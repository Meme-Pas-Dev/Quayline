# Modèle de sécurité de Quayline

*English version: [security.md](security.md). Ce document en français fait référence ;
les deux sont tenus à jour ensemble.*

## Ce que Quayline protège

| Menace | Protection |
|---|---|
| Vol du fichier coffre (sauvegarde, disque volé) | Chiffrement XChaCha20-Poly1305 ; clé dérivée par Argon2id coûteux |
| Attaque par force brute du mot de passe | Argon2id 256 Mio / 3 passes / 4 voies ; mot de passe ≥ 12 caractères |
| Modification malveillante du coffre | En-tête et contenu authentifiés (AEAD + AAD) ; paramètres Argon2 bornés (1 Gio, 10 passes), un seul slot « mot de passe », 16 slots au plus |
| Lecture de la mémoire par un autre processus de l'utilisateur | `PR_SET_DUMPABLE=0` (ptrace et `/proc/<pid>/mem` interdits) |
| Fuite via core dump | `RLIMIT_CORE=0` |
| Poste laissé ouvert | Verrouillage automatique après inactivité, au verrouillage de la session KDE/GNOME et avant la mise en veille ; `Ctrl+Maj+L` |
| Mot de passe dérobé par un faux dialogue | Les questions d'un serveur (keyboard-interactive) sont affichées comme telles, sous le nom de l'hôte, nettoyées des caractères de contrôle et d'inversion de texte |
| Clé d'hôte changée acceptée par erreur | Remplacement exigeant une confirmation explicite, vérifiée par le backend |
| Nom de fichier trompeur (`facture\u202Efdp.exe`) | Caractères de contrôle et d'inversion bidirectionnelle remplacés à l'affichage |
| Code malveillant injecté dans l'interface | CSP stricte, aucune ressource distante, commandes allow-listées, aucun secret renvoyé à la WebView ; l'interface ne peut pas lire le presse-papiers (le collage dans le terminal passe par le backend) ; vérifications du mot de passe maître temporisées |
| Corruption lors d'une coupure | Écriture atomique (fichier temporaire, `fsync`, `rename`) |
| Serveur SFTP malveillant renvoyant `../../.bashrc` | Noms contenant `/`, `\`, `\0`, `.` ou `..` rejetés à la lecture et au téléchargement |
| Écriture à travers un lien symbolique local | Un fichier de destination qui est un lien n'est jamais écrasé ; liens jamais suivis |
| Fichier tronqué après une coupure | Téléchargement dans `.nom.part-…`, renommé seulement une fois complet et synchronisé |
| Suppression locale par erreur | Les fichiers locaux vont à la corbeille (norme freedesktop, visible dans Dolphin) |
| Mot de passe laissé dans le presse-papiers | Copié par le backend (jamais par l'interface), exclu des historiques du presse-papiers (KDE : `x-kde-passwordManagerHint` ; Windows : historique `Win+V` et synchronisation ; macOS : `org.nspasteboard.ConcealedType`), effacé après le délai réglé, au verrouillage et à la fermeture — seulement s'il est encore présent |
| Programme distant qui lit ou remplit le presse-papiers (OSC 52) | Écriture seule : un serveur, ou un programme affiché dans la session, peut copier du texte (tmux, vim) mais une demande de lecture reste sans réponse ; presse-papiers système seulement, 1 million de caractères au plus, UTF-8 valide exigé ; désactivable (Réglages → Terminal). Gestionnaire propre plutôt que `@xterm/addon-clipboard`, qui répond aux lectures |
| Session oubliée ouverte | Par défaut, le verrouillage ferme les terminaux, les explorateurs SFTP et annule les transferts. Si l'utilisateur choisit de garder les sessions, elles restent masquées et inertes (ni clavier ni souris) derrière l'écran de verrouillage, et le backend refuse toute action tant que le coffre est verrouillé (saisie, collage, transferts, opérations sur les fichiers) ; le contenu affiché des terminaux reste alors en mémoire |

## Ce que Quayline ne protège pas

- Un poste déjà compromis avec les droits root, ou un enregistreur de frappe : il
  capturera le mot de passe maître à la saisie.
- Les copies de secrets laissées par la WebView ou le noyau lors de la saisie
  (tampons IPC) : elles sont hors de notre contrôle, mais ne quittent pas la RAM
  et disparaissent avec le processus.

## Limites connues

Points relevés lors de la revue de sécurité de la v1, acceptés en connaissance de cause :

- **Retrait d'un seul moyen de déverrouillage.** Changer le mot de passe maître
  renouvelle la clé de données et rechiffre tout le coffre : une ancienne copie, même
  ouverte avec un ancien moyen de déverrouillage, ne déchiffre plus le nouveau. Ce
  changement retire aussi le fournisseur d'identité et les clés FIDO2 (leur secret n'est
  pas disponible pour réemballer la nouvelle clé) : ils sont à réactiver. En revanche,
  retirer une seule clé FIDO2 ou le fournisseur d'identité ne renouvelle pas la clé de
  données. **Après la perte
  d'une clé FIDO2, changez donc le mot de passe maître**, puis réenregistrez les clés
  restantes.
- **Signature des paquets.** Le RPM et les empreintes (RPM et Flatpak) sont signés par
  une clé GPG propre au projet (clé publique : `packaging/signing-key.asc`) ; la
  vérification avant installation est décrite dans le README. L'application macOS est signée (Developer ID) et notarisée par
  Apple. La confiance repose sur ces clés, rangées dans des secrets GitHub : quelqu'un
  qui contrôlerait à la fois le dépôt et ses secrets pourrait signer. Les paquets
  publiés sont construits à partir des étiquettes de version, jamais d'une pull request.
- **Processus de la WebView.** Le durcissement (`PR_SET_DUMPABLE`) protège le processus
  principal, pas les processus de WebKitGTK où transitent les saisies (mot de passe
  maître, PIN). Un programme malveillant tournant sous le même compte peut les observer,
  comme il pourrait le faire avec un enregistreur de frappe.
- **Isolation du Flatpak.** Le paquet a besoin du dossier personnel (SFTP), du réseau,
  des périphériques (clés FIDO2) et de X11 (presse-papiers) : il ne faut pas le
  considérer comme un bac à sable.
- **Fichiers locaux.** L'explorateur SFTP peut lire et déplacer n'importe quel fichier de
  l'utilisateur ; c'est sa fonction. Un script injecté dans l'interface aurait le même
  pouvoir, d'où la CSP stricte et l'absence de tout contenu distant.
- **Serveur malveillant.** La négociation et l'authentification SSH disposent de
  45 secondes de temps serveur (le temps passé par l'utilisateur à répondre n'est pas
  compté) ; un téléchargement s'interrompt après 60 secondes sans données, au-delà du
  double de la taille annoncée (+ 64 Mio) ou de 64 niveaux de dossiers. Une session
  établie peut rester inactive aussi longtemps que le serveur le permet ; sa sortie est
  bornée par le terminal (historique de 10 000 lignes).
- **Temporisation des essais.** Le compteur d'échecs est remis à zéro au redémarrage ;
  chaque essai coûte de toute façon un calcul Argon2id (~1 s).

## Hiérarchie de clés

```
mot de passe maître ──Argon2id(sel 256 bits)──▶ KEK
                                                 │ XChaCha20-Poly1305
                                                 ▼
                         DEK aléatoire (256 bits) emballée dans un « slot »
                                                 │ XChaCha20-Poly1305 (AAD = en-tête)
                                                 ▼
                         contenu : hôtes, identités, clés d'hôte, réglages
```

La DEK n'est jamais dérivée du mot de passe : changer de mot de passe ne réécrit que le
slot. D'autres slots emballent la même DEK (fournisseur d'identité, clés FIDO2) sans
affaiblir le slot du mot de passe.

## Format du fichier

```
"QLVAULT\0" (8 o) | longueur de l'en-tête (u32 LE) | en-tête JSON | contenu chiffré
```

L'en-tête contient la version, les slots (paramètres KDF, sel, nonce, DEK emballée)
et le nonce du contenu, renouvelé à chaque enregistrement. Les octets
`magic | longueur | en-tête` servent de données associées au chiffrement du contenu.

**L'en-tête est authentifié, pas confidentiel** : il doit être lisible avant le
déverrouillage pour proposer les moyens disponibles. Un fichier de coffre dérobé révèle
donc, sans mot de passe, pour le fournisseur d'identité : l'adresse de l'instance, le
`client_id`, l'identifiant (`sub`) et le nom affiché du compte, le groupe exigé, le port
de retour et, s'il y en a un, le secret client ; pour chaque clé FIDO2 : le nom choisi,
le domaine (`rp_id`) et l'identifiant de la clé. Rien de cela ne permet d'ouvrir le
coffre ; la liste des serveurs, les identifiants et les clés restent chiffrés. Piste
envisagée : chiffrer le nom du compte et des clés avec la clé de données et n'afficher
qu'un libellé générique avant le déverrouillage.

## Export et import

Réglages → Données → Sauvegarde et transfert. Le fichier (`.qlexport`) est chiffré par une phrase
de passe propre à l'export (12 caractères minimum), indépendante du mot de passe maître :

```
"QLEXPORT" (8 o) | longueur de l'en-tête (u32 LE) | en-tête JSON | contenu chiffré
phrase de passe ──Argon2id (256 Mio, 3 passes)──▶ clé ──XChaCha20-Poly1305──▶ contenu
```

- L'en-tête ne contient que les paramètres Argon2, le sel et le nonce ; il sert de
  données associées. Rien d'autre n'est lisible, pas même le nombre d'hôtes.
- Exporter demande le mot de passe maître (avec la même temporisation qu'au
  déverrouillage) : le fichier contient les secrets du trousseau.
- Les fichiers sont choisis dans une boîte de dialogue ouverte par le backend :
  l'interface ne fournit jamais de chemin. Le fichier écrit est en `0600`.
- À l'import, le contenu déchiffré est revérifié avec les règles de saisie (un fichier
  peut avoir été fabriqué par un tiers), puis présenté en aperçu ; rien n'est modifié
  avant confirmation. Il reste en mémoire au plus le temps de l'import et est effacé au
  verrouillage.
- Une clé d'hôte différente de celle déjà approuvée n'est remplacée que sur demande
  explicite (« Remplacer ») : un serveur n'a qu'une clé approuvée.
- Le fournisseur d'identité et les clés FIDO2 ne sont jamais exportés : ils sont liés à l'installation.

## Modification des fichiers distants

- **Éditeur intégré** (5 Mio au plus) : le contenu va du serveur à l'interface et
  inversement, sans fichier local. Encodage détecté (`text_encoding.rs`) : BOM UTF-8 ou
  UTF-16, UTF-16 petit boutiste sans BOM, UTF-8, sinon Windows-1252 ; refus si binaire
  (octet nul, ou plus de 1 % de caractères de contrôle). Réenregistré dans le même
  encodage ; un caractère impossible à représenter (Windows-1252) bloque l'envoi.
- **Application par défaut du système** (512 Mio au plus) : copie dans
  `<cache de l'application>/remote-edits/<identifiant>/` (dossier `0700`, fichier
  `0600`), nom vérifié comme pour un téléchargement (`local_child`). La copie est
  surveillée (une fois par seconde) et renvoyée quand elle a fini de changer. Elle est
  supprimée quand le même fichier est rouvert, à la fermeture de la session SFTP, au
  verrouillage (même si les sessions sont gardées), à la fermeture de Quayline, et au
  démarrage suivant après une fermeture brutale. En cas de conflit, refuser le
  remplacement arrête aussi le suivi. Tant
  qu'elle existe, elle est lisible par tout programme de la session : c'est le prix de
  l'ouverture dans une autre application. Dans le Flatpak, l'ouverture passe par le
  portail `OpenURI.OpenFile` avec l'option `writable` (`platform/linux/portal.rs`) :
  `xdg-open` n'y donnerait qu'un accès en lecture, et l'enregistrement serait refusé.
  Sous macOS, la copie d'un fichier texte reçoit l'attribut `com.apple.TextEncoding`
  (encodage détecté comme pour l'éditeur intégré), que TextEdit lit et conserve : un
  fichier Windows-1252 garde ses accents.
- **Envoi** : comparaison préalable de la date et de la taille du fichier distant avec
  celles de l'ouverture (erreur « conflit » sinon, remplacement seulement sur demande) ;
  remplacement par un fichier temporaire du même dossier, permissions reprises, original
  mis de côté puis restauré si le renommage échoue. Écriture sur place si le fichier est
  un lien symbolique, appartient à un autre utilisateur (le remplacer en changerait le
  propriétaire) ou si le dossier n'accepte pas de nouveau fichier.
- **Permissions** : modification des bits `0o7777` seulement (jamais à travers un lien
  symbolique pour les fichiers locaux ; pas sous Windows, qui utilise des ACL).

## Connexions SSH : algorithmes et post-quantique

- Bibliothèques russh 0.66 et ssh-key 0.7 (`ssh.rs`). Algorithmes par défaut de russh,
  sans SHA-1 ni CBC ; jamais `ssh-rsa` (signature SHA-1) pour la clé d'hôte, les clés
  RSA restant acceptées avec `rsa-sha2-256` / `rsa-sha2-512`.
- **Échange de clés** : hybrides post-quantiques en tête, `mlkem768x25519-sha256`
  (OpenSSH 9.9 et plus récent) puis `sntrup761x25519-sha512` (OpenSSH 9.0 et plus
  récent), avant `curve25519-sha256` et les groupes Diffie-Hellman. La clé de session
  reste sûre tant que l'une des deux moitiés de l'hybride tient : c'est la protection
  contre « enregistrer maintenant, déchiffrer plus tard ».
- **Réglage « Échange de clés post-quantique »** (Réglages → Sécurité) : « Préféré » par
  défaut, ou « Exigé ». Exigé, un échange classique est refusé dès la fin de
  l'échange de clés (`kex_done`), avant l'authentification : aucun secret ne part. Un
  import qui ferait repasser le réglage à « Préféré » est signalé comme affaiblissement.
- **Authentification** : clés générées en Ed25519 (par défaut), ML-DSA-44 + Ed25519
  (`ssh-mldsa44-ed25519`, hybride, OpenSSH 10.6 et plus récent), RSA 3072 ou ECDSA
  P-384 ; les clés ML-DSA créées par `ssh-keygen` s'importent aussi. Une signature ne
  sert qu'au moment de la connexion : un algorithme cassé plus tard ne déchiffre pas
  les sessions passées, mais permettrait de se faire passer pour l'utilisateur ou le
  serveur lors d'une connexion en direct.
- **Clé d'hôte** : ML-DSA demandée en premier pour un serveur inconnu ou déjà connu par
  une clé ML-DSA ; placée derrière les clés classiques quand une clé classique est déjà
  approuvée pour ce serveur, pour qu'il présente toujours la même (pas de fausse alerte
  de clé modifiée).
- **Affichage** : chaque session résume son échange de clés, la clé d'hôte présentée et
  la méthode qui a authentifié l'utilisateur (la clé, si elle a été acceptée avant un
  second facteur). Niveaux : « Post-quantique » (les trois), « Chiffrement
  post-quantique » (échange seul), « Échange classique ». Un mot de passe ou un code
  compte comme non concerné : pas de clé publique à casser, et il circule dans le canal
  chiffré.
- Vérifié contre OpenSSH 10.6p2, 10.0p2 et 9.6 (décembre 2026).

## Terminal local

- Shell de la machine dans un onglet (`local_term.rs`, crate `portable-pty` : PTY sous
  Linux et macOS, ConPTY sous Windows) : shell de connexion de l'utilisateur (base des
  utilisateurs) sous Linux et macOS, PowerShell 7 ou Windows PowerShell sous Windows ;
  dossier personnel, `TERM=xterm-256color`. Il a les droits de l'utilisateur, comme
  n'importe quel terminal ; aucun secret du coffre n'y passe.
- Ouverture et saisie refusées coffre verrouillé ; collage lu par le backend, comme pour
  SSH. Au verrouillage, fermé ou gardé selon « Sessions au verrouillage » ; fermé à la
  réinitialisation et à la fermeture de Quayline (fin du processus, fermeture du PTY).
- **Absent du Flatpak** : le shell y serait celui du bac à sable, et lancer celui de la
  machine demanderait la permission `org.freedesktop.Flatpak`, qui permet d'exécuter
  n'importe quelle commande hors du bac à sable et annulerait l'isolation de toute
  l'application (décision du 18 octobre 2026).
- **Désactivé par défaut sous Windows** (1.11.1, réglage Terminal → Terminal local,
  propre à l'ordinateur) : SentinelOne a bloqué la 1.11.0 sur un poste d'entreprise
  (« pseudo console created by an unsigned process », lancement de PowerShell, lecture
  de sa sortie). Le code fait ce que fait tout terminal (ConPTY, `CreateProcessW`) ;
  la vraie solution est la signature Authenticode de l'exécutable Windows.
- **Recherche des DLL restreinte sous Windows** (`SetDefaultDllDirectories`, au
  démarrage) : dossier de l'application et `System32` seulement. `portable-pty` charge
  `conpty.dll` par un nom relatif, que Windows chercherait sinon aussi dans le dossier
  courant et dans le `PATH`.

## Réinitialisation

- Réglages → Données → « Réinitialiser Quayline » (`reset.rs`) : coffre ouvert,
  **mot de passe maître exigé** (même temporisation qu'au déverrouillage, même si le
  coffre a été ouvert par FIDO2 ou OIDC) et mot à taper (REINITIALISER / RESET,
  vérifié par l'interface). Jamais depuis l'écran de verrouillage : une personne de
  passage ne doit pas pouvoir tout effacer.
- Ordre : modifications externes arrêtées, sessions fermées, coffre verrouillé (clé de
  données effacée, verrou du fichier relâché), puis suppression du fichier du coffre
  (échec = arrêt, le coffre reste utilisable), de son `.lock`, des fichiers temporaires
  d'un enregistrement interrompu, des coffres laissés sous un ancien identifiant (sinon
  repris au démarrage), des copies locales et de la clé du fournisseur d'identité dans
  le trousseau. Les fichiers restés en place sont signalés. L'interface efface ses
  préférences (`quayline.*` du stockage local) et revient à la création du coffre.
- Mot de passe oublié : procédure manuelle dans le README public (dossier de données
  par système, entrée du trousseau).

## Fournisseur d'identité (OIDC)

Pocket ID, Authentik, Authelia, Keycloak, Microsoft Entra ID, Google, ou tout fournisseur
OpenID Connect conforme. Les modèles ne font que pré-remplir les réglages ; le flux et
les contrôles sont les mêmes pour tous.

OIDC prouve une identité mais ne fournit aucun secret capable de déchiffrer le coffre.
Le déverrouillage fonctionne donc ainsi :

1. **Activation** (coffre déverrouillé, mot de passe maître ressaisi) : authentification
   auprès du fournisseur, puis une clé aléatoire de 256 bits emballe la DEK dans un
   nouveau slot. Cette clé est rangée dans le trousseau système (Secret Service sous
   Linux, Trousseau sous macOS). Le compte autorisé et les réglages (modèle, instance,
   Client ID, `sub`, groupe exigé, port, scopes, donnée des groupes, secret client) sont
   inclus dans les données authentifiées du slot : les modifier dans le fichier rend le
   slot inutilisable.
2. **Déverrouillage** : Authorization Code + PKCE S256 avec `state` et `nonce`, retour sur
   `http://127.0.0.1:<port>/callback`. Le jeton d'identité est vérifié : signature
   asymétrique avec les clés publiques de l'instance (jamais `none` ni HMAC), `iss` (tel
   qu'annoncé par la découverte, « / » final compris), `aud`, expiration, `nonce`. Le
   `sub` doit être celui enregistré, et le groupe exigé doit figurer dans le jeton, sous
   la donnée configurée (`groups` par défaut, ou un chemin comme `realm_access.roles`).
   La clé est alors lue dans le trousseau et ouvre le slot.
3. **Depuis un téléphone** (Device Authorization Grant, RFC 8628), si l'instance annonce
   `device_authorization_endpoint` : l'écran de verrouillage affiche un QR code et un
   code court ; on valide sur le téléphone avec sa passkey, Quayline interroge l'instance
   jusqu'à la validation, sans port local. L'adresse du QR code doit appartenir à
   l'instance configurée (même origine), ou à un domaine connu du fournisseur choisi
   (microsoft.com et login.microsoft(online).com pour Entra) ; le code court, à comparer
   sur le téléphone, protège contre l'hameçonnage par code. Le jeton reçoit les mêmes contrôles, à ceci
   près que le `nonce` n'est vérifié que s'il est renvoyé : le jeton vient directement de
   l'instance, en échange du code de l'appareil, et ne transite pas par le navigateur.

Après une connexion dans le navigateur ou sur le téléphone, la fenêtre de Quayline est
ramenée au premier plan (au mieux : certains bureaux refusent le vol de focus et font
seulement clignoter l'application). Au retour dans le navigateur, l'onglet reste en
attente jusqu'à la décision finale (jeton, compte, groupe, ouverture du coffre) : il
affiche « Connexion réussie » seulement si le coffre est réellement déverrouillé, sinon
la raison du refus. Cette page n'a droit à aucune ressource externe (CSP
`default-src 'none'`).

Données demandées au fournisseur : le minimum, soit `openid` (identifiant du compte),
`profile` (un nom à afficher) et, si besoin, les groupes. L'adresse e-mail n'est ni
demandée par défaut ni affichée.

Contrôles complémentaires : HTTPS obligatoire (HTTP accepté uniquement en local, pour
les tests), l'issuer annoncé par la découverte doit être exactement celui configuré,
certificats vérifiés par le magasin du système (une autorité privée ajoutée à Fedora
est donc reconnue), client public de préférence. Le secret client, quand le fournisseur
l'exige (Google), est conservé dans le fichier du coffre en clair mais authentifié : pour
une application de bureau il n'est pas confidentiel (RFC 8252, §8.5), Google le dit
lui-même. Seul le `sub` enregistré peut déverrouiller ; chez Google, sans groupes, c'est
la seule restriction.

**Niveau de sécurité.** Ce mode équivaut à « session ouverte + compte chez le
fournisseur » : quelqu'un qui contrôle déjà votre session (et donc votre trousseau)
pourrait lire la clé sans passer par le fournisseur. Le mot de passe maître reste la
racine, et le moyen de secours. Pour un facteur matériel qui ne dépend pas du trousseau, voir ci-dessous.

**Authentification récente.** Hors délai de grâce, une session ancienne chez le
fournisseur ne suffit pas : la connexion par navigateur exige une authentification
datant de moins de 5 minutes (`max_age=300`), et Quayline vérifie l'heure `auth_time` du
jeton (marge d'une minute). `prompt=login` (nouvelle authentification même si la session
vient d'être ouverte) est ajouté pour les fournisseurs génériques, Authentik, Authelia,
Keycloak et Entra ; pas pour Google, qui ne l'accepte pas, ni pour Pocket ID (1.12.0) :
après une connexion faite à l'instant, il redemandait la clé d'accès, et Firefox sous
Linux ne proposait plus la connexion par QR code. Pocket ID respecte `max_age` ; sans
`auth_time` dans son jeton, la connexion est refusée. **Délai de grâce** (réglage « Nouvelle connexion au fournisseur d'identité »,
15 minutes par défaut, 0 à 60) : dans ce délai après la dernière connexion par le
navigateur, la session du fournisseur suffit (un clic), sans `prompt` ni `max_age` :
c'est Quayline qui compte le délai (un `max_age` égal au délai faisait redemander la clé
d'accès par Pocket ID, qui semble l'appliquer à l'ouverture de sa session dans le
navigateur, parfois vieille de plusieurs jours).
Le délai est compté depuis la dernière connexion réussie, en mémoire seulement : après
un redémarrage de l'application, une nouvelle connexion est exigée. Compromis assumé :
pendant ce délai, une personne devant le poste (session du bureau ouverte, Quayline
verrouillé) peut déverrouiller en un clic ; « À chaque déverrouillage » le supprime.
Un fournisseur qui n'envoie pas `auth_time` est accepté, mais l'activation le signale :
la réauthentification n'est alors pas vérifiable. La connexion depuis un téléphone
demande de toute façon une validation explicite sur le téléphone.

## Clés de sécurité FIDO2

Une clé FIDO2 (YubiKey, Nitrokey, SoloKey…) peut ouvrir le coffre grâce à l'extension
CTAP2 `hmac-secret` : la clé calcule un HMAC à partir d'un secret qu'elle seule détient
(propre à l'identifiant créé pour Quayline) et d'un sel aléatoire de 256 bits stocké
dans le slot. Ce HMAC est la clé qui emballe la DEK.

- **Rien n'est stocké hors de la clé** : ni dans le trousseau système, ni dans le coffre.
- **Code PIN obligatoire** : le secret est demandé avec vérification de l'utilisateur.
  Les authentificateurs renvoient un secret différent avec et sans vérification ;
  le slot ne s'ouvre donc qu'avec le PIN, et la clé se bloque après plusieurs erreurs.
- **Toucher obligatoire** (présence de l'utilisateur) à chaque déverrouillage.
- L'identifiant de la clé, le sel et le nom donné font partie des données authentifiées
  du slot. Plusieurs clés peuvent être enregistrées (une clé de secours est conseillée) ;
  une même clé ne peut pas l'être deux fois.
- Ajouter une clé demande le mot de passe maître ; le retirer supprime simplement le slot.
- La clé est jointe directement en USB (`hidraw`), sans navigateur. Les passkeys
  stockées dans un téléphone ou un gestionnaire de mots de passe ne sont pas prises en
  charge.

Ce mode est plus fort que le fournisseur d'identité : il faut posséder la clé physique et connaître son
PIN, et une session déjà compromise ne suffit pas à lire le secret.

## Verrouillage avec le système

Sous Linux, le coffre se verrouille quand la session de bureau est verrouillée (propriété
`LockedHint` et signal `Lock` de logind, signal `ActiveChanged` de
`org.freedesktop.ScreenSaver`) et juste avant une mise en veille ou une hibernation
(`PrepareForSleep` de logind). Le réglage « Sessions au verrouillage » s'applique : les
connexions sont fermées par défaut. Sous macOS, il se verrouille au verrouillage de
l'écran et avant la mise en veille. Ce comportement peut être désactivé dans les
réglages.
