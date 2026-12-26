# Personnes citées

Le plugin des personnes tient le **registre des personnes** d'un projet et
compose leur **index nominum**. Il ne devine jamais un nom dans la prose :
une personne n'entre dans l'index que lorsqu'elle est nommée par une balise
explicite.

## Le registre

Les personnes vivent dans `personnes.toml`, à la racine du projet :

```toml
[[entrees]]
cle = "augustin"
nom = "Augustin d'Hippone"
nom_simple = "Augustin"
alias = "Saint Augustin"
tri = "Augustin"
naissance = "354"
mort = "430"
qualite = "évêque d'Hippone"
variantes = ["saint Augustin"]
image = "images/personnes/augustin.jpg"

[[entrees]]
cle = "aquin"
nom = "Thomas d'Aquin"
nom_simple = "Thomas"
alias = "le Docteur angélique"
tri = "Aquin"
naissance = "1225"
mort = "1274"
qualite = "théologien dominicain"
```

- `cle` est l'identifiant stable appelé par le texte ; il ne change pas
  quand le nom affiché change ;
- `nom` est le nom complet ;
- `nom_simple` est la forme de reprise ; sans elle, le nom complet sert de
  repli ;
- `alias` est le nom de plume ou la forme d'usage ; sans lui, le nom simple
  sert de repli ;
- `tri` choisit la place alphabétique — `Aquin` classe Thomas d'Aquin à A ;
- `naissance` et `mort` sont les bornes des dates ; `dates` reste lu comme
  texte libre de repli ;
- `qualite` est facultative ;
- `variantes` sert seulement à la recherche dans la fenêtre du registre ;
  aucune variante n'est reconnue automatiquement dans le texte ;
- `image` (facultative) associe un portrait à la fiche : chemin relatif dans
  le projet (`images/personnes/…`, choisi par fichier) ou lien internet
  (`https://…`). Le catalogue livré fournit des liens Wikipédia ; l'image
  n'est téléchargée dans `images/personnes/` que lorsqu'elle est explicitement
  appelée dans un document via `|image`.

Le fichier est écrit de façon atomique. Un fichier illisible n'est jamais
remplacé par un registre vide : l'application refuse la sauvegarde et le dit.

## Écrire une mention

```text
{{p augustin}}                         règles des normes : Augustin
{{p augustin|simple}}                  nom simple : Augustin
{{p augustin|complet}}                 nom complet : Augustin d'Hippone
{{p augustin|alias}}                   alias : Saint Augustin
{{p augustin|nom+dates}}               Augustin d'Hippone (354-430)
{{p augustin|simple+naissance+mort}}   Augustin 354 430
{{p augustin|auto}}                    règles du plugin
{{p augustin|image}}                   insère l'image de la fiche
{{p augustin|image largeur=5cm}}       image dimensionnée (ou legende=…)
{{p aquin|Thomas}}                     forme libre
```

La balise ne retient que la **clé**. Le nom affiché reste dans le registre et
peut être corrigé sans réécrire les mentions. Sans expression après `|`, les
règles de première mention et de reprise des normes s'appliquent ; leurs
valeurs par défaut sont le nom simple, et une norme peut demander le nom
complet à la première mention.

Une expression peut être :

- une forme nommée : `complet`, `simple` ou `alias` — le nom seul, sans dates ;
- une liste de champs séparés par `+`, `,` ou `;` : `nom`/`nom_complet`,
  `simple`/`nom_simple`, `alias`, `naissance`, `mort`, `dates`, `qualite` ;
- `auto` : la même règle que la balise nue, écrite explicitement ;
- `image` : insère le portrait associé à la fiche (avec options facultatives
  `largeur=…`, `hauteur=…`, `legende="…"`) ; si la fiche pointe vers un lien
  internet, l'image est automatiquement téléchargée et ajoutée sous
  `images/personnes/` lors de cet appel explicite (sans consommer la première
  mention nominative dans le texte) ;
- tout autre texte : une forme libre, conservée telle quelle.

Dans une liste de champs, `dates` ajoute les dates formatées entre parenthèses
(`nom+dates`), tandis que `naissance` et `mort` ajoutent les valeurs brutes.
Un champ absent du registre ne produit rien.

## Poser l'index

```text
{{ip}}
```

L'index se recalcule à chaque rendu :

- les entrées sont classées selon `tri`, puis selon la clé ;
- le nom de l'index suit la forme choisie (complet, simple ou alias) ;
- les initiales peuvent faire des sections (`A`, `B`…) ;
- les pages sont demandées à Typst, ce qui donne `p. 12, 18` et `12n` pour
  une mention dans une note ;
- sans pages, l'index affiche le nombre de mentions ;
- les dates suivent la forme choisie et la qualité se montre ou se cache.

## Gérer le registre

Taper `{{p ` directement dans l'éditeur ouvre aussi l'**autocomplétion en ligne**
sur le registre du projet et les **2 000 fiches** du catalogue livré : `↑` / `↓`
parcourent les suggestions, `Tab` ou `Entrée` insère la clé et ajoute la fiche au
projet si nécessaire.

La fenêtre **Personnes citées** s'ouvre par la commande « Ouvrir les
personnes citées » de la palette (`Ctrl+K` ou `/`), par la section du panneau
de travail ou par l'onglet **Personnes** du panneau des plugins. Elle permet
de chercher, créer, modifier et supprimer une entrée, puis d'insérer
`{{p clé}}` ou l'index au curseur.

Le raccourci de la balise « personne » ouvre le **panneau d'insertion** : un
champ de recherche filtre le registre, la fiche choisie remplit tous ses
champs, et la balise insérée ne contient que la clé.

## Où chercher

Le sélecteur **Chercher dans** du panneau d'insertion choisit l'étendue de la
recherche, du plus proche au plus large :

- **Ce document** — les personnes déjà citées par le texte ouvert. C'est la
  liste des balises `{{p …}}` présentes, dans l'ordre d'apparition ; une clé
  absente du registre s'y montre sous sa clé, sans nom inventé ;
- **Application** — la liste livrée avec l'application : le catalogue de 2 000
  personnes (pères de l'Église, théologiens, philosophes, écrivains, monarques,
  ecclésiastiques, figures politiques, scientifiques…), puis les fiches ajoutées
  au registre de l'application (`personnes.toml` à la racine des données) ;
- **Tous les projets** — l'union des registres de tous les projets ouverts par
  l'application, fusionnés par clé.

Le catalogue part avec le binaire : il ne demande ni réseau ni dossier de
données, et il ne cite personne tout seul. Choisir une de ses fiches puis
l'insérer écrit d'abord cette personne dans `personnes.toml` du projet, puis
pose la balise : la mention se résout donc toujours, même si la fiche venait
d'ailleurs. Un clic droit sur une
balise `{{p …}}` rouvre ce panneau avec la clé et l'expression déjà remplie ;
valider remplace la balise au lieu d'en ajouter une seconde.

## Les réglages

L'onglet **Personnes** du panneau des plugins règle le registre et l'index
dans le fichier de normes :

- les formes du nom pour les balises sans expression (et `auto`) : première
  mention, reprises et index (complet, simple ou alias) ;
- la forme des dates de `auto` (naissance et mort, naissance, mort ou texte
  libre) et leur affichage à la première mention seulement ;
- montrer les pages ;
- grouper sous l'initiale ;
- afficher les dates et la qualité ;
- une à quatre colonnes.

Une clé inconnue n'est jamais effacée : la mention reste visible sous sa
forme de secours, et l'index la montre avec sa clé. Corriger le registre
suffit ensuite à lui rendre son nom.

## Exemple typique

1. Créer la fiche `augustin` dans la fenêtre Personnes.
2. Écrire `{{p augustin}}` à la première mention, puis `{{p augustin|simple}}`
   aux reprises si les normes ne le font pas.
3. Écrire `{{ip}}` à l'endroit de l'index.
4. Régler les formes et les colonnes dans **Plugins → Personnes**.
5. Vérifier l'index et les pages dans le PDF.

## Voir aussi

- [La palette](../palette.md)
- [Les normes des plugins](../normes/plugins.md)
- [Les fichiers](../fichiers.md)
