#!/usr/bin/env bash
# Fabrique le paquet Linux de typst-writer : un tarball installable par
# l'utilisateur, avec son inventaire vérifié (intégrité) et son annulation.
#
#   bash scripts/paquet-linux.sh
#
# Produit dans dist/ :
#   typst-writer-<version>-linux-x86_64.tar.gz   le paquet
#   typst-writer-<version>-linux-x86_64.sha256   son empreinte
#
# Le paquet se vérifie par l'inventaire de ses fichiers et `ldd` — jamais
# en lançant le binaire : une application qui s'ouvre pendant la vérification
# pourrait toucher aux vrais documents de l'utilisateur.
set -euo pipefail

racine="$(cd "$(dirname "$0")/.." && pwd)"
cd "$racine"

version="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"
arch="$(uname -m)"
nom="typst-writer-${version}-linux-${arch}"
dossier="dist/${nom}"

echo "==> Build release"
cargo build --release

echo "==> Assemblage de ${nom}"
rm -rf "$dossier"
mkdir -p "$dossier/bin" \
         "$dossier/share/applications" \
         "$dossier/share/icons/hicolor/scalable/apps" \
         "$dossier/share/icons/hicolor/256x256/apps" \
         "$dossier/share/doc/typst-writer"

cp target/release/typst-writer "$dossier/bin/typst-writer"
if [ -f assets/typst-writer.svg ]; then
    cp assets/typst-writer.svg "$dossier/share/icons/hicolor/scalable/apps/typst-writer.svg"
fi
if [ -f assets/typst-writer.png ]; then
    cp assets/typst-writer.png "$dossier/share/icons/hicolor/256x256/apps/typst-writer.png"
fi
cp README.md CHANGELOG.md RELEASE_NOTES.md "$dossier/share/doc/typst-writer/"
# Dans le paquet, le guide est installé à côté du README, pas dans docs/ :
# les liens du README doivent rester valables une fois installé.
sed -i 's#docs/guide/#guide/#g' "$dossier/share/doc/typst-writer/README.md"
cp -r docs/guide "$dossier/share/doc/typst-writer/guide"
if [ -f LICENSE ]; then
    cp LICENSE "$dossier/share/doc/typst-writer/"
fi

# L'entrée de menu : avec son icône officielle. `%f` passe le fichier au programme :
# un `.tw` de projet s'ouvre d'un double-clic et se décompresse.
cat > "$dossier/share/applications/typst-writer.desktop" <<'BUREAU'
[Desktop Entry]
Type=Application
Name=Typst Writer
Comment=Écrire en Typst, avec le rendu du document final
Exec=typst-writer %f
Icon=typst-writer
StartupWMClass=typst-writer
Terminal=false
Categories=Office;TextEditor;
MimeType=application/x-typst-writer;
BUREAU

# Le type de fichier : `*.tw` est un projet Typst Writer. Sans cette
# déclaration, le système ne sait pas à quoi associer le fichier.
mkdir -p "$dossier/share/mime/packages"
cat > "$dossier/share/mime/packages/typst-writer.xml" <<'MIME'
<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-typst-writer">
    <comment>Projet Typst Writer</comment>
    <comment xml:lang="fr">Projet Typst Writer</comment>
    <glob pattern="*.tw"/>
  </mime-type>
</mime-info>
MIME

cp scripts/installer-linux.sh "$dossier/install.sh"
cp scripts/desinstaller-linux.sh "$dossier/desinstaller.sh"
chmod +x "$dossier/install.sh" "$dossier/desinstaller.sh"

# L'inventaire : chaque fichier, son empreinte — c'est ce que l'installeur
# vérifie avant de copier, et ce que la désinstallation retrouve.
echo "==> Inventaire (intégrité)"
(
    cd "$dossier"
    find . -type f ! -name 'inventaire.txt' -print0 \
        | sort -z \
        | xargs -0 sha256sum > inventaire.txt
)

echo "==> Tarball"
tar -C dist -czf "dist/${nom}.tar.gz" "$nom"
( cd dist && sha256sum "${nom}.tar.gz" > "${nom}.sha256" )

echo
echo "Paquet : dist/${nom}.tar.gz"
echo "Empreinte : dist/${nom}.sha256"
echo "Installation : tar -xzf dist/${nom}.tar.gz && ./${nom}/install.sh"
