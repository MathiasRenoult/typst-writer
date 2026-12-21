# Notes de bas de page

Avec `Ctrl+Maj+N` par défaut, saisissez le texte de la note, puis appuyez
sur `Entrée` pour poursuivre la phrase. `Échap` revient au document sans
insérer. Le [raccourci est modifiable](../parametres.md).

Une note libre s'écrit dans le fil du texte avec `^[contenu]` :

```text
Une distinction utile^[Voir la distinction de Jean 3.16.].
```

Le contenu reste écrit en clair dans le `.tw` ; l'éditeur replie simplement
la note en repère discret dès que le curseur la quitte, et le rendu la place en
bas de page.

## Une note riche

Le contenu d'une note est du texte inline ordinaire : gras, italique, code,
liens, citations et même une autre note.

```text
Un point^[Voir **Augustin**, *Confessions*, et @augustin2000[p. 12].].
```

Un appel bibliographique dans une note ne crée **pas** une note dans la note.
Sous un style de notes (Chicago notes), c'est la **notice** qui est composée à
sa place, suivie de la page après une virgule, telle que l'auteur l'a écrite :
la mise en page
bibliographique du style n'a pas d'emplacement de localisateur. Sous un style
auteur-date ou numérique (APA, IEEE), l'appel garde la forme du style —
`(Dupont, 2023, p. 45)` — et la page y est composée par le style lui-même.
C'est la classe du style chargé qui décide.

Une note peut aussi contenir une référence biblique :

```text
Le texte^[Comparer {{Jn 3.16}} et {{Rm 8.1}}.].
```

## Comptage et export

Les mots des notes sont comptés à part dans la barre d'état : ils
n'augmentent pas le volume du corps. À l'export DOCX, les notes restent de
vraies notes de bas de page : LibreOffice ne les lit pas dans le HTML
intermédiaire, alors l'export les y remet après coup. Voir
[Exporter](../exports.md).

## Voir aussi

- [Texte et mise en forme](texte.md)
- [Citations et références](citations.md)
- [Les notes dans les normes](../normes/notes.md)
- [La palette](../palette.md)
