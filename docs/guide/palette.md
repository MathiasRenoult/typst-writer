# La palette d'insertion et de commandes

La palette est le point d'entrée unique des balises, des snippets et des
commandes. Elle s'ouvre par `Ctrl+K`, par `/` dans le texte ou par `,,` pour
les balises.

## Les déclencheurs

| Geste | Ce qu'il ouvre |
| --- | --- |
| `Ctrl+K` | toutes les commandes |
| `Ctrl+K`, puis `@` | consulter les [sources du projet](plugins/bibliographie.md) |
| `Ctrl+K`, puis `raccourcis` et `Entrée` | [échanger deux raccourcis](parametres.md) sans quitter le clavier |
| `/` en début de mot, suivi d'un caractère | les commandes système (`Échap` ou clic extérieur restitue le `/`) |
| `,,` n'importe où dans le texte | les balises et snippets insérables |

`↑` / `↓` ou la molette parcourent **toute** la liste des résultats (sans limite
cachée), `Entrée` insère directement, `Tab` ouvre le formulaire de la balise
sélectionnée, `Échap` ou un clic hors de la carte referme la palette. La
recherche filtre sur le titre, la description et les alias.

Les mots peuvent être saisis dans le désordre et sans accents. Essayez
`publication atelier` ou `espace insecable`. La ligne indique votre raccourci.
Pour vérifier un verset, tapez par exemple `Rm 8,28` après `Ctrl+K` :
[le plugin biblique](plugins/references-bibliques.md) affiche le passage.
Une ouverture explicite par `Ctrl+K` ne remplace pas le mot sous le curseur.

## Les balises insérables

| Balise | Ce qu'elle insère | Page |
| --- | --- | --- |
| Couleur | `{{c red\|}}`, curseur dans le contenu | [Texte](ecrire/texte.md) |
| Date | `{{d }}` | [Dates](ecrire/dates-metadonnees.md) |
| Terme du glossaire | `{{g }}` | [Glossaire](plugins/glossaire.md) |
| Référence biblique | panneau de composition | [Références bibliques](plugins/references-bibliques.md) |
| Page de garde | `{{garde}} … {{/garde}}` | [Pages de garde](ecrire/pages-garde-placement.md) |
| Bloc placé | `{{place centre}} … {{/place}}` | [Placement](ecrire/pages-garde-placement.md) |
| Métadonnée | `{{m }}` | [Métadonnées](ecrire/dates-metadonnees.md) |
| Note de bas de page | `^[ ]` | [Notes](ecrire/notes.md) |
| Figure / Image | panneau d'image | [Images](ecrire/images.md) |
| Lien | `[]()` | [Liens](ecrire/liens.md) |
| Renvoi | lien interne | [Liens](ecrire/liens.md) |
| Étiquette | étiquette de figure | [Liens](ecrire/liens.md) |
| Tableau | panneau de création | [Tableaux](ecrire/tableaux.md) |
| Graphique | panneau de graphique | [Graphiques](plugins/graphiques.md) |
| Encadré | panneau d'encadré | [Encadrés](plugins/callouts.md) |
| Sommaire | `{{s}}` | [Titres](ecrire/titres-listes.md) |
| Bibliographie | `{{bib}}` | [Bibliographie](plugins/bibliographie.md) |
| Section glossaire | `{{gs}}` | [Glossaire](plugins/glossaire.md) |
| Index biblique | `{{idx}}` | [Références bibliques](plugins/references-bibliques.md) |
| Personne citée | panneau du registre | [Personnes](plugins/personnes.md) |
| Index des personnes | `{{ip}}` | [Personnes](plugins/personnes.md) |

## Les variantes prêtes à remplir

Les snippets du menu `,,` écrivent la forme canonique et laissent le curseur
dans le contenu.

| Famille | Variantes |
| --- | --- |
| Callouts | `note`, `important`, `attention`, `astuce`, `citation` |
| Placements | `haut`, `centre`, `bas`, `gauche`, `droite`, `haut-gauche`, `haut-droite`, `bas-gauche`, `bas-droite` |
| Graphiques | `bar`, `pie`, `line`, `scatter`, `box` |
| Bible | référence simple, nom long, nom court |
| Personnes | mention simple, forme complète, alias, auto |
| Glossaire | pluriel, majuscule, majuscule pluriel |
| Structure | structure de thèse, nouvelle partie, nouvelle section, bloc de citation, tableau simple, saut de page |
| Date | date du jour |

Chaque snippet place le curseur à l'endroit à compléter. Par exemple,
**Callout · note** écrit `{{callout note "Note"}}` puis `> ` et attend le
texte ; **Bloc placé · haut** écrit l'ouverture, une ligne vide et la
fermeture, curseur entre les deux.

## Les formulaires

Les balises simples ont un formulaire : couleur, date, terme du glossaire,
métadonnée, personne et titre de tableau. `Tab` circule, `Entrée` valide,
`Échap` annule. Une balise déjà écrite se rouvre par **clic droit** : le
formulaire est prérempli et **Remplacer** réécrit la balise au lieu d'en
ajouter une seconde.

Les panneaux spécialisés restent accessibles par **Insérer** : citation
biblique, image, tableau, graphique et callout.

## Les commandes

Le catalogue couvre les familles suivantes :

- **Fichier et projet** : enregistrer, nouveau projet, ouvrir, importer,
  exporter, sauvegarder, bibliothèque, dossier de données ;
- **Écriture** : gras, italique, souligné, barré, code, formule, titres 1 à 6,
  listes, citation de bloc, note, bloc Typst, couleurs ;
- **Déplacement** : monter/descendre un bloc, titre suivant/précédent,
  indenter/désindenter, déplacer une ligne de liste, aligner les tableaux ;
- **Affichage et espace de travail** : rendu, Typst, aperçu, suivi du curseur,
  scinder à droite ou en bas, fermer l'onglet actif, dupliquer la vue, onglet
  ou panneau suivant, zoom (`+`, `-`, ajuster), compteur de mots, mode focus,
  numéros de ligne, thème ;
- **Récupération** : corbeille, sauvegardes, restaurer une version ;
- **Plugins** : ouvrir le glossaire, les personnes, les paramètres des
  plugins, activer ou désactiver chaque plugin ;
- **Recherche et aide** : rechercher, aide et raccourcis.

Toutes les commandes sont cherchables par leur nom ou leurs alias. `F1` ouvre
la carte des raccourcis.

## Voir aussi

- [Raccourcis](raccourcis.md)
- [Les normes](normes.md)
- [Les plugins](plugins/index.md)
