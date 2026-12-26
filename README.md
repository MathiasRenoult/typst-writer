# Typst Writer

**Écrivez vos textes longs dans un fichier simple, avec la mise en page finale sous les yeux.**

Typst Writer réunit un éditeur pensé pour les thèses, mémoires et livres et le
moteur de composition [Typst](https://typst.app/). Vous rédigez dans un texte
clair proche du Markdown ; l'application compose la page PDF en direct, gère
notes de bas de page, citations bibliographiques, références bibliques, analyse
Strongs, correction orthographique, index et normes typographiques — sans base
propriétaire ni compte en ligne.

> **Version `0.7.1`** · Linux (Wayland / X11) · Licence MIT

---

## Pourquoi Typst Writer ?

- **Votre texte reste lisible et pérenne.** Tout vit localement dans des
  fichiers texte ouverts (`document.tw`, `references.bib`, `mise-en-page.toml`)
  avec sauvegardes automatiques étagées, historique de restauration, corbeille
  réversible, duplication de projets et verrouillage multi-instance (avec badge
  *Lecture seule* cliquable pour reprendre le verrou).
- **Un véritable aperçu PDF en direct et fiable.** Marges, polices, notes,
  tables des matières, figures numérotées et liens internes cliquables viennent
  du moteur Typst `0.15.1` embarqué. Le rendu en direct est toujours compilé
  sur le contenu exact du tampon d'édition.
- **Taillé pour la rédaction académique et théologique :**
  - **Navigateur biblique & analyse Strongs** : 12 versions gratuites
    embarquées (FR : LSG, Darby, Crampon, Martin, Septante Giguet ; EN : WEB,
    KJV, ASV, KJVA ; Sources : GNT, LXX, WLC), deutérocanoniques avec repli
    automatique, comparaison multi-versions, sélection multi-passages vers
    l'éditeur, lexiques Strongs grec/hébreu avec concordance canonique,
    statistiques par projet/étagère/corpus et aperçu `Ctrl+survol` ;
  - **Correcteur orthographique FR/EN & Wiktionnaire** : dictionnaires complets
    embarqués, dictionnaire utilisateur commun à tous les projets, soulignement
    discret par type d'erreur, suggestions au clic droit, panneau de relecture
    dédié dans l'atelier *Relecture* (`F2`, `Alt+C`, `Alt+D`, `Alt+P`) et
    définitions Wiktionnaire en infobulle (`F10` / `Maj+F10`) ;
  - **Bibliographie CSL & Zotero** : composeur interactif (`@`), styles CSL ou
    collection Zotero synchronisée en lecture seule ;
  - **Personnes citées & Glossaire** : registre avec catalogue de **2 000 fiches**
    et autocomplétion en ligne (`{{p …`), portraits intégrables via
    `{{p cle|image}}` (téléchargement automatique à la demande depuis Wikipédia
    ou URL), index des personnes et glossaire ;
  - **Tableaux, graphiques et encadrés** : tableaux Markdown assistés au
    clavier et au clic droit, encadrés (`callout`) configurables avec alias
    français, graphiques primaviz unifiés.
- **Séparation nette entre fond et forme.** Les réglages typographiques et
  les réglages des plugins vivent dans **Normes & Plugins** (`Ctrl+P`), en
  copie de travail stricte (*Métadonnées* comprises) ; changez de modèle de
  normes sans toucher à votre manuscrit.
- **Interface cohérente et souple.** Six ateliers (`F4`–`F9`), panneaux
  scindables (`Ctrl+Maj+D` / `Ctrl+Maj+H`, onglets fermables via `Ctrl+W`),
  contraste WCAG 2.1, typographie unifiée, bibliothèque par couvertures et
  étagères, compteur de mots personnalisable en direct et mode focus (`F11`).

---

## Aperçu rapide de la syntaxe

```text
# Introduction

Un texte clair avec du **gras**, une citation @dupont2023[p. 45] et une note^[Une précision.].

Voir {{Jn 3.16 ; Rm 8.28}}, {{p augustin}} et {{p augustin|image largeur=5cm}}.

{{callout note "À retenir"}}
> La mise en page vient des normes, jamais du bruit autour du texte.

===
```

- `Ctrl+K` (ou `/`) ouvre la palette de commandes.
- `,,` insère balises, encadrés, graphiques, tableaux et pages de garde (`Entrée` insère, `Tab` ouvre le formulaire).
- `@` lance l'autocomplétion bibliographique ; `[[` insère un lien interne numéroté ; `{{p ` complète une personne.
- `Ctrl+survol` sur une référence biblique affiche son extrait (≤ 5 versets), `Ctrl+clic gauche` ouvre le navigateur biblique, `clic droit` ouvre l'éditeur unifié.
- `F2` / `Maj+F2` parcourt les erreurs orthographiques (`Alt+C` corriger, `Alt+D` ajouter au dictionnaire, `Alt+P` passer) ; `F10` affiche la définition Wiktionnaire (`Maj+F10` ouvre la page web).
- `F1` affiche la carte complète des raccourcis ; les outils de récupération vivent dans **Paramètres → Données**.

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
3. Ajustez la présentation et les plugins dans **Normes & Plugins** (`Ctrl+P`).
4. Exportez quand votre texte est prêt :
   - **PDF** prêt pour l'impression (métadonnées incluses en export unitaire et par lot) ;
   - **Markdown** canonique ou **Markdown standard** (`[^1]`, `[@clé, p. 45]`) pour Pandoc/Obsidian ;
   - **DOCX** asynchrone via LibreOffice (titres 1–6, listes, citations, mise en forme en ligne, notes de bas de page, balises `.tw` usuelles, images relatives et légendes `| légende`) ;
   - **Archive portable** ou **`.tw` unique** embarquant contenu éditeur en mémoire, normes, styles, bibliographies (locale + Zotero) et ressources.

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
