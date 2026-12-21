# Typst Writer 0.7.0

**Un studio d'écriture plus fluide, lisible et fiable au quotidien.**

La version `0.7.0` parachève l'ergonomie générale de l'application : une
interface harmonisée avec des ateliers ciblés, un panneau **Normes & Plugins**
cherchable, une bibliothèque par couvertures, un compteur de mots
personnalisable, 2 000 fiches de personnes citées avec autocomplétion en direct,
et une longue série de correctifs de confort d'écriture.

## Ce qui change en 0.7.0

### Interface et premier lancement

- **Ateliers et barre d'outils :** six ateliers (`Rédaction`, `Recherche`,
  `Relecture`, `Organisation`, `Publication`, `Classique`, `F4`–`F9`), boutons
  directs *Enregistrer*, *Annuler*, *Rétablir*, *Rechercher*, menu *Mise en
  forme* toujours accessible avec ses raccourcis, et menu de débordement sur
  fenêtre étroite.
- **Raccourcis clavier personnalisables :** modifiables dans **Paramètres →
  Éditeur** ou directement depuis `Ctrl+K`.
- **Accueil et identité :** icône d'application officielle (fenêtre et paquet
  Linux), page de titre et premier titre amorcés dès l'accueil, champ *Titre
  du document* éditable en tête de *Normes → Métadonnées*, et barre d'état
  cliquable sans jargon technique.
- **Modales et onglets :** toasts flottants visibles au-dessus des modales,
  sélecteur de couleur correctement empilé, fermeture au clic hors des menus,
  et fermeture du dernier onglet qui ramène proprement à la Bibliothèque.

### Écriture, recherche et palette

- **Confort de prose :** `Ctrl+S` sauvegarde explicitement avec confirmation,
  `Ctrl+H` ouvre le remplacement, `Ctrl+B / I / U` posent et retirent les
  marqueurs en gardant la sélection, les touches AZERTY et `Cmd` (macOS) sont
  prises en charge, et les raccourcis IDE/Vim surprenants (`Ctrl+Alt+V`,
  `Ctrl+Shift+P`…) sont désactivés en rédaction.
- **Césure et sélection françaises :** les espaces insécables ne sont plus
  coupées avant la ponctuation, le double-clic sélectionne élisions et traits
  d'union, et `Début` / `Fin` suivent la ligne visuelle.
- **Recherche non-bloquante :** les clics dans le texte restent libres pendant la
  recherche, `Aa` (casse) et `Mot` (mot entier) s'ajoutent au mode regex, le
  surlignage suit exactement 1:1 les résultats, et la recherche projet lit aussi
  les tampons non enregistrés.
- **Palette `/` et balises :** liste défilable sans plafond à 10 résultats, `/`
  restitué sur `Échap` pour ne jamais tronquer la prose, `Entrée` insère
  directement et `Tab` ouvre le formulaire de balise.

### Normes, plugins, tableaux et exports

- **Normes & Plugins :** fenêtre unifiée avec champ de recherche de réglages,
  sélection rapide de modèle et conservation permanente d'une norme chargée.
- **Bibliothèque et compteur de mots :** étagères, tris, sélection multiple
  pour export/normage en lot, glisser-déposer sans confondre clic et
  déplacement, et compteur de mots personnalisable (catégories, découpage,
  sélection en direct).
- **Tableaux et mise en page :** menu contextuel complet au clic droit sur un
  tableau, `Ctrl+Suppr` / `Maj+Suppr` rendus à l'édition cellulaire, saut de
  page explicite par `===`, et propriétés de décor étendues (`police`,
  `taille`, `colonnes`, `centré`, `ombre`, `rotation`, `echelle`…).
- **Personnes, images et DOCX :** registre enrichi à **2 000 personnes**,
  autocomplétion `{{p …`, insertion d'images par glisser-déposer sur la
  fenêtre, et export DOCX asynchrone avec prise en charge des images relatives.

## Installation

### Sous Linux (paquet autonome ou sources)

Le script de construction génère un paquet autonome (`.tar.gz`) avec
installateur utilisateur (`./install.sh`), icône et entrée de menu :

```sh
bash scripts/paquet-linux.sh
```

Ou depuis les sources (Rust stable récent requis) :

```sh
git clone https://github.com/MathiasRenoult/typst-writer.git
cd typst-writer
cargo build --release
./target/release/typst-writer
```

## Limites connues

- L'export DOCX repose sur LibreOffice (`soffice`) et n'interprète pas encore
  les balises `{{…}}` avancées ni les citations à l'intérieur des notes.
- Aucun correcteur orthographique ni impression directe (`Ctrl+P`) intégrés.
- Linux est la plateforme principale ; Windows et macOS compilent en CI, sans
  installateurs dédiés à ce stade.
