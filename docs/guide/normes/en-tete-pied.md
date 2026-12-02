# En-tête et pied de page

L'en-tête et le pied ont chacun trois places : gauche, centre et droite.
Leur contenu se rédige librement ; les quick parts sont remplacés au rendu.

## Contenu

Chaque place est une ligne de saisie. Le menu **Quick part…** ajoute un
marqueur à la fin du champ. Les marqueurs disponibles sont :

| Marqueur | Valeur |
| --- | --- |
| `{page}` | le numéro de la page courante |
| `{pages}` | le nombre total de pages |
| `{date}` | la date du document |
| `{titre}` | le titre du document |
| `{projet}` | le nom du projet |
| `{document}` | le nom du document |
| `{clé}` | la valeur de la métadonnée `clé` |

Exemples de pied de page :

```text
gauche : {titre}
centre : p. {page}
droite : {page}/{pages}
```

## Numérotation

Le champ **La forme du numéro** accepte `1`, `a`, `A`, `i`, `I`, `α`, `Α`,
`א` ou un format libre. L'aperçu montre le résultat. La numérotation
s'active ou se désactive selon le contenu du pied ; une page de garde et une
page de titre restent sans numéro.

## Distance dans la marge

Deux champs règlent la distance entre le texte de l'en-tête ou du pied et le
bord de la zone de texte : `1cm`, `0.5in`… Vide : 30 % de la marge, le défaut
de Typst. Ce n'est pas la marge du document.

## Images

Une image peut être insérée dans une place. Le champ **Hauteur des images**
règle sa hauteur en pourcentage de la hauteur de l'en-tête ou du pied ; les
proportions sont conservées, sans débordement.

## Voir aussi

- [Page](page.md)
- [Métadonnées](metadonnees.md)
- [Les normes](../normes.md)
