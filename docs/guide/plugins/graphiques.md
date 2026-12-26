# Graphiques

Le plugin Graphiques compose des graphiques à partir d'un petit CSV placé
dans le document. Il utilise le paquet Typst
[primaviz](https://typst.app/universe/package/primaviz), vendu avec
l'application et installé localement : aucun téléchargement au rendu.

## Syntaxe

Un graphique se déclare par une balise `{{ch …}}` suivie de ses données en
CSV :

```text
{{ch bar "Évolution" 10cm×6cm centre}}
Jan,10
Fév,20
Mar,15
```

Le premier mot est le type : `bar` (par défaut), `pie` (secteurs), `line`
(lignes), `scatter` (nuage de points), `box` (boîtes à moustaches), `area`
(aires) ou `lollipop`. Le titre, entre guillemets, est facultatif. La taille `largeur×hauteur` et le
placement — `centre`, `gauche`, `droite` ou `pleine` — le sont aussi.
`sans-legende` et `sans-valeurs` désactivent les deux options quand le type
les connaît.

La forme longue est également reconnue :

```text
{{ch type=pie titre="Répartition" sous-titre="2026" largeur=12cm hauteur=7cm placement=centre legende=true valeurs=true grille=true graduations=true points=true aire=false courbe=smooth donut=false anneau=40% horizontal=false}}
region,ventes
Nord,30
Sud,70
```

Les clés longues sont `type`, `titre`, `sous-titre`, `x-label`, `y-label`,
`largeur`, `hauteur`, `placement`, `legende`, `valeurs`, `grille`,
`graduations`, `points`, `aire`, `courbe`, `donut`, `anneau` et
`horizontal`. Une clé inconnue est ignorée par le lecteur ; une donnée
invalide laisse la balise du texte et la compilation dit pourquoi.

## Les données

Les colonnes dépendent du type :

| Type | Colonnes |
| --- | --- |
| `bar`, `pie`, `line`, `area`, `lollipop` | `étiquette,valeur` |
| `scatter` | `x,y` |
| `box` | `étiquette,min,q1,médiane,q3,max` |

Une ligne d'en-tête est reconnue et sautée. La virgule et le point-virgule
sont acceptés comme séparateurs, et les valeurs entre guillemets gardent
leurs virgules.

## Le graphique simple `{{gr}}`

Le graphique simple reste une construction distincte de `{{ch}}` : il
accepte un type, un titre et des lignes `label | valeur`.

```text
{{gr type=barre titre="Ventes"}}
Nord | 30
Sud | 70
```

Les types sont `barre`, `ligne` et `secteur`. Le graphique simple est
composé par primaviz, comme `{{ch}}` ; pour les options fines et le CSV
complet, utilisez `{{ch}}`.

## Le panneau

Le menu **Insérer → Graphique…** est le point d'entrée unique : type, titre,
taille, placement, légende, valeurs et un vrai champ CSV où coller plusieurs
lignes ou importer un fichier. Il n'y a pas d'aperçu séparé : le document
composé est la prévisualisation.

## Exemples

Un camembert simple :

```text
{{ch pie "Répartition"}}
Oui,60
Non,40
```

Des barres horizontales sans légende :

```text
{{ch bar "Classement" 12cm×6cm gauche sans-legende horizontal=true}}
A,30
B,20
C,10
```

Un nuage de points :

```text
{{ch scatter "Corrélation" x-label="X" y-label="Y"}}
1,2
2,4
3,3
```

Une boîte à moustaches :

```text
{{ch box "Distribution"}}
A,1,2,3,4,5
B,2,3,4,5,6
```

## Erreurs

Une balise sans données valides reste du texte. Un CSV fautif ne casse pas le
document : la compilation signale la ligne et la valeur. Vérifiez le rendu
dans le PDF, surtout pour les types `box` et `scatter`.

## Voir aussi

- [La palette](../palette.md)
- [Les normes des plugins](../normes/plugins.md)
- [Erreurs de compilation](../ecrire/diagnostic-compilation.md)
