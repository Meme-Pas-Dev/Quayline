//! Instance unique sous Linux, sur le bus de session : un second lancement ramène la
//! fenêtre ouverte au premier plan et s'arrête.
//!
//! Remplace la partie Linux de tauri-plugin-single-instance, restée en zbus 5
//! (RUSTSEC-2026-0724) ; macOS et Windows gardent le plugin. Mêmes nom, chemin et
//! interface D-Bus que lui, pour qu'une version précédente déjà ouverte soit reconnue.

use tauri::plugin::{Builder, TauriPlugin};
use tauri::{AppHandle, Manager, Runtime};
use zbus::{connection, interface, Connection};

const INTERFACE: &str = "org.SingleInstance.DBus";

struct Activator<R: Runtime> {
    app: AppHandle<R>,
    on_second_launch: fn(&AppHandle<R>),
}

#[interface(name = "org.SingleInstance.DBus")]
impl<R: Runtime> Activator<R> {
    /// Appelé par le second lancement (arguments et dossier courant non utilisés).
    fn execute_callback(&self, _argv: Vec<String>, _cwd: String) {
        (self.on_second_launch)(&self.app);
    }
}

/// Garde le nom réservé tant que l'application tourne.
struct Held(#[allow(dead_code)] Connection);

pub fn init<R: Runtime>(on_second_launch: fn(&AppHandle<R>)) -> TauriPlugin<R> {
    Builder::new("single-instance")
        .setup(move |app, _api| {
            let name = format!("{}.SingleInstance", app.config().identifier);
            let path = format!("/{}", name.replace('.', "/").replace('-', "_"));
            let activator = Activator { app: app.clone(), on_second_launch };
            let served = tauri::async_runtime::block_on(
                connection::Builder::session()
                    .name(name.as_str())
                    .replace_existing_names(false)
                    .allow_name_replacements(false)
                    .serve_at(path.as_str(), activator)
                    .build(),
            );
            match served {
                Ok(connection) => {
                    app.manage(Held(connection));
                }
                Err(zbus::Error::NameTaken) => {
                    // Déjà ouvert : l'autre copie passe au premier plan, celle-ci s'arrête
                    // avant d'ouvrir quoi que ce soit.
                    let argv: Vec<String> = std::env::args_os().map(|a| a.to_string_lossy().into_owned()).collect();
                    let cwd = std::env::current_dir().unwrap_or_default().to_string_lossy().into_owned();
                    let _ = tauri::async_runtime::block_on(async {
                        let connection = Connection::session().await?;
                        connection
                            .call_method(Some(name.as_str()), path.as_str(), Some(INTERFACE), "ExecuteCallback", &(argv, cwd))
                            .await
                    });
                    app.cleanup_before_exit();
                    std::process::exit(0);
                }
                // Pas de bus de session : pas de détection, le verrou du coffre protège
                // toujours contre deux copies qui écriraient en même temps.
                Err(_) => {}
            }
            Ok(())
        })
        .build()
}
