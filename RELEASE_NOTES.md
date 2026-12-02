# Typst Writer 0.6.4

**Une seule syntaxe, et une mise en page qui appartient au document.**

La 0.6.4 rassemble le nettoyage du langage, la refonte des marges et du
placement, les corrections de typographie et de listes, et une documentation
découpée par fonction et par plugin.

> **Rupture de syntaxe.** Les anciennes graphies ne sont plus lues. Un
> document qui contient encore `{…}`, `{glo:…}`, `{date:…}`, `{callout …}`,
> `{encadré}`, `{position=…}`, `{chart …}`, `[[TOC]]` ou les noms longs doit
> être migré vers `{{…}}` et les noms courts. Les fichiers ne sont pas
> réécrits : les anciennes balises restent du texte et perdent seulement leur
> effet. Sauvegardez une copie avant d'ouvrir un projet ancien.

## Les changements de la 0.6.4

### Une syntaxe unique `{{…}}`

- Toutes les balises, tous les blocs et toutes les directives s'écrivent avec
  deux accolades : `{{…}}`. La forme courte est la seule lue : `c`, `d`, `g`,
  `b`, `m`, `p`, `t`, `s`, `bib`, `gs`, `idx`, `ip`, `e`, `gr`, `ch`,
  `place`, `callout` et `garde`.
- Les anciennes formes `{…}`, les noms longs (`{{index}}`, `{{sommaire}}`,
  `{{bibliographie}}`, `{{graphique …}}`…) et `[[TOC]]` ne produisent plus de
  bloc. Une balise incomplète reste visible dans le texte et ne casse pas la
  compilation.
- La palette d'insertion propose les formes prêtes à remplir : tons de
  callout, neuf placements, cinq graphiques, références bibliques longues et
  courtes, formes de personnes, variantes du glossaire, date du jour et saut
  de page.
- Le formulaire d'une balise existante se rouvre par clic droit et remplace
  la balise au lieu d'en ajouter une seconde.

### Marges, page de garde et placement

- Les marges personnalisées gouvernent le corps et toutes les pages
  normales. La page de garde et la page de titre gardent une marge propre de
  2 cm pour rester des compositions indépendantes.
- `#set page(margin: 2cm)` et `#set text(...)` du modèle historique ne
  masquent plus les normes : ils sont retirés en mémoire à la compilation.
- Un **groupe placé** accepte plusieurs blocs : titres, paragraphes,
  métadonnées et listes. `{{place haut}} … {{/place}}` fonctionne dans le
  corps comme dans une page de garde ; les positions sont `haut`, `centre`,
  `bas`, `gauche`, `droite` et les quatre coins. `x=`, `y=` et `largeur=`
  ajoutent les décalages et la largeur du groupe. Le groupe se déplace d'un
  seul geste.

### Paragraphes, listes et typographie

- Une ligne non vide est un paragraphe. Une ligne vide est une respiration,
  deux lignes vides — ou `===` seul — ouvrent une nouvelle page, et `---`
  seul pose un séparateur horizontal.
- Les listes ont leur propre interligne et leurs espaces avant/après ; vides,
  elles reprennent les valeurs des paragraphes. Les paragraphes ont aussi des
  espaces avant/après distincts de l'espace historique.
- L'interligne se choisit comme dans un traitement de texte : Simple, 1,15,
  1,5, Double ou valeur libre.
- Les espaces avant et après les titres suivent une priorité explicite : le
  niveau, puis le réglage global nouveau, puis l'ancien réglage par niveau,
  puis l'ancien réglage global. Modifier un réglage global efface les
  surcharges qui le masqueraient.
- Les points de suspension reçoivent l'espace de fin de phrase demandée, sans
  espace devant une parenthèse, un crochet ou une accolade fermante. Les
  apostrophes droites entre deux lettres deviennent l'apostrophe
  typographique, et les citations bibliques ne laissent plus d'espace parasite
  à la ponctuation qui les suit.
- Les blocs de citation ont désormais leur propre onglet dans les normes.

### Normes et compilation

- **Appliquer** les normes relance réellement une compilation : il n'est plus
  nécessaire de fermer et rouvrir l'application après une modification.
- La fenêtre des normes porte les réglages des titres, des listes, des
  citations, de l'en-tête et du pied, des dates, des couleurs et du décor dans
  des onglets séparés ; le panneau des plugins reste une seconde vue du même
  fichier de normes.
- Les espacements de titres, de listes, de citations et d'en-tête/pied sont
  émis par le gabarit Typst et déplacent réellement le corps.

### Documentation

- Le guide est découpé en chapitres : `ecrire/` contient une page par
  fonction, `normes/` une page par onglet, et `plugins/` une page par plugin.
- `docs/guide/ecrire/balises.md` réunit la référence de toutes les balises,
  de leurs options et des formes qui ne sont plus lues.
- Les pages d'application — espace de travail, palette, aperçu, exports,
  recherche, fichiers — ont leur propre page. Les anciennes pages de plugin
  redirigent vers les pages détaillées.
- Les liens relatifs, les tableaux Markdown et les blocs de code du guide ont
  été vérifiés ; les exemples emploient la syntaxe canonique.

## Télécharger et installer

Cette version est livrée **en source uniquement** : pas de binaire, pas
d'archive de test, pas d'action GitHub. Le code se compile avec une chaîne
Rust à jour :

```sh
cargo build --release --locked
./target/release/typst-writer
```

La vérification de cette version a été faite sur la machine Linux de
l'auteur. Aucune promesse de compatibilité n'est faite pour Windows ou macOS
dans cette livraison.

## Ce qui reste inchangé

Les projets, les bibliographies, les normes et les sauvegardes restent
locaux ; aucune donnée n'est envoyée. Le document source reste un fichier
texte `document.tw`, lisible et portable. Les anciens documents restent
intacts sur le disque, même si leurs anciennes balises ne produisent plus
d'effet.

## Documentation

- [Prise en main](docs/guide/prise-en-main.md)
- [Écrire](docs/guide/ecrire.md)
- [Référence des balises](docs/guide/ecrire/balises.md)
- [Les normes](docs/guide/normes.md)
- [Les plugins](docs/guide/plugins/index.md)
- [La palette](docs/guide/palette.md)
- [Raccourcis](docs/guide/raccourcis.md)

Bonne écriture.
