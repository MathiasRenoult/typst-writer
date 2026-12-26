# Les raccourcis

`F1` ouvre cette même carte dans l'application. Les infobulles de la
barre d'outils portent leurs combinaisons. Sur clavier AZERTY, les touches
chiffrées du haut (`1`–`6`, `0`) et `Cmd` sous macOS sont reconnues.

## Écrire et le document

| Touches | Effet |
| --- | --- |
| `Ctrl+S` | enregistrer immédiatement |
| `Ctrl+Z` / `Ctrl+Y` | annuler / refaire |
| `Ctrl+N` | le document d'écriture |
| `Ctrl+O` | ouvrir ou importer un document (`.tw` ou `.typ`) |
| `Ctrl+W` | fermer l'onglet actif |
| `Ctrl+Maj+J` | citer une source, puis `Tab` pour la page et `Entrée` pour insérer |
| `Ctrl+Maj+N` | écrire une [note de bas de page](ecrire/notes.md) |
| `Ctrl+Maj+B` | saisir une [référence biblique](plugins/references-bibliques.md) ou un groupe |
| `Ctrl+Maj+M` | choisir les dimensions et le titre d'un tableau |
| `Ctrl+Maj+Espace` | insérer une espace insécable (U+00A0) |
| `Ctrl+P` | les normes du document et plugins |
| `Ctrl+,` | les paramètres de l'application |
| `Ctrl+T` / `Ctrl+Maj+T` | le titre suivant / précédent |
| `Ctrl+1` à `Ctrl+6` | insérer ou appliquer un titre de niveau 1 à 6 |
| `Ctrl+Maj+Haut` / `Bas` | le bloc entier monte ou descend |
| `Ctrl+B` | basculer le gras sur la sélection ou le mot sous le curseur |
| `Ctrl+I` | basculer l'italique sur la sélection ou le mot sous le curseur |
| `Ctrl+U` | basculer le souligné sur la sélection ou le mot sous le curseur |
| `Ctrl+Suppr` / `Ctrl+Retour` | supprimer le mot suivant / précédent (y compris dans un tableau) |
| `Début` / `Fin` | début / fin de la ligne visuelle ; avec `Maj` : étendre la sélection |
| `Tab` / `Maj+Tab` | sur une ligne de liste : indenter / désindenter |
| `Tab` / `Maj+Tab` | dans un tableau : cellule suivante / précédente |
| `Entrée` / `Maj+Entrée` | dans un tableau : même colonne, ligne suivante / précédente |
| `"`, `(`, `[`, `{` sur une sélection | encadrer la sélection avec la paire correspondante |
| `Ctrl+Tab` / `Ctrl+Entrée` | dans un tableau : nouvelle colonne à droite / nouvelle ligne en dessous |
| `Ctrl+Maj+flèches` | dans un tableau : déplacer la rangée ou la colonne |
| clic droit sur du texte ou un tableau | menu contextuel (formats, note, recherche ; actions complètes de tableau) |
| `@` | ouvrir le composeur de citation au curseur |
| `{{p ` | lancer l'autocomplétion des [personnes citées](plugins/personnes.md) |
| `Ctrl+K` puis `@` | consulter les sources du projet ; `↑` / `↓` pour parcourir, `Entrée` pour préparer une citation |
| `Tab` après `@…` | rouvrir le menu contextuel de citation sans quitter le document |

Un lien interne peut afficher une numérotation calculée : `[[adoption-coutume|"chapitre"]]`
donne « chapitre 2.3 », `[[planche|"figure"]]` donne « Figure 4 » et
`[[adoption-coutume|"page"]]` donne la page du document.

Cette page donne les touches d'origine. Les cinq insertions, les six
[ateliers](espace-travail.md) et les vues `Ctrl+E` et `Ctrl+Maj+E` sont
[personnalisables](parametres.md) dans **Paramètres → Éditeur** ou avec
`Ctrl+K` puis `raccourcis`. `F1` montre les affectations actuelles.

## La palette des commandes

| Touches | Effet |
| --- | --- |
| `Ctrl+K` | ouvrir la palette de toutes les commandes |
| `/` dans le texte | ouvrir les commandes système (`Échap` ou clic extérieur restitue le `/`) |
| `,,` dans le texte | ouvrir les balises et snippets insérables, partout — même après un mot |
| `↑` / `↓` | parcourir les résultats (liste défilable) |
| `Entrée` | insérer directement |
| `Tab` | ouvrir le formulaire de création de la balise sélectionnée |
| `Échap` | fermer la palette sans insérer |

## Chercher et remplacer

| Touches | Effet |
| --- | --- |
| `Ctrl+F` | ouvrir la recherche (éditeur ou rendu selon la vue active), préremplie depuis la sélection |
| `Ctrl+H` | ouvrir directement Rechercher et remplacer |
| `Ctrl+C` | copier la sélection (éditeur ou rendu) |
| `Aa` / `Mot` / `.*` | respecter la casse / mot entier uniquement / expression régulière |
| `F3` / `Maj+F3` | l'occurrence suivante / précédente |
| `Entrée` | dans le motif : suivant — dans le remplacement : remplacer l'occurrence courante |

## Correction orthographique et Wiktionnaire

| Touches | Effet |
| --- | --- |
| `F2` / `Maj+F2` | erreur orthographique suivante / précédente |
| `Alt+C` | appliquer la première suggestion sur l'erreur courante |
| `Alt+D` | ajouter le mot courant au dictionnaire utilisateur commun |
| `Alt+P` | passer l'erreur courante |
| `F10` | afficher la définition Wiktionnaire du mot sous le curseur (infobulle intégrée) |
| `Maj+F10` | ouvrir la page Wiktionnaire du mot dans le navigateur web |

## L'affichage

| Touches | Effet |
| --- | --- |
| `F11` | le mode focus — la vue active prend toute la fenêtre ; `Échap` en sort |
| `Ctrl+E` | basculer édition / rendu |
| `Ctrl+Maj+E` | basculer en mode Typst (texte généré) |
| `Ctrl+Maj+L` | basculer la synchronisation automatique de l'aperçu |
| `Ctrl+=` / `Ctrl+-` | agrandir / réduire l'aperçu (ou `Ctrl+molette`) |
| `Ctrl+0` | ajuster l'aperçu à la largeur |
| Paramètres → Éditeur | afficher ou masquer les numéros de ligne |
| `Ctrl+survol` | afficher l'extrait (jusqu'à 5 versets) d'une référence biblique |
| `Ctrl+clic gauche` sur une référence | ouvrir le navigateur biblique sur le verset cliqué |
| `clic droit` sur une référence | modifier la balise dans le panneau biblique |

## L'espace de travail

| Touches | Effet |
| --- | --- |
| `F4` / `F5` / `F6` | Rédaction / Recherche / Relecture |
| `F7` / `F8` / `F9` | Organisation / Publication / Classique |
| `Ctrl+Maj+D` / `Ctrl+Maj+H` | scinder le panneau vers la droite / le bas (alias : `Ctrl+\` / `Ctrl+Maj+\`) |
| glisser un onglet | déplacer, détacher ou diviser un panneau |
| `Ctrl+Tab` / `Ctrl+Maj+Tab` | hors tableau : l'onglet suivant / le panneau suivant |
| `Maj+clic` sur un projet | ouvrir dans un nouvel onglet |
| clic sur un projet | remplacer l'onglet actif |

## Les fenêtres

Toutes se conduisent de même.

| Touches | Effet |
| --- | --- |
| `Tab` / `Maj+Tab` | le champ suivant / précédent |
| `Entrée` | valider |
| `Échap` | fermer la fenêtre au premier plan |
