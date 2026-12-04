# Rechercher et remplacer

`Ctrl+F` ouvre la barre de recherche ; `Échap` la ferme. Dans une vue de
rendu, `Ctrl+F` cherche dans le document composé — voir la section « Lire
l'aperçu » du guide Écrire — et la barre de l'éditeur garde son rôle pour
la source.

## Document ou projet

Dans la barre de l'éditeur, le bouton **Document / Projet** change la portée.
En mode **Document**, la barre liste les occurrences du texte ouvert : leur
ligne, leur colonne et l'extrait de la ligne ; l'occurrence visitée se lit en
couleur d'accent, et un clic va à l'une d'elles. Au-delà de dix, la barre dit
« … et N autres ».

En mode **Projet**, la recherche parcourt tous les fichiers `.tw` et `.typ` du
projet, affiche le chemin, la ligne et un extrait, et un clic ouvre le fichier
à l'occurrence. Le remplacement reste limité au document courant : une
correction globale n'écrit jamais dans un fichier qu'on n'a pas sous les yeux.

## Deux modes : littéral ou expression régulière

Le bouton `Aa` / `.*` à gauche du motif bascule entre les deux modes :

- **Littéral** (`Aa`) : le motif est pris au pied de la lettre. Un point,
  un dollar, une parenthèse n'ont aucun sens spécial.
- **Expression régulière** (`.*`) : le motif est une regex —
  `chapitre \d+`, `^# `, `\bthéologie\b`.

La barre compte les occurrences trouvées. La mise en évidence dans l'éditeur
utilise un mécanisme distinct et peut ne pas correspondre au motif,
notamment en mode regex : vérifiez la sélection courante.

## Les champs

Les deux champs — le motif et le remplacement — sont conduits au clavier :

- `Entrée` dans le motif cherche le **suivant** ;
- `Entrée` dans le remplacement **remplace l'occurrence courante** ;
- `F3` et `Maj+F3` vont au suivant et au précédent, même la barre fermée
  — `F3` la rouvre au besoin.

Le compte — `3/17` — suit ce qu'on visite.

## Le remplacement rappelle ses groupes

En mode regex, un motif peut **capturer** : `(\w+)@(\w+)` prend deux
groupes. Le remplacement les rappelle au dollar : `$1-$2`. Tout se fait
du dernier au premier — **Tout remplacer** ne décale jamais les
occurrences restantes.

**Tout remplacer** demande d'abord son mot : la question dit combien
d'occurrences le geste touche, et rien ne bouge avant la réponse. Le
remplacement entier est une seule annulation — `Ctrl+Z` remet le texte
d'avant, quel que soit le nombre d'occurrences.

Un motif fautif se dit dans la barre, en rouge, sans jamais effacer ce
qui est cherché.
