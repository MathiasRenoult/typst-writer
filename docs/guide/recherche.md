# Rechercher et remplacer

`Ctrl+F` ouvre la barre de recherche (préremplie avec le texte sélectionné
s'il tient sur une ligne), `Ctrl+H` l'ouvre directement avec le champ de
remplacement, et `Échap` la referme depuis n'importe quel champ. La barre est
non bloquante : vous pouvez cliquer, déplacer le curseur et faire défiler
l'éditeur pendant qu'elle reste ouverte.

Dans une vue de rendu, `Ctrl+F` cherche dans le document PDF composé.

## Document ou projet

Le bouton **Doc / Projet** change la portée :

- **Doc** : liste les occurrences du texte ouvert avec leur ligne, leur
  colonne et un extrait. L'occurrence visitée est mise en valeur ; cliquer sur
  une ligne de la liste y saute aussitôt.
- **Projet** : parcourt tous les fichiers `.tw` et `.typ` du projet en tenant
  compte des **tampons modifiés non encore enregistrés**. Cliquer sur un
  résultat ouvre ou active le fichier à l'occurrence sans fermer la recherche. Le
  remplacement reste limité au document actif.

## Options et surlignage exact

Trois pilules à droite du motif gouvernent l'interprétation :

- **`Aa`** : respecter la casse ;
- **`Mot`** : ne retenir que les mots entiers (`\b…\b`) ;
- **`.*`** : interpréter le motif comme une expression régulière (`chapitre \d+`, `^# `…). Par défaut, la recherche est **littérale** : `.` ou `(` ne sont jamais interprétés comme métacaractères.

Le surlignage dans l'éditeur suit **exactement 1:1** les résultats et les
options choisies (`Aa`, `Mot`, `.*`), en distinguant l'occurrence courante des
autres.

## Navigation et remplacement

- `Entrée` dans le motif passe au **suivant** (`F3` / `Maj+F3` fonctionnent
  aussi barre fermée).
- `Entrée` dans le remplacement ou le bouton dédié remplace **l'occurrence
  courante** (les groupes regex `$1`, `$2`… sont rappelés).
- **Tout remplacer** demande d'abord confirmation avec le compte exact
  d'occurrences et modifie la plage en une seule étape annulable (`Ctrl+Z`).

Un motif régulier invalide s'affiche en rouge dans la barre sans rien effacer.
