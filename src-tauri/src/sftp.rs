//! Explorateur SFTP : navigation distante et locale, transferts.
//!
//! Chaque explorateur ouvre sa propre connexion SSH (même vérification de clé d'hôte et
//! même authentification que le terminal), puis le sous-système `sftp`.
//!
//! Point de sécurité : les noms de fichiers renvoyés par le serveur ne sont pas de
//! confiance. Un serveur malveillant pourrait renvoyer `../../.bashrc` pour écrire hors
//! du dossier de destination lors d'un téléchargement récursif : ces noms sont rejetés
//! (voir [`safe_name`]), et chaque chemin local est construit par [`local_child`], qui
//! applique aussi les règles de Windows (`C:x`, `CON`…) et vérifie le résultat.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, UNIX_EPOCH};

use russh::client;
use russh_sftp::client::SftpSession;
use russh_sftp::protocol::FileAttributes;
use serde::Serialize;
use tauri::ipc::Channel;
use tauri::{AppHandle, Manager, State};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::Semaphore;
use uuid::Uuid;

use crate::i18n::tr;
use crate::error::{CmdError, CmdResult};
use crate::ssh::{self, Asker, HostKeyVerifier, SessionEvent, Target};
use crate::state::AppState;

const CHUNK: usize = 256 * 1024;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(150);
const PARALLEL_TRANSFERS: usize = 3;
/// Surveillance de la connexion : fermeture constatée à chaque tour, aller-retour
/// (ping) régulier pour les coupures silencieuses (réseau perdu, mise en veille). Le
/// délai de réponse est large : pendant un téléchargement sur une ligne lente, la
/// réponse attend derrière les données déjà envoyées par le serveur.
const WATCH_INTERVAL: Duration = Duration::from_secs(2);
const PING_INTERVAL: Duration = Duration::from_secs(15);
const PING_TIMEOUT: Duration = Duration::from_secs(30);

// ───────────────────────────── État ─────────────────────────────

struct Conn {
    sftp: Arc<SftpSession>,
    // Garde la connexion SSH ouverte tant que l'explorateur existe.
    ssh: Arc<client::Handle<HostKeyVerifier>>,
    limiter: Arc<Semaphore>,
}

#[derive(Default)]
pub struct SftpManager {
    conns: Mutex<HashMap<Uuid, Conn>>,
    /// Incrémenté à chaque verrouillage : une connexion qui aboutit après un
    /// verrouillage est abandonnée au lieu de rester ouverte.
    lock_generation: AtomicU64,
    transfers: Mutex<HashMap<Uuid, Arc<AtomicBool>>>,
    events: Mutex<Option<Channel<TransferEvent>>>,
}

impl SftpManager {
    pub(crate) fn get(&self, id: Uuid) -> CmdResult<(Arc<SftpSession>, Arc<Semaphore>)> {
        let conns = self.conns.lock().unwrap_or_else(|p| p.into_inner());
        let c = conns.get(&id).ok_or_else(|| CmdError::new("no_session", tr!("err.sftp.closed")))?;
        if c.ssh.is_closed() {
            return Err(CmdError::new("no_session", tr!("err.sftp.connectionLost")));
        }
        Ok((c.sftp.clone(), c.limiter.clone()))
    }

    /// Vrai si la connexion était encore ouverte.
    pub fn close(&self, id: Uuid) -> bool {
        self.conns.lock().unwrap_or_else(|p| p.into_inner()).remove(&id).is_some()
    }

    fn is_open(&self, id: Uuid) -> bool {
        self.conns.lock().unwrap_or_else(|p| p.into_inner()).contains_key(&id)
    }

    /// Verrouillage : ferme les connexions et annule les transferts.
    pub fn close_all(&self) {
        let mut conns = self.conns.lock().unwrap_or_else(|p| p.into_inner());
        self.lock_generation.fetch_add(1, Ordering::AcqRel);
        conns.clear();
        drop(conns);
        for flag in self.transfers.lock().unwrap_or_else(|p| p.into_inner()).values() {
            flag.store(true, Ordering::Relaxed);
        }
    }

    fn emit(&self, event: TransferEvent) {
        if let Some(ch) = self.events.lock().unwrap_or_else(|p| p.into_inner()).as_ref() {
            let _ = ch.send(event);
        }
    }
}

// ───────────────────────────── Modèle ─────────────────────────────

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    name: String,
    path: String,
    kind: &'static str, // "dir" | "file" | "link"
    /// Pour un lien : vrai s'il pointe vers un dossier.
    is_dir: bool,
    size: u64,
    modified: Option<u64>,
    permissions: Option<String>,
    /// Bits de permission (`0o7777`), pour l'affichage en octal et la modification.
    mode: Option<u32>,
    /// Propriétaire et groupe : nom si le système le donne, sinon numéro.
    owner: Option<String>,
    group: Option<String>,
}

#[derive(Clone, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum TransferEvent {
    #[serde(rename_all = "camelCase")]
    Started { id: Uuid, sftp_id: Uuid, direction: &'static str, name: String, destination: String },
    #[serde(rename_all = "camelCase")]
    Progress { id: Uuid, done: u64, total: u64, files: u32 },
    #[serde(rename_all = "camelCase")]
    Finished { id: Uuid, error: Option<String>, cancelled: bool, skipped: u32 },
}

/// Nom de fichier acceptable comme composant de chemin (jamais de traversée).
pub fn safe_name(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', '\0'])
}

/// Nom acceptable par Windows pour un fichier : pas de lecteur (`C:x` remplacerait tout
/// le chemin de destination), de flux (`a:b`), de caractère interdit, de nom de
/// périphérique (`CON`, `nul.txt`…), ni de point ou d'espace final (retirés par Win32).
fn windows_name_ok(name: &str) -> bool {
    if name.contains([':', '<', '>', '"', '|', '?', '*']) || name.ends_with(['.', ' ']) {
        return false;
    }
    let stem = name.split('.').next().unwrap_or("").trim_end().to_ascii_uppercase();
    let device = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.as_bytes()[3].is_ascii_digit())
        || ((stem.starts_with("COM") || stem.starts_with("LPT"))
            && matches!(stem.get(3..), Some("¹" | "²" | "³")));
    !device
}

/// Chemin local d'un élément `name` du dossier `dir`, pour y écrire. `None` si le nom
/// n'est pas un simple nom de fichier sur ce système : le résultat est vérifié, pas
/// seulement le nom (sous Windows, `Path::join` remplace le chemin par un nom qui
/// commence par un lecteur).
pub fn local_child(dir: &Path, name: &str) -> Option<PathBuf> {
    if !safe_name(name) || name.chars().any(char::is_control) || name.len() > 255 {
        return None;
    }
    if cfg!(windows) && !windows_name_ok(name) {
        return None;
    }
    let mut parts = Path::new(name).components();
    match (parts.next(), parts.next()) {
        (Some(std::path::Component::Normal(_)), None) => Some(dir.join(name)),
        _ => None,
    }
}

fn new_local_path(dir: &Path, name: &str) -> CmdResult<PathBuf> {
    local_child(dir, name).ok_or_else(|| CmdError::invalid(tr!("err.sftp.badName")))
}

fn validate_new_name(name: &str) -> CmdResult<()> {
    if safe_name(name) && name.chars().count() <= 255 {
        Ok(())
    } else {
        Err(CmdError::invalid(tr!("err.sftp.badName")))
    }
}

pub fn join_remote(dir: &str, name: &str) -> String {
    if dir.ends_with('/') { format!("{dir}{name}") } else { format!("{dir}/{name}") }
}

fn remote_basename(path: &str) -> &str {
    path.trim_end_matches('/').rsplit('/').next().unwrap_or(path)
}

fn mode_string(mode: u32) -> String {
    let flags = [(0o400, 'r'), (0o200, 'w'), (0o100, 'x'), (0o040, 'r'), (0o020, 'w'), (0o010, 'x'), (0o004, 'r'), (0o002, 'w'), (0o001, 'x')];
    flags.iter().map(|&(bit, c)| if mode & bit != 0 { c } else { '-' }).collect()
}

/// Le détail vient du serveur (message d'état SFTP) : neutralisé.
pub(crate) fn sftp_err(e: russh_sftp::client::error::Error) -> CmdError {
    CmdError::new("sftp", tr!("err.sftp.generic", detail = crate::text::neutralize(&e.to_string(), 500)))
}

pub(crate) fn io_err(e: std::io::Error) -> CmdError {
    CmdError::new("io", tr!("err.sftp.local", detail = e))
}

fn sort_entries(entries: &mut [FileEntry]) {
    entries.sort_by(|a, b| {
        b.is_dir.cmp(&a.is_dir).then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
}

// ───────────────────────────── Connexion ─────────────────────────────

#[tauri::command]
pub fn sftp_open(app: AppHandle, host_id: Uuid, events: Channel<SessionEvent>) -> CmdResult<Uuid> {
    let target = Target::load(&app, host_id)?;
    let id = Uuid::new_v4();
    let generation = app.state::<SftpManager>().lock_generation.load(Ordering::Acquire);
    tauri::async_runtime::spawn(async move {
        let asker = Asker::new(&app, &events);
        match connect(&asker, target).await {
            Ok((sftp, ssh_handle, home, security)) => {
                let ssh = Arc::new(ssh_handle);
                let registered = {
                    let manager = app.state::<SftpManager>();
                    let mut conns = manager.conns.lock().unwrap_or_else(|p| p.into_inner());
                    let current = manager.lock_generation.load(Ordering::Acquire) == generation;
                    if current {
                        let limiter = Arc::new(Semaphore::new(PARALLEL_TRANSFERS));
                        conns.insert(id, Conn { sftp: Arc::new(sftp), ssh: ssh.clone(), limiter });
                    }
                    current
                };
                if !registered {
                    let _ = events.send(SessionEvent::Closed {
                        error: Some(tr!("err.sftp.lockedAbort")),
                    });
                    return;
                }
                let _ = events.send(SessionEvent::SftpReady { home, security });
                watch(&app, id, &ssh).await;
                // Connexion perdue alors que l'explorateur était ouvert : fermée ici, et
                // l'interface propose de se reconnecter, comme pour un terminal.
                if app.state::<SftpManager>().close(id) {
                    app.state::<crate::sftp_edit::EditManager>().stop_session(id);
                    let _ = events.send(SessionEvent::Closed { error: Some(tr!("err.sftp.connectionLost")) });
                }
            }
            Err(error) => {
                let _ = events.send(SessionEvent::Closed { error: Some(error) });
            }
        }
    });
    Ok(id)
}

/// Rend la main quand la connexion est perdue, ou quand l'explorateur a été fermé
/// (onglet, déconnexion, verrouillage).
async fn watch(app: &AppHandle, id: Uuid, ssh: &client::Handle<HostKeyVerifier>) {
    let mut last_ping = Instant::now();
    loop {
        tokio::time::sleep(WATCH_INTERVAL).await;
        if !app.state::<SftpManager>().is_open(id) || ssh.is_closed() {
            return;
        }
        if last_ping.elapsed() >= PING_INTERVAL {
            if !matches!(tokio::time::timeout(PING_TIMEOUT, ssh.send_ping()).await, Ok(Ok(()))) {
                return;
            }
            last_ping = Instant::now();
        }
    }
}

async fn connect(
    asker: &Asker,
    target: Target,
) -> Result<(SftpSession, client::Handle<HostKeyVerifier>, String, ssh::Security), String> {
    let (session, security) = ssh::establish(asker, target).await?;
    let channel = session.channel_open_session().await.map_err(|e| tr!("err.ssh.channel", detail = e))?;
    channel
        .request_subsystem(true, "sftp")
        .await
        .map_err(|e| tr!("err.sftp.refused", detail = e))?;
    let sftp = SftpSession::new(channel.into_stream()).await.map_err(|e| tr!("err.sftp.init", detail = e))?;
    let home = sftp.canonicalize(".").await.unwrap_or_else(|_| "/".into());
    Ok((sftp, session, home, security))
}

#[tauri::command]
pub fn sftp_close(mgr: State<'_, SftpManager>, edits: State<'_, crate::sftp_edit::EditManager>, sftp_id: Uuid) {
    edits.stop_session(sftp_id);
    mgr.close(sftp_id);
}

// ───────────────────────────── Navigation distante ─────────────────────────────

fn remote_entry(dir: &str, name: String, attrs: &FileAttributes, target_is_dir: bool) -> FileEntry {
    let ft = attrs.file_type();
    let kind = if ft.is_dir() { "dir" } else if ft.is_symlink() { "link" } else { "file" };
    FileEntry {
        path: join_remote(dir, &name),
        name,
        kind,
        is_dir: ft.is_dir() || (ft.is_symlink() && target_is_dir),
        size: attrs.len(),
        modified: attrs.mtime.map(u64::from),
        permissions: attrs.permissions.map(mode_string),
        mode: attrs.permissions.map(|m| m & 0o7777),
        owner: attrs.user.clone().map(|u| crate::text::neutralize(&u, 64)).or(attrs.uid.map(|u| u.to_string())),
        group: attrs.group.clone().map(|g| crate::text::neutralize(&g, 64)).or(attrs.gid.map(|g| g.to_string())),
    }
}

#[tauri::command]
pub async fn sftp_list(
    state: State<'_, AppState>,
    mgr: State<'_, SftpManager>,
    sftp_id: Uuid,
    path: String,
) -> CmdResult<Vec<FileEntry>> {
    state.require_unlocked()?;
    let (sftp, _) = mgr.get(sftp_id)?;
    let dir = sftp.canonicalize(path).await.map_err(sftp_err)?;
    let mut entries = Vec::new();
    for entry in sftp.read_dir(dir.clone()).await.map_err(sftp_err)? {
        let name = entry.file_name();
        // Noms dangereux ou absurdes renvoyés par le serveur : ignorés.
        if !safe_name(&name) {
            continue;
        }
        let attrs = entry.metadata();
        let link_to_dir = if attrs.file_type().is_symlink() {
            sftp.metadata(join_remote(&dir, &name)).await.map(|m| m.file_type().is_dir()).unwrap_or(false)
        } else {
            false
        };
        entries.push(remote_entry(&dir, name, &attrs, link_to_dir));
    }
    sort_entries(&mut entries);
    Ok(entries)
}

/// Résout un chemin distant (`~`, `..`, liens) en chemin absolu.
#[tauri::command]
pub async fn sftp_realpath(
    state: State<'_, AppState>,
    mgr: State<'_, SftpManager>,
    sftp_id: Uuid,
    path: String,
) -> CmdResult<String> {
    state.require_unlocked()?;
    let (sftp, _) = mgr.get(sftp_id)?;
    sftp.canonicalize(path).await.map_err(sftp_err)
}

#[tauri::command]
pub async fn sftp_mkdir(
    state: State<'_, AppState>,
    mgr: State<'_, SftpManager>,
    sftp_id: Uuid,
    dir: String,
    name: String,
) -> CmdResult<()> {
    state.require_unlocked()?;
    validate_new_name(&name)?;
    let (sftp, _) = mgr.get(sftp_id)?;
    sftp.create_dir(join_remote(&dir, &name)).await.map_err(sftp_err)
}

#[tauri::command]
pub async fn sftp_rename(
    state: State<'_, AppState>,
    mgr: State<'_, SftpManager>,
    sftp_id: Uuid,
    path: String,
    new_name: String,
) -> CmdResult<()> {
    state.require_unlocked()?;
    validate_new_name(&new_name)?;
    let (sftp, _) = mgr.get(sftp_id)?;
    let parent = path.trim_end_matches('/').rsplit_once('/').map(|(p, _)| if p.is_empty() { "/" } else { p }).unwrap_or(".");
    sftp.rename(path.clone(), join_remote(parent, &new_name)).await.map_err(sftp_err)
}

/// Déplacement vers un autre dossier du serveur (glisser sur un dossier, « Déplacer
/// vers… ») : renommage par le serveur, sans copie. Jamais par-dessus un élément
/// existant ; arrêt au premier échec (les éléments déjà déplacés le restent).
#[tauri::command]
pub async fn sftp_move(
    state: State<'_, AppState>,
    mgr: State<'_, SftpManager>,
    sftp_id: Uuid,
    paths: Vec<String>,
    destination: String,
) -> CmdResult<()> {
    state.require_unlocked()?;
    let (sftp, _) = mgr.get(sftp_id)?;
    let dest = sftp.canonicalize(destination).await.map_err(sftp_err)?;
    for path in &paths {
        let source = path.trim_end_matches('/');
        let name = remote_basename(source);
        validate_new_name(name)?;
        if dest == source || dest.starts_with(&format!("{source}/")) {
            return Err(CmdError::invalid(tr!("err.sftp.moveInside", name = crate::text::neutralize(name, 255))));
        }
        let target = join_remote(&dest, name);
        if target == source {
            continue;
        }
        if sftp.symlink_metadata(target.clone()).await.is_ok() {
            return Err(CmdError::invalid(tr!("err.sftp.existsIn", name = crate::text::neutralize(name, 255))));
        }
        sftp.rename(source.to_string(), target).await.map_err(sftp_err)?;
    }
    Ok(())
}

#[tauri::command]
pub async fn sftp_delete(
    state: State<'_, AppState>,
    mgr: State<'_, SftpManager>,
    sftp_id: Uuid,
    paths: Vec<String>,
) -> CmdResult<()> {
    state.require_unlocked()?;
    let (sftp, _) = mgr.get(sftp_id)?;
    for path in paths {
        remove_remote(&sftp, &path, 0).await?;
    }
    Ok(())
}

/// Suppression récursive, bornée en profondeur comme le téléchargement. Les liens
/// symboliques sont supprimés, jamais suivis.
fn remove_remote<'a>(
    sftp: &'a SftpSession,
    path: &'a str,
    depth: u32,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = CmdResult<()>> + Send + 'a>> {
    Box::pin(async move {
        if depth > MAX_SIZE_DEPTH {
            return Err(CmdError::invalid(tr!("err.sftp.tooDeep", path = path, count = MAX_SIZE_DEPTH)));
        }
        let meta = sftp.symlink_metadata(path).await.map_err(sftp_err)?;
        if meta.file_type().is_dir() {
            for entry in sftp.read_dir(path).await.map_err(sftp_err)? {
                let name = entry.file_name();
                if safe_name(&name) {
                    remove_remote(sftp, &join_remote(path, &name), depth + 1).await?;
                }
            }
            sftp.remove_dir(path).await.map_err(sftp_err)
        } else {
            sftp.remove_file(path).await.map_err(sftp_err)
        }
    })
}

// ───────────────────────────── Navigation locale ─────────────────────────────

#[tauri::command]
pub fn local_home() -> String {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("/")).to_string_lossy().into_owned()
}

/// Droits Unix d'un fichier local (absents sous Windows, qui utilise des ACL).
#[cfg(unix)]
fn local_permissions(meta: &std::fs::Metadata) -> Option<String> {
    use std::os::unix::fs::PermissionsExt;
    Some(mode_string(meta.permissions().mode()))
}

#[cfg(not(unix))]
fn local_permissions(_meta: &std::fs::Metadata) -> Option<String> {
    None
}

#[cfg(unix)]
fn local_mode(meta: &std::fs::Metadata) -> Option<u32> {
    use std::os::unix::fs::PermissionsExt;
    Some(meta.permissions().mode() & 0o7777)
}

#[cfg(not(unix))]
fn local_mode(_meta: &std::fs::Metadata) -> Option<u32> {
    None
}

/// Propriétaire et groupe d'un fichier local (noms des comptes du système).
#[cfg(unix)]
fn local_owner(meta: &std::fs::Metadata) -> (Option<String>, Option<String>) {
    use std::os::unix::fs::MetadataExt;
    (Some(crate::platform::account_name(meta.uid(), false)), Some(crate::platform::account_name(meta.gid(), true)))
}

#[cfg(not(unix))]
fn local_owner(_meta: &std::fs::Metadata) -> (Option<String>, Option<String>) {
    (None, None)
}

/// Propriétés à jour d'un fichier distant (pour la fenêtre « Propriétés »).
#[tauri::command]
pub async fn sftp_stat(
    state: State<'_, AppState>,
    mgr: State<'_, SftpManager>,
    sftp_id: Uuid,
    path: String,
) -> CmdResult<FileEntry> {
    state.require_unlocked()?;
    let (sftp, _) = mgr.get(sftp_id)?;
    let attrs = sftp.symlink_metadata(path.clone()).await.map_err(sftp_err)?;
    let link_to_dir = attrs.file_type().is_symlink()
        && sftp.metadata(path.clone()).await.map(|m| m.file_type().is_dir()).unwrap_or(false);
    let (dir, name) = split_remote(&path);
    Ok(remote_entry(&dir, name, &attrs, link_to_dir))
}

/// Modifie les permissions d'un fichier distant (bits `0o7777`).
#[tauri::command]
pub async fn sftp_chmod(
    state: State<'_, AppState>,
    mgr: State<'_, SftpManager>,
    sftp_id: Uuid,
    path: String,
    mode: u32,
) -> CmdResult<()> {
    state.require_unlocked()?;
    check_mode(mode)?;
    let (sftp, _) = mgr.get(sftp_id)?;
    let mut attrs = FileAttributes::empty();
    attrs.permissions = Some(mode);
    sftp.set_metadata(path, attrs).await.map_err(sftp_err)
}

/// Propriétés à jour d'un fichier local.
#[tauri::command(async)]
pub fn local_stat(state: State<'_, AppState>, path: String) -> CmdResult<FileEntry> {
    state.require_unlocked()?;
    let p = PathBuf::from(&path);
    let meta = std::fs::symlink_metadata(&p).map_err(io_err)?;
    let target_is_dir = meta.file_type().is_symlink() && p.is_dir();
    Ok(local_entry(&p, &meta, target_is_dir))
}

/// Modifie les permissions d'un fichier local (Unix seulement : Windows utilise des
/// listes de contrôle d'accès).
#[tauri::command(async)]
pub fn local_chmod(state: State<'_, AppState>, path: String, mode: u32) -> CmdResult<()> {
    state.require_unlocked()?;
    check_mode(mode)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // Jamais à travers un lien : on modifierait sa cible.
        let meta = std::fs::symlink_metadata(&path).map_err(io_err)?;
        if meta.file_type().is_symlink() {
            return Err(CmdError::invalid(tr!("err.sftp.chmodUnsupported")));
        }
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).map_err(io_err)
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Err(CmdError::invalid(tr!("err.sftp.chmodUnsupported")))
    }
}

fn check_mode(mode: u32) -> CmdResult<()> {
    if mode > 0o7777 {
        return Err(CmdError::invalid(tr!("err.sftp.badMode")));
    }
    Ok(())
}

/// Dossier parent et nom d'un chemin distant (« / » pour la racine).
pub(crate) fn split_remote(path: &str) -> (String, String) {
    let trimmed = path.trim_end_matches('/');
    match trimmed.rfind('/') {
        Some(0) => ("/".into(), trimmed[1..].into()),
        Some(i) => (trimmed[..i].into(), trimmed[i + 1..].into()),
        None => (".".into(), trimmed.into()),
    }
}

/// Chemin local affiché. Sous Windows, `canonicalize` renvoie la forme étendue
/// (« \\?\C:\… », « \\?\UNC\serveur\… ») : forme usuelle, acceptée partout ailleurs.
fn display_path(path: &Path) -> String {
    let s = path.to_string_lossy();
    if cfg!(windows) {
        if let Some(rest) = s.strip_prefix(r"\\?\UNC\") {
            return format!(r"\\{rest}");
        }
        if let Some(rest) = s.strip_prefix(r"\\?\") {
            return rest.to_owned();
        }
    }
    s.into_owned()
}

/// Racine « Ce PC » sous Windows (chemin vide) : les lecteurs présents.
fn local_drives() -> Vec<FileEntry> {
    if !cfg!(windows) {
        return Vec::new();
    }
    (b'A'..=b'Z')
        .filter_map(|letter| {
            let root = format!("{}:\\", letter as char);
            std::fs::metadata(&root).ok().filter(std::fs::Metadata::is_dir)?;
            Some(FileEntry {
                name: format!("{}:", letter as char),
                path: root,
                kind: "dir",
                is_dir: true,
                size: 0,
                modified: None,
                permissions: None,
                mode: None,
                owner: None,
                group: None,
            })
        })
        .collect()
}

fn local_entry(path: &Path, meta: &std::fs::Metadata, target_is_dir: bool) -> FileEntry {
    let ft = meta.file_type();
    let kind = if ft.is_dir() { "dir" } else if ft.is_symlink() { "link" } else { "file" };
    FileEntry {
        name: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        path: display_path(path),
        kind,
        is_dir: ft.is_dir() || (ft.is_symlink() && target_is_dir),
        size: meta.len(),
        modified: meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map(|d| d.as_secs()),
        permissions: local_permissions(meta),
        mode: local_mode(meta),
        owner: local_owner(meta).0,
        group: local_owner(meta).1,
    }
}

#[tauri::command]
pub async fn local_list(state: State<'_, AppState>, path: String) -> CmdResult<Vec<FileEntry>> {
    state.require_unlocked()?;
    tauri::async_runtime::spawn_blocking(move || {
        if cfg!(windows) && path.is_empty() {
            return Ok(local_drives());
        }
        let dir = std::fs::canonicalize(&path).map_err(io_err)?;
        let mut entries = Vec::new();
        for entry in std::fs::read_dir(&dir).map_err(io_err)?.flatten() {
            let p = entry.path();
            let Ok(meta) = std::fs::symlink_metadata(&p) else { continue };
            let target_is_dir = meta.file_type().is_symlink() && p.is_dir();
            entries.push(local_entry(&p, &meta, target_is_dir));
        }
        sort_entries(&mut entries);
        Ok(entries)
    })
    .await
    .map_err(|_| CmdError::new("internal", tr!("err.interrupted")))?
}

#[tauri::command(async)]
pub fn local_realpath(state: State<'_, AppState>, path: String) -> CmdResult<String> {
    state.require_unlocked()?;
    if cfg!(windows) && path.is_empty() {
        return Ok(path);
    }
    std::fs::canonicalize(path).map(|p| display_path(&p)).map_err(io_err)
}

#[tauri::command(async)]
pub fn local_mkdir(state: State<'_, AppState>, dir: String, name: String) -> CmdResult<()> {
    state.require_unlocked()?;
    std::fs::create_dir(new_local_path(Path::new(&dir), &name)?).map_err(io_err)
}

#[tauri::command(async)]
pub fn local_rename(state: State<'_, AppState>, path: String, new_name: String) -> CmdResult<()> {
    state.require_unlocked()?;
    let p = PathBuf::from(&path);
    let parent = p.parent().ok_or_else(|| CmdError::invalid(tr!("err.sftp.badPath")))?;
    let target = new_local_path(parent, &new_name)?;
    if target.exists() {
        return Err(CmdError::invalid(tr!("err.sftp.exists")));
    }
    std::fs::rename(&p, target).map_err(io_err)
}

/// Déplacement vers un autre dossier de l'ordinateur, mêmes règles que [`sftp_move`].
#[tauri::command(async)]
pub fn local_move(state: State<'_, AppState>, paths: Vec<String>, destination: String) -> CmdResult<()> {
    state.require_unlocked()?;
    move_local(&paths, Path::new(&destination))
}

fn move_local(paths: &[String], dest: &Path) -> CmdResult<()> {
    if !dest.is_dir() {
        return Err(CmdError::invalid(tr!("err.sftp.badPath")));
    }
    for path in paths {
        let source = PathBuf::from(path);
        let name = source.file_name().and_then(|n| n.to_str()).ok_or_else(|| CmdError::invalid(tr!("err.sftp.badName")))?;
        // Comparaison par composants : « /a/b » ne commence pas par « /a/bc ».
        if dest.starts_with(&source) {
            return Err(CmdError::invalid(tr!("err.sftp.moveInside", name = name)));
        }
        let target = new_local_path(dest, name)?;
        if target == source {
            continue;
        }
        if target.symlink_metadata().is_ok() {
            return Err(CmdError::invalid(tr!("err.sftp.existsIn", name = name)));
        }
        std::fs::rename(&source, &target).map_err(io_err)?;
    }
    Ok(())
}

/// Les fichiers locaux vont à la corbeille (récupérables), jamais supprimés définitivement.
#[tauri::command(async)]
pub fn local_trash(state: State<'_, AppState>, paths: Vec<String>) -> CmdResult<()> {
    state.require_unlocked()?;
    trash::delete_all(&paths).map_err(|e| CmdError::new("io", tr!("err.sftp.trash", detail = e)))
}

// ───────────────────────────── Transferts ─────────────────────────────

#[tauri::command]
pub fn transfers_subscribe(mgr: State<'_, SftpManager>, events: Channel<TransferEvent>) {
    *mgr.events.lock().unwrap_or_else(|p| p.into_inner()) = Some(events);
}

#[tauri::command]
pub fn transfer_cancel(mgr: State<'_, SftpManager>, transfer_id: Uuid) {
    if let Some(flag) = mgr.transfers.lock().unwrap_or_else(|p| p.into_inner()).get(&transfer_id) {
        flag.store(true, Ordering::Relaxed);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Direction {
    Upload,
    Download,
}

/// Progression partagée d'un transfert (éventuellement récursif).
struct Job {
    id: Uuid,
    app: AppHandle,
    sftp: Arc<SftpSession>,
    cancel: Arc<AtomicBool>,
    overwrite: bool,
    total: u64,
    done: u64,
    files: u32,
    skipped: u32,
    last_emit: Instant,
}

impl Job {
    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    fn advance(&mut self, n: u64) {
        self.done += n;
        if self.last_emit.elapsed() >= PROGRESS_INTERVAL {
            self.last_emit = Instant::now();
            self.emit_progress();
        }
    }

    fn emit_progress(&self) {
        self.app.state::<SftpManager>().emit(TransferEvent::Progress {
            id: self.id,
            done: self.done,
            total: self.total,
            files: self.files,
        });
    }
}

const CANCELLED: &str = "\u{0}cancelled";

#[tauri::command]
pub fn sftp_upload(
    state: State<'_, AppState>,
    app: AppHandle,
    sftp_id: Uuid,
    local_paths: Vec<String>,
    remote_dir: String,
    overwrite: bool,
) -> CmdResult<Vec<Uuid>> {
    state.require_unlocked()?;
    start_transfers(app, sftp_id, Direction::Upload, local_paths, remote_dir, overwrite)
}

#[tauri::command]
pub fn sftp_download(
    state: State<'_, AppState>,
    app: AppHandle,
    sftp_id: Uuid,
    remote_paths: Vec<String>,
    local_dir: String,
    overwrite: bool,
) -> CmdResult<Vec<Uuid>> {
    state.require_unlocked()?;
    start_transfers(app, sftp_id, Direction::Download, remote_paths, local_dir, overwrite)
}

fn start_transfers(
    app: AppHandle,
    sftp_id: Uuid,
    direction: Direction,
    sources: Vec<String>,
    destination: String,
    overwrite: bool,
) -> CmdResult<Vec<Uuid>> {
    let mgr = app.state::<SftpManager>();
    let (sftp, limiter) = mgr.get(sftp_id)?;
    let mut ids = Vec::new();
    for source in sources {
        let id = Uuid::new_v4();
        let cancel = Arc::new(AtomicBool::new(false));
        mgr.transfers.lock().unwrap_or_else(|p| p.into_inner()).insert(id, cancel.clone());
        let name = match direction {
            Direction::Upload => Path::new(&source).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
            Direction::Download => remote_basename(&source).to_string(),
        };
        mgr.emit(TransferEvent::Started {
            id,
            sftp_id,
            direction: if direction == Direction::Upload { "upload" } else { "download" },
            name: name.clone(),
            destination: destination.clone(),
        });

        let (app, sftp, limiter, destination) = (app.clone(), sftp.clone(), limiter.clone(), destination.clone());
        tauri::async_runtime::spawn(async move {
            let _permit = limiter.acquire_owned().await;
            let mut job = Job { id, app: app.clone(), sftp, cancel, overwrite, total: 0, done: 0, files: 0, skipped: 0, last_emit: Instant::now() };
            let result = match direction {
                Direction::Upload => upload(&mut job, &source, &destination, &name).await,
                Direction::Download => download(&mut job, &source, &destination, &name).await,
            };
            job.emit_progress();
            let (error, cancelled) = match result {
                Ok(()) => (None, false),
                Err(e) if e == CANCELLED || job.cancelled() => (None, true),
                // Les messages reprennent des chemins et des textes du serveur.
                Err(e) => (Some(crate::text::neutralize(&e, 1000)), false),
            };
            let mgr = app.state::<SftpManager>();
            mgr.transfers.lock().unwrap_or_else(|p| p.into_inner()).remove(&id);
            mgr.emit(TransferEvent::Finished { id, error, cancelled, skipped: job.skipped });
        });
        ids.push(id);
    }
    Ok(ids)
}

// ── Envoi ──

fn local_size(path: &Path) -> u64 {
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.is_dir() => std::fs::read_dir(path)
            .map(|rd| rd.flatten().map(|e| local_size(&e.path())).sum())
            .unwrap_or(0),
        Ok(m) if m.is_file() => m.len(),
        _ => 0,
    }
}

async fn upload(job: &mut Job, source: &str, remote_dir: &str, name: &str) -> Result<(), String> {
    let src = PathBuf::from(source);
    job.total = tokio::task::spawn_blocking({
        let src = src.clone();
        move || local_size(&src)
    })
    .await
    .unwrap_or(0);
    upload_item(job, &src, &join_remote(remote_dir, name)).await
}

fn upload_item<'a>(
    job: &'a mut Job,
    src: &'a Path,
    dest: &'a str,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'a>> {
    Box::pin(async move {
        if job.cancelled() {
            return Err(CANCELLED.into());
        }
        let meta = tokio::fs::symlink_metadata(src).await.map_err(|e| tr!("err.sftp.pathError", path = src.display(), detail = e))?;
        if meta.is_dir() {
            if !job.sftp.try_exists(dest).await.unwrap_or(false) {
                job.sftp.create_dir(dest).await.map_err(|e| tr!("err.sftp.create", path = dest, detail = e))?;
            }
            let mut rd = tokio::fs::read_dir(src).await.map_err(|e| e.to_string())?;
            while let Some(entry) = rd.next_entry().await.map_err(|e| e.to_string())? {
                let name = entry.file_name().to_string_lossy().into_owned();
                upload_item(job, &entry.path(), &join_remote(dest, &name)).await?;
            }
            Ok(())
        } else if meta.is_file() {
            upload_file(job, src, dest, meta.len()).await
        } else {
            // Liens symboliques et fichiers spéciaux : ignorés (jamais suivis).
            job.skipped += 1;
            Ok(())
        }
    })
}

async fn upload_file(job: &mut Job, src: &Path, dest: &str, size: u64) -> Result<(), String> {
    if !job.overwrite && job.sftp.try_exists(dest).await.unwrap_or(false) {
        job.skipped += 1;
        job.advance(size);
        return Ok(());
    }
    let mut input = tokio::fs::File::open(src).await.map_err(|e| tr!("err.sftp.pathError", path = src.display(), detail = e))?;
    let mut output = job.sftp.create(dest).await.map_err(|e| tr!("err.sftp.writing", path = dest, detail = e))?;
    let mut buf = vec![0u8; CHUNK];
    loop {
        if job.cancelled() {
            drop(output);
            let _ = job.sftp.remove_file(dest).await;
            return Err(CANCELLED.into());
        }
        let n = input.read(&mut buf).await.map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        output.write_all(&buf[..n]).await.map_err(|e| tr!("err.sftp.writing", path = dest, detail = e))?;
        job.advance(n as u64);
    }
    output.shutdown().await.map_err(|e| tr!("err.sftp.writing", path = dest, detail = e))?;
    job.files += 1;
    Ok(())
}

// ── Téléchargement ──

/// Profondeur maximale explorée pour estimer la taille d'un dossier distant : un
/// serveur malveillant pourrait présenter une arborescence sans fin.
const MAX_SIZE_DEPTH: u32 = 64;

fn remote_size<'a>(
    sftp: &'a SftpSession,
    path: &'a str,
    cancel: &'a AtomicBool,
    depth: u32,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = u64> + Send + 'a>> {
    Box::pin(async move {
        if depth > MAX_SIZE_DEPTH || cancel.load(Ordering::Relaxed) {
            return 0;
        }
        let Ok(meta) = sftp.symlink_metadata(path).await else { return 0 };
        if meta.file_type().is_dir() {
            let mut total = 0;
            if let Ok(rd) = sftp.read_dir(path).await {
                for entry in rd {
                    if cancel.load(Ordering::Relaxed) {
                        break;
                    }
                    let name = entry.file_name();
                    if safe_name(&name) {
                        total += remote_size(sftp, &join_remote(path, &name), cancel, depth + 1).await;
                    }
                }
            }
            total
        } else if meta.file_type().is_file() {
            meta.len()
        } else {
            0
        }
    })
}

/// Délai maximal sans recevoir de données pendant un téléchargement.
const READ_STALL: Duration = Duration::from_secs(60);

/// Quantité maximale acceptée pour un fichier annoncé à `size` octets : le double,
/// plus 64 Mio (un journal peut grossir pendant le téléchargement). Au-delà, le
/// serveur envoie plus qu'annoncé et le téléchargement est interrompu, au lieu de
/// remplir le disque.
fn download_limit(size: u64) -> u64 {
    size.saturating_mul(2).saturating_add(64 * 1024 * 1024)
}

async fn download(job: &mut Job, source: &str, local_dir: &str, name: &str) -> Result<(), String> {
    let Some(dest) = local_child(Path::new(local_dir), name) else {
        return Err(tr!("err.sftp.refusedName", name = name));
    };
    job.total = remote_size(&job.sftp.clone(), source, &job.cancel.clone(), 0).await;
    download_item(job, source, &dest, 0).await
}

fn download_item<'a>(
    job: &'a mut Job,
    src: &'a str,
    dest: &'a Path,
    depth: u32,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + 'a>> {
    Box::pin(async move {
        if job.cancelled() {
            return Err(CANCELLED.into());
        }
        if depth > MAX_SIZE_DEPTH {
            return Err(tr!("err.sftp.tooDeep", path = src, count = MAX_SIZE_DEPTH));
        }
        let meta = job.sftp.symlink_metadata(src).await.map_err(|e| tr!("err.sftp.pathError", path = src, detail = e))?;
        let ft = meta.file_type();
        if ft.is_dir() {
            match tokio::fs::symlink_metadata(dest).await {
                Ok(m) if m.is_dir() => {}
                Ok(_) => return Err(tr!("err.sftp.notDir", path = dest.display())),
                Err(_) => tokio::fs::create_dir(dest).await.map_err(|e| tr!("err.sftp.pathError", path = dest.display(), detail = e))?,
            }
            let entries: Vec<String> = job
                .sftp
                .read_dir(src)
                .await
                .map_err(|e| tr!("err.sftp.pathError", path = src, detail = e))?
                .map(|e| e.file_name())
                .collect();
            for name in entries {
                let Some(child) = local_child(dest, &name) else {
                    job.skipped += 1;
                    continue;
                };
                download_item(job, &join_remote(src, &name), &child, depth + 1).await?;
            }
            Ok(())
        } else if ft.is_file() {
            download_file(job, src, dest, meta.len()).await
        } else {
            job.skipped += 1;
            Ok(())
        }
    })
}

/// Nom du fichier temporaire d'un téléchargement : `.<nom>.part-<id>`, le nom étant
/// raccourci pour rester sous la limite de 255 octets des systèmes de fichiers.
fn part_name(name: &str, id: &str) -> String {
    let mut end = name.len().min(255 - ".".len() - ".part-".len() - id.len());
    while !name.is_char_boundary(end) {
        end -= 1;
    }
    format!(".{}.part-{id}", &name[..end])
}

async fn download_file(job: &mut Job, src: &str, dest: &Path, size: u64) -> Result<(), String> {
    // Ne jamais écrire à travers un lien symbolique local existant.
    if let Ok(m) = tokio::fs::symlink_metadata(dest).await {
        if m.file_type().is_symlink() || !job.overwrite {
            job.skipped += 1;
            job.advance(size);
            return Ok(());
        }
    }
    let part = dest.with_file_name(part_name(
        &dest.file_name().map(|n| n.to_string_lossy()).unwrap_or_default(),
        &job.id.simple().to_string()[..8],
    ));
    let mut input = job.sftp.open(src).await.map_err(|e| tr!("err.sftp.reading", path = src, detail = e))?;
    let mut output = tokio::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&part)
        .await
        .map_err(|e| tr!("err.sftp.pathError", path = dest.display(), detail = e))?;
    let mut buf = vec![0u8; CHUNK];
    let limit = download_limit(size);
    let result: Result<(), String> = async {
        let mut received: u64 = 0;
        loop {
            if job.cancelled() {
                return Err(CANCELLED.into());
            }
            let n = match tokio::time::timeout(READ_STALL, input.read(&mut buf)).await {
                Err(_) => return Err(tr!("err.sftp.readTimeout", path = src)),
                Ok(r) => r.map_err(|e| tr!("err.sftp.reading", path = src, detail = e))?,
            };
            if n == 0 {
                break;
            }
            received += n as u64;
            if received > limit {
                return Err(tr!("err.sftp.tooMuch", path = src, size = size));
            }
            output.write_all(&buf[..n]).await.map_err(|e| e.to_string())?;
            job.advance(n as u64);
        }
        output.sync_all().await.map_err(|e| e.to_string())?;
        Ok(())
    }
    .await;
    drop(output);
    match result {
        Ok(()) => {
            tokio::fs::rename(&part, dest).await.map_err(|e| tr!("err.sftp.pathError", path = dest.display(), detail = e))?;
            job.files += 1;
            Ok(())
        }
        Err(e) => {
            let _ = tokio::fs::remove_file(&part).await;
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn move_local_into_subfolder() {
        let root = std::env::temp_dir().join(format!("quayline-move-{}", Uuid::new_v4()));
        let sub = root.join("sub");
        std::fs::create_dir_all(sub.join("inner")).unwrap();
        std::fs::write(root.join("a.txt"), "a").unwrap();
        std::fs::write(root.join("b.txt"), "b").unwrap();
        std::fs::write(sub.join("b.txt"), "déjà là").unwrap();
        let s = |p: PathBuf| p.to_string_lossy().into_owned();

        // Déplacement simple.
        move_local(&[s(root.join("a.txt"))], &sub).unwrap();
        assert!(!root.join("a.txt").exists() && sub.join("a.txt").exists());
        // Jamais par-dessus un élément existant.
        assert!(move_local(&[s(root.join("b.txt"))], &sub).is_err());
        assert_eq!(std::fs::read_to_string(sub.join("b.txt")).unwrap(), "déjà là");
        assert!(root.join("b.txt").exists());
        // Un dossier ne va ni dans lui-même ni dans l'un de ses sous-dossiers.
        assert!(move_local(&[s(sub.clone())], &sub).is_err());
        assert!(move_local(&[s(sub.clone())], &sub.join("inner")).is_err());
        // Vers le dossier parent.
        move_local(&[s(sub.join("a.txt"))], &root).unwrap();
        assert!(root.join("a.txt").exists());
        // Destination absente.
        assert!(move_local(&[s(root.join("a.txt"))], &root.join("absent")).is_err());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn download_limit_leaves_room_but_stays_bounded() {
        assert_eq!(download_limit(0), 64 * 1024 * 1024);
        assert_eq!(download_limit(1_000), 2_000 + 64 * 1024 * 1024);
        assert_eq!(download_limit(u64::MAX), u64::MAX);
    }

    #[test]
    fn rejects_traversal_names() {
        for bad in ["", ".", "..", "../etc", "a/b", "a\\b", "x\0y"] {
            assert!(!safe_name(bad), "{bad:?} devrait être refusé");
        }
        for ok in ["fichier.txt", ".bashrc", "..cache", "nom avec espaces", "été"] {
            assert!(safe_name(ok), "{ok:?} devrait être accepté");
        }
    }

    #[test]
    fn local_children_stay_in_their_folder() {
        let dir = Path::new("dest");
        assert_eq!(local_child(dir, "fichier.txt"), Some(dir.join("fichier.txt")));
        for bad in ["", "..", "a/b", "a\\b", "x\ny", "x\u{1b}y", &"a".repeat(256)] {
            assert_eq!(local_child(dir, bad), None, "{bad:?} devrait être refusé");
        }
        for bad in ["C:evil.dll", "x:flux", "CON", "nul.txt", "Com1", "LPT9.log", "a.", "a ", "a?b", "a*", "COM¹"] {
            assert!(!windows_name_ok(bad), "{bad:?} devrait être refusé sous Windows");
        }
        for ok in ["fichier.txt", ".bashrc", "console.log", "COM10", "connexion", "a..b"] {
            assert!(windows_name_ok(ok), "{ok:?} devrait être accepté sous Windows");
        }
        if cfg!(windows) {
            assert_eq!(local_child(Path::new(r"C:\Users\x"), "C:evil.dll"), None);
        }
    }

    #[test]
    fn remote_paths_split_and_modes_are_checked() {
        assert_eq!(split_remote("/etc/hosts"), ("/etc".into(), "hosts".into()));
        assert_eq!(split_remote("/hosts"), ("/".into(), "hosts".into()));
        assert_eq!(split_remote("/srv/app/"), ("/srv".into(), "app".into()));
        assert!(check_mode(0o755).is_ok() && check_mode(0o4755).is_ok());
        assert!(check_mode(0o10000).is_err());
        assert_eq!(mode_string(0o640), "rw-r-----");
    }

    #[test]
    fn part_names_fit_the_file_system() {
        assert_eq!(part_name("a.txt", "12345678"), ".a.txt.part-12345678");
        let long = "é".repeat(127);
        let part = part_name(&long, "12345678");
        assert!(part.len() <= 255 && part.ends_with(".part-12345678"));
    }

    #[test]
    fn remote_paths() {
        assert_eq!(join_remote("/", "etc"), "/etc");
        assert_eq!(join_remote("/home/demo", "a.txt"), "/home/demo/a.txt");
        assert_eq!(remote_basename("/home/demo/dossier/"), "dossier");
        assert_eq!(remote_basename("/a.txt"), "a.txt");
    }

    #[test]
    fn permissions_rendering() {
        assert_eq!(mode_string(0o100644), "rw-r--r--");
        assert_eq!(mode_string(0o40755), "rwxr-xr-x");
    }
}
