# Référence des balises

Toutes les balises s'écrivent avec **deux accolades**, `{{…}}`. Une accolade
seule, un nom long ou une ancienne graphie restent du texte. Une balise
inconnue ou incomplète ne produit rien : elle ne casse pas la compilation.

## Texte, dates et métadonnées

| Balise | Effet | Exemple |
| --- | --- | --- |
| `{{c couleur\|texte}}` | teinte le passage | `{{c red\|mot}}` |
| `{{d spec}}` | date composée par les normes | `{{d 1789.07.14}}` |
| `{{d spec "format"}}` | date au format demandé | `{{d 1789.07.14 "d MMMM yyyy"}}` |
| `{{g clé}}` | terme du glossaire | `{{g sdo}}` |
| `{{g clé pluriel}}` | terme au pluriel | `{{g sdo pluriel}}` |
| `{{g clé majuscule}}` | terme avec majuscule | `{{g sdo majuscule}}` |
| `{{m clé}}` | métadonnée du projet | `{{m auteur}}` |
| `{{p clé}}` | personne du registre | `{{p augustin}}` |

Les options de `{{g}}` et `{{p}}` se cumulent : `{{g sdo majuscule pluriel}}`,
`{{p augustin|complet}}`, `{{p augustin|alias}}`, `{{p augustin|auto}}`,
`{{p augustin|nom+dates}}`, ou `{{p augustin|image}}` pour insérer le portrait
de la fiche (téléchargé automatiquement si lié à une URL).

## Références bibliques

| Balise | Effet |
| --- | --- |
| `{{Jean 3:16}}` | référence dans la version consultée |
| `{{b Jean 3:16}}` | forme explicite, équivalente |
| `{{Jean 3:16\|long}}` | nom long du livre |
| `{{Jean 3:16\|court}}` | nom court |
| `{{Jean 3:16\|vulgate}}` | version nommée |
| `{{Jean 3:16 ; Rom 8:28}}` | références groupées |

La forme du nom affiché vient des [normes des références](../plugins/references-bibliques.md)
ou du suffixe `|long` / `|court`.

## Blocs et listes

| Balise | Effet |
| --- | --- |
| `{{t}}` | tableau sans titre, à compléter |
| `{{t "Titre"}}` | tableau avec légende et ancre |
| `{{e type=note titre="Note"\|contenu}}` | encadré compact |
| `{{callout note "Titre"}}` | encadré habillant le bloc de citation qui suit |
| `{{garde}}` … `{{/garde}}` | pages liminaires sans numéro |
| `{{place haut}}` … `{{/place}}` | groupe de blocs placé sur la page |
| `{{gr type=barre titre="Titre"}}` | graphique simple, données `label \| valeur` |
| `{{ch bar "Titre"}}` | graphique primaviz, données CSV |

## Listes, index et bibliographie

| Balise | Effet |
| --- | --- |
| `{{s}}` | table des matières |
| `{{bib}}` | bibliographie finale |
| `{{gs}}` | liste du glossaire |
| `{{gs tout}}` | liste de tous les termes, y compris non cités |
| `{{idx}}` | index biblique |
| `{{ip}}` | index des personnes |

## Décor

Une ligne de propriétés précède le bloc qu'elle décore :

```text
{{bordure=1pt rayon=4pt marge=8pt}}
> une citation encadrée
```

Les clés sont `largeur`, `hauteur`, `bordure`, `remplissage`, `rayon`,
`marge`, `marge_ext` et `espace`. Voir [Décor explicite](decor.md).

## Ponctuation et structure

| Écriture | Effet |
| --- | --- |
| ligne non vide | paragraphe |
| ligne vide | respiration |
| `===` seul | saut de page |
| `---` seul | séparateur horizontal |
| `// …` en début de ligne | commentaire conservé, non composé |
| `#`, `##` … | titres de niveau 1 à 6 |
| `- `, `1. ` | listes à puces et numérotées |
| `> ` | citation de bloc |
| `![légende](image.png)` | figure |
| `[texte](url)` | lien externe |
| `[[référence]]` | lien interne |
| `^[note]` | note de bas de page |
| `$…$`, `$$…$$` | formules Typst |
| bloc de code `typst` | Typst brut |

## Ce qui n'est pas une balise

`{{index}}`, `{{sommaire}}`, `{{bibliographie}}`, `{{graphique …}}`,
`{{personne …}}`, `{{couleur …}}`, `{…}` et les noms longs ne sont plus
reconnus. Ils restent du texte et ne doivent pas être employés. La forme
courte est la seule : `{{idx}}`, `{{s}}`, `{{bib}}`, `{{ch …}}`, `{{p …}}`,
`{{c …}}`.

## Voir aussi

- [Écrire — sommaire](../ecrire.md)
- [La palette](../palette.md)
- [Les normes](../normes.md)
