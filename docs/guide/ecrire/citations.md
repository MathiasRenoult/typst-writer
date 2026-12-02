# Citations et références

Deux objets différents portent le mot « citation » : la **citation de bloc**
(`>`) et l'**appel bibliographique** (`@clé`). Le premier est une mise en
forme du texte ; le second produit une note et une entrée dans la
bibliographie.

## Citation de bloc

```text
> Une phrase citée.
> Une seconde ligne de la même citation.
```

Chaque ligne commence par `> `. Le bloc peut contenir du gras, des liens,
des notes et des appels bibliographiques. Son apparence — police, taille,
couleur, retrait, italique, interligne, espaces — se règle dans l'onglet
**Citations** des [normes](../normes/citations.md).

## Appel bibliographique

```text
@dupont2023
@dupont2023[p. 45]
@dupont2023[pp. 12-15]
```

`@clé` renvoie à une notice de la bibliographie du projet. La page est
facultative et s'écrit entre crochets. L'appel reste visible dans la source :
l'éditeur ne le remplace pas par un numéro ; le rendu compose la note et la
liste finale.

## Plusieurs références, une seule note

```text
@dupont[p. 45]; @martin2020
@dupont[p. 45]; @martin2020[p. 12]
```

Un point-virgule sépare les références d'un même appel. Elles produisent
**une seule** note de bas de page, avec toutes les mentions. Un appel collé
au mot qu'il appuie est accepté : `famille@grudem[p. 981]`. Une adresse
électronique reste du texte : `user@example.com`.

## Le composeur

Le menu **Insérer** ouvre le composeur au curseur. Taper `@` ouvre le même
composeur ; `Tab` après `@exemple` ouvre le menu contextuel. On choisit la
référence, la page, puis on ajoute éventuellement une autre référence.
`Entrée` insère, `Échap` ne laisse rien.

## Style et bibliographie

Le style des appels et de la liste finale se choisit dans le panneau des
plugins, onglet **Bibliographie**. Le style peut venir du moteur, d'un
fichier `.csl` importé ou d'un style installé dans Zotero. Voir
[Bibliographie](../plugins/bibliographie.md).

## Voir aussi

- [Notes de bas de page](notes.md)
- [Références bibliques](references-bibliques.md)
- [Normes des citations](../normes/citations.md)
