# Typst Writer

**Écrivez vos textes longs dans un fichier simple, avec la mise en page finale sous les yeux.**

Typst Writer réunit un éditeur pensé pour les thèses, mémoires et livres et le
moteur de composition [Typst](https://typst.app/). Vous rédigez dans un texte
clair proche du Markdown ; l'application compose la page PDF en direct, gère
notes de bas de page, citations bibliographiques, références bibliques, index
et normes typographiques — sans base propriétaire ni compte en ligne.

> **Version `0.7.0`** · Linux (Wayland / X11) · Licence MIT

---

## Pourquoi Typst Writer ?

- **Votre texte reste lisible et pérenne.** Tout vit localement dans des
  fichiers texte ouverts (`document.tw`, `references.bib`, `mise-en-page.toml`)
  avec sauvegardes automatiques étagées, historique de restauration et
  verrouillage multi-instance.
- **Un véritable aperçu PDF en direct.** Marges, polices, notes, tables des
  matières, figures numérotées et liens internes cliquables viennent du moteur
  Typst `0.15.1` embarqué.
- **Taillé pour la rédaction académique et théologique :**
  - **Bibliographie CSL & Zotero** : composeur interactif (`@`), styles CSL ou
    collection Zotero synchronisée en lecture seule ;
  - **Références bibliques** : Louis Segond et Darby intégrées + import JSON/USFM,
    bulle au survol, index des citations et statistiques ;
  - **Personnes citées & Glossaire** : registre avec catalogue de **2 000 fiches**
    et autocomplétion en ligne (`{{p …`), index des personnes et glossaire ;
  - **Tableaux, graphiques et encadrés** : tableaux Markdown assistés au
    clavier et au clic droit, callouts configurables, graphiques intégrés.
- **Séparation nette entre fond et forme.** Les réglages typographiques et
  les styles des plugins vivent dans les **Normes** (`Ctrl+P`) ; changez de
  modèle de présentation sans toucher à votre manuscrit.
- **Interface souple.** Six ateliers (`F4`–`F9`), panneaux scindables par
  onglets, bibliothèque par couvertures et étagères, compteur de mots
  personnalisable en direct et mode focus (`F11`).

---

## Aperçu rapide de la syntaxe

```text
# Introduction

Un texte clair avec du **gras**, une citation @dupont2023[p. 45] et une note^[Une précision.].

Voir {{Jn 3.16 ; Rm 8.28}} et {{p augustin}}.

{{callout note "À retenir"}}
> La mise en page vient des normes, jamais du bruit autour du texte.

===
```

- `Ctrl+K` (ou `/`) ouvre la palette de commandes.
- `,,` insère balises, encadrés, graphiques, tableaux et pages de garde (`Entrée` insère, `Tab` ouvre le formulaire).
- `@` lance l'autocomplétion bibliographique ; `[[` insère un lien interne numéroté ; `{{p ` complète une personne.
- `F1` affiche la carte complète des raccourcis et l'écran de récupération des sauvegardes.

---

## Démarrer

### Prérequis

- Une chaîne Rust stable récente (testée avec Rust `1.92+`).
- Sous Linux : Wayland ou X11 avec un pilote graphique récent. LibreOffice
  (`soffice`) est facultatif et sert uniquement à l'export `.docx`.

### Lancer depuis les sources

```sh
git clone https://github.com/MathiasRenoult/typst-writer.git
cd typst-writer
cargo build --release
./target/release/typst-writer
```

### Créer un paquet installable (Linux)

Un script assemble un paquet autonome (`.tar.gz` + empreinte `.sha256`) avec
installateur utilisateur (`./install.sh`, dans `~/.local/` sans `sudo`), icône,
entrée de menu et association des fichiers `*.tw` :

```sh
bash scripts/paquet-linux.sh
```

Voir aussi le [guide d'installation Linux](docs/guide/installation-linux.md).

---

## Premiers pas et exports

1. Créez un projet depuis la bibliothèque (ou renseignez votre titre à l'accueil).
2. Rédigez dans le panneau central ; l'aperçu PDF à droite suit en direct (`Ctrl+E`).
3. Ajustez la présentation et les plugins dans **Normes** (`Ctrl+P`).
4. Exportez quand votre texte est prêt :
   - **PDF** prêt pour l'impression ;
   - **Markdown** canonique ou **Markdown standard** (`[^1]`, `[@clé, p. 45]`) pour Pandoc/Obsidian ;
   - **DOCX** via LibreOffice (avec notes de bas de page et images du projet) ;
   - **Archive portable** ou **`.tw` unique** embarquant sources, normes et ressources.

---

## Documentation et vérifications

- **Manuel complet :** [`docs/guide/index.md`](docs/guide/index.md) (prise en
  main, écriture, balises, normes, plugins, recherche, raccourcis, exports).
- **Nouveautés et historique :** [`RELEASE_NOTES.md`](RELEASE_NOTES.md) et
  [`CHANGELOG.md`](CHANGELOG.md).
- **Tests et contrôle qualité :** [`docs/verification.md`](docs/verification.md)
  (`cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`,
  `cargo deny check`, batterie d'épreuves en `HOME` jetable).

---

## Licence

MIT — voir [`LICENSE`](LICENSE).
