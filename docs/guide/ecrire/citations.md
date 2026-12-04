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

La page traverse **telle qu'elle est écrite** : `@dupont2023[649]` s'affiche
`649`, `@dupont2023[p. 649]` s'affiche `p. 649`. L'application n'ajoute aucune
étiquette — la forme des citations appartient au fichier `.csl` choisi dans les
normes, et à lui seul.

## Plusieurs références, une seule note

```text
@dupont[p. 45]; @martin2020
@dupont[p. 45]; @martin2020[p. 12]
```

Un point-virgule sépare les références d'un même appel. Elles produisent
**une seule** note de bas de page, avec toutes les mentions. Un appel collé
au mot qu'il appuie est accepté : `famille@grudem[p. 981]`. Une adresse
électronique reste du texte : `user@example.com`.

## Dans une note de bas de page

Une citation écrite à l'intérieur d'une note ne crée pas une seconde note.
Sous un style auteur-date ou numérique (APA, IEEE), l'appel garde la forme du
style, `(Dupont, 2023, p. 45)`, et la page y est composée par le style. Le
même appel dans le corps du texte continue de produire une note ordinaire.

Une note qui n'est **que** l'appel — `^[@dupont[p. 45]]`, et même suivie de sa
ponctuation, `^[@dupont[p. 45].]` — est composée par le **moteur de
citations** : la citation porte elle-même la note, et le fichier `.csl` donne
au localisateur sa forme exacte — `p. 45` si le style l'écrit, `45` s'il ne
l'écrit pas. Le point final sort de la note et reste celui de la phrase.

Une note qui mêle du texte et un appel — `^[comme le dit @dupont[p. 45]]` —
reçoit la forme que votre fichier `.csl` destine aux notes : l'application
dérive, **en mémoire**, une copie du style dont la mise en page
bibliographique est celle des citations, et le moteur compose la citation avec
elle. Le localisateur y prend donc sa forme — « p. 45 » si le style l'écrit,
« 45 » s'il ne l'écrit pas — et rien n'est ajouté à la main.

Deux réserves, dites franchement :

- les styles **intégrés** au moteur (« chicago-notes », « apa »…) n'ont pas de
  source à dériver : pour eux, la note garde la notice bibliographique, suivie
  de la page telle qu'écrite ;
- la forme de citation d'un style de notes ne peut pas, dans le moteur Typst,
  être composée dans une note existante — seulement dans la note que la
  citation crée elle-même (bogue amont
  [#8126](https://github.com/typst/typst/issues/8126)). La copie dérivée
  contourne cette limite par la forme `full`, sans la masquer.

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
