# Les paramètres de l'application

La page **Paramètres** règle l'application elle-même : la barre supérieure,
l'éditeur et son apparence. Elle ne touche **jamais** au document ni à ses
normes — le papier, les marges, les titres et les citations se règlent dans
[Les normes](normes.md), avec `Ctrl+P`.

Ouvrez-la par l'icône d'engrenage à droite de la barre, par `Ctrl+,`, ou par
la palette de commandes (`Ctrl+K`, puis « paramètres »).

## La barre supérieure

L’[atelier](espace-travail.md) et la largeur de la fenêtre déterminent les
boutons visibles. En **Classique**, la barre se lit en trois domaines :

- **Projet et document** : la bibliothèque des projets, le menu `Projet`
  (création, archives, imports et exports), les boutons rapides *Enregistrer*,
  *Annuler*, *Rétablir* et *Rechercher*, l'ouverture du document, l'export PDF
  et la fermeture de l'onglet actif ;
- **Écriture** : le menu `Mise en forme` (toujours accessible en édition `.tw`
  avec ses raccourcis) et le menu `Insérer` ;
- **Document et application** : les commandes, **Normes & Plugins** (`Ctrl+P`),
  le panneau de travail, le mode focus, l'aide (`F1`) et **Paramètres**
  (`Ctrl+,`).

Deux réglages retirent les gestes d'écriture de la barre :

- **Mise en forme** : gras, italique, titres, listes, citation de
  bloc et couleurs. Le masquer convient à qui écrit déjà tout au clavier ;
- **Menu Insérer** : sommaire, notes, citations, images, tableaux, graphiques,
  encadrés, personnes et sections.

Les raccourcis et la palette de commandes restent actifs quand ces boutons
sont masqués. La note de bas de page, la citation bibliographique et le bloc
Typst brut restent dans le menu `Insérer` : la mise en page peut disparaître
sans emporter l'insertion.

## L'éditeur

L'affichage des **numéros de ligne** est une préférence de lecture, pas une
propriété du document : elle vaut pour tous les projets et survit au
redémarrage. Elle est masquée par défaut en prose.

Dans **Raccourcis clavier**, choisissez une touche sur la ligne d’une commande.
Les treize commandes des ateliers, des insertions et des vues s’échangent
leurs touches. Les combinaisons sont prédéfinies pour laisser libres la
frappe, `AltGr`, la sélection et le presse-papiers. Une commande de plugin
inactif garde son affectation mais ne se déclenche pas.

Pour changer une touche sans souris, ouvrez `Ctrl+K`, tapez `raccourcis`, puis
`Entrée`. Cherchez la commande par son nom ou sa touche actuelle. `Entrée`
affiche les choix. Parcourez-les avec les flèches ou **écrivez le nom** de la
touche, par exemple `F4` ou `Ctrl E`. Lisez l’échange annoncé avant de le
confirmer avec `Entrée`. `Échap` ferme sans appliquer. Par exemple, attribuer
`F4` à la note de bas de page donne `Ctrl+Maj+N` à la rédaction si les
réglages étaient ceux d’origine.

`F1`, le menu Insérer et la palette reprennent les choix enregistrés.
**Rétablir les raccourcis d'origine** annule ces échanges sans modifier les
autres préférences.

## L'apparence

Le thème de l'interface, le mode d'apparence (système, clair ou sombre), le
chargement d'un thème, son édition et sa suppression vivent ici. Les thèmes
ne changent que l'application ; ils ne modifient pas la mise en page du
document.

Un thème a trois sections, et chacune dit **où ses couleurs se voient** :

| Section | Ce qu'elle colore |
|---|---|
| `[colors]` | l'interface : panneaux, barres, boutons, messages |
| `[editor]` | la page d'écriture : fond, texte, sélection, gouttière, repères |
| `[syntax]` | le texte de la rédaction, selon ce qu'il est |

L'éditeur de thème présente les mêmes champs, dans le même ordre, avec le
lieu d'application en toutes lettres — « Notes de bas de page (« ^[…] ») »
plutôt que « note ». Un **aperçu** montre, sous le nom du thème, un fragment
du `.tw` composé avec ses couleurs : un titre, du gras et de l'italique, une
note, une citation avec sa page, une balise, un lien, un saut de page. Chaque
couleur s'y voit donc sur la construction qu'elle colore, et l'aperçu suit la
copie de travail sans attendre l'enregistrement.

Les rôles de `[syntax]` couvrent le `.tw` tel qu'il s'écrit :

| Rôle | Où il se voit |
|---|---|
| `heading` | les titres (`# Titre`) |
| `strong`, `emphasis` | le gras (`**…**`), l'italique (`*…*`) |
| `raw` | le code (`` `…` ``) |
| `link` | les liens (`[…](…)`) |
| `note` | le corps d'une note de bas de page (`^[…]`) |
| `citation` | une clé bibliographique (`@clé`) |
| `tag` | une balise (`{{…}}`) |
| `keyword` | structure, puces, sauts de page (`===`) |
| `number` | les nombres, et les pages citées (`p. 45`) |
| `comment` | les commentaires, les citations de bloc (`> texte`) |
| `constant` | les échappements (`\x`) |
| `text` | ce qui n'a pas d'autre couleur |

Un rôle laissé vide est déduit des couleurs de l'interface. Les thèmes natifs
(Clair, Sombre) reçoivent la même palette : la coloration ne dépend pas du
thème choisi pour être complète.

Les onze thèmes livrés déclarent **toutes** leurs couleurs, rôle par rôle :
ce sont aussi des exemples à lire. Une épreuve vérifie que chacun les déclare
et que chaque couleur se lit sur le fond de sa page d'écriture.

Ces fichiers sont écrits dans le dossier des thèmes au premier lancement, puis
laissés en paix : une mise à jour ne réécrit pas un thème que vous avez pu
retoucher. Pour reprendre la version de l'application — nouveaux rôles
compris —, la palette offre **Restaurer les thèmes livrés** : elle demande
confirmation, puis réinstalle les onze fichiers.

## Correcteur orthographique

Le panneau **Paramètres** règle également le **correcteur orthographique**
(dictionnaires français et anglais complets embarqués) :

- activation ou désactivation globale ;
- choix de la langue (**français** ou **anglais**) ;
- détection optionnelle des répétitions, des majuscules et de la typographie ;
- gestion du **dictionnaire utilisateur commun** à tous les projets (ajout et
  retrait de mots).

En rédaction, les erreurs sont soulignées discrètement par couleur selon leur
type ; un clic droit propose corrections, ajout au dictionnaire, recherche
Wiktionnaire et ignoré pour la session. L'atelier **Relecture** (`F6`) réunit
un panneau dédié pilotable au clavier (`F2`/`Maj+F2`, `Alt+C`, `Alt+D`,
`Alt+P`).

## Les données

Le panneau **Données** nomme le dossier local où vivent les projets, les
sauvegardes, les thèmes et la session de travail. Il propose également l'accès
direct au dossier, à la **Corbeille**, aux **Sauvegardes**, à **Restaurer une
version** et au **Diagnostic** ; rien n'est envoyé ailleurs.

## Ce qui est retenu

Les deux réglages de la barre, les numéros de ligne, le thème et le mode
d'apparence sont enregistrés dans la **session de travail**, avec la
disposition des panneaux. Ils se retrouvent au prochain lancement, sans être
écrits dans le projet ni dans ses normes.
