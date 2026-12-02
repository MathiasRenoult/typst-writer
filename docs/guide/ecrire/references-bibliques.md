# Références bibliques

Une référence biblique s'écrit entre doubles accolades. La forme courte
`{{Jn 3.16}}` est la plus lisible ; le livre peut aussi être nommé en entier,
en code OSIS, ou avec ses variantes françaises.

## Syntaxe de base

```text
{{Jn 3.16}}
{{Jean 3.16}}
{{John 3:16}}
{{1Jn 3.16}}
```

Le nom abrégé, un chapitre et un verset suffisent. La forme explicite
`{{b Jean 3:16}}` est équivalente à `{{Jean 3:16}}` ; elle est utile quand un
livre pourrait être confondu avec un autre nom. Les livres numérotés
acceptent `1Jn` comme `1 Jean`. Les séparateurs `3:16` et `3,16` sont lus.
Une balise qui ne contient pas une référence valide reste du texte ; elle
n'est jamais avalée en silence.

## Plusieurs références

```text
{{Genèse 3.15 ; Marc 2.8 ; Jean 3.16}}
{{Gn 1-11}}                       → Genèse 1 à 11
{{Jn 3.16, 17 ; Rm 8.1}}
{{Jn 3.16 ; 17 ; 4.1}}
```

Le point-virgule sépare les membres ; la virgule prolonge le membre courant.
Un même livre n'est nommé qu'une fois : ses occurrences sont réunies et
séparées par une virgule. L'ordre des livres suit leur première apparition,
sauf si la norme **Ranger les références dans l'ordre canonique** est cochée
dans l'onglet **Biblique** des plugins.

```text
{{2 Ch 5.6 ; Js 1.9 ; 2 Ch 7.6-12}}
→ Josué 1.9 ; 2 Chroniques 5.6, 7.6-12   (forme longue, ordre canonique)
→ 2Ch 5.6, 7.6-12 ; Js 1.9               (forme courte, ordre du texte)
```

## Texte libre

Un membre entre guillemets reste du texte, où que ce soit dans la balise :

```text
{{Jn 3.16 ; "cf. aussi" ; Gn 1.1}}
```

Un point-virgule entre guillemets ne coupe pas la citation. Le texte libre
est affiché tel quel et ne devient pas une référence.

## Formes d'affichage

Un suffixe choisit la forme des noms de livres pour cette balise :

| Suffixe | Exemple |
| --- | --- |
| `\|long` | `{{Jean 3.16\|long}}` → Jean 3.16 |
| `\|court` | `{{Jn 3.16\|court}}` → Jn 3.16 |
| `\|osis` | `{{John 3.16\|osis}}` → John 3.16 |
| `\|sanspoint` | abréviation sans point |
| `\|tob` | abréviations de la TOB |

Sans suffixe, c'est la forme réglée pour le projet qui s'applique. Le panneau
des plugins (onglet **Biblique**) choisit aussi les chiffres des chapitres et
des versets, les séparateurs et l'ordre canonique.

## Traduction

Une référence peut nommer sa traduction :

```text
{{Jn 3.16|lsg}}       → Jn 3.16 (LSG)
{{Jn 3.16|darby}}     → Jn 3.16 (DARBY)
{{Tob 1.1|vulgate}}   → Tob 1.1 (VULGATE)
```

La traduction se met sur chaque référence, avant le suffixe de forme :
`{{Jn 3.16|lsg|long}}`. Sans précision, aucune mention de traduction n'est
ajoutée. Les versions ajoutées s'installent depuis le panneau biblique ; voir
[Versions bibliques](../plugins/bibles.md).

## Livres non canoniques

Tobie, Judith, Sagesse, Siracide, Baruch, les Maccabées, les Esdras
additionnels, Hénoch, les Jubilés, les Testaments des douze patriarches et
les principales apocalypses sont citables avec la même syntaxe. Leurs
références se composent et s'indexent. Les deux traductions embarquées ne
fournissent pas leur texte, mais une version ajoutée peut le fournir.

## Index et outils

`{{idx}}` pose l'index des citations bibliques, recalculé au rendu. L'index
peut montrer les pages, regrouper les références sous leur livre, choisir la
forme des livres, le canon et le nombre de colonnes. Voir
[Le plugin des références bibliques](../plugins/references-bibliques.md).

Le survol d'une référence affiche son extrait ; un clic ouvre **La référence
cliquée** dans le panneau gauche, et les statistiques bibliques listent les
références du document. Le panneau d'insertion permet de composer plusieurs
références avant d'écrire une seule balise.

## Voir aussi

- [Citations et références](citations.md)
- [Versions bibliques](../plugins/bibles.md)
- [Normes des plugins](../normes/plugins.md)
