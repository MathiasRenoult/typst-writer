# Les normes

La fenêtre des normes — `Ctrl+P`, ou le bouton de la barre — porte les
réglages de mise en page du document. Ce qu'elle montre est une **copie de
travail** : seul **Appliquer** écrit dans le projet, et les valeurs fautives
sont dites champ par champ avant toute écriture.

Les normes activent ou désactivent les add-ons. Les paramètres propres à un
plugin — style bibliographique, références bibliques, glossaire, graphiques,
callouts, personnes — se règlent dans le panneau des plugins, mais ils
appartiennent au **même fichier de normes** : `mise-en-page.toml` les emporte
avec lui. Quand un document est ouvert, l'interface, l'éditeur et les plugins
prennent sa mise en page et son paramétrage.

Le nom du fichier est affiché dans la barre d'état, sous le nom du document :
`Norme : mise-en-page.toml`. Quand une norme de la bibliothèque a été
appliquée, son nom est retenu dans `norme.txt` à côté du document et il suit
même après une retouche : `Norme : mise-en-page.toml · Thèse`. Un document
antérieur, sans ce fichier, est reconnu par la comparaison exacte de ses
réglages avec la bibliothèque. Une norme personnalisée n'affiche que le
fichier ; une norme absente est dite `(absente)`.

## Les onglets

| Onglet | Ce qu'il règle | Page |
| --- | --- | --- |
| Métadonnées | quick parts, profils, valeurs du document | [Métadonnées](normes/metadonnees.md) |
| Page | papier, orientation, marges | [Page](normes/page.md) |
| Texte | police, taille, interligne, paragraphes, listes | [Texte](normes/texte.md) |
| Citations | apparence des blocs `>` | [Citations](normes/citations.md) |
| Notes | repère, relance, texte et filet des notes de bas de page | [Notes](normes/notes.md) |
| Titres | numérotation, styles et espacements par niveau | [Titres](normes/titres.md) |
| Figures et dates | légendes, numérotation, dates | [Figures et dates](normes/figures-dates.md) |
| En-tête et pied | trois places, quick parts, numéros | [En-tête et pied](normes/en-tete-pied.md) |
| Typographie | espaces, guillemets, langue | [Typographie](normes/typographie.md) |
| Couleurs et décor | couleurs et mesures du décor | [Couleurs et décor](normes/couleurs-decor.md) |
| Add-ons | activation des plugins | [Plugins](normes/plugins.md) |

Le bouton **Fichiers…** ouvre la bibliothèque des normes ; le bouton
**Plugins** bascule vers la seconde vue de la même fenêtre. La copie de
travail reste la même pendant la bascule.

## Les fichiers de normes

La bibliothèque interne charge, importe, exporte et supprime des fichiers
`.toml`. Une norme importée reste une norme interne et est proposée à la
création d'un projet comme les normes livrées. Voir
[Fichiers de normes](normes/fichiers.md).

## Le principe

La source dit l'intention ; les normes disent la mesure. Un `{{callout note}}`
ne porte ni couleur ni épaisseur : il les trouve dans le décor du document.
Changer une valeur dans les normes change le document entier, sans toucher à
une ligne de `document.tw`.

## Voir aussi

- [Écrire](ecrire.md)
- [Les plugins](plugins/index.md)
- [La palette](palette.md)
