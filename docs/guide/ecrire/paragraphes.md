# Paragraphes et pages

Une ligne du fichier est un paragraphe. Cette règle simple décide de la
structure du document : il n'y a pas de paragraphe qui continue sur la ligne
suivante, et une ligne vide est une intention explicite.

## Une ligne, un paragraphe

```text
Premier paragraphe.
Deuxième paragraphe.
```

Le rendu compose deux paragraphes distincts. Pour écrire une phrase longue,
on peut la laisser sur une seule ligne ; l'éditeur ne la coupe pas. Pour
créer un nouveau paragraphe, on appuie sur Entrée.

## Ligne vide, respiration

```text
Premier paragraphe.

Second paragraphe.
```

Une ligne vide entre deux paragraphes devient une `LigneVide` : c'est une
respiration volontaire, qui survit à l'aller-retour et se voit dans le PDF.
Elle ne compte pas comme un paragraphe vide dans le compteur de mots.

## Saut de page

Deux lignes vides entre deux paragraphes — donc trois sauts de ligne —
ouvrent une nouvelle page. La forme explicite et stable est `===`, seule sur
sa ligne :

```text
Premier paragraphe.

===

Second paragraphe.
```

`===` fonctionne partout : devant un titre, une liste, une citation ou une
image. C'est la forme que le sérialiseur écrit pour un saut de page, parce
qu'elle ne dépend pas du voisinage.

Trois lignes vides restent aussi un saut de page pour les documents plus
anciens. Autour d'un titre, d'une liste, d'une citation ou d'un tableau, une
ou deux lignes vides sont des séparateurs de blocs : elles ne doivent pas
devenir une page blanche par accident.

## Séparateur horizontal

Une ligne qui ne contient que `---` produit un séparateur horizontal. Ce
n'est ni une liste ni un titre : la ligne reste un bloc à part.

```text
Un paragraphe.

---

Un autre paragraphe.
```

## Commentaires

```text
// Ceci est un commentaire conservé dans le .tw, ignoré au rendu.
```

Un commentaire commence par `//` en début de ligne. Il est conservé dans le
fichier, mais ne paraît jamais dans le document composé.

## Échappement

Une barre oblique échappe le caractère qui suit :

```text
\{ une accolade littérale \}
\@ un arobase littéral
\* une étoile littérale
\; un point-virgule sans espace typographique
```

L'échappement est la porte de sortie universelle : ce qui est échappé reste
du texte, sans interprétation syntaxique ni typographique.

## Voir aussi

- [Texte et mise en forme](texte.md)
- [Titres et listes](titres-listes.md)
- [Erreurs de compilation](diagnostic-compilation.md)
