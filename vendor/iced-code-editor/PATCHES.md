# iced-code-editor — copie vendorisée

Ce dossier est une copie de `iced-code-editor` 0.5.2, dans laquelle ce projet
apporte **vingt-huit modifications**. Le reste du fichier est la version amont.

Le raccordement se fait par `[patch.crates-io]` dans le `Cargo.toml` racine :

```toml
[patch.crates-io]
iced-code-editor = { path = "vendor/iced-code-editor" }
```

## Pourquoi une copie plutôt qu'un réglage

Ces deux modifications ne sont pas exposées par une option du crate. Le
retour à la ligne est découpé au caractère sans qu'aucun réglage ne permette
de le changer, et la liste des serveurs de langage reconnus est une constante
privée. Il n'existe donc aucune voie de configuration : modifier le code est
la seule option.

## Les vingt modifications

### 1. Retour à la ligne aux frontières de mots

`src/canvas_editor/render/wrapping.rs`, fonction
`WrappingCalculator::calculate_visual_lines_range`.

La version amont découpe au dernier caractère qui tient dans la largeur :
« aa bbbbbbbb cc » sur une ligne de dix caractères devient « aa bbbbbbb »
puis « b cc ». Le mot est tranché en deux alors que l'espace qui le précède
est un point de rupture tout trouvé — ce qui, en prose, se lit très mal.

La version corrigée, quand la ligne débordet, recule jusqu'à la **dernière
espace du segment** et rompt juste après. L'espace reste à la fin de la ligne
terminée, donc :

- aucun caractère n'est perdu ni dupliqué,
- les colonnes de la ligne logique gardent leur sens, et la correspondance
  curseur ↔ position (clic, flèches, sélection) reste valable sans
  modification.

Cas particuliers conservés :

- un **mot plus long que la ligne** n'a pas d'autre issue que d'être coupé :
  la rupture revient alors au caractère, comme avant ;
- une ligne qui **tient entièrement** produit un seul segment, inchangé ;
- une ligne **vide** produit un segment vide, inchangé ;
- l'**écriture CJK**, sans espaces, se découpe toujours au caractère — c'est
  le comportement attendu pour ces écritures.

Tests ajoutés dans le même fichier, module `tests` :
`test_wrap_at_word_boundary`, `test_no_word_is_cut_across_segments`,
`test_word_longer_than_the_line_is_still_cut`.

### 2. Tinymist comme serveur de langage pour Typst

`src/canvas_editor/lsp/process/config.rs`, deux tables constantes.

Un fichier `.typ` n'était associé à aucun serveur : l'association
extension → langue → serveur ne connaissait que Rust, Python, TypeScript, Lua
et Go. Deux entrées suffisent, le chemin générique de résolution de commande
traitant les clés inconnues (variable d'environnement, puis nom du programme
dans le `PATH`) :

- `LSP_LANGUAGE_MAPPINGS` : `typ` → langue `typst` → serveur `tinymist` ;
- `LSP_SERVER_CONFIGS` : commande `tinymist lsp`, variables `TINYMIST` /
  `TINYMIST_PATH` pour désigner un binaire ailleurs que dans le `PATH`.

### 4. Touches réservées à l'hôte (`reserved_keys`)

**Pourquoi.** Une liste de complétion a besoin des flèches, d'Entrée, de
Tabulation et d'Échap. L'éditeur les consomme, donc l'hôte ne les voit jamais —
et les flèches déplaceraient le curseur *en plus* de la sélection.

**Quoi.** Un champ `reserved_keys`, une méthode `set_reserved_keys`, et huit
lignes dans `handle_keyboard_event` : une touche réservée est *déclinée* plutôt
que traitée. Un événement qu'un widget décline continue son chemin, et l'hôte le
reçoit.

**Ce qui continue de marcher.** Tout le reste : on continue de taper, la liste
peut donc se filtrer à la frappe, et un retour arrière reste un retour arrière.

**Ce qui disparaît si l'on revient à l'amont.** La liste de complétion ne peut
plus être pilotée au clavier ; il ne reste que la souris.

### 3. Palette de coloration syntaxique fournie par l'application

`src/canvas_editor/render/highlighting.rs` et `src/canvas_editor/mod.rs`.

Le crate choisissait sa palette de coloration en dur, par **nom**, dans le
`ThemeSet` de syntect : `base16-ocean.dark` ou `base16-ocean.light` selon la
clarté du fond, sans aucun moyen d'en fournir une autre. Un thème de
l'application ne pouvait donc décrire la coloration, et la rattacher au reste de
la fenêtre était impossible.

Sont ajoutés :

- `SyntaxRule` — un sélecteur de portée TextMate et une couleur ;
- `SyntaxPalette` — la couleur du texte ordinaire, le fond, et les règles
  **dans l'ordre d'application** ;
- `CodeEditor::set_syntax_palette(Option<SyntaxPalette>)` — `None` revient au
  comportement d'origine.

La palette fournie est construite en `syntect::highlighting::Theme` et primée
sur la recherche par nom. Elle est conservée en `&'static` (fuite assumée, une
fois par changement de thème) parce que tout le chemin de résolution manipule
déjà des références statiques ; la faire tenir autrement aurait demandé de
reprendre la structure du cache `ResolvedSyntax`. Poser une nouvelle palette
vide ce cache, sans quoi l'ancienne resterait en mémoire.

L'ordre des règles est délibérément sous la responsabilité de l'application :
syntect compare les portées **par préfixe** et retient la dernière règle qui
correspond, si bien qu'une règle générale doit précéder une règle fine —
`constant` avant `constant.numeric`, `keyword` avant `keyword.operator`.

### 5. Changer de palette invalide la coloration déjà calculée

`src/canvas_editor/render/highlighting.rs`, fonction `set_syntax_palette`.

Le cache de coloration garde des couleurs **résolues**, et non les portées qui
les ont produites : changer la palette sans vider ce cache laisse donc à
l'écran les couleurs de l'ancienne. `set_theme` fait déjà l'invalidation ;
`set_syntax_palette`, écrit juste après lui, l'avait oubliée — et la
coloration ne dépendait pas du thème choisi.

Le remède est la même invalidation, au même endroit que dans `set_theme`.

### 6. Texte sélectionné exposé à la barre de mise en forme

`src/canvas_editor/editing/selection.rs`, méthode `CodeEditor::selected_text`.

L'éditeur sait extraire le texte sélectionné pour ses propres commandes, mais ne
l'exposait qu'à l'intérieur du crate. La barre de mise en forme du projet doit
pouvoir entourer la sélection avec le balisage de l'AST ; cette méthode publique
renvoie donc le texte du curseur primaire, ou `None` sans sélection. Elle
réutilise l'extraction Unicode existante, sans dupliquer les calculs d'octets.

### 7. Auto-pairage des apostrophes configurable indépendamment

`src/canvas_editor/mod.rs`, `src/canvas_editor/bool_options.rs`,
`src/canvas_editor/config.rs` et `src/canvas_editor/input/update/text_input.rs`.

Le réglage historique traitait les apostrophes comme les parenthèses. En français,
`l'` devenait `l''`, ce qui obligeait l'utilisateur à franchir un caractère
fantôme ; désactiver toutes les paires rendait en revanche les liens Markdown,
notes et couleurs plus pénibles à écrire. Le nouveau booléen indépendant permet
aux documents `.tw` d'auto-fermer les crochets, parenthèses et accolades tout en
laissant `'` littéral. Les autres formats gardent leur comportement existant.

### 8. Le texte de secours du surligneur reste opaque

`src/canvas_editor/render/highlighting.rs`.

Pour borner le temps de rendu des gros fichiers, syntect ne traite qu'un nombre
limité de lignes par image. Une ligne profonde pas encore colorée retombait sur
`style.text_color` ; avec un thème où cette couleur est transparente, le texte
était sélectionnable mais invisible. Le secours prend maintenant la couleur de
texte de la palette syntaxique (et force son opacité), comme les lignes déjà
colorées. Un test épuisant le budget vérifie ce cas.

### 9. Largeur réelle du canvas exposée à l'interface hôte

`src/canvas_editor/metrics.rs`, méthode `CodeEditor::canvas_width`.

`viewport_width` ne reçoit parfois sa mesure réelle qu'au premier événement de
défilement. L'interface hôte en a besoin plus tôt pour borner ses bulles au
panneau et pouvait donc les placer hors écran dans une fenêtre étroite. La
nouvelle lecture renvoie la dernière largeur observée par le dessin du canvas.

### 10. Les notes fondues en un glyphe

`src/canvas_editor/marques.rs` (nouveau), `render/text.rs`,
`render/wrapping.rs`, `editing/cursor.rs`, `render/overlays.rs`, `caches.rs`,
`theme.rs`.

Une citation groupée est **une** note, une note libre `^[…]` en est une
autre : l'application demande qu'elles s'écrivent d'un petit numéro en
exposant, à la place du texte qu'elles portent. Le texte reste le vrai —
c'est la mise en page qui le tait.

Une *marque* est une plage de colonnes de sa ligne logique. Sous elle, les
caractères ne pèsent rien, et le premier porte la largeur du glyphe : cette
seule règle de largeur (`largeur_caractere`) réfracte l'habillage, la
géométrie des surlignages, la position du curseur et la conversion des clics,
qui passent tous par là. Le dessin marche en *bouts* — ce qui se lit, puis le
glyphe — pour que le texte fondu sorte du tracé sans laisser de trou.

La prise `set_marques(Vec<Marque>)` porte les plages et fait monter une
révision qui invalide le cache d'habillage ; la lecture `marques()` rend
les plages à l'hôte, pour qu'il ne les repose que si elles ont changé. La couleur des glyphes est
`Style::mark_color`. Les tests du module prouvent la règle de largeur.

### 14. La grammaire de l'éditeur `.tw`

`src/canvas_editor/grammaire_tw.rs` (nouveau),
`render/highlighting.rs`, `canvas_editor/mod.rs`.

L'éditeur `.tw` se colorait en markdown nu : les formules `$…$` et
`$$…$$` n'étaient que du texte. Une grammaire `tw` est désormais
enregistrée dans le jeu de syntaxes : le markdown est inclus tel quel,
et les formules sont portées par un **prototype** — ces règles suivent
le texte jusque dans les contextes du markdown, là où une inclusion
simple les perdrait. Les tests du module prouvent les deux formes, et
que le markdown colore toujours.

### 15. Réafficher une vue sans garder les caches de l'ancienne

`src/canvas_editor/metrics.rs`, méthode `CodeEditor::preparer_reaffichage`.

Le `scrollable` de l'éditeur est détruit quand on quitte la vue ; le modèle
survit, mais sa fenêtre de cache et ses géométries restent calculées pour
l'ancien défilement. Au retour, le canvas reconstruit pouvait donc peindre
une plage décalée, voire rien dans la zone visible jusqu'au premier
défilement. L'hôte signale le premier affichage avec `Sensor::on_show` ;
`preparer_reaffichage` vide les caches de contenu, d'overlay, de lignes
visuelles et de largeur maximale, puis remet la fenêtre de rendu à zéro. Le
défilement sauvegardé est ensuite replacé par `defiler_vers_offset`.

## La feature `two-face` est nécessaire pour tester

Les tests de ce crate **doivent** être lancés avec la feature, sinon il n'y a
pas de grammaire Typst :

```sh
cargo test --lib --features two-face
```

Sans elle, `find_syntax_by_extension("typ")` ne trouve rien et tout retombe
silencieusement sur du texte brut : les tests de coloration passent à vide, et
l'on croit avoir vérifié quelque chose. C'est exactement le piège qui a fait
échouer la première version du test de palette.

Pour la même raison, l'identifiant de syntaxe est **`typ`**, pas `typst` :
`find_syntax_by_extension("typst")` ne trouve aucune définition et replie sur du
texte brut sans le dire.

## Reprendre une nouvelle version amont

Les modifications sont localisées dans les fichiers concernés, à des
endroits identifiables par les commentaires qui les entourent. Pour passer à une
version `N+1` :

1. remplacer le contenu de ce dossier par la nouvelle version amont ;
2. réappliquer les neuf modifications ci-dessus ;
3. vérifier que les tests ajoutés passent depuis ce dossier :
   `cargo test --lib --features two-face`.

Les tests de ce crate **ne sont pas exécutés** par le `cargo test` de la racine :
la copie n'est pas un membre de l'espace de travail, car l'ajouter en membre
ferait entrer ses dépendances dans la résolution du projet. Il faut donc les
lancer depuis ce dossier.

## Licence

MIT, comme le crate amont. Le fichier `Cargo.toml.orig` de la version amont est
conservé pour référence.
### 11. La note est un caractère entier, et le clic est sa seule porte
Une note fondu en un glyphe ne doit pas rester un **fantôme** : on la
touchait par derrière, au clavier, et son texte invisible se copiait, se
remplaçait, s'éditait au fil de la frappe. Elle est devenue un caractère
entier. Le curseur **la saute d'un bond** (flèches) et **atterrit sur ses
bords** (haut/bas, clic) ; la sélection la couvre d'un bloc ; Backspace et
Suppr **l'emportent entière** au lieu de la grignoter. Et un clic dessus est
**la seule porte d'édition** d'une citation — la frappe n'ouvre plus jamais le
composeur — pendant que le pointeur, sur le glyphe, devient **cliquable**
(`mouse::Interaction::Pointer`). Au moteur : `Marque::commençant_a` /
`finissant_a`, `CodeEditor::marque_au_point(Point)`, `dernier_clic_marque` —
un clic sur un glyphe est mémorisé, l'hôte décide seul d'ouvrir quoi. Le
pied de page, lui, se déplie sous le curseur pour s'y écrire, et replie dès
qu'on le quitte.

### 13. La note entière est un groupe, et le collage est une étape
Une note sur plusieurs lignes avait une marque par rangon, mais les gests ne
voyaient que le rangon sous le curseur : Backspace en emportait la moitié, et
l'autre moitié restait orpheline. `Marque` porte maintenant un `groupe` — la
note entière — et `bords_du_groupe` donne ses deux bords : la suppression,
les flèches et les sauts traitent le groupe comme **un** caractère. Autre
piège voisin : coller sur une sélection faisait deux commandes (suppression,
puis insertion), et Ctrl+Z ne reprenait que la seconde. `paste_text` groupe
les deux en une seule étape d'annulation.

`marques.rs` (`groupe`, `bords_du_groupe`), `editing/cursor.rs`,
`input/update/deletion.rs`, `editing/clipboard.rs`.

### 12. La sélection remplace, les retours arrière ne comptent plus
Un remplacement bâti en N retours arrière est un piège : N se comptait en
**octets** là où chaque frappe efface un **caractère**, et la suppression en
caractère entier (modification 11) fait qu'une note part en une seule
frappe — tout le reste des retours rongeait le texte d'avant. Le crate
gagne `CodeEditor::selectionner(debut, fin)` : la plage devient une
sélection, que le collage remplace d'un geste. Aucun comptage, aucune
unité à égaliser.

`editing/cursor.rs` (`selectionner`).


## La recherche du crate est désactivée par l'application

Ce n'est plus un correctif de la copie : le défaut de `search_replace_enabled`
reste celui de l'amont, et c'est l'application qui le pose à `false` à la
construction de chaque éditeur (`src/editor/mod.rs`), par l'API publique. La
recherche propre au crate — sans expressions régulières ni rappel de groupes —
laissait `Ctrl+F` sans emploi pour celle de l'application, qui en a ; le
raccourci est donc libre. Un défaut modifié dans la copie cassait deux tests
amont de la ligne de commande vim, qui comptent sur la recherche activée.

### 15. La sélection qui coupe une note l'emporte entière

Une note est un caractère — Backspace et Suppr savaient déjà l'emporter
d'un seul geste quand le curseur est sur son bord. Mais une **sélection**
qui ne prenait qu'une partie de la note laissait le reste du texte fondu
à nu : les caractères de la clé de citation apparaissaient, fantômes, et
le `.tw` s'abîmait. `etendre_selections_aux_marques` étend toute sélection
qui touche un groupe aux deux bords de ce groupe, avant chaque
`delete_selection` — Backspace, Suppr, frappe sur sélection, collage.
Jamais de texte fondu laissé à nu.

`input/update/deletion.rs` (`etendre_selections_aux_marques`),
`editing/clipboard.rs` (appel en tête de `delete_selection`).

### 16. Ctrl+Suppr supprime le mot après le curseur

`DeleteWord` (Ctrl+Suppr) supprime le mot situé après le curseur, au lieu
d'un seul caractère. `handle_delete_word` calcule la fin du mot via
`word_end_in_line`, supprime les caractères par `DeleteForwardCommand`
(un par un, pour que l'annulation reprenne le geste entier), ou fusionne
la ligne suivante si le curseur est en fin de mot. La sélection existante
est d'abord emportée — la note entière avec, comme partout.

`canvas_editor/mod.rs` (`Message::DeleteWord`),
`input/shortcuts.rs` (Ctrl+Suppr), `input/update/dispatch.rs`,
`input/update/mod.rs` (liste des opérations d'édition),
`input/update/deletion.rs` (`handle_delete_word`).

### 17. Recherche externe : surligner sans ouvrir la boîte du crate

> **Note :** deux tests du mode vim (`vim_slash_search_and_n_capital_n_repeat`
> et `vim_command_line_backspace_edits_search_text`) échouent depuis avant
> cette série de correctifs. La recherche vim `/` ne positionne pas le
> curseur. Problème amont, non régressif.

`set_search_query` ouvre la boîte de dialogue du crate en même temps qu'il
surligne : l'application, qui a sa propre barre de recherche, se retrouvait
avec **deux panneaux**. Une seconde voie, `set_search_query_silencieux`,
définit le motif et les correspondances sans toucher à `is_open` ;
`search_highlights_enabled` porte alors le surlignage, et
`effacer_recherche_silencieuse` l'efface. `recherche_surlignee` expose cet
état à l'hôte.

`canvas_editor/mod.rs` (`search_highlights_enabled`),
`canvas_editor/features/search/mod.rs` (`set_search_query_silencieux`,
`effacer_recherche_silencieuse`, `recherche_surlignee`,
`search_matches_visible`), `canvas_editor/features/search/update.rs`
(`handle_close_search_msg`).

### 18. Soulignements de diagnostics

`set_soulignements` reçoit des plages de caractères (ligne, début, fin) et une
couleur. Elles sont dessinées dans la couche d'overlay, sous forme de traits
fins, sans invalider la géométrie du texte. L'application pose ainsi les
erreurs du compilateur directement dans la page, en plus de sa liste.

`canvas_editor/mod.rs` (`SoulignementDiagnostic`, champ `soulignements`),
`canvas_editor/marques.rs` (`set_soulignements`),
`canvas_editor/render/overlays.rs` (`draw_soulignements`),
`canvas_editor/render/canvas.rs` (appel après les surlignages de recherche),
`src/lib.rs` (export public).

### 19. Défilement exact et révélation d'une occurrence

`defiler_vers_offset(offset)` remet le scrollable à une position verticale
absolue, et met `viewport_scroll` à jour avant même l'événement de
défilement ; l'hôte s'en sert pour retrouver la vue d'édition au pixel près
après un changement de mode. `defiler_vers_curseur()` amène le curseur dans
la fenêtre sans le déplacer : une occurrence de recherche hors écran est
ainsi réellement montrée, pas seulement sélectionnée.

`canvas_editor/features/search/mod.rs` (`defiler_vers_offset`,
`defiler_vers_curseur`).
### 20. La plage de sélection exposée à l'hôte

La commande de liste de l'hôte doit connaître les lignes exactes que la
sélection touche, sans deviner à partir du texte sélectionné : une sélection
peut commencer ou finir au milieu d'une ligne. `CodeEditor::selected_range`
rend la plage normalisée du curseur principal, en caractères, sans exposer
les curseurs internes du crate.

`canvas_editor/editing/selection.rs`.

### 21. Métriques de vue fraîches et défilement borné

Après un redimensionnement, un changement de mode ou une modification de la
disposition, la hauteur et la largeur réelles du widget peuvent changer sans
événement de défilement. Le viewport restait alors sur ses anciennes mesures :
la plage peinte s'arrêtait avant le bas réel, et les dernières lignes — texte
et numéros — n'étaient plus dessinées.

Le canvas retient désormais les bornes réelles à chaque `draw()` ; l'hôte peut
aussi appeler `set_viewport_size` (le `Sensor` de l'éditeur le fait après la
disposition). La hauteur de canvas est calculée avec la largeur réelle, et
`defiler_vers_offset`, `scroll_to_cursor` et `scroll_to_line` bornent leur
décalage au contenu. Un ancien défilement restauré ne peut donc plus peindre
une zone vide sous la dernière ligne.

`canvas_editor/mod.rs` (`last_canvas_height`), `canvas_editor/metrics.rs`
(`largeur_vue_effective`, `hauteur_vue_effective`, `set_viewport_size`),
`canvas_editor/render/canvas.rs`, `canvas_editor/render/view.rs`,
`canvas_editor/editing/cursor.rs`, `canvas_editor/features/search/mod.rs`.

### 22. La grammaire `.tw` couvre les marqueurs du langage

La grammaire de l'éditeur ne connaissait que le markdown et les formules :
les notes `^[…]`, les citations `@clé[p. 45]` et les balises `{{…}}` étaient
reconnues par le langage, jamais mises en valeur dans l'éditeur.

Les marqueurs vivent maintenant dans un contexte `marqueurs-tw`, employé par
prototype dans tout le markdown **et** dans le corps d'une note — une note
peut citer, échapper, ouvrir une formule. Le crochet d'un localisateur ne
ferme plus la note qui le contient, puisque le localisateur est un contexte
qui se referme avant elle. Les balises distinguent leur nom, leurs paramètres
`clé=` et leurs chaînes ; un crochet isolé reste du texte, et un lien
markdown garde sa portée.

`canvas_editor/grammaire_tw.rs`.

### 23. Le saut à une ligne amène la vue avec elle

`scroll_to_cursor` ne bouge que si le curseur est hors de la vue **selon ses
propres calculs**, et il ne retient pas l'offset visé : après un saut, la vue
pouvait rester où elle était. `defiler_vers_la_ligne(ligne, lignes_au_dessus)`
rend le déplacement explicite — lignes **visuelles** (le retour à la ligne
compte), marge de respiration au-dessus, offset retenu pour que la vue s'en
souvienne avant même que le défilement ne l'applique.

Publique pour l'hôte : un sommaire saute à un titre, le signet d'une note à sa
ligne, et l'écran doit suivre.

Le calcul ne dépend d'aucun cache obligatoire : sans lignes visuelles (largeur
inconnue, cache vidé par une frappe), il retombe sur la ligne logique ; sans
hauteur de vue connue, il ne borne pas à zéro. Ce dernier point est ce qui
ramenait la vue **tout en haut** d'un document : une hauteur de vue absente ou
non finie rendait le maximum nul, et le moindre saut se clampait à zéro.

`canvas_editor/features/search/mod.rs`.

### 24. La hauteur de vue n'est pas celle de la toile

`hauteur_vue_effective` préférait `last_canvas_height`, renseigné par
`draw()` avec les bornes de la toile — et la toile porte **le document
entier**, puisqu'elle est posée dans le défilement. Sur un livre de 400
lignes, la « vue » mesurait 95 281 px : `maximum = contenu − vue` valait zéro,
et **tout** défilement programmé se bornait à zéro. Le saut d'un sommaire
ramenait donc en haut, et le suivi du curseur ne pouvait pas dépasser le
premier écran.

La hauteur annoncée par l'hôte (`set_viewport_size`, ou le viewport du
défilement) fait désormais foi ; la toile n'est qu'un repli. Épreuve :
`la_hauteur_de_vue_n_est_pas_celle_de_la_toile`.

`canvas_editor/metrics.rs`.

### 25. Rendre le clavier lors d'une ouverture de dialogue

`lose_focus()` masquait le curseur mais `is_focused()` désignait toujours
l'éditeur. Le dialogue biblique rendait ce décalage visible dès qu'une
session restaurée recevait le clavier au démarrage. Libérer l'identifiant
uniquement s'il appartient encore au canevas : un autre onglet a pu le
prendre entre-temps. À la reprise, l'hôte rend l'identifiant et envoie
`CanvasFocusGained`.

`canvas_editor/focus.rs`.

### 26. Profil rédaction : désactivation des raccourcis IDE/Vim et historique élargi

L'option `ide_shortcuts_enabled` (défaut `true`, désactivable par `set_ide_shortcuts_enabled`) neutralise les raccourcis développeur surprenants en prose (`Ctrl+Alt+V` mode Vim, `Ctrl+Shift+P` palette interne, `Ctrl+L` / `Ctrl+Shift+L`, `Ctrl+G`, `Ctrl+/`, `Ctrl+D`, `Ctrl+Alt+Haut/Bas`, `Alt+Haut/Bas`). L'historique d'annulation passe de `100` à `500` opérations.

`canvas_editor/mod.rs`, `bool_options.rs`, `config.rs`, `input/shortcuts.rs`.

### 27. Ergonomie prose française : césure, double-clic, Début/Fin et IME/clics

- `wrapping.rs` : `est_espace_secable` interdit de rompre une ligne après une espace insécable (`\u{00a0}`, `\u{202f}`, `\u{2007}`, `\u{2060}`), évitant les ponctuations françaises orphelines.
- `editing/cursor.rs` : en `.tw` (`!auto_close_apostrophes`), le double-clic inclut apostrophes et traits d'union pour sélectionner `l'homme` ou `c'est-à-dire` d'un geste.
- `input/update/navigation.rs` : `Début`/`Fin` (`Home`/`End`) visent la ligne visuelle affichée ; `Ctrl+Maj+Début/Fin` étendent la sélection.
- `metrics.rs`, `mod.rs`, `input/events.rs`, `render/view.rs` : `last_canvas_width` part de `0.0`, les caractères de largeur nulle (`Some(0)`) valent `0.0` px, `offset_at_point` réutilise `calculate_cursor_from_point`, le rectangle IME utilise `calculate_segment_geometry` avec `Marques`, et les touches mortes multi-caractères sont conservées.

### 28. Surlignement exact piloté par l'hôte

`set_search_occurrences` et `set_search_current_match` permettent à l'application hôte d'injecter ses correspondances exactes (littéral, regex, casse, mot entier) et leurs longueurs individuelles (`custom_lengths`), tout en dessinant l'occurrence courante et le total dans `draw_search_highlights`.

`canvas_editor/features/search/mod.rs`, `canvas_editor/render/overlays.rs`.
