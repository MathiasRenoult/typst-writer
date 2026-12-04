# Utiliser Typst Writer

Cette documentation décrit **l'application telle qu'elle est**. Chaque
fonction, chaque plugin et chaque réglage a sa page ; les choix de conception
restent dans `docs/design/`.

## Démarrer

| Page | Ce qu'elle couvre |
| --- | --- |
| [Prise en main](prise-en-main.md) | lancer, écrire, voir, exporter |
| [Le premier lancement](premier-lancement.md) | l'accueil, la première explication et les métadonnées |
| [L'espace de travail](espace-travail.md) | panneaux, onglets, bibliothèque |
| [Installer sous Linux](installation-linux.md) | le paquet et les sources |

## Écrire

| Page | Ce qu'elle couvre |
| --- | --- |
| [Écrire — sommaire](ecrire.md) | le contrat de base et toutes les balises |
| [Référence des balises](ecrire/balises.md) | toutes les balises, toutes leurs options |
| [Paragraphes et pages](ecrire/paragraphes.md) | lignes, respirations, sauts de page |
| [Texte et mise en forme](ecrire/texte.md) | gras, italique, code, couleurs |
| [Notes de bas de page](ecrire/notes.md) | `^[…]`, notes riches, export |
| [Titres et listes](ecrire/titres-listes.md) | niveaux, numérotation, listes |
| [Citations et références](ecrire/citations.md) | blocs `>`, `@clé`, pages |
| [Références bibliques](ecrire/references-bibliques.md) | syntaxe, formes, traductions |
| [Liens et renvois](ecrire/liens.md) | liens internes, numéros de figure/page |
| [Images et figures](ecrire/images.md) | légendes, figures, import |
| [Tableaux](ecrire/tableaux.md) | grille, titres, édition |
| [Formules et Typst brut](ecrire/formules-typst.md) | formules inline et à part, blocs Typst |
| [Décor explicite](ecrire/decor.md) | propriétés `clé=valeur` devant un bloc |
| [Pages de garde et placement](ecrire/pages-garde-placement.md) | `{{garde}}`, `{{place}}` |
| [Dates et métadonnées](ecrire/dates-metadonnees.md) | `{{d …}}`, `{{m …}}` |
| [Erreurs de compilation](ecrire/diagnostic-compilation.md) | diagnostics et corrections |

## Mettre en page

| Page | Ce qu'elle couvre |
| --- | --- |
| [Les normes](normes.md) | la fenêtre, les onglets, le principe |
| [Fichiers de normes](normes/fichiers.md) | charger, importer, exporter, supprimer |
| [Page](normes/page.md) | papier, orientation, marges |
| [Texte](normes/texte.md) | police, interligne, paragraphes, listes |
| [Citations](normes/citations.md) | blocs `>` |
| [Titres](normes/titres.md) | numérotation et styles par niveau |
| [Figures et dates](normes/figures-dates.md) | légendes et formats de dates |
| [En-tête et pied](normes/en-tete-pied.md) | trois places, quick parts, numéros |
| [Typographie](normes/typographie.md) | espaces et guillemets |
| [Couleurs et décor](normes/couleurs-decor.md) | couleurs et mesures |
| [Métadonnées](normes/metadonnees.md) | quick parts et profils |
| [Plugins dans les normes](normes/plugins.md) | paramètres et add-ons |

## Les plugins

Chaque plugin a sa page, avec sa syntaxe, son panneau et ses exemples :

- [Bibliographie](plugins/bibliographie.md)
- [Références bibliques](plugins/references-bibliques.md)
- [Versions bibliques](plugins/bibles.md)
- [Glossaire](plugins/glossaire.md)
- [Personnes citées](plugins/personnes.md)
- [Graphiques](plugins/graphiques.md)
- [Callouts](plugins/callouts.md)
- [Index des plugins](plugins/index.md)

## L'application

| Page | Ce qu'elle couvre |
| --- | --- |
| [La palette](palette.md) | commandes, balises, snippets préfabriqués |
| [Rechercher et remplacer](recherche.md) | littéral, expression régulière |
| [L'aperçu](apercu.md) | lire le PDF, sélectionner, chercher |
| [Les fichiers](fichiers.md) | où tout vit, versions, verrou, corbeille |
| [Exporter](exports.md) | PDF, Markdown, DOCX, `.tw`, archive |
| [Paramètres](parametres.md) | barre, éditeur, apparence, données |
| [Raccourcis](raccourcis.md) | le clavier, entier |

## Le principe de l'écriture

Un document se compose dans une couche simple, `document.tw` : du markdown
qu'on lit et qu'on compare ligne à ligne. Le Typst reste le maître du rendu —
l'aperçu est celui du document final, compilé par le vrai compilateur — et
tout ce que la couche ne couvre pas passe par un bloc brut, sans jamais se
perdre.

La mise en page ne se porte pas sur les épaules de l'écrivain : les mesures
vivent dans les normes du document, et la source dit l'intention. Voir
[Écrire](ecrire.md) et [Les normes](normes.md).
