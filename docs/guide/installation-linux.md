# Installer Typst Writer sous Linux

La version `0.7.0` dispose d'un script d'empaquetage Linux générant une
archive installable sans `sudo`, avec icône officielle, entrée de menu et
association des fichiers `*.tw`.

## Construire le paquet utilisateur

Depuis la racine du dépôt (une chaîne Rust stable récente est requise) :

```sh
bash scripts/paquet-linux.sh
```

Le script produit dans `dist/` une archive `typst-writer-0.7.0-linux-<arch>.tar.gz`
et son empreinte `.sha256`. Une fois extraite, l'installation utilisateur se
fait par :

```sh
./install.sh
```

L'installeur place :

- le binaire dans `~/.local/bin/typst-writer` ;
- les icônes (`typst-writer.svg` et `256×256` `.png`) dans `~/.local/share/icons/hicolor/` ;
- l'entrée de menu `typst-writer.desktop` dans `~/.local/share/applications/` ;
- la déclaration MIME `application/x-typst-writer` pour `*.tw` (un fichier projet
  s'ouvre d'un double-clic et se décompresse dans la bibliothèque).

Le script `./desinstaller.sh` retire ces fichiers sans jamais toucher à vos
documents.

## Compiler et lancer directement

```sh
git clone https://github.com/MathiasRenoult/typst-writer.git
cd typst-writer
cargo build --release
./target/release/typst-writer
```

L'application demande Linux avec Wayland ou X11 et un pilote graphique récent.
LibreOffice (`soffice`) est facultatif (utile uniquement pour l'export `.docx`).

## Où vivent les données

`~/.typst-writer/` — projets, bibliographies, normes, thèmes, bibles ajoutées
et corbeille. Ce dossier est aussi accessible depuis l'aide (`F1`) et
**Paramètres → Données**.
