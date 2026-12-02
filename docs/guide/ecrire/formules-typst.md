# Formules et Typst brut

## Formule en ligne

Entre dollars :

```text
Soit $x^2$ dans le texte.
```

Le contenu est du **math Typst**, mot pour mot. Une barre de dollars dans le
texte s'échappe : `\$`.

## Formule à part

Sur ses propres lignes :

```text
$$
x^2 + y^2 = z^2
$$
```

La formule à part est un bloc, pas un paragraphe de texte. Elle reste opaque
au balisage inline.

## Bloc Typst brut

Pour ce que la couche ne couvre pas, un bloc Typst est inséré tel quel :

````text
```typst
#figure(
  table(columns: 2, [a], [b]),
  caption: [Un tableau],
)
```
````

Le contenu va dans le document compilé, mot pour mot. Il ne compte pas comme
du texte rédigé dans le volume de mots.

## Voir aussi

- [Texte et mise en forme](texte.md)
- [Erreurs de compilation](diagnostic-compilation.md)
