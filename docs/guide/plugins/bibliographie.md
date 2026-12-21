# Bibliographie

Le plugin Bibliographie tient les notices du projet, compose les appels
`@clé` et imprime la liste finale à l'endroit demandé. Il peut travailler sur
une bibliothèque locale `references.bib` ou sur une collection Zotero liée.

## Les références du projet

Le panneau de gauche liste les références par **auteur et par titre**, jamais
par clé : l'auteur au premier registre, l'ouvrage au second. Un clic sur une
ligne insère `@cle` au curseur. Le crayon ouvre la fiche, la corbeille
supprime la notice. **Tout supprimer** vide la bibliothèque locale après
confirmation ; le fichier complet part à la corbeille et les commentaires du
`.bib` restent en place.

## Vérifier une source sans quitter sa phrase

Ouvrez `Ctrl+K`, puis tapez `@` dans la palette. Sans autre texte, vous
pouvez parcourir toutes les notices de la bibliographie chargée. Pour en
retrouver une, ajoutez des mots de l’auteur, du titre, de l’année ou de la
clé. Par exemple, `@theo 2021 dupont` retrouve un titre contenant « Théologie »
de Dupont paru en 2021. L’ordre et les accents n’importent pas.

La fiche présente le titre, les auteurs, le lieu, l’éditeur et l’année quand
ils sont disponibles, ainsi que la clé. `↑` et `↓` changent de fiche. `Échap`
revient au texte sans rien insérer. La recherche ne contacte pas Zotero :
synchronisez la collection pour retrouver vos ajouts récents. Si la bibliothèque
est vide, `Tab` ou **Importer un fichier .bib…** ouvre le sélecteur de fichier
en édition. Une recherche sans résultat dans une bibliothèque déjà remplie
ne déclenche jamais cet import.

En édition d’un `.tw` modifiable, `Entrée` ou `Tab` ouvre directement la
page facultative du [composeur](../ecrire/citations.md). Tapez `42`, puis
`Entrée` pour citer la page 42. `Maj+Tab` retrouve la recherche et le choix ;
`Échap` annule encore sans écrire. En rendu ou en lecture seule, vous pouvez
consulter les notices sans insérer de citation.

## La fiche de référence

Le crayon d'une ligne ouvre sa fiche ; **Nouvelle référence** en crée une. La
clé se numérote d'elle-même et ne se réutilise jamais. La fiche porte :

- le type de document — livre, article, chapitre, actes, thèse, rapport, en
  ligne, autre ;
- le nom et le prénom ;
- le titre et le titre court ;
- l'année ;
- l'éditeur et le lieu.

`Tabulation` circule dans les champs, `Maj+Tabulation` revient, `Entrée`
enregistre, `Échap` ferme sans rien écrire. Une notice neuve est jugée par le
parseur bibliographique avant d'être acceptée.

## Les deux sources

| Source | Écriture | Lecture |
| --- | --- | --- |
| Bibliothèque locale `references.bib` | la fiche réécrit les champs de son entrée, et rien d'autre | oui |
| Collection Zotero liée | Zotero maîtrise la collection ; la synchronisation reprend ses valeurs | lecture seule |

Quand les deux fichiers existent, le document lit **les deux** : une
bibliothèque locale encore vide ne masque donc jamais les notices de l'export
Zotero. Les clés communes restent signalées comme ambiguës.

## Lier un projet à Zotero

Le bouton **Lier une collection Zotero…** liste les collections de la
bibliothèque Zotero ouverte — nom, chemin (« Thèse / Chapitre 2 »), nombre de
notices. Une collection choisie s'exporte dans le projet ; **Synchroniser**
reprend l'export quand la collection bouge.

Zotero doit être **ouvert** pendant la liaison. Si son API locale est
désactivée, l'application le dit au lieu d'attendre : dans Zotero, ouvrez
**Réglages → Avancé** et cochez l'autorisation des autres applications à
communiquer avec Zotero, puis redémarrez-le. Le panneau interroge ensuite la
bibliothèque locale sur `127.0.0.1:23119`.

Quand le projet est déjà lié, la ligne Zotero propose **Changer…** pour
choisir une autre collection et **Délier** pour rompre le lien. Changer de
collection demande confirmation : les citations écrites depuis l'ancienne
collection peuvent ne plus se résoudre. La liaison vit dans `zotero.json`, à
côté du projet.

## Écrire une citation

```text
@dupont2023
@dupont2023[p. 45]
@dupont2023[pp. 12-15]
@dupont[p. 45]; @martin2020
famille@grudem[p. 981]
```

Un appel groupé produit une seule note de bas de page. Une adresse
électronique (`user@example.com`) reste du texte. Dans une note de bas de
page, l'appel ne crée jamais une note dans la note : sous un style de notes,
la notice est composée à sa place, la page après une virgule, telle qu'écrite ;
sous un style
auteur-date ou numérique, l'appel garde la forme du style. Voir
[Citations et références](../ecrire/citations.md).

## La bibliographie imprimée

La bibliographie ne s'ajoute pas automatiquement : une ligne explicite la
pose à l'endroit voulu :

```text
{{bib}}
```

Le style des citations et de la liste finale se choisit dans l'onglet
**Bibliographie** du panneau des plugins. Il peut venir du catalogue du
moteur, d'un fichier `.csl` importé ou d'un style installé dans Zotero ; un
style importé est copié dans `styles/` sans écraser l'original.

Le choix **Le document décide (sa directive)** laisse le style fixé par
`main.typ` faire autorité. L'aperçu sous le choix est rendu par le moteur du
projet ; un style invalide est refusé et rien n'est prévisualisé. Le style des
normes s'applique à **toutes** les bibliographies : celle de `main.typ`, la
section visible née de `{{bib}}` et la bibliographie cachée qui résout les
appels `@clé` quand aucune section n'est demandée. Sans style choisi, c'est
`chicago-notes` : les appels deviennent des notes de bas de page, jamais des
`[1]`.

L'onglet règle aussi :

- **Un saut de page avant la bibliographie** ;
- **La bibliographie en titre de niveau 1** — un vrai titre : même style,
  même place au sommaire et la même numérotation que les autres titres de
  niveau 1 ;
- l'aperçu du rendu par le moteur ;
- l'import d'un `.csl` et les styles Zotero.

## La liste imprimée

La liste a ses propres critères, sous **Plugins → Bibliographie → La liste** :

| Champ | Ce qu'il fait |
| --- | --- |
| **Titre** | le mot imprimé ; vide : « Bibliographie » |
| **Écart entre les notices** | l'espace vertical entre deux entrées ; `0.6em` par défaut, là où le moteur laissait un trou d'un bloc entier |
| **Interligne, taille** | l'interligne et la taille des notices ; vide : ceux du texte courant |
| **Notices justifiées** | justifiées comme le texte (défaut), ou laissées à gauche |
| **Toutes les notices, même non citées** | coché (défaut) : toute la bibliothèque est imprimée ; décoché : seules les œuvres citées |

Les valeurs s'écrivent comme des longueurs Typst : `0.6em`, `8pt`, `3mm`.
Les critères de la liste s'appliquent à chaque rendu, y compris dans un projet
ancien : ils n'attendent pas qu'on réapplique des normes. Un champ vide
n'émet aucune règle et laisse le défaut du moteur.

Par défaut, la liste imprime **toutes** les notices du fichier — c'est ce que
l'application faisait avant que le choix existe, et une liste ne se rétrécit
pas dans le dos de l'auteur. Décochez la case pour ne garder que les œuvres
citées : sur un export Zotero de plusieurs centaines de notices, le PDF cesse
d'imprimer ce que le texte n'appelle jamais. Un `full:` écrit dans `main.typ`
reste le choix du document.

Un style défini explicitement dans `main.typ` reste prioritaire. Une
bibliographie sans directive n'apparaît pas, même si un `references.bib`
existe : le fichier seul n'est pas une instruction.

## Exemple typique

1. Ajouter une notice dans le panneau Bibliographie.
2. Écrire `@dupont2023` dans le texte ; ajouter `[p. 45]` si nécessaire.
3. Écrire `{{bib}}` à la fin.
4. Choisir le style dans **Plugins → Bibliographie**.
5. Vérifier les citations et la liste dans le PDF final.

Pour un projet lié à Zotero, la bibliothèque affichée et celle utilisée par
l'assemblage Typst peuvent différer : synchronisez la collection et vérifiez
le PDF avant de le remettre.

## Voir aussi

- [Citations et références](../ecrire/citations.md)
- [Les normes des plugins](../normes/plugins.md)
- [Les fichiers](../fichiers.md)
