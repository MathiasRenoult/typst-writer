# Typst Writer 0.7.1

**Navigateur biblique complet, analyse Strongs, correcteur orthographique FR/EN, intégration Wiktionnaire, portraits des personnes et grande passe de fiabilité UX et code.**

> **Note de publication :** cette version `0.7.1` est publiée **sans binaires
> précompilés** (code source uniquement). Vous pouvez la compiler localement
> avec `cargo build --release` ou produire une archive Linux via
> `bash scripts/paquet-linux.sh`.

---

## Nouvelles fonctionnalités

### Navigateur biblique intégré et 12 versions embarquées

- **Accès direct depuis la barre d'outils** (bouton **Bible**, intégré comme
  extension du plugin biblique).
- **12 versions bibliques gratuites embarquées**, classées par langue et usage :
  - **Français :** Louis Segond 1910, J.N. Darby, Crampon, Martin, Septante
    Giguet ;
  - **Anglais :** WEB, KJV, ASV, KJVA ;
  - **Langues sources :** Greek New Testament (GNT), Septante (LXX), Westminster
    Leningrad Codex (WLC).
- **Deutérocanoniques / apocryphes** : affichage filtrable dans la liste des
  livres et la recherche, navigation par chapitres dédiée et traduction de repli
  automatique lorsqu'une version ne couvre pas ces livres.
- **Comparaison multi-versions** propre (sans surlignage parasite) et recherche
  ciblée sur un livre donné avec surlignage du terme recherché.
- **Sélection multi-passages vers l'éditeur** : `Tab` accumule plusieurs
  versets ou passages dans une même session, puis **Insérer / Citation** ouvre
  l'utilitaire d'insertion biblique prérempli (format, texte libre).
- **Suivi des citations et statistiques** : marquage des versets cités selon
  la portée choisie (projet courant, étagère, tous les projets), détail des
  occurrences par projet au clic sur *Cité ×n*, liste des citations du projet
  triable par ordre canonique ou ordre d'appel, et affichage discret pour les
  chapitres entiers.
- **Interactions éditeur précises** : `Ctrl+survol` affiche un aperçu limité à
  5 versets (même sur une référence coupée par le retour à la ligne
  automatique), `Ctrl+clic gauche` ouvre le navigateur biblique au bon verset
  et le clic droit ouvre l'éditeur unifié prérempli.

### Analyse biblique par codes Strongs

- **Dictionnaires Strongs grec et hébreu embarqués**, intégrés au navigateur
  biblique.
- **Affichage des codes Strongs dans les textes sources** (grec et hébreu) et
  consultation de la fiche lexicale complète.
- **Concordance et occurrences** : liste des livres classée dans l'ordre
  canonique, aperçu des versets dans la version active avec mise en évidence du
  mot correspondant, et défilement direct jusqu'au verset choisi au clic.

### Correcteur orthographique français & anglais

- **Dictionnaires FR et EN complets embarqués** et paramétrables dans
  **Paramètres** (activation, langue, répétitions, majuscules, typographie).
- **Dictionnaire utilisateur commun à tous les projets**.
- **Soulignement discret par type d'erreur**, suggestions et actions au clic
  droit (corriger, ajouter au dictionnaire, ignorer pour la session).
- **Utilitaire de relecture orthographique** intégré dans l'atelier
  *Relecture*, avec navigation et actions en une touche : `F2` / `Maj+F2`
  (erreur suivante / précédente), `Alt+C` (appliquer la première suggestion),
  `Alt+D` (ajouter au dictionnaire), `Alt+P` (passer).

### Intégration Wiktionnaire dynamique

- Inspection de **n'importe quel mot** (pas seulement les mots soulignés).
- `F10` importe dynamiquement la définition depuis le Wiktionnaire dans une
  infobulle intégrée à l'application ; `Maj+F10` ouvre directement la page web.
- Correction du lien Wiktionnaire depuis le panneau de relecture orthographique
  (cible exactement le mot sélectionné) et gestion des réponses HTTP 501.

### Portraits des personnes citées

- Ajout d'un champ **Image** sur chaque fiche de personne (fichier local ou URL
  internet), avec liens Wikipédia renseignés sur le catalogue livré.
- Insertion dans le document via `{{p cle|image}}` (avec options `largeur`,
  `hauteur`, `legende`). Les images distantes ne sont **pas** stockées dans le
  dépôt : elles sont téléchargées automatiquement dans `images/personnes/`
  uniquement lors de leur appel explicite dans un document.

---

## Corrections du code, stabilité et cohérence UX

### Fiabilité, démarrage et rendu en direct

- **Blocage au démarrage corrigé** : `reference_au` utilisait une borne
  inclusive (`offset <= fin`) provoquant une boucle infinie sur certaines
  références bibliques adjacentes (test de régression ajouté).
- **Rendu PDF live exact** : la compilation et l'indicateur *à jour* se fondent
  strictement sur le contenu courant exact du tampon d'édition (plus besoin de
  retour à la ligne pour déclencher la bonne compilation).
- **Prévisualisation biblique sur wrapping** : les références enveloppées sur
  plusieurs lignes visuelles gardent leur aperçu `Ctrl+survol`.
- **Décodeur HTTP chunked UTF-8 (Zotero)** corrigé pour décoder par octets
  (avec gestion des extensions `;ext`) avant conversion UTF-8.

### Résolution complète de l'audit UX & architecture

- **Modales, focus et `Échap`** : ordre de pile strictement aligné entre
  `ui/mod.rs` et `fermeture_du_dessus`, fermeture toujours autorisée même en
  lecture seule ou lorsque le plugin concerné est désactivé, `F1` bloqué sous
  les modales supérieures, fermeture au clic hors de la carte sur l'aide, le
  glossaire et les personnes, retour systématique du focus à l'éditeur.
- **Normes & Plugins unifiés (`Ctrl+P`)** : bouton unique dans la barre
  d'outils, barre supérieure partagée entre *Normes* et *Plugins*, activation
  des plugins directement dans l'en-tête de chaque onglet (suppression du
  bandeau `MODULES` et de l'onglet doublon `Add-ons`), copie de travail stricte
  (onglet *Métadonnées* compris), confirmations sur les actions destructives
  (`NormesEcraser`, suppression de profil/encadré, réinitialisation de thème).
- **Raccourcis clavier AZERTY et navigation** : ajout de `Ctrl+W` (fermer
  l'onglet actif), scission `Ctrl+Maj+D` / `Ctrl+Maj+H` (en conservant les
  alias `Ctrl+\` / `Ctrl+Maj+\`), séparation physique `Ctrl+6` / `Ctrl+-`,
  fermeture d'onglet sélectionnant l'onglet voisin du même panneau, 14
  commandes ajoutées à la palette, outils de récupération regroupés dans
  **Paramètres → Données**.
- **Bibliothèque, corbeille et verrou** : duplication de projet
  (`ProjetDupliquer`), badge **Lecture seule** cliquable pour retenter la prise
  de verrou (`ReessayerVerrou`), vidage de la corbeille avec confirmation
  (`CorbeilleVider`), gestion d'erreur de création d'étagère, récupération
  automatique des temporaires perdus au démarrage.
- **Fusion de formulaires dupliqués et petits formulaires** : suppression de
  `src/ui/extension.rs` (redirigé vers le panneau unifié `src/ui/chart.rs`) et
  de `src/ui/bible_edition.rs` (fusionné dans `src/ui/bible.rs` avec
  vérification des offsets et préservation du texte libre/traduction) ; rejet
  des notes de bas de page vides ; états vides Zotero ; traduction française des
  types BibTeX.
- **Design System et accessibilité** : contraste WCAG 2.1 sRGB linéarisé,
  unification des polices de l'interface (fin du mélange serif / sans-serif),
  unification des boutons, en-têtes et marges de dialogues, correction des
  scrollbars qui masquaient le texte à droite, seuils responsives ajustés sur
  la barre d'outils (zéro débordement de 820 px à 1440 px), terminologie
  unifiée (**Plugins**, **Encadrés**, **Modèles de normes**).

### Exports, parseur `.tw`, asynchrone et documentation

- **PDF** : métadonnées chargées systématiquement en export unitaire et par lot.
- **DOCX** : export enrichi (titres 1–6, listes, citations, mise en forme en
  ligne gras/italique/souligné/barré/code/liens, échappement `\^[`, balises
  `.tw` usuelles, séparateurs `---`/`===`, légendes d'images `| légende`,
  vrais séparateurs de tableaux Markdown) et nettoyage RAII garanti des
  dossiers temporaires `/tmp/tw-export-docx-*`.
- **`.tw` portable** : embarque désormais la bibliographie Zotero
  (`@bibliographie-zotero`), le contenu éditeur en mémoire lors de l'export,
  déduplique `glossaire.toml` et protège de manière réversible les lignes
  `~~~~` dans le corps du document.
- **Parseur `.tw` et diagnostics** : alias français et underscore pour les
  encadrés (`gauche|centre|droite`, `continu|tirets|pointilles`), valeurs entre
  guillemets `"…"` dans `lire_proprietes_ligne`, gestion des échappements dans
  `reference_bible` et `lien_interne`, traduction française des diagnostics Typst
  courants avec `hints`.
- **Asynchrone UI** : `StyleParentTelecharger`, l'export par lot, la lecture de
  miniature et l'instantané `.tw` périodique (60 s) sont exécutés hors du fil
  d'interface.
- **Documentation** : `README.md`, `CHANGELOG.md` et l'ensemble des guides dans
  `docs/guide/` mis à jour pour refléter l'état réel de la `0.7.1`.

### Vérifications

- `cargo fmt --check` → OK
- `cargo clippy --all-targets -- -D warnings` → OK (0 avertissement)
- `cargo deny check` → OK (`advisories`, `bans`, `licenses`, `sources`)
- `cargo test --release` → `1082 passed; 0 failed; 300 ignored`
- Batterie isolée `scripts/batterie-epreuves.py` → `265/265 épreuves réussies`
- Tests du crate vendoré `iced-code-editor` → `661 passed; 0 failed; 2 ignored`

---

## Installation depuis les sources

```sh
git clone https://github.com/MathiasRenoult/typst-writer.git
cd typst-writer
git checkout v0.7.1
cargo build --release
./target/release/typst-writer
```

## Limites connues

- L'export DOCX repose sur LibreOffice (`soffice`) et ne couvre pas encore les
  constructions Typst arbitraires ni la mise en forme avancée à l'intérieur des
  notes de bas de page.
- Les définitions Wiktionnaire en infobulle et le téléchargement des portraits
  de personnes nécessitent une connexion internet au moment de l'appel explicite.
- Linux est la plateforme principale ; Windows et macOS compilent en CI, sans
  installateurs dédiés à ce stade.
