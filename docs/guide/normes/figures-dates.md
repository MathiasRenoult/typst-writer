# Figures et dates

L'onglet **Figures et dates** règle les légendes des figures et la
composition des dates.

## Légendes de figures

| Champ | Ce qu'il fait | Exemple |
| --- | --- | --- |
| **Numérotation des figures** | le format du numéro | `1`, `A`, `a`, `I`, `i`, `1.1` |
| **Libellé de la légende** | le préfixe affiché | `fig.`, `Figure` |
| **Style de la légende** | `italique`, `gras`, `normal` ou défaut | `italique` |

Une image avec légende devient une figure numérotée ; son ancre est stable.
Un tableau titré suit le style des légendes de figures et possède son propre
compteur. Voir [Images et figures](../ecrire/images.md) et
[Tableaux](../ecrire/tableaux.md).

## Dates

| Champ | Ce qu'il fait |
| --- | --- |
| **Langue des dates** | la langue des noms de mois et de jours, indépendante de l'interface |
| **Mot du siècle** | « siècle », « s. »… |
| **Mot du millénaire** | « millénaire »… |
| **Époque après** | « ap. J.-C. », « EC »… |
| **Époque avant** | « av. J.-C. », « AEC »… |
| **Format des dates pleines** | le format par défaut, avec les jetons ci-dessous |

Les jetons de format sont : `yyyy` (an sur 4), `yy` (an sur 2), `MMMM` (mois
en lettres), `MMM` (mois abrégé), `MM` (mois sur 2), `M` (mois), `dddd` (jour
de la semaine), `ddd` (abrégé), `dd` (jour sur 2), `d` (jour). Tout le reste
s'écrit tel quel : barres, points, lettres.

```text
"dd/MM/yyyy"          → 03/11/2026
"dddd d MMMM yyyy"    → mardi 3 novembre 2026
"MMMM yyyy"           → novembre 2026
```

Voir [Dates et métadonnées](../ecrire/dates-metadonnees.md).

## Voir aussi

- [Page](page.md)
- [Titres](titres.md)
- [Les normes](../normes.md)
