# Écrire

Le document se compose dans `document.tw`, un fichier texte lisible et
comparable ligne à ligne. Cette page est le sommaire du chapitre : chaque
facette de l'écriture a sa page, avec ses exemples et ses pièges.

## Le contrat de base

- une ligne non vide est un paragraphe ;
- une ligne vide entre deux paragraphes est une respiration volontaire ;
- deux lignes vides entre deux paragraphes — trois sauts de ligne — sont un
  saut de page ;
- `===` seul sur sa ligne est le saut de page explicite, reconnu partout ;
- une balise ou une directive s'écrit avec **deux accolades** : `{{…}}` ;
- tout ce qui n'est pas reconnu reste du texte : une ancienne graphie ne
  devient jamais un bloc, une couleur ou une balise silencieuse ;
- une barre oblique protège le caractère suivant : `\{`, `\@`, `\*`.

## Les pages du chapitre

| Page | Ce qu'elle couvre |
| --- | --- |
| [Paragraphes et pages](ecrire/paragraphes.md) | lignes, lignes vides, sauts de page, commentaires, échappement |
| [Texte et mise en forme](ecrire/texte.md) | gras, italique, souligné, barré, code, couleurs, notes |
| [Notes de bas de page](ecrire/notes.md) | `^[…]`, notes riches, comptage, export |
| [Titres et listes](ecrire/titres-listes.md) | niveaux, numérotation, ancres, listes à puces et numérotées |
| [Citations et références](ecrire/citations.md) | citations de bloc, `@clé`, pages, citations groupées |
| [Références bibliques](ecrire/references-bibliques.md) | syntaxe, formes, traductions, livres non canoniques |
| [Liens et renvois](ecrire/liens.md) | liens externes, liens internes, numéros de figure ou de page |
| [Images et figures](ecrire/images.md) | images, légendes, figures numérotées, import |
| [Tableaux](ecrire/tableaux.md) | grille Markdown, titres, alignements, édition |
| [Formules et Typst brut](ecrire/formules-typst.md) | `$…$`, `$$…$$`, blocs Typst |
| [Décor explicite](ecrire/decor.md) | propriétés `clé=valeur` devant un bloc |
| [Pages de garde et placement](ecrire/pages-garde-placement.md) | `{{garde}}`, `{{place}}`, coordonnées, page de titre |
| [Dates et métadonnées](ecrire/dates-metadonnees.md) | `{{d …}}`, `{{m …}}`, profils et quick parts |
| [Erreurs de compilation](ecrire/diagnostic-compilation.md) | diagnostics, panneau, aperçu, texte conservé |

## Les balises en un coup d'œil

La référence complète, toutes options comprises, est dans
[la référence des balises](ecrire/balises.md).

| Balise | Usage | Page |
| --- | --- | --- |
| `{{c couleur\|texte}}` | teinter un passage | [Texte](ecrire/texte.md) |
| `{{d …}}` | déclarer une date | [Dates et métadonnées](ecrire/dates-metadonnees.md) |
| `{{g clé}}` | appeler un terme du glossaire | [Glossaire](plugins/glossaire.md) |
| `{{p clé}}` | nommer une personne du registre | [Personnes](plugins/personnes.md) |
| `{{m clé}}` | appeler une métadonnée du projet | [Dates et métadonnées](ecrire/dates-metadonnees.md) |
| `{{b …}}` / `{{Jean 3:16}}` | citer la Bible | [Références bibliques](ecrire/references-bibliques.md) |
| `{{s}}` | poser la table des matières | [Titres et listes](ecrire/titres-listes.md) |
| `{{bib}}` | poser la bibliographie | [Bibliographie](plugins/bibliographie.md) |
| `{{gs}}` / `{{gs tout}}` | poser la liste du glossaire | [Glossaire](plugins/glossaire.md) |
| `{{idx}}` | poser l'index biblique | [Références bibliques](ecrire/references-bibliques.md) |
| `{{ip}}` | poser l'index des personnes | [Personnes](plugins/personnes.md) |
| `{{e …}}` / `{{callout …}}` | encadrer une citation | [Callouts](plugins/callouts.md) |
| `{{ch …}}` | poser un graphique | [Graphiques](plugins/graphiques.md) |
| `{{t}}` / `{{t "Titre"}}` | titrer un tableau | [Tableaux](ecrire/tableaux.md) |
| `{{garde}} … {{/garde}}` | composer des pages liminaires | [Pages de garde](ecrire/pages-garde-placement.md) |
| `{{place …}} … {{/place}}` | poser plusieurs blocs sur la page | [Placement](ecrire/pages-garde-placement.md) |

## Un exemple complet

```text
# Une étude

Le texte commence ici.
Une seconde ligne ouvre un second paragraphe.

Ce paragraphe est séparé par une respiration.

{{c red|Ce passage est teinté}} et ceci est une note^[Une précision.].

{{place centre}}
# Une épigraphe
{{/place}}

===

# Chapitre suivant

Voir {{Jean 3:16}} et @dupont2023[p. 45].
```

Le même document peut se relire dans l'éditeur, se composer dans l'aperçu
et s'exporter en PDF sans changer de syntaxe. Les mesures — marges, polices,
interlignes, décor — ne sont pas dans ce fichier : elles vivent dans les
[normes](normes.md).

## Voir aussi

- [La palette d'insertion](palette.md) pour les balises et les variantes
  prêtes à remplir ;
- [Les normes](normes.md) pour la mise en page et les paramètres des plugins ;
- [Les plugins](plugins/index.md) pour la bibliographie, le glossaire, les
  personnes, les bibles, les graphiques et les callouts.
