# Changelog · Journal des modifications

Each version is described in English, then in French. The section of a version is
used as the text of its GitHub release.

Chaque version est décrite en anglais, puis en français. La section d'une version sert
de texte à sa release GitHub.

## [Unreleased]

### English

**Added**
- Debian and Ubuntu package (`.deb`, preview): Debian 12 or later, Ubuntu 22.04 or later
  and their derivatives, attached to each release with a signed checksum.

### Français

**Ajouté**
- Paquet Debian et Ubuntu (`.deb`, préversion) : Debian 12 ou plus récent, Ubuntu 22.04
  ou plus récent et leurs dérivées, joint à chaque release avec une empreinte signée.

## [1.17.2] - 2026-12-30

### English

**Added**
- English translation of the security model (`docs/security.md`), linked from the README.

**Security**
- zbus 6.11 (RUSTSEC-2026-0740): a single D-Bus message could make Quayline use up a
  lot of memory or cut it off from the bus, which silently disabled locking before sleep
  and when the session is locked (Linux). zbus 5 and zvariant 5 (RUSTSEC-2026-0741),
  listed among the dependencies but compiled on no system, also move to their fixed
  versions.

### Français

**Ajouté**
- Traduction anglaise du modèle de sécurité (`docs/security.md`), liée depuis le README.

**Sécurité**
- zbus 6.11 (RUSTSEC-2026-0740) : un seul message D-Bus pouvait faire consommer beaucoup
  de mémoire à Quayline ou le couper du bus, ce qui désactivait sans le signaler le
  verrouillage avant la mise en veille et au verrouillage de la session (Linux). zbus 5
  et zvariant 5 (RUSTSEC-2026-0741), listés parmi les dépendances mais compilés pour
  aucun système, passent aussi à leurs versions corrigées.

## [1.17.1] - 2026-12-27

### English

**Security**
- zbus 6.9 (RUSTSEC-2026-0724): a crafted D-Bus message could cut Quayline off from the
  system bus, which silently disabled locking before sleep and when the session is
  locked (Linux). secret-service 6.0 (system keyring) and the detection of a second
  launch move to the same version: zbus 5 is no longer compiled at all.

### Français

**Sécurité**
- zbus 6.9 (RUSTSEC-2026-0724) : un message D-Bus piégé pouvait couper Quayline du bus
  système, ce qui désactivait sans le signaler le verrouillage avant la mise en veille
  et au verrouillage de la session (Linux). secret-service 6.0 (trousseau du système) et
  la détection d'un second lancement passent à la même version : zbus 5 n'est plus du
  tout compilé.

## [1.17.0] - 2026-12-22

### English

**Added**
- Post-quantum SSH. The key exchange is now post-quantum with OpenSSH 9.0 and later
  (ML-KEM from 9.9, NTRU Prime before), protecting sessions recorded today against a
  future quantum computer. A security setting can require it.
- Keychain: ML-DSA-44 + Ed25519 keys, hybrid post-quantum keys accepted by OpenSSH
  10.6 and later, can be generated or imported. With such a server, the server's own
  key is post-quantum too for a new server or one already known by such a key; a
  server already known by a classic key keeps it, with no false "key changed" alert.
- Sessions show their protection: "Post-quantum" (encryption, your authentication and
  the server's), "Post-quantum encryption" (encryption only) or "Classic exchange",
  with the details in a tooltip.

**Security**
- Vite 7.3.8 (GHSA-p4f5-76q4-ffq7), tool used to build the interface: its development
  server could run code sent from the network when exposed on it. Quayline's only
  listens locally, and Vite is not part of the delivered application.

### Français

**Ajouté**
- SSH post-quantique. L'échange de clés est désormais post-quantique avec OpenSSH 9.0 et
  plus récent (ML-KEM depuis la 9.9, NTRU Prime avant), ce qui protège les sessions
  enregistrées aujourd'hui contre un futur ordinateur quantique. Un réglage de sécurité
  permet de l'exiger.
- Trousseau : clés ML-DSA-44 + Ed25519, hybrides post-quantiques acceptées par OpenSSH
  10.6 et plus récent, à la génération comme à l'import. Avec un tel serveur, sa propre
  clé est aussi post-quantique pour un nouveau serveur ou un serveur déjà connu par une
  telle clé ; un serveur déjà connu par une clé classique la garde, sans fausse alerte
  « clé modifiée ».
- Les sessions indiquent leur protection : « Post-quantique » (chiffrement, votre
  authentification et celle du serveur), « Chiffrement post-quantique » (chiffrement
  seul) ou « Échange classique », avec le détail en infobulle.

**Sécurité**
- Vite 7.3.8 (GHSA-p4f5-76q4-ffq7), outil de construction de l'interface : son serveur
  de développement pouvait exécuter du code envoyé par le réseau lorsqu'il y était
  exposé. Celui de Quayline n'écoute qu'en local, et Vite ne fait pas partie de
  l'application livrée.

## [1.16.1] - 2026-12-10

### English

**Security**
- p521 0.14.1 (RUSTSEC-2026-0662): private key leak risk with certain ECDSA P-521
  signing functions. Only concerns P-521 SSH keys imported into the keychain (Quayline
  does not generate this type); ecdsa 0.17.1 and serde 1.0.230 (previous versions
  withdrawn).

### Français

**Sécurité**
- p521 0.14.1 (RUSTSEC-2026-0662) : risque de fuite de la clé privée avec certaines
  fonctions de signature ECDSA P-521. Ne concerne que les clés SSH P-521 importées dans
  le trousseau (Quayline ne génère pas ce type) ; ecdsa 0.17.1 et serde 1.0.230
  (versions précédentes retirées).

## [1.16.0] - 2026-12-08

### English

**Added**
- Keychain: choice of key type when generating a key. Ed25519 remains the default and
  recommended type; RSA 3072 and ECDSA P-384 are offered for servers or security
  policies that require them, or that rule out 256-bit curves.

### Français

**Ajouté**
- Trousseau : choix du type de clé à la génération. Ed25519 reste le type par défaut et
  recommandé ; RSA 3072 et ECDSA P-384 sont proposés pour les serveurs ou politiques de
  sécurité qui les exigent, ou qui écartent les courbes de 256 bits.

## [1.15.2] - 2026-12-07

### English

**Security**
- url 2.5.9 (RUSTSEC-2026-0592): stack overflow on nested `blob:` addresses. Quayline
  only compares the origin of `https` addresses (identity provider) and was not
  exposed.
- cookie 0.18.3 (RUSTSEC-2026-0594), pulled in by Tauri: the flaw concerns encrypted
  cookies, which Quayline does not use.
- curve25519-dalek 5.1.0 (RUSTSEC-2026-0620): calculation error limited to the AVX-512
  backend, which Quayline's builds do not use. jsonwebtoken 12 (identity provider
  token verification) now shares the same cryptography as SSH, which removes the
  older versions of these libraries; russh 0.65.4.
- serde_json 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650): booby-trapped JSON data
  could crash the program. In Quayline, only the content of an identity provider
  token, read after its signature has been checked, was concerned.
- rsa 0.10.0, brought in by jsonwebtoken 12 and russh, fixes the timing attack on RSA
  signatures ("Marvin", RUSTSEC-2023-0071), which had no fix until now.

### Français

**Sécurité**
- url 2.5.9 (RUSTSEC-2026-0592) : débordement de pile sur des adresses `blob:`
  imbriquées. Quayline ne compare l'origine que d'adresses `https` (fournisseur
  d'identité) et n'était pas exposé.
- cookie 0.18.3 (RUSTSEC-2026-0594), tiré par Tauri : la faille touche les cookies
  chiffrés, que Quayline n'utilise pas.
- curve25519-dalek 5.1.0 (RUSTSEC-2026-0620) : erreur de calcul limitée au moteur
  AVX-512, que les compilations de Quayline n'utilisent pas. jsonwebtoken 12
  (vérification des jetons du fournisseur d'identité) partage désormais la même
  cryptographie que SSH, ce qui retire les anciennes versions de ces bibliothèques ;
  russh 0.65.4.
- serde_json 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650) : des données JSON piégées
  pouvaient faire planter le programme. Dans Quayline, seul le contenu d'un jeton du
  fournisseur d'identité, lu après vérification de sa signature, était concerné.
- rsa 0.10.0, apporté par jsonwebtoken 12 et russh, corrige l'attaque temporelle sur
  les signatures RSA (« Marvin », RUSTSEC-2023-0071), restée jusqu'ici sans correctif.

## [1.15.1] - 2026-11-18

### English

**Security**
- trash 5.4.0, which no longer uses chrono (no longer maintained, RUSTSEC-2026-0543).
  chrono remains only through russh-sftp, for remote file dates, until it moves away
  from it; the advisory reports no flaw.

### Français

**Sécurité**
- trash 5.4.0, qui n'utilise plus chrono (plus maintenu, RUSTSEC-2026-0543). chrono
  ne reste tiré que par russh-sftp, pour les dates des fichiers distants, en attendant
  qu'il s'en passe ; l'avis ne signale aucune faille.

## [1.15.0] - 2026-11-14

### English

**Added**
- Built-in editor: "Wrap lines" option for lines wider than the window, remembered.
- File explorer: permissions of several selected items changed at once. A box that
  differs between them is shown as mixed and, left as it is, keeps each item's value.
- File explorer: right-clicking an empty part of a list opens a menu (new folder,
  refresh, select all).
- File explorer: selected items moved into a subfolder by dragging them onto it, or
  with "Move to…" (subfolder or parent folder), on the computer and on the server.
  Never over an existing item.
- File explorer: items dropped on a folder of the other side are transferred into
  that folder.
- File explorer: holding the left button down on an unselected row and moving the
  mouse selects the rows passed over (added to the selection with Ctrl or ⌘). A
  selection is dragged from one of its rows. A click on an empty part of a list
  clears the selection.

**Fixed**
- File explorer: a lost connection (closed by the server, network lost, computer
  asleep) is detected; the explorer says so and offers to reconnect, as the terminal
  does. Actions used to do nothing, without an error message.

**Security**
- russh 0.65.1 (RUSTSEC-2026-0495): the flaw is in russh's SSH agent server, which
  Quayline does not use. async-executor 1.14.1 and crypto-bigint 0.7.11 (previous
  versions withdrawn).

### Français

**Ajouté**
- Éditeur intégré : option « Retour à la ligne » pour les lignes plus larges que la
  fenêtre, mémorisée.
- Explorateur de fichiers : permissions de plusieurs éléments sélectionnés modifiées en
  une fois. Une case qui diffère entre eux est affichée comme mixte et, laissée telle
  quelle, garde la valeur de chacun.
- Explorateur de fichiers : un clic droit dans une partie vide d'une liste ouvre un
  menu (nouveau dossier, actualiser, tout sélectionner).
- Explorateur de fichiers : éléments sélectionnés déplacés dans un sous-dossier en les
  glissant dessus, ou par « Déplacer vers… » (sous-dossier ou dossier parent), sur
  l'ordinateur comme sur le serveur. Jamais par-dessus un élément existant.
- Explorateur de fichiers : des éléments lâchés sur un dossier de l'autre côté sont
  transférés dans ce dossier.
- Explorateur de fichiers : bouton gauche maintenu sur une ligne non sélectionnée,
  le déplacement de la souris sélectionne les lignes survolées (ajoutées à la
  sélection avec Ctrl ou ⌘). Une sélection se glisse depuis l'une de ses lignes. Un
  clic dans une partie vide d'une liste annule la sélection.

**Corrigé**
- Explorateur de fichiers : une connexion perdue (fermée par le serveur, réseau perdu,
  ordinateur en veille) est détectée ; l'explorateur l'indique et propose de se
  reconnecter, comme le terminal. Les actions restaient jusqu'ici sans effet, sans
  message d'erreur.

**Sécurité**
- russh 0.65.1 (RUSTSEC-2026-0495) : la faille touche le serveur d'agent SSH de russh,
  que Quayline n'utilise pas. async-executor 1.14.1 et crypto-bigint 0.7.11 (versions
  précédentes retirées).

## [1.14.1] - 2026-10-25

### English

**Changed**
- Software centres (GNOME Software, Discover) show a fuller description of Quayline,
  the notes of the latest versions and its brand colours.
- Preparation for Flathub: the Flathub version will leave updates to Flathub, without
  checking GitHub for new versions. The other versions are unchanged.

### Français

**Modifié**
- Les logithèques (Logiciels, Discover) affichent une description plus complète de
  Quayline, les notes des dernières versions et ses couleurs.
- Préparation pour Flathub : la version Flathub laissera les mises à jour à Flathub,
  sans chercher de nouvelle version sur GitHub. Les autres versions ne changent pas.

## [1.14.0] - 2026-10-25

### English

**Added**
- New host: “+ Add an identity…” at the end of the keychain identity list opens the
  identity form over the host form; the new identity is then selected, without leaving
  the host being created.
- SFTP: sort by column (name, permissions, size, date): click a column header, click
  again to reverse the order. Folders stay first; the order is remembered for each
  side.

### Français

**Ajouté**
- Nouvel hôte : « + Ajouter une identité… », en fin de liste des identités du
  trousseau, ouvre le formulaire d'identité par-dessus celui de l'hôte ; la nouvelle
  identité est ensuite choisie, sans quitter l'hôte en cours de création.
- SFTP : tri par colonne (nom, permissions, taille, date) : clic sur l'en-tête, second
  clic pour inverser l'ordre. Les dossiers restent en tête ; l'ordre est retenu pour
  chaque panneau.

## [1.13.0] - 2026-10-24

### English

**Added**
- Terminal: tmux, vim and other programs can copy text to your clipboard (OSC 52), for
  example with `set -g set-clipboard on` in tmux. Write only: a program can never read
  your clipboard. Can be turned off in Settings → Terminal.

### Français

**Ajouté**
- Terminal : tmux, vim et d'autres programmes peuvent copier du texte dans votre
  presse-papiers (OSC 52), par exemple avec `set -g set-clipboard on` dans tmux.
  Écriture seule : un programme ne peut jamais lire votre presse-papiers. Désactivable
  dans Réglages → Terminal.

## [1.12.1] - 2026-10-24

### English

**Changed**
- Windows is no longer a preview: same features as Linux and macOS, tested on every
  version since 1.7.0. The installer is still unsigned (SmartScreen warning) and
  updates are installed by hand.

**Added**
- License: an additional permission (GPL section 7, `LICENSE-APPSTORE`) allows
  distribution through Apple's app stores, provided the source code stays freely
  available; contribution rules (`CONTRIBUTING.md`). The license itself is unchanged
  (GPL-3.0-or-later).

**Security**
- ctutils 0.4.5 (RUSTSEC-2026-0385): constant-time comparisons in the cryptography
  used by SSH.
- crypto-bigint 0.7.6 (RUSTSEC-2026-0387): constant-time arithmetic in the
  cryptography used by SSH. tokio 1.54.1 (RUSTSEC-2026-0386). clipboard-win 5.4.3
  (Windows; the previous version was withdrawn).

### Français

**Modifié**
- Windows n'est plus une préversion : mêmes fonctions que sous Linux et macOS, testées
  à chaque version depuis la 1.7.0. L'installateur n'est toujours pas signé
  (avertissement SmartScreen) et les mises à jour s'installent à la main.

**Ajouté**
- Licence : une permission additionnelle (section 7 de la GPL, `LICENSE-APPSTORE`)
  autorise la distribution par les boutiques d'applications d'Apple, à condition que le
  code source reste librement disponible ; règles de contribution (`CONTRIBUTING.md`).
  La licence elle-même ne change pas (GPL-3.0-or-later).

**Sécurité**
- ctutils 0.4.5 (RUSTSEC-2026-0385) : comparaisons en temps constant dans la
  cryptographie utilisée par SSH.
- crypto-bigint 0.7.6 (RUSTSEC-2026-0387) : calculs en temps constant dans la
  cryptographie utilisée par SSH. tokio 1.54.1 (RUSTSEC-2026-0386). clipboard-win
  5.4.3 (Windows ; la version précédente avait été retirée).

## [1.12.0] - 2026-10-21

### English

**Changed**
- New dark theme, in the colours of the project website (night blue and mint):
  secondary text is much easier to read, and the terminal follows the same palette.
  Contrast also improved in the light theme.

**Accessibility**
- Every text now meets the WCAG AA contrast ratio, in both themes. Better support for
  screen readers: main area and titles, SFTP file list as a grid (columns, selection),
  names for the settings lists and the editor, password strength gauge. Lighthouse
  accessibility score: 100 on every screen (81 to 95 before).

**Security**
- rustls-webpki 0.103.16 and webpki-root-certs 1.0.10 (RUSTSEC-2026-0382,
  RUSTSEC-2026-0383): distrusted intermediate certificates are no longer accepted.

**Fixed**
- Pocket ID: signing in from a browser with no Pocket ID session (for example with a
  phone, through a QR code) asked for the passkey a second time, which Firefox on Linux
  could only offer as a USB key: Quayline kept waiting. A sign-in less than 5 minutes
  old is still required, and checked.

### Français

**Modifié**
- Nouveau thème sombre, aux couleurs du site du projet (bleu nuit et menthe) : textes
  secondaires bien plus lisibles, terminal assorti. Contraste amélioré aussi dans le
  thème clair.

**Accessibilité**
- Tous les textes respectent le contraste WCAG AA, dans les deux thèmes. Meilleure
  prise en charge des lecteurs d'écran : zone principale et titres, liste des fichiers
  SFTP en grille (colonnes, sélection), noms des listes des réglages et de l'éditeur,
  jauge de solidité du mot de passe. Score d'accessibilité Lighthouse : 100 sur chaque
  écran (81 à 95 auparavant).

**Sécurité**
- rustls-webpki 0.103.16 et webpki-root-certs 1.0.10 (RUSTSEC-2026-0382,
  RUSTSEC-2026-0383) : les certificats intermédiaires retirés de la confiance ne sont
  plus acceptés.

**Corrigé**
- Pocket ID : une connexion depuis un navigateur sans session Pocket ID (par exemple
  avec un téléphone, par QR code) redemandait la clé d'accès, que Firefox sous Linux ne
  proposait plus que sur clé USB : Quayline restait en attente. Une connexion de moins
  de 5 minutes reste exigée, et vérifiée.

## [1.11.1] - 2026-10-19

### English

**Changed**
- Windows: the local terminal is now off by default, and can be turned on in
  Settings → Terminal. Some corporate security software (EDR) blocked Quayline when it
  opened a console, because the Windows build is not signed yet. Linux and macOS are
  unchanged.

**Security**
- Windows: libraries loaded while the application runs are only looked for in its own
  folder and in the system folder, never in the current folder or in the `PATH`.

### Français

**Modifié**
- Windows : le terminal local est désormais désactivé par défaut ; il s'active dans
  Réglages → Terminal. Certains logiciels de sécurité d'entreprise (EDR) bloquaient
  Quayline à l'ouverture d'une console, car la version Windows n'est pas encore
  signée. Rien ne change sous Linux et macOS.

**Sécurité**
- Windows : les bibliothèques chargées pendant l'exécution ne sont cherchées que dans
  le dossier de l'application et dans le dossier système, jamais dans le dossier
  courant ni dans le `PATH`.

## [1.11.0] - 2026-10-18

### English

**Added**
- Local terminal: a shell of this computer in a tab, next to SSH sessions (“Local
  terminal” button on the Hosts page, `Ctrl+Shift+T` or `Cmd+T` on macOS). Your login
  shell on Linux and macOS, PowerShell on Windows. It follows the “Sessions on lock”
  setting. Not available in the Flatpak, which stays isolated from the system.

**Changed**
- The project website, [memepas.dev/en/quayline](https://memepas.dev/en/quayline/), is now
  the homepage shown by software centres (AppStream) and by `dnf info quayline`, and is
  linked from the README.

### Français

**Ajouté**
- Terminal local : un shell de cet ordinateur dans un onglet, à côté des sessions SSH
  (bouton « Terminal local » de la page Hôtes, `Ctrl+Maj+T` ou `Cmd+T` sur macOS). Votre
  shell de connexion sous Linux et macOS, PowerShell sous Windows. Il suit le réglage
  « Sessions au verrouillage ». Absent du Flatpak, qui reste isolé du système.

**Modifié**
- Le site du projet, [memepas.dev/fr/quayline](https://memepas.dev/fr/quayline/), est
  désormais la page d'accueil affichée par les logithèques (AppStream) et par
  `dnf info quayline`, et le README y renvoie.

## [1.10.0] - 2026-10-14

### English

**Added**
- Settings → Data → “Reset Quayline”: erases all data on this computer (vault, open
  sessions, identity provider key in the system keychain, interface preferences), as
  after a fresh installation. Vault open, master password and a typed confirmation
  required; never from the lock screen. The README explains what to delete by hand if
  the master password is forgotten.

**Security**
- rustls updated to 0.23.46 (RUSTSEC-2026-0346, RUSTSEC-2026-0347). Quayline neither
  prints TLS session values nor uses ECH: no known impact.

**Changed**
- Settings always open on the General tab; the chosen tab is kept only while the page
  stays open.

**Fixed**
- Identity provider: within the grace period, Pocket ID no longer asks for the passkey
  again when its browser session is older than the grace period (Quayline no longer
  sends `max_age` within the grace period; it counts the period itself).
- Linux (Wayland): the identity provider's sign-in page now opens in front of Quayline
  instead of behind it.
- Settings: the content no longer shifts sideways when switching between tabs of
  different lengths (space for the scrollbar is always reserved).

### Français

**Ajouté**
- Réglages → Données → « Réinitialiser Quayline » : efface toutes les données sur cet
  ordinateur (coffre, sessions ouvertes, clé du fournisseur d'identité dans le
  trousseau, préférences de l'interface), comme après une installation neuve. Coffre
  ouvert, mot de passe maître et mot de confirmation exigés ; jamais depuis l'écran de
  verrouillage. Le README indique quoi supprimer à la main en cas de mot de passe
  maître oublié.

**Sécurité**
- rustls mis à jour en 0.23.46 (RUSTSEC-2026-0346, RUSTSEC-2026-0347). Quayline
  n'affiche pas les valeurs de session TLS et n'utilise pas ECH : pas d'effet connu.

**Modifié**
- Les réglages s'ouvrent toujours sur l'onglet Général ; l'onglet choisi n'est gardé
  que tant que la page reste ouverte.

**Corrigé**
- Fournisseur d'identité : dans le délai de grâce, Pocket ID ne redemande plus la clé
  d'accès quand sa session dans le navigateur est plus ancienne que le délai (Quayline
  n'envoie plus `max_age` dans le délai ; il le compte lui-même).
- Linux (Wayland) : la page de connexion du fournisseur d'identité s'ouvre devant
  Quayline au lieu de derrière.
- Réglages : le contenu ne se décale plus en passant d'un onglet à l'autre (place de la
  barre de défilement toujours réservée).

## [1.9.0] - 2026-10-13

### English

**Added**
- SFTP browser: optional “Permissions” column, and a “Properties” window (right-click):
  path, size, date, owner and group, permissions as letters and in octal. Permissions
  can be changed there, on the server and on Linux and macOS for local files.
- Editing remote files: “Edit” opens a text file in a built-in editor (search, undo,
  `Ctrl+S` / `Cmd+S`, syntax highlighting for shell, YAML, JSON, INI and systemd,
  nginx, Dockerfile, PowerShell, Python, SQL, Markdown, XML/HTML and more); nothing is
  written to the local disk. Files are recognised by their content, whatever their
  extension (`.sh`, `.log`, `.bat`, `/etc/hosts`…), in UTF-8, UTF-16 or Windows-1252,
  and saved back in their original encoding. “Open with the default
  application” opens any file in the system application and sends each save to the
  server; the local copy is kept in a private folder and deleted when the file is
  opened again, when the SFTP session is closed, when Quayline locks or quits. Nothing
  to stop by hand: a notification confirms each save, and a conflict asks before
  replacing. It also works in the Flatpak (the chosen application may save the file),
  and on macOS TextEdit keeps the file's encoding.
- Before sending, Quayline checks that the file was not modified on the server in the
  meantime, and asks before replacing it. The file is replaced through a temporary file
  renamed into place, keeping its permissions.

**Fixed**
- SFTP browser: opening a file's menu now closes the one open in the other pane, and
  the menu moves to the left of or above the cursor instead of being cut off at the
  edge of the window.

### Français

**Ajouté**
- Explorateur SFTP : colonne « Permissions » facultative, et fenêtre « Propriétés »
  (clic droit) : chemin, taille, date, propriétaire et groupe, permissions en lettres et
  en octal. Les permissions s'y modifient, sur le serveur, et sous Linux et macOS pour
  les fichiers locaux.
- Modification des fichiers distants : « Modifier » ouvre un fichier texte dans un
  éditeur intégré (recherche, annulation, `Ctrl+S` / `Cmd+S`, coloration syntaxique pour
  shell, YAML, JSON, INI et systemd, nginx, Dockerfile, PowerShell, Python, SQL,
  Markdown, XML/HTML et d'autres) ; rien n'est écrit sur le disque local. Les fichiers
  sont reconnus à leur contenu, quelle que soit leur extension (`.sh`, `.log`, `.bat`,
  `/etc/hosts`…), en UTF-8, UTF-16 ou Windows-1252, et réenregistrés dans leur encodage
  d'origine. « Ouvrir avec l'application par défaut » ouvre n'importe quel fichier
  dans l'application du système et envoie chaque enregistrement au serveur ; la copie
  locale est gardée dans un dossier privé et supprimée quand le fichier est rouvert, à
  la fermeture de la session SFTP, au verrouillage et à la fermeture de Quayline. Rien
  à arrêter à la main : une notification confirme chaque envoi, et un conflit est
  soumis avant remplacement. Fonctionne aussi dans le Flatpak (l'application choisie
  peut enregistrer le fichier), et sous macOS TextEdit garde l'encodage du fichier.
- Avant l'envoi, Quayline vérifie que le fichier n'a pas été modifié sur le serveur
  entre-temps, et demande avant de le remplacer. Le fichier est remplacé par un fichier
  temporaire renommé, en gardant ses permissions.

**Corrigé**
- Explorateur SFTP : ouvrir le menu d'un fichier ferme celui resté ouvert dans l'autre
  panneau, et le menu s'affiche à gauche ou au-dessus du curseur au lieu d'être coupé au
  bord de la fenêtre.

## [1.8.3] - 2026-10-13

### English

**Security** (code audit, continued)
- Unlocking with an identity provider in the browser now requires signing in again
  once the grace period has passed (new setting “Sign in again to the identity
  provider”: 15 minutes by default, or at every unlock); within it, one click is
  enough, as before. If the provider does not report when you signed in, enabling it
  shows a warning.
- Importing a file: the host keys it contains are listed (server, type, fingerprint)
  and approved only if you tick the box; otherwise each fingerprint is checked at the
  first connection. Security settings the file would change are shown.
- SSH: host keys signed with SHA-1 (“ssh-rsa”) are no longer accepted, as in OpenSSH;
  a clear message explains it. RSA keys signed with SHA-2 still work.
- Names, paths and messages sent by a server are cleaned of more invisible characters
  that could disguise them, including in the file browser's path bar and in error
  messages.

**Changed**
- The window no longer freezes while the master password is being checked, and saving
  no longer blocks the interface.
- Terminal menu and some messages translated; on macOS, system menu items follow the
  system language.

### Français

**Sécurité** (audit du code, suite)
- Le déverrouillage par fournisseur d'identité dans le navigateur demande désormais de
  se reconnecter une fois le délai de grâce écoulé (nouveau réglage « Nouvelle
  connexion au fournisseur d'identité » : 15 minutes par défaut, ou à chaque
  déverrouillage) ; dans ce délai, un clic suffit, comme avant. Si le fournisseur
  n'indique pas l'heure de connexion, son activation affiche un avertissement.
- Import d'un fichier : les clés d'hôte qu'il contient sont listées (serveur, type,
  empreinte) et approuvées seulement si vous cochez la case ; sinon chaque empreinte est
  vérifiée à la première connexion. Les réglages de sécurité que le fichier modifierait
  sont affichés.
- SSH : les clés d'hôte signées en SHA-1 (« ssh-rsa ») ne sont plus acceptées, comme
  dans OpenSSH ; un message clair l'explique. Les clés RSA signées en SHA-2 restent
  utilisables.
- Les noms, chemins et messages envoyés par un serveur sont débarrassés de davantage de
  caractères invisibles qui pourraient les maquiller, y compris dans la barre de chemin
  de l'explorateur et dans les messages d'erreur.

**Modifié**
- La fenêtre ne se fige plus pendant la vérification du mot de passe maître, et les
  enregistrements ne bloquent plus l'interface.
- Menu du terminal et quelques messages traduits ; sous macOS, les éléments de menu du
  système suivent la langue du système.

## [1.8.2] - 2026-10-12

### English

**Security** (fixes following a code audit)
- Only one copy of the application runs at a time: launching it again brings the
  existing window to the front. The vault file is also reserved for the copy that
  unlocked it, and a change is no longer saved over a vault modified elsewhere in the
  meantime: two copies could undo each other's changes, including a password change
  made after losing a security key.
- Pasting into a terminal: control characters are removed from the pasted text. A
  crafted text could end “bracketed paste” mode early and run a command without
  confirmation.
- Windows: SFTP downloads refuse file names that Windows would interpret differently
  (drive letter such as `C:name`, `:` streams, device names such as `CON` or `NUL`,
  trailing dot or space). A malicious server could otherwise write outside the chosen
  folder.
- Enabling the identity provider with 15 security keys registered no longer writes a
  vault that cannot be opened again; a vault is never saved in a state the
  application would refuse to read.
- macOS: copied passwords are excluded from clipboard history managers (Maccy,
  Raycast, Paste, Alfred…), as on Linux and Windows.
- While the vault is locked, the application refuses terminal input, transfers and
  local file operations, even for sessions kept open behind the lock screen.
- Encrypted export: the file is written atomically and always with owner-only
  permissions, even when replacing an existing file.
- Hardening against hostile servers: size limits on identity provider and update
  responses, depth limit on recursive deletion, limit on the decryption cost of an
  imported private key, more robust reading of the browser's return after signing in.

**Fixed**
- Very long file names could not be downloaded (temporary name too long).
- Minimum password length now counted the same way in the window and in the vault.
- Fedora package: icon installed in the standard 256×256 folder.

### Français

**Sécurité** (corrections à la suite d'un audit du code)
- Une seule copie de l'application à la fois : la relancer ramène la fenêtre existante
  au premier plan. Le fichier du coffre est en plus réservé à la copie qui l'a
  déverrouillé, et une modification n'est plus enregistrée par-dessus un coffre modifié
  ailleurs entre-temps : deux copies pouvaient annuler les changements l'une de
  l'autre, y compris un changement de mot de passe fait après la perte d'une clé de
  sécurité.
- Collage dans un terminal : les caractères de contrôle sont retirés du texte collé.
  Un texte piégé pouvait terminer le mode « collage encadré » avant l'heure et faire
  exécuter une commande sans validation.
- Windows : les téléchargements SFTP refusent les noms de fichiers que Windows
  interpréterait autrement (lecteur comme `C:nom`, flux `:`, noms de périphériques comme
  `CON` ou `NUL`, point ou espace final). Un serveur malveillant pouvait sinon écrire
  hors du dossier choisi.
- Activer le fournisseur d'identité avec 15 clés de sécurité enregistrées n'écrit plus
  un coffre impossible à rouvrir ; le coffre n'est jamais enregistré dans un état que
  l'application refuserait de relire.
- macOS : les mots de passe copiés sont exclus des gestionnaires d'historique du
  presse-papiers (Maccy, Raycast, Paste, Alfred…), comme sous Linux et Windows.
- Coffre verrouillé, l'application refuse la saisie dans les terminaux, les transferts
  et les opérations sur les fichiers locaux, même pour les sessions gardées ouvertes
  derrière l'écran de verrouillage.
- Export chiffré : fichier écrit de façon atomique et toujours lisible par son seul
  propriétaire, même quand il remplace un fichier existant.
- Durcissement face aux serveurs hostiles : taille limitée des réponses du fournisseur
  d'identité et de la recherche de mise à jour, profondeur limitée pour la suppression
  récursive, coût de déchiffrement limité pour une clé privée importée, lecture plus
  robuste du retour du navigateur après la connexion.

**Corrigé**
- Les fichiers aux noms très longs ne pouvaient pas être téléchargés (nom temporaire
  trop long).
- Longueur minimale du mot de passe comptée de la même façon dans la fenêtre et dans le
  coffre.
- Paquet Fedora : icône installée dans le dossier standard 256×256.

## [1.8.1] - 2026-10-11

### English

**Changed**
- Settings split into tabs: General, Security, Terminal, Data, About. The last tab
  opened is remembered.
- Host tiles: new “Compact” display (Settings → General), without the address (shown
  on hover) and with the badges under the name. “Standard” stays the default.
- Update notice: better contrast for the “View” button.
- Settings page centered in the window, with equal margins on both sides.

### Français

**Modifié**
- Réglages répartis en onglets : Général, Sécurité, Terminal, Données, À propos. Le
  dernier onglet ouvert est retenu.
- Tuiles des hôtes : nouvel affichage « Compact » (Réglages → Général), sans l'adresse
  (affichée au survol) et avec les badges sous le nom. « Standard » reste l'affichage
  par défaut.
- Encart de mise à jour : bouton « Voir » mieux contrasté.
- Page des réglages centrée dans la fenêtre, avec des marges égales des deux côtés.

## [1.8.0] - 2026-10-11

### English

**Added**
- Windows: security keys (FIDO2), through Windows' own window for the PIN and the
  touch. A key registered on Linux or macOS also opens the vault on Windows, and the
  other way round.

### Français

**Ajouté**
- Windows : clés de sécurité (FIDO2), par la fenêtre de Windows pour le code PIN et le
  toucher. Une clé enregistrée sous Linux ou macOS ouvre aussi le coffre sous Windows,
  et inversement.

## [1.7.1] - 2026-10-11

### English

**Fixed**
- macOS: installing an update from the application failed, because the `.dmg` asks to
  accept the license when opened.
- Update notice: centered buttons, shorter error messages.

### Français

**Corrigé**
- macOS : l'installation d'une mise à jour depuis l'application échouait, le `.dmg`
  demandant d'accepter la licence à l'ouverture.
- Encart de mise à jour : boutons centrés, messages d'erreur raccourcis.

## [1.7.0] - 2026-10-11

### English

**Added**
- Windows 11 (preview): installer for the current user (no administrator account) or
  for all users. Identity provider key in the Windows Credential Manager, vault locked
  with the session (Win+L) and before sleep, copied passwords kept out of the Win+V
  history. Security keys (FIDO2) are not available on Windows yet.
- File browser: drag and drop between the local and remote panes now also works on
  Windows.

**Changed**
- Linux: desktop entry and AppStream metadata in English with a French translation,
  declaring both supported languages. The RPM packages (GitHub release and COPR) now
  include the AppStream metadata, so software centers such as Discover can list the
  application.

### Français

**Ajouté**
- Windows 11 (préversion) : installateur pour l'utilisateur actif (sans compte
  administrateur) ou pour tous. Clé du fournisseur d'identité dans le Gestionnaire
  d'identifiants de Windows, coffre verrouillé avec la session (Win+L) et avant la mise
  en veille, mots de passe copiés exclus de l'historique Win+V. Les clés de sécurité
  (FIDO2) ne sont pas encore disponibles sous Windows.
- Explorateur de fichiers : le glisser-déposer entre les panneaux local et distant
  fonctionne aussi sous Windows.

**Modifié**
- Linux : entrée du menu et métadonnées AppStream en anglais avec la traduction
  française, langues prises en charge déclarées. Les paquets RPM (release GitHub et
  COPR) incluent maintenant les métadonnées AppStream, pour que les logithèques comme
  Discover listent l'application.

## [1.6.1] - 2026-10-10

### English

**Fixed**
- Button labels no longer wrap onto two lines (update question, dialogs).

**Changed**
- Simpler wording for the update question shown after unlocking.

### Français

**Corrigé**
- Les libellés des boutons ne passent plus sur deux lignes (question des mises à jour,
  fenêtres de dialogue).

**Modifié**
- Question des mises à jour, posée après le déverrouillage, formulée plus simplement.

## [1.6.0] - 2026-10-10

### English

**Added**
- Update check: after unlocking (at most every 12 hours) or on demand in
  Settings → About. A new version is announced in the sidebar, with “View” and “Skip
  this version”. The choice to check automatically is asked once, after unlocking.
- macOS: install updates from the application. After your consent, the `.dmg` is
  downloaded and checked (checksum, Apple signature from the same team, Gatekeeper,
  version) before replacing the application, then Quayline restarts.
- Fedora: COPR repository `matt-mpd/quayline`, with updates through `dnf upgrade` or
  Discover.

### Français

**Ajouté**
- Recherche des mises à jour : après le déverrouillage (au plus toutes les 12 heures)
  ou à la demande dans Réglages → À propos. Une nouvelle version est signalée dans la
  barre latérale, avec « Voir » et « Ignorer cette version ». Le choix de la recherche
  automatique est demandé une fois, après le déverrouillage.
- macOS : installation des mises à jour depuis l'application. Après accord, le `.dmg`
  est téléchargé et vérifié (empreinte, signature Apple de la même équipe, Gatekeeper,
  version) avant de remplacer l'application, puis Quayline redémarre.
- Fedora : dépôt COPR `matt-mpd/quayline`, mises à jour par `dnf upgrade` ou Discover.

## [1.5.0] - 2026-10-10

### English

**Added**
- English interface, alongside French. The language follows the system by default
  (English if the system language is not supported) and can be changed in
  Settings → Appearance, without restarting. Messages from the backend (errors, browser
  page after an identity provider sign-in, macOS menu) follow the same language.
- Bilingual README and security policy.

**Changed**
- Phone sign-in: the verification address is shown on its own line.

### Français

**Ajouté**
- Interface en anglais, en plus du français. La langue suit celle du système par
  défaut (anglais si elle n'est pas prise en charge) et se change dans
  Réglages → Apparence, sans redémarrer. Les messages du backend (erreurs, page du
  navigateur après une connexion par fournisseur d'identité, menu macOS) suivent la
  même langue.
- README et politique de sécurité bilingues.

**Modifié**
- Connexion par téléphone : l'adresse de validation est affichée sur sa propre ligne.

## [1.4.1] - 2026-10-10

### English

- First public version: GPL-3.0-or-later license, public repository, signed packages
  (RPM, Flatpak) and signed, notarized macOS application.

### Français

- Première version publique : licence GPL-3.0 ou ultérieure, dépôt public, paquets
  signés (RPM, Flatpak) et application macOS signée et notarisée.
