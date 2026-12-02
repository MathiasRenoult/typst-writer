# Titres et listes

Les titres structurent le document et alimentent le sommaire. Les listes
gardent une syntaxe Markdown simple ; leurs mesures viennent des normes.

## Les titres

Un titre commence par un à six dièses, suivi d'une espace :

```text
# Partie
## Section
### Sous-section
#### Niveau quatre
##### Niveau cinq
###### Niveau six
```

Le niveau 1 est le plus haut. La numérotation, la police, la casse et les
espacements se règlent dans l'onglet **Titres** des [normes](../normes/titres.md).
Sans numérotation demandée, les titres restent des titres sans numéro.

Le sommaire se pose à l'endroit voulu avec `{{s}}` ; il est composé par le
moteur à partir des titres. `{{s}}` ne crée pas de titre : il place la table
des matières.

Chaque titre reçoit une **ancre** stable, fabriquée à partir de son texte.
Deux titres qui portent le même texte reçoivent un suffixe `-2`, `-3`… On
peut alors y renvoyer avec `[[titre-de-la-section|voir la section]]` ; voir
[Liens et renvois](liens.md).

## Les listes

```text
- une puce
- une autre puce
  - une puce imbriquée

1. premier point
2. second point
   1. un point imbriqué
```

Une ligne de liste commence par `- ` ou par un numéro suivi de `. `. Les
niveaux s'imbriquent par l'indentation. Les commandes **Liste à puces** et
**Liste numérotée** de la palette ou de la barre d'outils transforment la
ligne courante ; avec une sélection, elles traitent toutes les lignes non
vides couvertes.

`Tab` enfonce la ligne de liste, `Maj+Tab` la remonte. Les listes ont leur
propre interligne et leurs propres espaces avant/après dans les normes :
voir [Texte des normes](../normes/texte.md).

## Autour des blocs

Une ligne vide qui précède ou suit un titre ou une liste est une séparation
de blocs, pas une respiration de paragraphe. Pour changer de page, écrivez
`===` : voir [Paragraphes et pages](paragraphes.md).

## Voir aussi

- [Sommaire et table des matières](../normes/titres.md)
- [Liens et renvois](liens.md)
- [La palette](../palette.md)
