# Décor et style explicite d'un bloc

Les mesures d'un bloc viennent normalement des [normes](../normes/couleurs-decor.md).
Quand un bloc doit paraître autrement, une ligne de propriétés le précède :

```text
{{bordure=1pt rayon=4pt}}
> une citation encadrée
```

La ligne s'applique au bloc qui suit : citation, paragraphe, tableau, liste,
image. Les propriétés sont des mots-clés simples ou des paires `clé=valeur` ;
une valeur qui contient une espace s'écrit entre guillemets `"…"` ou entre
accolades `{…}` :

```text
{{centré police="Libertinus Serif" taille=12pt couleur=navy}}
Un passage mis en forme.

{{colonnes=2 gouttiere=1.5em}}
> Un bloc sur deux colonnes.
```

## Mots-clés rapides

| Mot-clé | Effet |
| --- | --- |
| `centré`, `gauche`, `droite` | aligne le bloc horizontalement |
| `justifié` | justifie les paragraphes du bloc |
| `gras`, `italique` | applique une graisse ou une italique au texte du bloc |
| `encadré`, `plein`, `ombre` | encadre avec les réglages du décor, remplit le fond ou ajoute une ombre légère |
| `insécable` (`non-secable`) | empêche le bloc d'être coupé sur deux pages |
| `collant`, `rogné` | garde le bloc solidaire du suivant (`sticky`) ou rogne ce qui déborde (`clip`) |

## Propriétés `clé=valeur`

| Clé | Argument Typst | Exemple |
| --- | --- | --- |
| `largeur` | `width` | `50%`, `12cm`, `auto` |
| `hauteur` | `height` | `4cm`, `auto` |
| `bordure` | `stroke` | `1pt`, `red`, `(paint: gray, thickness: 1pt)` |
| `remplissage` | `fill` | `luma(240)`, `#ff0000`, `{gradient.linear(#blue, #red)}` |
| `rayon` | `radius` | `4pt`, `(top-left: 4pt)` |
| `marge` | `inset` | `8pt`, `(x: 4pt, y: 8pt)` |
| `marge_ext` | `outset` | `2pt` |
| `espace` | `spacing` | `1em` |
| `alignement` (`align`) | `#align(...)` | `gauche`, `centré`, `droite` |
| `police` (`font`) | `font` | `"New Computer Modern"` |
| `taille` (`size`) | `size` | `11pt`, `0.95em` |
| `couleur` (`color`) | `fill` du texte | `#2c2b28`, `navy` |
| `interligne` (`leading`) | `leading` | `0.8em` |
| `retrait`, `espacement_par`, `justifie` | `#par(...)` | `retrait=1em justifie=true` |
| `colonnes` (`columns`), `gouttiere` | `#columns(...)` | `colonnes=2 gouttiere=12pt` |
| `rotation` (`angle`), `echelle` (`scale`) | `#rotate` / `#scale` | `rotation=5deg`, `echelle=90%` |

Une clé inconnue passe telle quelle à `#block(...)`. Une valeur invalide ne
casse pas l'éditeur : vérifiez le diagnostic et le PDF.

## Voir aussi

- [Normes — couleurs et décor](../normes/couleurs-decor.md)
- [Encadrés](../plugins/callouts.md)
- [Tableaux](tableaux.md)
