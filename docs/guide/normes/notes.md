# Notes

L'onglet **Notes** règle les notes de bas de page écrites `^[texte]` : le
repère, le texte et le filet de séparation. Chaque champ vide laisse le défaut
de Typst.

## Le repère

| Champ | Ce qu'il fait |
| --- | --- |
| **Numérotation** | un motif Typst : `1`, `a`, `i`, `A`, `*`, `1)` ; vide : `1` |
| **Repartir à un sur chaque page** | le repère recommence à un au début de chaque page |

Le motif est **vérifié par le moteur** : un motif illisible est signalé dans le
pied de la fenêtre et n'est jamais écrit dans le gabarit. La relance par page
se fait dans l'en-tête, seul endroit où Typst la reconnaît — si le document n'a
pas d'en-tête rédigé, une en-tête vide lui est ajoutée, et rien ne se voit.

## Le texte et le filet

| Champ | Ce qu'il fait |
| --- | --- |
| **Taille, interligne** | la taille et l'interligne des notes ; vide : ceux du texte courant |
| **Filet** | la longueur du filet — `30%`, `5cm` — ou `aucun` pour le retirer ; vide : le filet de Typst |
| **Espace avant** | la distance entre le corps et la première note ; vide : le défaut |
| **Retrait** | le retrait du texte des notes ; vide : `1em` |

La taille et l'interligne se posent **dans** la note, pas seulement sur son
élément : sans cela, la typographie du corps les écraserait — c'est le même
piège que pour les couleurs des titres.

## Exemple

Une note discrète, en petits caractères, avec un filet court :

```text
Numérotation     : 1
Relance          : non
Taille           : 9pt
Interligne       : 0.65em
Filet            : 20%
Espace avant     : 1em
Retrait          : 1em
```

## Voir aussi

- [Écrire des notes](../ecrire/notes.md)
- [Le texte](texte.md)
- [Les normes](../normes.md)
