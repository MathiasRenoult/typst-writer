# Glossaire

Le glossaire porte les termes du document — sigles, concepts, noms propres —
avec leurs formes et leur définition. Le paquet
[glossarium](https://typst.app/universe/package/glossarium) compose le rendu :
première occurrence développée, reprises serrées, liste finale avec renvoi aux
pages.

## Gérer les termes

La section **Glossaire** du panneau gauche, sous la bibliographie :

- **Nouveau terme** (icône `+`) ouvre la fiche : clé, forme courte, forme
  longue, définition, formes plurielles, groupe ;
- un **clic sur un terme** insère sa référence au curseur ;
- au survol, le **crayon** corrige, la **corbeille** supprime ;
- la **loupe** cherche par clé, formes ou définition.

Les termes vivent dans `glossaire.toml`, à la racine du projet, dans l'ordre
où ils ont été posés. Ils voyagent avec le projet — archive portable et `.tw`
unique.

```toml
[[entrees]]
key = "sdo"
short = "sdo"
long = "docteur scolastique"
description = "Titre universitaire médiéval."
plural = "sdos"
longplural = "docteurs scolastiques"
group = "Titres"
```

**La clé est un identifiant** : lettres, chiffres, `-`, `_`, `.` — sans
espace ni deux-points. Elle ne bouge plus une fois citée. Pour une autre clé,
créez un terme neuf et supprimez l'ancien.

## Référencer un terme

| Ce qu'on écrit | Ce que le document rend |
| --- | --- |
| `{{g sdo}}` | la forme développée à la première occurrence, puis la forme courte |
| `{{g sdo pluriel}}` | la forme plurielle |
| `{{g sdo majuscule}}` | la forme avec majuscule, en début de phrase |
| `{{g sdo majuscule pluriel}}` | la majuscule et le pluriel |

```text
Le {{g sdo}} est un titre ancien.
Les {{g sdo pluriel}} se rencontrent au Moyen Âge.
{{g sdo majuscule}} désigne ici le même titre.
```

Sur un chapitre `.typ` brut, l'insertion au curseur écrit la forme Typst
équivalente : `#gls("sdo")`.

## La liste finale

Là où vous la voulez — en général à la fin :

```text
{{gs}}
```

Par défaut, la liste ne montre que les termes **référencés**. `{{gs tout}}` y
ajoute ceux qui ont été définis sans être cités.

Sans `{{gs}}`, les termes se composent sans lien : il n'y a pas de liste où
pointer. Un terme dont la clé n'existe pas se compose en `[clé]` et se
signale dans les diagnostics — le document compile toujours.

## Les formes

À la première occurrence, le terme développe sa **forme longue**, et la
reprise garde la **forme courte**. Dans la fiche :

- **Forme courte** — le sigle : « sdo » ;
- **Forme longue** — le développement : « docteur scolastique » ;
- **Pluriels** — les formes plurielles ; sans elles, glossarium improvise ;
- **Définition** — la glose, dans la liste finale ;
- **Groupe** — la rubrique de la liste finale.

## Exemple typique

1. Créer le terme `sdo` avec sa forme longue et sa définition.
2. Écrire `{{g sdo}}` à la première occurrence.
3. Écrire `{{g sdo pluriel}}` pour les reprises au pluriel.
4. Poser `{{gs}}` à la fin, ou `{{gs tout}}` pour tout montrer.
5. Vérifier la première occurrence et la liste dans le PDF.

## Voir aussi

- [La palette](../palette.md)
- [Les normes des plugins](../normes/plugins.md)
- [Les fichiers](../fichiers.md)
