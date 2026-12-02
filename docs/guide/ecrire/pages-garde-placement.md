# Pages de garde et placement

## Page de garde

Une page de garde se délimite par deux lignes :

```text
{{garde}}
# Dédicace

À ceux qui cherchent.
{{/garde}}
```

Son contenu est composé **avant le sommaire**, sur une page **sans numéro**,
et n'entre pas dans la table des matières — même si la page contient des
titres. On peut répéter le bloc pour plusieurs pages : chacune commence sur
sa propre page.

Le menu `,,`, sous **Page de garde**, écrit le bloc et place le curseur à
l'intérieur.

## Groupe placé

Un **groupe placé** encadre autant de blocs que nécessaire — titres,
paragraphes, métadonnées, listes :

```text
{{garde}}
{{place haut}}
# Titre du travail
{{/place}}

{{place centre}}
{{m auteur}}
{{/place}}

{{place bas}}
2026
{{/place}}
{{/garde}}
```

Les positions nommées sont `haut`, `centre`, `bas`, `gauche`, `droite`,
`haut-gauche`, `haut-droite`, `bas-gauche` et `bas-droite`.

On peut donner des décalages et une largeur :

```text
{{place haut-gauche x=2cm y=1cm largeur=8cm}}
# Une épigraphe
{{/place}}
```

Sans position nommée, `x` et `y` se lisent depuis le coin supérieur gauche.
`largeur` est une mesure Typst et s'applique au groupe entier. Un groupe
placé ne participe plus au flux de la page ; il peut contenir plusieurs
blocs et se déplacer d'un seul geste. Il fonctionne dans le corps comme dans
une page de garde.

Les positions sont françaises ; les variantes anglaises ne sont plus lues.
Un groupe placé est la seule façon de poser des blocs sur la page.

## Page de titre

La page de titre des normes suit la même règle : elle est composée sans
numéro et n'ajoute aucune entrée au sommaire. Si les normes en composent déjà
une, elle précède les pages de garde ; désactivez-la pour la remplacer. Une
page de titre sans aucune métadonnée n'est pas composée : elle ne laisse pas
de page blanche avant la première garde.

## Voir aussi

- [Dates et métadonnées](dates-metadonnees.md)
- [Normes — page](../normes/page.md)
- [La palette](../palette.md)
