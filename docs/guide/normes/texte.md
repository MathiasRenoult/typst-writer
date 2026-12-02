# Texte

L'onglet **Texte** règle le corps du document, les paragraphes et les
listes. Les valeurs vides gardent le défaut de Typst ou le repli indiqué.

## Police et langue

| Champ | Ce qu'il fait | Exemple |
| --- | --- | --- |
| **Police** | la police de composition, par son nom système | `New Computer Modern` |
| **Hébreu** | la police prioritaire du script hébreu ; vide : la police de base | `Ezra SIL SR` |
| **Grec** | la police prioritaire du script grec ; vide : la police de base | `Galatia SIL` |
| **Corps, langue** | la taille du texte et la langue de césure | `11pt`, `fr` |

Les polices par script ne s'appliquent qu'aux caractères du script concerné :
le latin garde la police du texte. Laisser un champ vide ne change pas le
document existant.

## Interligne et paragraphes

| Champ | Ce qu'il fait |
| --- | --- |
| **Interligne** | Simple (`0.65em`), 1,15 (`0.9em`), 1,5 (`1.2em`), Double (`1.7em`) ou valeur libre |
| **Espace** | l'espace entre les paragraphes (`1.2em`) |
| **Paragraphes — avant, après** | l'espace au-dessus et sous chaque paragraphe ; dès qu'un des deux est rempli, il remplace l'espace historique |
| **Retrait de la 1re ligne** | le retrait du premier paragraphe ; `0cm` pour aucun retrait |
| **Paragraphes justifiés** | justifie le corps |

Une ligne vide du source est une respiration de l'auteur ; l'espace avant et
après est une norme de mise en page. Les deux peuvent coexister. Voir
[Paragraphes et pages](../ecrire/paragraphes.md).

## Listes

| Champ | Ce qu'il fait |
| --- | --- |
| **Listes — interligne** | l'interligne des items ; vide : celui du texte courant |
| **Listes — avant, après** | l'espace au-dessus et sous une liste ; vide : celui des paragraphes |

Remplir ces champs évite qu'une liste numérotée soit collée au texte qui la
précède ou la suit. Les deux types de listes — puces et numéros — partagent
ces réglages.

## Voir aussi

- [Titres](titres.md)
- [Citations](citations.md)
- [Typographie](typographie.md)
