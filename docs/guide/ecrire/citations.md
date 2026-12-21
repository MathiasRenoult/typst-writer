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
@dupont2023[45]
@dupont2023[12–15]
```

`@clé` renvoie à une notice de la bibliographie du projet. La page est
facultative et s'écrit entre crochets. L'appel reste visible dans la source :
l'éditeur ne le remplace pas par un numéro ; le rendu compose la note et la
liste finale.

Saisissez **le numéro seul** : dans `@dupont2023[649]`, le composeur écrit
`649` et le style de citation décide de l'étiquette à l'affichage. Si vous
écrivez aussi l'étiquette, elle risque d'apparaître deux fois.

## Plusieurs références, une seule note

```text
@dupont[45]; @martin2020
@dupont[45]; @martin2020[12]
```

Un point-virgule sépare les références d'un même appel. Elles produisent
**une seule** note de bas de page, avec toutes les mentions. Un appel collé
au mot qu'il appuie est accepté : `famille@grudem[981]`. Une adresse
électronique reste du texte : `user@example.com`.

## Dans une note de bas de page

Une citation écrite à l'intérieur d'une note ne crée pas une seconde note.
Sous un style auteur-date ou numérique (APA, IEEE), l'appel garde la forme du
style, `(Dupont, 2023, p. 45)`, et la page y est composée par le style. Le
même appel dans le corps du texte continue de produire une note ordinaire.

Une note qui n'est **que** l'appel — `^[@dupont[45]]`, et même suivie de sa
ponctuation, `^[@dupont[45].]` — est composée par le **moteur de
citations** : la citation porte elle-même la note, et le fichier `.csl` donne
au localisateur sa forme exacte — `p. 45` si le style l'écrit, `45` s'il ne
l'écrit pas. Le point final sort de la note et reste celui de la phrase.

Une note qui mêle du texte et un appel — `^[comme le dit @dupont[45]]` —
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

Avec le plugin **Bibliographie** actif, appuyez sur `Ctrl+Maj+J` (par défaut),
tapez `@` ou utilisez le menu **Insérer**. Pour citer la page 42 du livre
*Théologie* de Jean Dupont, publié en 2023, tapez `theo 2023 dupont`, puis `Tab`, `42`, `Entrée`.
Si la clé est `dupont2023`, le texte reçoit `@dupont2023[42]`. Vous pouvez
continuer la phrase sans cliquer dans l'éditeur.

| Dans le composeur | Geste |
| --- | --- |
| Rechercher | Combinez des fragments de nom, de titre, d'année ou de clé, dans n'importe quel ordre, sans tenir compte des accents ni des majuscules. |
| Choisir | `↑` et `↓` déplacent la sélection. `Entrée` insère directement sans passer par le champ de page. |
| Préciser la page | `Tab` ou un clic sur le résultat, puis le numéro ou la plage. `Maj+Tab` revient à la recherche en gardant la page. |
| Ajouter une référence | Dans le champ de page, même vide, `Tab` garde la référence et ouvre une nouvelle recherche. `Entrée` immédiatement après termine sans ajouter la première suggestion. |
| Corriger | `Tab` dans un appel existant le rouvre. Remontez avec `↑` ou cliquez sur une ligne de la note, puis `Tab` pour modifier sa page. L'ordre est conservé. |
| Terminer | `Entrée` ou `Ctrl+Espace` insère la ligne **Source**. `Échap` annule les changements du composeur, sans effacer ce qui était déjà tapé. |

Si aucun résultat ne correspond, une **clé valide** absente de la bibliothèque
peut être insérée manuellement. Une recherche de plusieurs mots sans résultat
reste dans le champ pour que vous puissiez la corriger.

Pour vérifier une édition avant de la citer, tapez `@` **dans la palette**
(`Ctrl+K`) plutôt que dans le texte. La [fiche de lecture](../plugins/bibliographie.md)
montre les informations disponibles sur l’édition. Une citation insérée juste après un mot est séparée
du mot par une espace : `étude @dupont2023`, et non `étude@dupont2023` que le
lecteur de citations prendrait pour une adresse électronique.

## Style et bibliographie

Le style des appels et de la liste finale se choisit dans le panneau des
plugins, onglet **Bibliographie**. Le style peut venir du moteur, d'un
fichier `.csl` importé ou d'un style installé dans Zotero. Voir
[Bibliographie](../plugins/bibliographie.md).

## Voir aussi

- [Notes de bas de page](notes.md)
- [Références bibliques](references-bibliques.md)
- [Normes des citations](../normes/citations.md)
