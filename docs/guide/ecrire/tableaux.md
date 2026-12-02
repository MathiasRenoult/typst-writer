# Tableaux

Un tableau s'écrit avec la grille Markdown et sa ligne de séparation :

```text
| En-tête | Valeur |
| --- | :-: |
| a | 1 |
| b | 2 |
```

`---` aligne à gauche, `:-:` au centre, `---:` à droite. Les cellules portent
du texte ordinaire — emphase, code, citations ; une barre dans une cellule
s'échappe : `\|`. Sans la ligne de séparation, ce n'est pas un tableau : la
ligne reste du texte.

## Titre et ancre

Un tableau peut recevoir un titre, comme une figure :

```text
{{t "Taux de croissance"}}
| Année | Taux |
| --- | --- |
| 2024 | 3 % |
```

Le titre devient la légende du tableau (numérotée « Tableau 1 ») et donne une
ancre stable, `tableau-taux-de-croissance`. On peut alors le citer :

```text
[[tableau-taux-de-croissance]]
[[tableau-taux-de-croissance|"tableau"]]
[[taux-de-croissance show-title=true|voir le tableau]]
```

Un tableau sans titre n'a pas de légende visible, mais reçoit une ancre de
rang (`tableau-1`, `tableau-2`…). `show-title=true` affiche le titre s'il
existe ; sinon le texte du lien reste affiché.

## Édition dans une cellule

- `Tab` / `Maj+Tab` : cellule suivante / précédente ;
- `Entrée` / `Maj+Entrée` : même colonne, ligne suivante / précédente ;
- `Ctrl+Tab` : insérer une colonne vide à droite ;
- `Ctrl+Entrée` : insérer une ligne vide sous la ligne courante ;
- `Ctrl+Suppr` : supprimer la ligne de données courante ;
- `Maj+Suppr` : supprimer la colonne courante ;
- `Ctrl+Maj+flèches` : déplacer la rangée ou la colonne ;
- clic droit sur l'en-tête d'une colonne : tourner son alignement.

Dès que le curseur change de cellule ou qu'une commande réussit, le tableau
courant est aligné automatiquement. Les colonnes prennent la largeur de leur
contenu, les pipes restent alignés et les alignements sont conservés.
L'en-tête, la ligne de séparation et la dernière colonne ne sont jamais
supprimés.

Une ligne qui porte plus de cellules que l'en-tête **élargit le tableau** au
lieu de perdre la fin de la ligne. Vérifiez tout de même le rendu d'un tableau
irrégulier dans le PDF.

## Voir aussi

- [Liens et renvois](liens.md)
- [La palette](../palette.md)
- [Normes — figures et dates](../normes/figures-dates.md)
