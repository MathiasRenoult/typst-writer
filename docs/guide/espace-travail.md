# L'espace de travail

L'éditeur se divise en panneaux, chaque panneau porte des onglets, et le
même document peut s'ouvrir dans plusieurs vues. La disposition est
retrouvée au lancement.

## Choisir son atelier

Dans la barre, ouvrez le menu qui porte le nom de l’atelier actif. Au
clavier, utilisez les touches ci-dessous ou `Ctrl+K`, puis « atelier ».
Le choix est commun aux onglets et conservé au redémarrage. Il change
les outils, jamais le texte, les normes ni la vue de l’onglet.

| Touche par défaut | Atelier | À portée de main |
| --- | --- | --- |
| `F4` | Rédaction | Écrire sans panneau latéral, citer et poser une note |
| `F5` | Recherche | Bibliographie en tête, Bible, glossaire et personnes |
| `F6` | Relecture | Volume, sommaire, relecture orthographique, termes, personnes et recherche |
| `F7` | Organisation | Sommaire et projets |
| `F8` | Publication | Volume, sommaire, rendu et export PDF |
| `F9` | Classique | Tous les modules actifs, dans votre ordre habituel |

Les modules désactivés dans les normes restent masqués. L’atelier Classique
est le réglage initial. En rédaction, vous pouvez rouvrir le panneau complet
sans changer d’atelier. Sur une petite fenêtre, la barre se raccourcit :
`Ctrl+K` reste disponible. `F11` masque les barres, mais garde les formulaires.

**Exemple.** Rédigez avec `F4`, passez à `F5` pour vérifier une source,
puis à `F8` pour la publication. `Ctrl+E` affiche le rendu et revient au texte ;
`Ctrl+Maj+E` montre le code Typst généré. La [carte des raccourcis](raccourcis.md)
et les [paramètres](parametres.md) permettent de retrouver vos touches.

## Les panneaux

`Ctrl+Maj+D` scinde le panneau vers la droite, `Ctrl+Maj+H` vers le bas
(alias : `Ctrl+\` et `Ctrl+Maj+\`). `Ctrl+W` ferme l'onglet actif. Un panneau
vide montre une page d'accueil : **Créer**, **Ouvrir**, **Bibliothèque**.

## Les onglets

Chaque panneau a ses onglets. Un onglet peut être :

- **édition** : le texte `.tw`, point bleu ;
- **rendu** : le PDF composé, point vert ;
- **Typst** : le code généré, point orange.

Un clic sur un projet remplace l'onglet actif après sauvegarde ; `Maj+clic`
l'ouvre dans un nouvel onglet. Glisser un onglet le déplace d'un panneau à
l'autre, le détache ou divise le panneau cible. `Ctrl+Tab` passe à l'onglet
suivant, `Ctrl+Maj+Tab` au panneau suivant.

## La bibliothèque

Le bouton **Bibliothèque** ouvre la galerie plein écran. Les projets se voient
par couvertures, rangés sur des **étagères** que l'on crée librement, y
compris vides. Les flèches ↑ ↓ d'une étagère la déplacent ; **+ Nouveau
projet** y pose le projet à naître.

Un projet s'ouvre d'un clic. `Ctrl+clic` ajoute ou retire un document de la
sélection ; `Maj+clic` sélectionne la plage. La sélection donne accès aux
exports rapides : PDF, `.tw`, normes, Markdown et DOCX. Les exports vont dans
un dossier choisi, un fichier par document, et n'écrasent jamais un fichier
existant.

Chaque couverture est la **première page réelle** du projet, présentée au
format A4, même si le document est en Letter, A5 ou paysage. Les pages sont
mises en cache. Chaque projet peut aussi être **dupliqué** directement depuis
sa carte ou sa ligne. **Changer la miniature** accepte un PNG ou un JPG, le
recadre au centre au format A4 et le garde avec le projet.

## Le panneau de travail

À gauche :

- **Repères** : nom du document, volume, références, notices, glossaire ;
- le **Sommaire** en arborescence — il vient de la composition (titres, pages),
  et retombe automatiquement sur les titres vivants du document s'il n'y a pas
  encore d'aperçu ou en cas d'erreur de compilation : un document qui a des
  titres a toujours son sommaire à jour. Chaque titre
  mène à sa ligne dans l'éditeur (et à sa page dans l'aperçu quand elle est
  connue), les titres trop longs sont abrégés par des points de suspension, et
  un titre qui a des sous-titres porte une **flèche** à sa gauche : elle replie
  ou déplie toute la branche, sans rien changer à ce que fait le clic sur le
  titre lui-même. Les titres venus d'un autre fichier — la page de garde, par
  exemple — n'y figurent pas : ils n'ont pas de ligne à ouvrir dans le
  document ;
- les **Statistiques bibliques** ;
- la **bibliographie** ;
- le **glossaire** ;
- les autres projets.

Chaque section se replie — et **entièrement** : repliée, un module ne garde
que son titre, avec ses gestes et sa liste rangés avec le reste du corps. Le
sommaire replie aussi ses **branches**, une par une : fermer un chapitre cache
ses sous-titres jusqu'au chapitre suivant, et le repli suit le titre (son
niveau, son texte, son rang parmi ses homonymes), pas sa ligne — écrire un
paragraphe au-dessus ne rouvre donc pas la branche.

Les modules se **déplacent** : la poignée à droite de chaque titre se presse,
se glisse sur un autre titre, et s'y pose. L'ordre retenu est enregistré dans
la session de travail — il survit au redémarrage, et n'entre jamais dans le
document. Le bloc **Repères**, lui, reste en tête : c'est la réponse à « où
j'en suis ? », pas un module parmi d'autres.

Le panneau se masque par la commande **Afficher ou masquer le panneau**.

## Les barres

La **barre supérieure** porte à gauche le projet, les gestes rapides
(*Enregistrer*, *Annuler*, *Rétablir*, *Rechercher*), au centre les gestes
d'écriture (**Mise en forme**, **Bible** et **Insérer**), et à droite les
commandes, **Normes & Plugins** (`Ctrl+P`), le panneau de travail et
**Paramètres** (`Ctrl+,`). Les contrôles de la barre se règlent dans
[Paramètres](parametres.md) ; sur une fenêtre étroite, les actions masquées
restent accessibles dans le menu de débordement (`⋯`).

La **barre d'état** montre le projet courant, la norme associée (cliquable),
l'atelier actif, le badge **Lecture seule** cliquable pour retenter la prise du
verrou si le projet est verrouillé ailleurs, la position du curseur
(`Ligne · Col`), les diagnostics cliquables, le témoin d'enregistrement et le
compteur de mots personnalisable (y compris pour la sélection). Un message
flottant s'affiche également au-dessus des fenêtres modales si une erreur ou
confirmation survient.

## Voir aussi

- [Prise en main](prise-en-main.md)
- [La palette](palette.md)
- [Raccourcis](raccourcis.md)
