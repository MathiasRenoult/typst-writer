# Page

L'onglet **Page** règle le papier et les marges du corps.

## Les champs

| Champ | Ce qu'il fait | Exemple |
| --- | --- | --- |
| **Format** | le papier de composition : `a4`, `a5`, `a3`, `letter`, `legal`, `auto` | `a4` |
| **Orientation** | portrait ou paysage | `portrait` |
| **Marges (haut, bas)** | la marge verticale | `2cm` |
| **Marges (gauche, droite)** | la marge horizontale | `2cm` |

Toute mesure Typst est acceptée. Les marges personnalisées gouvernent le
corps et toutes les pages normales. La **page de garde** et la **page de
titre** gardent une marge propre de 2 cm : elles ne suivent pas les marges du
corps, pour que la couverture reste une composition indépendante.

## Exemple

Un mémoire en A4, marges de 3 cm à gauche et 2 cm ailleurs :

```text
Format       : a4
Orientation  : portrait
Haut, bas    : 2cm
Gauche, droite : 3cm, 2cm
```

La page de garde garde sa marge de 2 cm même si le corps demande 3 cm. Voir
[Pages de garde et placement](../ecrire/pages-garde-placement.md).

## Voir aussi

- [Texte](texte.md)
- [En-tête et pied](en-tete-pied.md)
- [Les normes](../normes.md)
