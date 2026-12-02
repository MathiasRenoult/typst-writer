# Erreurs de compilation

Le document composé est la vérité : une erreur de syntaxe ou de Typst ne doit
jamais être masquée par un aperçu incomplet.

## Où lire les erreurs

- la **barre d'état** indique le nombre de diagnostics ;
- le panneau gauche les liste sous **n erreur(s) de compilation** ;
- le panneau de rendu garde sa propre liste détaillée quand il est ouvert ;
- un clic sur une ligne place le curseur à la ligne et à la colonne
  signalées.

Les erreurs de composition sont aussi visibles dans l'aperçu, au-dessus du
document — jamais écrites dans la page composée.

## Ce qui reste du texte

Une balise inconnue ou incomplète reste du texte. Une ancienne graphie
`{…}` n'est plus interprétée : elle ne devient ni un bloc, ni une couleur,
ni une balise silencieuse. Si une balise canonique est incomplète, elle reste
visible dans le document et le diagnostic dit ce qui manque.

## Corriger

1. Lisez le message et la ligne signalée.
2. Cliquez sur le diagnostic pour y aller.
3. Corrigez la source ; la compilation suivante repart automatiquement.
4. Si le message vient d'un bloc Typst brut, vérifiez le Typst lui-même :
   l'application ne réécrit jamais ce bloc.

## Voir aussi

- [L'aperçu](../apercu.md)
- [Les fichiers](../fichiers.md)
- [Le langage](../ecrire.md)
