# Titres

L'onglet **Titres** règle la numérotation, les styles et les espacements des
six niveaux. Les champs vides prennent le défaut global ou l'ancien réglage
de niveau, qui sert de repli.

## Numérotation

Le champ **Numérotation des titres** accepte un modèle : `1`, `a`, `A`, `i`,
`I`, `1.1`, `A.a`, `1)`… Un modèle ou un format libre est accepté. L'aperçu
sous le champ montre le résultat.

## La grille des niveaux

Chaque niveau a sa ligne :

| Colonne | Ce qu'elle règle |
| --- | --- |
| **Taille** | la taille du titre |
| **Gras** | le gras |
| **Italique** | l'italique |
| **Souligné** | le soulignement |
| **Casse** | minuscules, majuscules, petites capitales… |
| **Avant** | l'espace au-dessus |
| **Après** | l'espace sous le titre |
| **Couleur** | la couleur du titre |

Une case à bascule montre l'état réel du niveau ; cliquer écrit l'état
inverse. Un champ vide reprend le réglage global.

## Priorité des espacements

L'ordre est : niveau explicite, puis nouveau global, puis ancien espacement
par niveau, puis ancien espacement global. Modifier un champ global non vide
**efface les surcharges par niveau** qui le masqueraient ; les champs par
niveau reposés ensuite redeviennent prioritaires.

## Exemple

```text
Numérotation : 1.1
Niveau 1 : 18pt, gras, avant 1.2em, après 0.8em
Niveau 2 : 14pt, gras, avant 1em, après 0.5em
Niveau 3 : 12pt, italique, avant 0.8em, après 0.4em
```

Voir [Titres et listes](../ecrire/titres-listes.md).

## Voir aussi

- [Texte](texte.md)
- [Figures et dates](figures-dates.md)
- [Les normes](../normes.md)
