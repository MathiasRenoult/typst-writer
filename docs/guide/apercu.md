# L'aperçu

Le panneau de rendu est un lecteur du PDF exporté. Il montre le document
composé par le vrai moteur Typst, pas une approximation de l'éditeur.

## Lire et naviguer

Les pages sont centrées dans la largeur disponible. L'aperçu précharge une
bande de la page voisine pour qu'un défilement rapide ne montre pas de page
blanche. `Ctrl+=` / `Ctrl+-` règlent le zoom, `Ctrl+0` ajuste à la largeur,
`Ctrl+molette` zoome aussi. Un pied de page discret indique la page courante
et le nombre total de pages.

Les liens du document sont actifs : un lien interne amène à la page visée, un
lien externe ouvre l'adresse avec l'outil du système.

## Sélection

Un simple clic ne sélectionne rien : la sélection naît du **clic suivi d'un
mouvement**. Un double-clic sélectionne le mot, un triple-clic la ligne.
`Ctrl+C` copie la sélection ; `Maj+clic` l'étend depuis son point de départ.

## Rechercher dans le rendu

Dans une vue de rendu, `Ctrl+F` cherche dans le **document composé** —
titres, notes et bibliographie compris — et non dans la source. La barre
compte les occurrences, `F3` et `Maj+F3` passent au résultat suivant ou
précédent, et les résultats sont surlignés dans la page. `Échap` ferme la
recherche. Dans l'éditeur, `Ctrl+F` garde son sens habituel.

## Erreurs

Les erreurs de compilation occupent toute la largeur du panneau, au-dessus du
document ; aucun message de compilation n'est écrit dans la page. Un clic sur
un diagnostic place le curseur à la ligne et à la colonne signalées. Voir
[Erreurs de compilation](ecrire/diagnostic-compilation.md).

Le défilement a de l'**élan** : quand le geste s'achève sur le pavé tactile,
la page continue de glisser, de moins en moins vite, puis s'arrête — au lieu
de se figer au dernier événement. L'élan naît d'une rafale de mouvements
rapprochés : une molette tournée à la main, un saut de page ou un changement
de zoom ne le déclenchent pas, et le bord du document l'arrête net.

## Revenir au même endroit

Changer de mode ne renvoie jamais au début : chaque vue retrouve **exactement**
le défilement qu'elle avait — au pixel près, dans les deux sens, y compris
entre l'édition et le rendu. Aucune traduction page → ligne ne s'interpose :
une page ne désigne qu'un titre, et un titre qu'une ligne, ce qui n'est jamais
l'endroit qu'on avait sous les yeux. Les deux ancres vivent dans la vue, pas
dans le fichier ; la reprise est appliquée au premier affichage de la vue
reconstruite, jamais avant sa mise en page.

## Voir aussi

- [L'espace de travail](espace-travail.md)
- [Exporter](exports.md)
- [Prise en main](prise-en-main.md)
