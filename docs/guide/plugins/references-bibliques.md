# Plugin des références bibliques

Le plugin biblique couvre l'insertion, l'affichage, le survol, la référence
cliquée, les statistiques et l'index des citations. La syntaxe d'écriture est
décrite dans [Références bibliques](../ecrire/references-bibliques.md) ; cette
page décrit l'interface et les réglages.

## Vérifier un verset sans quitter la phrase

Ouvrez `Ctrl+K` et écrivez `Jn 3.16` ou `Rm 8,28-30`. La palette montre
le passage disponible dans la traduction de consultation. `Échap` ferme
sans insérer. Dans un document `.tw` modifiable, `Entrée` insère uniquement
la référence, suivant les normes du projet. En rendu, la lecture reste
possible sans modifier le document.

Cette consultation rapide accepte un verset ou jusqu’à dix versets du même
chapitre. Pour des groupes ou des chapitres entiers, utilisez le panneau.

## Le panneau d'insertion

`Ctrl+Maj+B` par défaut, **Insérer → Référence biblique…** ou la commande
« Référence biblique » de la palette ouvrent le même panneau.

Pour écrire au clavier, tapez par exemple `Jn 3.16 ; Rm 8,28` dans le champ de
saisie directe, sans accolades. Vérifiez l’aperçu, puis appuyez sur `Entrée`.
Le groupe suit les normes du document ; la frappe reprend **après** la balise.
Une référence incomplète reste à corriger. `Échap` annule sans écrire.

Pour une saisie guidée, laissez le premier champ vide. Le formulaire permet
aussi d’ajouter du texte libre ou de changer la forme du nom. On y choisit :

- un livre dans une **liste déroulante cherchable** — seuls les livres réels
  peuvent être choisis ;
- un chapitre, ou une suite de chapitres entiers (`1-11`) ;
- des versets : `16`, `16-18`, `16, 17` ;
- autant de références que nécessaire, avant d'insérer **une seule** balise ;
- un **texte libre**, écrit entre guillemets et rendu tel quel.

Le livre, le chapitre et les versets laissés dans les champs sont pris en
compte au moment d'insérer, même sans cliquer sur **Ajouter**. Un nom de livre
tapé sans sélection peut être résolu s'il désigne un livre sans ambiguïté.

## Le survol et la référence cliquée

Le survol d'une référence affiche son extrait après un court repos, sans
touche à maintenir. La bulle est placée au-dessus du curseur et reste dans la
fenêtre. Tant qu'une fenêtre flottante est ouverte, le texte ne répond ni au
survol ni au clic : le pointeur ne fait que désigner la fenêtre.

Cliquer sur une balise ouvre **La référence cliquée** dans le panneau gauche :
chaque citation y est séparée, avec son livre et son chapitre (ou sa suite de
chapitres), et chacune porte son propre extrait. Le crayon d'une ligne ouvre
une fenêtre flottante (livre, chapitre, versets) ; **Enregistrer** réécrit la
balise entière en conservant son texte libre et sa forme.

## Les statistiques bibliques

La section **Statistiques bibliques** liste les références du document,
permet de les chercher, de les trier dans l'ordre du document ou dans l'ordre
canonique, et d'aller directement à leur citation d'un clic. Chercher une
référence dans les statistiques donne le clavier au champ de recherche, sans
écrire dans l'éditeur.

## Les réglages de l'onglet Biblique

| Réglage | Ce qu'il fait |
| --- | --- |
| **Traduction consultée** | LSG, Darby ou une version ajoutée ; fournit le texte affiché |
| **Ordre de la liste** | ordre d'apparition ou ordre canonique |
| **Forme des livres** | abréviation, nom complet, OSIS, sans point ou TOB |
| **Chiffres** | arabes ou romains |
| **Séparateurs** | chapitre/verset, plage de versets, entre livres, entre occurrences, entre chapitres entiers |
| **Gabarit d'une référence** | les jetons `{livre}`, `{chapitres}`, `{versets}`, `{nombres}`, `{chapitre}`, `{chapitre_fin}`, `{verset}`, `{verset_fin}`, `{reference}` |
| **Ranger les références dans l'ordre canonique** | applique l'ordre canonique au rendu |
| **Index des citations** | pages, regroupement par livre, canon, forme, colonnes |

Le **canon de l'index** accepte Protestant, Catholique, Orthodoxe, Téwahedo
et « Tout le corpus ». Les références hors du canon choisi sont rangées sous
« Livres non canoniques » ; « Tout le corpus » garde une seule liste. Un index
entièrement canonique n'affiche pas le titre « Livres canoniques », devenu
implicite.

## Exemple de réglage

```text
Traduction consultée : Louis Segond 1910
Ordre de la liste    : Ordre canonique
Forme des livres     : Abréviation
Chiffres             : Arabes
Séparateurs          : . / - / ; / , / -
Gabarit              : {livre} {nombres}
Index                : pages, regroupé par livre, canon protestant, 2 colonnes
```

Une balise peut toujours imposer sa forme : `{{Jn 3.16|long}}` ou
`{{1 S 1.1|tob}}`. Une référence peut nommer sa traduction :
`{{Jn 3.16|lsg}}` ou `{{Tob 1.1|vulgate}}`.

## Voir aussi

- [Références bibliques — syntaxe](../ecrire/references-bibliques.md)
- [Versions bibliques](bibles.md)
- [Les normes des plugins](../normes/plugins.md)
