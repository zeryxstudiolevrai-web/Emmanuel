# Emmanuel

Socle Rust hors-ligne d'une application d'etude biblique, avec editions catholique,
protestante et orthodoxe.

## Etat du projet

L'application ouvre une premiere fenetre native (Windows en priorite). La lecture
et l'etude biblique avec une interface complete restent a construire. La fenetre
peut rester reduite pendant que les mises a jour sont verifiees en arriere-plan;
la fermer arrete le suivi. Aucune console n'est ouverte par le binaire Windows.

Le code du projet est sous licence MIT. Les textes bibliques et les fichiers JSON
extraits sont des contenus distincts: ne les publiez pas sans verifier les droits
de distribution de la traduction.

## Prerequis

- Windows 10/11 (premiere cible; macOS/Linux ne sont pas couverts par la distribution automatisee)
- Rust stable (`rustup`), version 1.78 ou plus recente
- Python 3 pour l'extraction ponctuelle des PDF

## Compilation et tests

```powershell
cargo build
cargo test
cargo run
```

`cargo run` ouvre la fenetre Emmanuel. Sur Windows, lancer directement
`target\debug\emmanuel.exe` n'ouvre pas de terminal.

Au premier lancement, choisis l'edition dans la fenetre. Le choix est conserve
dans SQLite.

## Import des Bibles

Les PDF ne sont pas redistribues dans ce depot. Ils restent dans votre dossier local
et doivent avoir des droits d'utilisation/verbatim compatibles avec une distribution.

Installer l'extracteur Python:

```powershell
python -m pip install pypdf
```

Generer un fichier JSON intermédiaire:

```powershell
python tools/import_bible.py protestante "$env:USERPROFILE\Downloads\Bible-protestante.pdf" data\protestante.json
python tools/import_bible.py catholique "$env:USERPROFILE\Downloads\Bible-catholique.pdf" data\catholique.json
python tools/import_bible.py orthodoxe "$env:USERPROFILE\Downloads\Bible-orthodoxe.pdf" data\orthodoxe.json
```

Les fichiers de `data/` sont locaux et ignores par Git. La verification de
chaque extraction est obligatoire avant tout usage ou publication:
nombre de livres, nombre de versets, chapitres limites, accents, titres et absence de
texte parasite.

## Site et distribution

L'adresse prevue du site statique est
`https://zeryxstudiolevrai-web.github.io/Emmanuel/`. GitHub Actions publiera le
site et le manifeste signe `/updates/stable.json` sur GitHub Pages; les paquets
`.emm` seront des pieces jointes aux GitHub Releases. Pages n'est pas un serveur
d'application, mais ce mecanisme statique suffit pour les mises a jour. Il n'y a
pas besoin d'hebergeur payant ni de paiement Paysafecard.

Apres avoir pousse le depot sur GitHub, activez Pages dans **Settings > Pages**
avec la source **GitHub Actions**. Le workflow deploiement se declenche ensuite
sur les changements de `docs/` sur `main`.

Une fois la cle publique configuree dans le binaire, le logiciel verifie le
manifeste signe toutes les 10 minutes tant que la fenetre est ouverte. Cette
verification peut etre desactivee dans la fenetre. Les mises a jour ne sont
proposees qu'apres verification de la signature Ed25519 et de l'empreinte SHA-256;
l'installation demande une confirmation. Les donnees restent dans le dossier
utilisateur et ne sont pas remplacees avec le programme.

### Activer la signature des mises a jour

1. Genere une paire de cles sur ta machine:
   ```powershell
   cargo run --bin generate_update_keys
   ```
   La cle privee est enregistree dans le dossier de donnees local de l'application
   (fichier `%LOCALAPPDATA%\Emmanuel\Emmanuel\data\update-signing-key.hex`); le
   programme affiche uniquement la cle publique.
2. Dans les parametres GitHub du depot, ajoute la cle privee comme secret Actions
   `UPDATE_SIGNING_KEY` et la cle publique comme variable Actions
   `UPDATE_PUBLIC_KEY`. Ne publie jamais la cle privee dans Git.
3. Pousse le depot vers la branche `main` et active GitHub Pages avec **GitHub
   Actions** comme source.
4. Publie ensuite une version en poussant un tag SemVer correspondant a la version
   du `Cargo.toml`, par exemple `v0.1.0`.
   Le workflow construit l'application Windows, cree le paquet `.emm` signe, cree
   une GitHub Release et publie le manifeste signe sur Pages.
5. Pour installer une nouvelle version, le numero SemVer doit etre superieur au
   numero installe (par exemple `v0.1.1` apres `v0.1.0`).

Le paquet `.emm` est une archive ZIP contenant les executables Windows et le numero
de version. L'installation remplace uniquement les executables; SQLite reste dans
le dossier utilisateur et une copie de sauvegarde est creee avant l'installation.
Le workflow de publication ne peut pas fonctionner avant l'ajout des deux valeurs
Actions ci-dessus.

## Emplacement des donnees

SQLite est place dans le dossier standard de l'application via `directories`:

- Windows: `%APPDATA%\Emmanuel\Emmanuel\data\emmanuel.db`
- macOS: `~/Library/Application Support/org.Emmanuel.Emmanuel/emmanuel.db`
- Linux: `~/.local/share/emmanuel/emmanuel.db`

## Securite

- Toutes les annotations restent locales.
- Quand les mises a jour sont actives, Emmanuel contacte GitHub toutes les 10 minutes
  pendant que la fenetre est ouverte. Aucune base, annotation ou Bible n'est envoyee;
  GitHub peut toutefois journaliser l'adresse IP et les donnees habituelles de la
  connexion HTTPS.
- Les fichiers locaux dans `data/` sont ignores par Git pour eviter une publication
  accidentelle de textes dont les droits ne sont pas verifies.
- La cle privee de signature ne doit jamais etre ajoutee au depot; seul le secret
  GitHub Actions peut l'utiliser pour signer les sorties de publication.
