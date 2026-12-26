# Texte et mise en forme

Les marqueurs inline restent ceux d'un Markdown lisible. Ils peuvent se
combiner et se placer dans un titre, un paragraphe, une liste ou une note.

| Ce qu'on écrit | Effet |
| --- | --- |
| `**texte**` | gras |
| `*texte*` ou `_texte_` | italique |
| `***texte***` | gras et italique |
| `__texte__` | souligné |
| `~~texte~~` | barré |
| `` `code` `` | code inline, opaque |
| `[texte](https://…)` | lien externe |
| `^[texte]` | note de bas de page |
| `{{c red\|texte}}` | passage teinté |
| `{{d 1789.07.14}}` | date composée par les normes |

## Exemples

```text
Le **gras**, l'*italique*, le ***gras italique***, le __souligné__ et le
~~barré~~ se combinent dans une même phrase.

Le code `a < b` reste littéral : rien ne s'y ouvre ni ne s'y ferme.

Un passage {{c #e74c3c|rouge}} et un autre {{c blue|bleu}}.
```

La couleur accepte un nom français (`rouge`, `bleu`, `vert`, …), un nom Typst
(`red`, `blue`), une valeur hexadécimale (`#e74c3c`) ou une expression que Typst
sait composer. Une valeur vide ou inconnue ne doit pas casser le document :
vérifiez le rendu si vous utilisez une expression rare.

## Notes et citations

Une note libre s'écrit `^[texte]`. Elle peut contenir du gras, un lien ou
une citation bibliographique :

```text
Une affirmation^[Voir **Augustin**, *Confessions* ; @augustin2000[p. 12].].
```

Une note est composée en bas de page ; le texte reste visible dans la source.
Voir [Notes de bas de page](notes.md).

## Ce qui reste opaque

Le code inline, les blocs bruts Typst et les caractères échappés ne reçoivent
aucune règle typographique. Une barre oblique protège un marqueur :
`\*`, `\_`, `\{`.

## Voir aussi

- [Paragraphes et pages](paragraphes.md)
- [Dates et métadonnées](dates-metadonnees.md)
- [La palette](../palette.md)
