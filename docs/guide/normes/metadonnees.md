# Métadonnées

L'onglet **Métadonnées** contient les **quick parts** du projet : ce que
l'auteur veut, dans son ordre. Une quick part est une paire clé → valeur,
appelée dans le texte par `{{m clé}}` ou insérée dans un en-tête/pied.

## Les gestes

| Geste | Effet |
| --- | --- |
| **Titre du document** | règle directement le titre utilisé sur la page de titre et les en-têtes |
| **Ajouter une ligne** | ajoute une paire clé/valeur |
| champ **clé** | le nom de la quick part : `auteur`, `directeur`, `université`… |
| champ **valeur** | la valeur affichée |
| **×** | supprime la ligne |
| **Profil** | active un profil nommé |
| **Enregistrer** | range les valeurs courantes sous le nom du profil |
| **Remplacer les balises du texte par leurs valeurs** | remplace les `{clé}` du texte par les valeurs |

## Profils

Un profil est un jeu de valeurs nommé — par exemple « mémoire » et
« thèse ». Le profil actif donne ses valeurs aux balises et aux quick parts.
Changer de profil ne touche pas au document tant que la fenêtre n'est pas
appliquée.

## Où vivent les valeurs

Les métadonnées vivent dans `metadonnees.toml`, à la racine du projet. Elles
ne sont pas dans `mise-en-page.toml` et ne sont donc pas écrasées par une
norme. Les clés réservées aux balises (`c`, `d`, `g`, `b`, `p`, `m`, `t`,
etc.) ne peuvent pas être utilisées comme clés de métadonnée.

## Exemple

```text
auteur       : Augustin
directeur    : Jean Dupont
université   : Institut catholique
```

Dans le texte :

```text
{{m auteur}}
{{m directeur}}
```

Dans un pied de page : `{auteur} — p. {page}`.

## Voir aussi

- [Dates et métadonnées](../ecrire/dates-metadonnees.md)
- [En-tête et pied](en-tete-pied.md)
- [Les normes](../normes.md)
