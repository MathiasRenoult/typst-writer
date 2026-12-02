# Couleurs et décor

L'onglet **Couleurs et décor** règle les couleurs du document et les mesures
du décor des callouts.

## Couleurs

| Champ | Ce qu'il règle |
| --- | --- |
| **Texte** | la couleur du texte composé, en hexadécimal |
| **Gras** | la couleur du gras ; vide : celle du texte |
| **Italique** | la couleur de l'italique ; vide : celle du texte |
| **Titres** | la couleur des titres |
| **Liens** | la couleur des liens et des citations |
| **Papier** | la couleur du fond de page |

Une couleur s'écrit en hexadécimal (`#1e1e2e`) ou comme valeur Typst
(`gray`, `luma(240)`).

## Décor

Les mesures que la source ne porte jamais :

| Champ | Ce qu'il règle | Exemple |
| --- | --- | --- |
| **Couleur de bordure** | la couleur du trait | `gray`, `#555` |
| **Épaisseur** | la graisse du trait | `1pt`, `0.5pt` |
| **Rayon des coins** | l'arrondi | `4pt`, `0pt` |
| **Marge intérieure** | l'air entre la bordure et le contenu | `8pt` |
| **Remplissage** | la teinte de fond | `aucun`, une couleur, un dégradé Typst |

Un callout prend sa tenue dans ces valeurs ; changer une valeur ici change le
document entier, sans toucher à une ligne. La mesure explicite reste possible
pour l'exception : `{{rayon=0pt}}` devant le bloc. Voir
[Callouts](../plugins/callouts.md).

## Voir aussi

- [Texte](texte.md)
- [Callouts](../plugins/callouts.md)
- [Les normes](../normes.md)
