# Citations

L'onglet **Citations** règle l'apparence des **blocs de citation** (`>`).
Les appels bibliographiques (`@clé`) ont leur style dans l'onglet
**Bibliographie** des plugins.

## Les champs

| Champ | Ce qu'il fait |
| --- | --- |
| **Police** | la police des blocs de citation ; vide : celle du texte |
| **Taille, décalage** | la taille et le retrait à gauche |
| **Couleur** | la couleur du texte cité ; vide : celle du texte |
| **Citations en italique** | compose le bloc en italique |
| **Avant, après** | l'espace au-dessus et sous le bloc |
| **Interligne** | Simple, 1,5, Double ou valeur libre |

Chaque champ vide laisse le défaut de Typst. Le décalage s'écrit comme une
mesure : `1em`, `0.8cm`.

## Exemple

Une citation sobre, légèrement retirée et en italique :

```text
Police      : (vide)
Taille      : 10pt
Décalage    : 1.2em
Couleur     : #333333
Italique    : oui
Avant/après : 0.8em / 0.8em
Interligne  : 1,15
```

Le contenu de la citation reste dans le document : `> Une phrase.` Voir
[Citations et références](../ecrire/citations.md) et
[Bibliographie](../plugins/bibliographie.md).

## Voir aussi

- [Texte](texte.md)
- [Typographie](typographie.md)
- [Les normes](../normes.md)
