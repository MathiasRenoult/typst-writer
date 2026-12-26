# Les plugins dans les normes

Le panneau des plugins est une seconde vue de la fenêtre des normes. Ses
valeurs font partie du **fichier de normes** du document : elles suivent le
projet quand on l'ouvre. Il s'ouvre par le bouton **Plugins** du panneau des
normes, ou par **Normes** pour revenir.

## Les onglets

| Onglet | Ce qu'il règle | Documentation |
| --- | --- | --- |
| Bibliographie | style des citations et de la liste, critères de la liste, `.csl`, styles Zotero | [Bibliographie](../plugins/bibliographie.md) |
| Biblique | traduction, ordre, formes, chiffres, séparateurs, gabarit, index | [Références bibliques](../plugins/references-bibliques.md) |
| Glossaire | renvoi vers le panneau des termes | [Glossaire](../plugins/glossaire.md) |
| Graphiques | renvoi vers la fenêtre d'insertion | [Graphiques](../plugins/graphiques.md) |
| Personnes | registre, formes, dates, index | [Personnes](../plugins/personnes.md) |
| Encadrés | tons et mesures des encadrés | [Encadrés](../plugins/callouts.md) |

Chaque onglet de **Plugins** porte son interrupteur d'activation directement
dans son en-tête : bibliographie, glossaire, graphiques, références bibliques,
encadrés et personnes. Un plugin désactivé retire ses boutons et ses sections
de l'interface.

## Appliquer et écraser

Quand un réglage de plugin a été modifié et que le document porte un modèle de
normes, la barre supérieure partagée propose **Écraser « … »** (avec
confirmation) : le modèle de normes reçoit la nouvelle version. **Appliquer**
reste le geste qui écrit `mise-en-page.toml` dans le document.

## Voir aussi

- [Les plugins](../plugins/index.md)
- [Fichiers de normes](fichiers.md)
- [Les normes](../normes.md)
