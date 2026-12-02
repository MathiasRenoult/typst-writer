# Notes de bas de page

Une note libre s'écrit dans le fil du texte avec `^[contenu]` :

```text
Une distinction utile^[Voir la distinction de Jean 3.16.].
```

Le contenu reste dans le `.tw` ; le rendu le place en bas de page et ajoute
le numéro. L'éditeur ne remplace jamais la note par un glyphe.

## Une note riche

Le contenu d'une note est du texte inline ordinaire : gras, italique, code,
liens, citations et même une autre note.

```text
Un point^[Voir **Augustin**, *Confessions*, et @augustin2000[p. 12].].
```

Une note peut aussi contenir une référence biblique :

```text
Le texte^[Comparer {{Jn 3.16}} et {{Rm 8.1}}.].
```

## Comptage et export

Les mots des notes sont comptés à part dans la barre d'état : ils
n'augmentent pas le volume du corps. À l'export DOCX, les notes deviennent du
texte `[note: …]`, car la conversion par LibreOffice ne préserve pas les notes
de bas de page ; une confirmation le rappelle avant l'export. Voir
[Exporter](../exports.md).

## Voir aussi

- [Texte et mise en forme](texte.md)
- [Citations et références](citations.md)
- [La palette](../palette.md)
