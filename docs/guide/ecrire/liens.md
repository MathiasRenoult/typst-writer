# Liens et renvois

Un lien externe s'écrit comme en Markdown. Un lien interne vise une ancre
stable du document et peut afficher un numéro de chapitre, de figure, de
tableau ou de page.

## Lien externe

```text
[le site de Typst](https://typst.app)
```

Le texte entre crochets est affiché ; la cible entre parenthèses ouvre
l'adresse avec l'outil du système. Une parenthèse dans la cible s'échappe
avec une barre oblique.

## Lien interne

```text
[[titre-introduction|voir l'introduction]]
[[figure-planche|la planche]]
[[titre-introduction]]
```

Les titres, les figures et les tableaux reçoivent une **ancre** fabriquée à
partir de leur texte. Deux éléments qui portent le même texte reçoivent un
suffixe (`…-2`, `…-3`). Une ancre ne contient que lettres, chiffres, tirets,
points, deux-points et soulignés.

Taper `[[` ouvre la recherche des éléments linkables : la liste se filtre à
la frappe, `Tab` ou `Entrée` insère l'ancre choisie, et le curseur attend le
texte du lien. Si un titre est renommé, les liens qui visaient son ancienne
ancre ne trouvent plus leur cible ; le panneau gauche les signale sous
**liens internes à vérifier**.

## Afficher un numéro

Quand le texte du lien est un mot clé **entre guillemets**, il est remplacé
au rendu par la numérotation réelle :

```text
[[titre-adoption-coutume|"chapitre"]]   → chapitre 2.3
[[figure-planche|"figure"]]             → Figure 4
[[tableau-taux-de-croissance|"tableau"]] → Tableau 2
[[titre-adoption-coutume|"page"]]       → page 7
```

`"section"` et `"titre"` sont des synonymes de `"chapitre"` ; `"image"` est
un synonyme de `"figure"` et `"table"` de `"tableau"`. Sans guillemets, le
texte est affiché littéralement.

## Afficher le titre d'une table

Une table peut afficher son titre au lieu du texte du lien avec
`show-title=true` :

```text
[[taux-de-croissance show-title=true|voir le tableau]]
[[t show-title=true|titre]]
```

Si la table n'a pas de titre, le texte après la barre reste affiché : le lien
ne devient jamais vide. `show-title=false` garde le texte écrit.

## Ancres courtes

Les ancres complètes s'écrivent `titre-adoption-coutume` ou
`figure-planche`. Quand la forme courte est unique dans le document,
`adoption-coutume` suffit. Si un titre et une figure partagent la même forme
courte, l'ancre complète reste nécessaire.

## Voir aussi

- [Titres et listes](titres-listes.md)
- [Tableaux](tableaux.md)
- [Erreurs de compilation](diagnostic-compilation.md)
