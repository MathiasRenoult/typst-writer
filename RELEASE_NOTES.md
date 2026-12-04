# Typst Writer 0.6.5

**Le sommaire qui mène quelque part.**

Cette version rassemble le travail des dernières semaines : un sommaire qui se
lit, se replie et mène au bon endroit — dans le texte comme dans le PDF —, un
panneau de travail qui se range comme on veut, un accueil de première
ouverture, et une bonne série de corrections de défilement et de performance.

## Le sommaire

- Les titres trop longs sont abrégés avec des points de suspension, selon la
  **largeur réelle du panneau** : élargissez le panneau, la coupe recule.
- Le **numéro de page** s'affiche à droite dès qu'une composition l'a donné. Il
  est compté comme le lecteur le compte (la première page est la page 1).
- Un clic mène à la ligne du titre dans l'éditeur. En vue rendu, il amène le
  **PDF** à la page du titre — le sommaire ne vous arrache plus à votre
  lecture en changeant de mode.
- Une **flèche** à gauche des titres qui ont des sous-titres replie ou déplie
  toute la branche : les sous-chapitres d'un chapitre se ferment d'un geste.
- Les rangées sont des boutons de leur hauteur : plus de zone de clic à côté de
  la ligne, plus de survol qui saute d'une entrée à l'autre.

## Lire et écrire

- Le **retour en édition** reprend le défilement exact, au pixel.
- Un saut vers un titre fait vraiment défiler la vue : un défaut de mesure
  faisait croire au widget que sa fenêtre montrait tout le document, si bien
  que tout défilement programmé se bornait à zéro.
- L'aperçu a de l'**élan** : le geste du pavé tactile continue sur sa lancée et
  s'arrête en douceur.
- La **coloration du langage** distingue les notes, les citations et les
  balises, avec des rôles de couleur réglables par thème.
- L'**accueil de première ouverture** pose les premiers mots, le titre et
  l'auteur une fois pour toutes.

## Citations, notes et bibliographie

- Une citation placée dans une note est composée par une **copie du style CSL**
  dont la bibliographie prend la forme de la citation : le localisateur est
  étiqueté par le style (« p. 45 »), jamais ajouté par l'application.
- Les **notes de bas de page** se règlent : numérotation, relance par page,
  taille, interligne, séparateur, espace avant, retrait.
- La bibliographie peut ne lister que les notices citées.

## Fichiers et sauvegardes

- Un projet tient dans **un seul fichier `.tw`**, réécrit à la sauvegarde.
- Les sauvegardes sont gardées par paliers : vingt récentes, une par heure sur
  vingt-quatre heures, une par jour sur trente jours.
- La **restauration** montre la comparaison avec le texte en cours avant de
  remplacer quoi que ce soit.

## Exports et recherche

- **Markdown standard** : notes en `[^1]`, appels `[@clé, p. 45]`.
- **DOCX** : de vraies notes de bas de page, plus un simple renvoi entre
  crochets.
- La recherche liste les occurrences du document et le remplacement total est
  compté puis annulable d'un seul geste.

## Performance

- La bibliothèque de projets ne rame plus : l'empreinte d'une couverture se
  calcule une fois, à son arrivée, au lieu d'être recalculée à chaque message.
- Plus aucune analyse de document dans les chemins du tic de rendu.

## Installation

Cette version est publiée **sans paquet binaire** : elle se construit depuis
les sources.

```sh
git clone https://github.com/MathiasRenoult/typst-writer.git
cd typst-writer
cargo build --release
./target/release/typst-writer
```

Rust stable récent et les dépendances système de Typst sont nécessaires ; voir
`docs/guide/installation-linux.md`.

## Limites connues

- Le repli des branches du sommaire n'est pas conservé d'une session à
  l'autre.
- La coupe des titres s'appuie sur une largeur moyenne de caractère : un titre
  aux glyphes très larges peut encore déborder.
- Dans un DOCX exporté, une citation placée **dans une note** reste brute
  (`@dupont2023[p. 45]`) : les notes sont réelles, leur contenu citation n'est
  pas encore composé.
