# Décor explicite d'un bloc

Les mesures d'un bloc viennent normalement des [normes](../normes/couleurs-decor.md).
Quand un bloc doit paraître autrement, une ligne de propriétés le précède :

```text
{{bordure=1pt rayon=4pt}}
> une citation encadrée
```

La ligne s'applique au bloc qui suit : citation, paragraphe, tableau, liste,
image. Les propriétés sont des paires `clé=valeur` ; une valeur qui contient
une espace s'écrit entre accolades :

```text
{{remplissage={gradient.linear(#blue, #red)} marge=10pt}}
> un bloc teinté
```

## Les clés

| Clé | Argument Typst | Exemple |
| --- | --- | --- |
| `largeur` | `width` | `50%`, `12cm`, `auto` |
| `hauteur` | `height` | `4cm`, `auto` |
| `bordure` | `stroke` | `1pt`, `red`, `(paint: gray, thickness: 1pt)` |
| `remplissage` | `fill` | `luma(240)`, `#ff0000`, `gradient.linear(…)` |
| `rayon` | `radius` | `4pt`, `(top-left: 4pt)` |
| `marge` | `inset` | `8pt`, `(x: 4pt, y: 8pt)` |
| `marge_ext` | `outset` | `2pt` |
| `espace` | `spacing` | `1em` |

Une clé inconnue passe telle quelle à Typst. Une valeur invalide ne doit pas
empêcher le document de se composer : vérifiez le diagnostic et le PDF.

## Exemples

Un encadré sans arrondi :

```text
{{bordure=0.5pt rayon=0pt marge=6pt}}
> Une citation.
```

Un bloc large et teinté :

```text
{{largeur=80% remplissage=#f7f7f8 marge=10pt}}
Un paragraphe mis en valeur.
```

## Ce qui n'existe plus

Les anciens noms de style `{{encadré}}`, `{{plein}}` ou `{{discret}}` ne sont
plus des propriétés : ils restent du texte. Utilisez un
[callout](../plugins/callouts.md) pour une intention de ton, ou les paires
`clé=valeur` pour une mesure explicite.

## Voir aussi

- [Normes — couleurs et décor](../normes/couleurs-decor.md)
- [Callouts](../plugins/callouts.md)
- [Tableaux](tableaux.md)
