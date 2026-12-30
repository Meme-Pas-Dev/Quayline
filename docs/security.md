# Quayline security model

*Version française : [securite.md](securite.md). The French document is the reference;
both are kept in sync.*

## What Quayline protects against

| Threat | Protection |
|---|---|
| Theft of the vault file (backup, stolen disk) | XChaCha20-Poly1305 encryption; key derived with a costly Argon2id |
| Brute-force attack on the password | Argon2id 256 MiB / 3 passes / 4 lanes; password of at least 12 characters |
| Malicious modification of the vault | Header and content authenticated (AEAD + AAD); Argon2 parameters bounded (1 GiB, 10 passes), a single "password" slot, at most 16 slots |
| Memory read by another process of the user | `PR_SET_DUMPABLE=0` (ptrace and `/proc/<pid>/mem` denied) |
| Leak through a core dump | `RLIMIT_CORE=0` |
| Computer left unattended | Automatic locking after inactivity, when the KDE/GNOME session is locked and before sleep; `Ctrl+Shift+L` |
| Password stolen through a fake dialog | Questions from a server (keyboard-interactive) are shown as such, under the host's name, with control and text-reversal characters removed |
| Changed host key accepted by mistake | Replacement requires an explicit confirmation, checked by the backend |
| Misleading file name (`invoice\u202Efdp.exe`) | Control and bidirectional-override characters replaced on display |
| Malicious code injected into the interface | Strict CSP, no remote resources, allow-listed commands, no secret ever sent back to the WebView; the interface cannot read the clipboard (pasting into the terminal goes through the backend); master password attempts are rate-limited |
| Corruption during a power cut | Atomic writes (temporary file, `fsync`, `rename`) |
| Malicious SFTP server returning `../../.bashrc` | Names containing `/`, `\`, `\0`, `.` or `..` rejected when listing and downloading |
| Writing through a local symbolic link | A destination file that is a link is never overwritten; links are never followed |
| File truncated after a power cut | Download into `.name.part-…`, renamed only once complete and synced |
| Local deletion by mistake | Local files go to the trash (freedesktop standard, visible in Dolphin) |
| Password left in the clipboard | Copied by the backend (never by the interface), excluded from clipboard histories (KDE: `x-kde-passwordManagerHint`; Windows: `Win+V` history and sync; macOS: `org.nspasteboard.ConcealedType`), cleared after the configured delay, on lock and on exit — only if it is still there |
| Remote program reading or filling the clipboard (OSC 52) | Write only: a server, or a program shown in the session, can copy text (tmux, vim) but a read request gets no answer; system clipboard only, at most 1 million characters, valid UTF-8 required; can be turned off (Settings → Terminal). Own handler rather than `@xterm/addon-clipboard`, which answers reads |
| Session left open | By default, locking closes terminals and SFTP browsers and cancels transfers. If the user chooses to keep sessions, they stay hidden and inert (no keyboard or mouse) behind the lock screen, and the backend refuses every action while the vault is locked (input, paste, transfers, file operations); the content shown in terminals then stays in memory |

## What Quayline does not protect against

- A computer already compromised with root rights, or a keylogger: it will capture the
  master password as it is typed.
- Copies of secrets left by the WebView or the kernel while typing (IPC buffers): they
  are out of our control, but never leave RAM and disappear with the process.

## Known limitations

Points raised during the security review of v1, accepted knowingly:

- **Removing a single unlock method.** Changing the master password renews the data key
  and re-encrypts the whole vault: an old copy, even opened with an old unlock method,
  can no longer decrypt the new one. This change also removes the identity provider and
  the FIDO2 keys (their secret is not available to re-wrap the new key): they must be
  enabled again. However, removing a single FIDO2 key or the identity provider does not
  renew the data key. **After losing a FIDO2 key, change the master password**, then
  register the remaining keys again.
- **Package signing.** The RPM and the checksums (RPM and Flatpak) are signed with a GPG
  key specific to the project (public key: `packaging/signing-key.asc`); checking before
  installing is described in the README. The macOS application is signed (Developer ID)
  and notarized by Apple. Trust rests on these keys, kept in GitHub secrets: someone who
  controlled both the repository and its secrets could sign. Published packages are
  built from version tags, never from a pull request.
- **WebView processes.** Hardening (`PR_SET_DUMPABLE`) protects the main process, not the
  WebKitGTK processes that input goes through (master password, PIN). A malicious
  program running under the same account can observe them, as it could with a
  keylogger.
- **Flatpak isolation.** The package needs the home folder (SFTP), the network, devices
  (FIDO2 keys) and X11 (clipboard): it should not be considered a sandbox.
- **Local files.** The SFTP browser can read and move any of the user's files; that is
  its job. A script injected into the interface would have the same power, hence the
  strict CSP and the absence of any remote content.
- **Malicious server.** SSH negotiation and authentication get 45 seconds of server time
  (time spent by the user answering is not counted); a download stops after 60 seconds
  without data, beyond twice the announced size (+ 64 MiB) or 64 levels of folders. An
  established session can stay idle as long as the server allows; its output is bounded
  by the terminal (10,000-line scrollback).
- **Attempt rate limiting.** The failure counter is reset on restart; each attempt costs
  an Argon2id computation anyway (~1 s).

## Key hierarchy

```
master password ──Argon2id(256-bit salt)──▶ KEK
                                             │ XChaCha20-Poly1305
                                             ▼
                     random DEK (256 bits) wrapped in a "slot"
                                             │ XChaCha20-Poly1305 (AAD = header)
                                             ▼
                     content: hosts, identities, host keys, settings
```

The DEK is never derived from the password: changing the password only rewrites the
slot. Other slots wrap the same DEK (identity provider, FIDO2 keys) without weakening
the password slot.

## File format

```
"QLVAULT\0" (8 B) | header length (u32 LE) | JSON header | encrypted content
```

The header contains the version, the slots (KDF parameters, salt, nonce, wrapped DEK)
and the content nonce, renewed on every save. The bytes `magic | length | header` are
used as associated data for the content encryption.

**The header is authenticated, not confidential**: it must be readable before unlocking
to offer the available methods. A stolen vault file therefore reveals, without a
password, for the identity provider: the instance address, the `client_id`, the
account identifier (`sub`) and display name, the required group, the callback port and,
if there is one, the client secret; for each FIDO2 key: the chosen name, the domain
(`rp_id`) and the key identifier. None of this can open the vault; the server list,
credentials and keys stay encrypted. Idea under consideration: encrypt the account and
key names with the data key and show only a generic label before unlocking.

## Export and import

Settings → Data → Backup and transfer. The file (`.qlexport`) is encrypted with a
passphrase specific to the export (12 characters minimum), independent of the master
password:

```
"QLEXPORT" (8 B) | header length (u32 LE) | JSON header | encrypted content
passphrase ──Argon2id (256 MiB, 3 passes)──▶ key ──XChaCha20-Poly1305──▶ content
```

- The header contains only the Argon2 parameters, the salt and the nonce; it is used as
  associated data. Nothing else is readable, not even the number of hosts.
- Exporting asks for the master password (with the same rate limiting as unlocking):
  the file contains the keychain's secrets.
- Files are chosen in a dialog opened by the backend: the interface never supplies a
  path. The written file is `0600`.
- On import, the decrypted content is checked again with the input rules (a file may
  have been crafted by a third party), then shown as a preview; nothing is changed
  before confirmation. It stays in memory at most for the duration of the import and is
  erased on lock.
- A host key different from the one already approved is replaced only on explicit
  request ("Replace"): a server has only one approved key.
- The identity provider and FIDO2 keys are never exported: they are tied to the
  installation.

## Editing remote files

- **Built-in editor** (5 MiB at most): content goes from the server to the interface
  and back, with no local file. Encoding detection (`text_encoding.rs`): UTF-8 or
  UTF-16 BOM, little-endian UTF-16 without BOM, UTF-8, otherwise Windows-1252; refused if
  binary (null byte, or more than 1% control characters). Saved back in the same
  encoding; a character that cannot be represented (Windows-1252) blocks the upload.
- **System default application** (512 MiB at most): copy in
  `<application cache>/remote-edits/<identifier>/` (folder `0700`, file `0600`), name
  checked as for a download (`local_child`). The copy is watched (once per second) and
  sent back when it has stopped changing. It is deleted when the same file is opened
  again, when the SFTP session closes, on lock (even if sessions are kept), when
  Quayline closes, and on the next start after a crash. In case of conflict, declining
  the replacement also stops the watch. While it exists, it can be read by any program
  in the session: that is the price of opening it in another application. In the
  Flatpak, opening goes through the `OpenURI.OpenFile` portal with the `writable` option
  (`platform/linux/portal.rs`): `xdg-open` would only give read access there, and saving
  would be refused. On macOS, the copy of a text file gets the `com.apple.TextEncoding`
  attribute (encoding detected as for the built-in editor), which TextEdit reads and
  keeps: a Windows-1252 file keeps its accents.
- **Upload**: the remote file's date and size are first compared with those at opening
  (a "conflict" error otherwise, replaced only on request); replacement through a
  temporary file in the same folder, permissions carried over, original set aside then
  restored if the rename fails. Written in place if the file is a symbolic link, belongs
  to another user (replacing it would change its owner) or if the folder does not accept
  a new file.
- **Permissions**: only bits `0o7777` are changed (never through a symbolic link for
  local files; not on Windows, which uses ACLs).

## SSH connections: algorithms and post-quantum

- russh 0.66 and ssh-key 0.7 libraries (`ssh.rs`). russh default algorithms, without
  SHA-1 or CBC; never `ssh-rsa` (SHA-1 signature) for the host key, RSA keys remaining
  accepted with `rsa-sha2-256` / `rsa-sha2-512`.
- **Key exchange**: post-quantum hybrids first, `mlkem768x25519-sha256` (OpenSSH 9.9 and
  later) then `sntrup761x25519-sha512` (OpenSSH 9.0 and later), before
  `curve25519-sha256` and the Diffie-Hellman groups. The session key stays safe as long
  as either half of the hybrid holds: this is the protection against "record now,
  decrypt later".
- **"Post-quantum key exchange" setting** (Settings → Security): "Preferred" by default,
  or "Required". When required, a classic exchange is refused as soon as the key
  exchange ends (`kex_done`), before authentication: no secret is sent. An import that
  would switch the setting back to "Preferred" is flagged as a weakening.
- **Authentication**: keys generated as Ed25519 (default), ML-DSA-44 + Ed25519
  (`ssh-mldsa44-ed25519`, hybrid, OpenSSH 10.6 and later), RSA 3072 or ECDSA P-384;
  ML-DSA keys created by `ssh-keygen` can be imported too. A signature is only used at
  connection time: an algorithm broken later does not decrypt past sessions, but would
  allow impersonating the user or the server during a live connection.
- **Host key**: ML-DSA requested first for an unknown server or one already known by an
  ML-DSA key; placed after the classic keys when a classic key is already approved for
  this server, so that it always presents the same one (no false "key changed" alert).
- **Display**: each session summarizes its key exchange, the host key presented and the
  method that authenticated the user (the key, if it was accepted before a second
  factor). Levels: "Post-quantum" (all three), "Post-quantum encryption" (exchange
  only), "Classic exchange". A password or a code counts as not applicable: there is no
  public key to break, and it travels inside the encrypted channel.
- Tested against OpenSSH 10.6p2, 10.0p2 and 9.6 (December 2026).

## Local terminal

- The machine's shell in a tab (`local_term.rs`, `portable-pty` crate: PTY on Linux and
  macOS, ConPTY on Windows): the user's login shell (user database) on Linux and macOS,
  PowerShell 7 or Windows PowerShell on Windows; home folder, `TERM=xterm-256color`. It
  has the user's rights, like any terminal; no secret from the vault goes through it.
- Opening and input refused while the vault is locked; paste read by the backend, as for
  SSH. On lock, closed or kept according to "Sessions when locking"; closed on reset and
  when Quayline closes (end of the process, PTY closed).
- **Not in the Flatpak**: the shell there would be the sandbox's, and starting the
  machine's shell would require the `org.freedesktop.Flatpak` permission, which allows
  running any command outside the sandbox and would cancel the isolation of the whole
  application (decision of 18 October 2026).
- **Off by default on Windows** (1.11.1, setting Terminal → Local terminal, specific to
  the computer): SentinelOne blocked 1.11.0 on a corporate computer ("pseudo console
  created by an unsigned process", starting PowerShell, reading its output). The code
  does what any terminal does (ConPTY, `CreateProcessW`); the real solution is
  Authenticode signing of the Windows executable.
- **Restricted DLL search on Windows** (`SetDefaultDllDirectories`, at start): the
  application folder and `System32` only. `portable-pty` loads `conpty.dll` by a
  relative name, which Windows would otherwise also look for in the current folder and
  in the `PATH`.

## Reset

- Settings → Data → "Reset Quayline" (`reset.rs`): vault open, **master password
  required** (same rate limiting as unlocking, even if the vault was opened with FIDO2
  or OIDC) and a word to type (REINITIALISER / RESET, checked by the interface). Never
  from the lock screen: a passer-by must not be able to erase everything.
- Order: external edits stopped, sessions closed, vault locked (data key erased, file
  lock released), then deletion of the vault file (failure = stop, the vault stays
  usable), its `.lock`, temporary files from an interrupted save, vaults left under an
  old identifier (otherwise picked up at start), local copies and the identity
  provider's key in the keychain. Files left in place are reported. The interface
  clears its preferences (`quayline.*` in local storage) and goes back to vault
  creation.
- Forgotten password: manual procedure in the public README (data folder per system,
  keychain entry).

## Identity provider (OIDC)

Pocket ID, Authentik, Authelia, Keycloak, Microsoft Entra ID, Google, or any compliant
OpenID Connect provider. Templates only pre-fill the settings; the flow and the checks
are the same for all.

OIDC proves an identity but provides no secret able to decrypt the vault. Unlocking
therefore works as follows:

1. **Enabling** (vault unlocked, master password entered again): authentication with
   the provider, then a random 256-bit key wraps the DEK in a new slot. This key is
   stored in the system keychain (Secret Service on Linux, Keychain on macOS). The
   authorized account and the settings (template, instance, Client ID, `sub`, required
   group, port, scopes, groups claim, client secret) are included in the slot's
   authenticated data: changing them in the file makes the slot unusable.
2. **Unlocking**: Authorization Code + PKCE S256 with `state` and `nonce`, callback on
   `http://127.0.0.1:<port>/callback`. The ID token is checked: asymmetric signature
   with the instance's public keys (never `none` or HMAC), `iss` (as announced by
   discovery, trailing "/" included), `aud`, expiry, `nonce`. The `sub` must be the one
   recorded, and the required group must be in the token, under the configured claim
   (`groups` by default, or a path such as `realm_access.roles`). The key is then read
   from the keychain and opens the slot.
3. **From a phone** (Device Authorization Grant, RFC 8628), if the instance announces
   `device_authorization_endpoint`: the lock screen shows a QR code and a short code;
   you approve on the phone with its passkey, and Quayline polls the instance until
   approval, with no local port. The QR code's address must belong to the configured
   instance (same origin), or to a known domain of the chosen provider (microsoft.com
   and login.microsoft(online).com for Entra); the short code, to compare on the phone,
   protects against device-code phishing. The token gets the same checks, except that
   the `nonce` is only checked if it is returned: the token comes directly from the
   instance, in exchange for the device code, and does not go through the browser.

After signing in in the browser or on the phone, the Quayline window is brought back to
the front (best effort: some desktops refuse focus stealing and only make the
application flash). Back in the browser, the tab waits for the final decision (token,
account, group, opening the vault): it shows "Signed in" only if the vault is really
unlocked, otherwise the reason for the refusal. This page is allowed no external
resource (CSP `default-src 'none'`).

Data requested from the provider: the minimum, that is `openid` (account identifier),
`profile` (a name to display) and, if needed, groups. The email address is neither
requested by default nor displayed.

Additional checks: HTTPS required (HTTP accepted only locally, for testing), the issuer
announced by discovery must be exactly the configured one, certificates checked against
the system store (a private authority added to Fedora is therefore recognized), public
client preferred. The client secret, when the provider requires it (Google), is kept in
the vault file in clear but authenticated: for a desktop application it is not
confidential (RFC 8252, §8.5), as Google itself says. Only the recorded `sub` can
unlock; with Google, without groups, that is the only restriction.

**Security level.** This mode amounts to "open session + account with the provider":
someone who already controls your session (and therefore your keychain) could read the
key without going through the provider. The master password remains the root, and the
fallback. For a hardware factor that does not depend on the keychain, see below.

**Recent authentication.** Outside the grace period, an old session with the provider
is not enough: browser sign-in requires an authentication less than 5 minutes old
(`max_age=300`), and Quayline checks the token's `auth_time` (one-minute margin).
`prompt=login` (new authentication even if the session was just opened) is added for
generic providers, Authentik, Authelia, Keycloak and Entra; not for Google, which does
not accept it, nor for Pocket ID (1.12.0): after a sign-in made moments earlier, it asked
for the passkey again, and Firefox on Linux no longer offered sign-in by QR code.
Pocket ID honors `max_age`; without `auth_time` in its token, sign-in is refused.
**Grace period** (setting "Sign in again to the identity provider", 15 minutes by
default, 0 to 60): within this period after the last browser sign-in, the provider's
session is enough (one click), without `prompt` or `max_age`: Quayline counts the
period itself (a `max_age` equal to the period made Pocket ID ask for the passkey again,
as it seems to apply it to the opening of its session in the browser, sometimes several
days old). The period is counted from the last successful sign-in, in memory only:
after the application restarts, a new sign-in is required. Accepted trade-off: during
this period, someone at the computer (desktop session open, Quayline locked) can unlock
in one click; "At every unlock" removes it. A provider that does not send `auth_time` is
accepted, but enabling flags it: re-authentication then cannot be checked. Signing in
from a phone requires an explicit approval on the phone anyway.

## FIDO2 security keys

A FIDO2 key (YubiKey, Nitrokey, SoloKey…) can open the vault through the CTAP2
`hmac-secret` extension: the key computes an HMAC from a secret only it holds (specific
to the credential created for Quayline) and a random 256-bit salt stored in the slot.
This HMAC is the key that wraps the DEK.

- **Nothing is stored outside the key**: neither in the system keychain nor in the vault.
- **PIN required**: the secret is requested with user verification. Authenticators
  return a different secret with and without verification; the slot therefore only
  opens with the PIN, and the key locks itself after several errors.
- **Touch required** (user presence) on every unlock.
- The key's credential identifier, the salt and the given name are part of the slot's
  authenticated data. Several keys can be registered (a backup key is recommended); the
  same key cannot be registered twice.
- Adding a key requires the master password; removing it simply deletes the slot.
- The key is reached directly over USB (`hidraw`), without a browser. Passkeys stored in
  a phone or a password manager are not supported.

This mode is stronger than the identity provider: you need to own the physical key and
know its PIN, and an already compromised session is not enough to read the secret.

## Locking with the system

On Linux, the vault locks when the desktop session is locked (logind's `LockedHint`
property and `Lock` signal, `org.freedesktop.ScreenSaver`'s `ActiveChanged` signal) and
just before sleep or hibernation (logind's `PrepareForSleep`). The "Sessions when
locking" setting applies: connections are closed by default. On macOS, it locks when the
screen is locked and before sleep. This behavior can be turned off in the settings.
