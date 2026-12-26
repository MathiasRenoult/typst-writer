# Les normes

La fenêtre **Normes & Plugins** — `Ctrl+P`, ou le bouton dédié de la barre —
porte les réglages de mise en page du document et de ses plugins. Ce qu'elle
montre est une **copie de travail** (onglet **Métadonnées** compris) : seul
**Appliquer** écrit dans le projet, et les valeurs fautives sont dites champ
par champ avant toute écriture.

Les plugins s'activent ou se désactivent directement dans l'en-tête de chaque
onglet de la vue **Plugins**. Les paramètres propres à un plugin — style
bibliographique, références bibliques, glossaire, graphiques, encadrés,
personnes — appartiennent au **même fichier de normes** :
`mise-en-page.toml` les emporte avec lui. Quand un document est ouvert,
l'interface, l'éditeur et les plugins prennent sa mise en page et son
paramétrage.

La fenêtre unifiée **Normes & Plugins** (`Ctrl+P` ou le bouton dédié de la
barre) garde toujours un modèle chargé et affiche en haut :

- une bascule directe **Normes / Plugins** ;
- un sélecteur compact de norme avec indicateur de modification et bouton de
  mise à jour ;
- un champ de recherche en direct permettant de filtrer ou sauter immédiatement
  vers n'importe quel réglage ou onglet.

Dans la barre d'état, le libellé affiche le nom lisible de la norme associée
(`Norme : …`, ou `Norme : Standard (non enregistrée)` avant le premier enregistrement).

## Les onglets

| Onglet | Ce qu'il règle | Page |
| --- | --- | --- |
| Métadonnées | titre du document, variables, profils (copie de travail) | [Métadonnées](normes/metadonnees.md) |
| Page | papier, orientation, marges | [Page](normes/page.md) |
| Texte | police, taille, interligne, paragraphes, listes | [Texte](normes/texte.md) |
| Citations | apparence des blocs `>` | [Citations](normes/citations.md) |
| Notes | repère, relance, texte et filet des notes de bas de page | [Notes](normes/notes.md) |
| Titres | numérotation, styles et espacements par niveau | [Titres](normes/titres.md) |
| Figures et dates | légendes, numérotation, dates | [Figures et dates](normes/figures-dates.md) |
| En-tête et pied | trois places, variables, numéros | [En-tête et pied](normes/en-tete-pied.md) |
| Typographie | espaces, guillemets, langue | [Typographie](normes/typographie.md) |
| Couleurs et décor | couleurs et mesures du décor | [Couleurs et décor](normes/couleurs-decor.md) |
| Fichiers… | modèles de normes `.toml` | [Fichiers de normes](normes/fichiers.md) |

## Les modèles de normes

Les modèles de normes permettent de charger, importer, exporter et supprimer des
fichiers `.toml`. Un modèle importé reste disponible dans l'application et est
proposé à la création d'un projet comme les modèles livrés. Voir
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
