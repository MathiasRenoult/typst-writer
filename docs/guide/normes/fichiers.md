# Fichiers de normes

L'onglet **Fichiers de normes** — bouton **Fichiers…** — gère la
bibliothèque interne de normes. Une norme est un fichier `.toml` qui contient
la mise en page et les paramètres des plugins.

## Les gestes

| Geste | Effet |
| --- | --- |
| **Charger** | met le fichier dans la fenêtre des normes, sans toucher au document |
| **Appliquer au document** | écrit `mise-en-page.toml`, le gabarit Typst et met à jour les plugins |
| **Importer un fichier…** | ajoute un `.toml` à la bibliothèque ; le nom du fichier devient le nom de la norme, suffixé s'il est déjà pris |
| **Exporter** | écrit une copie `.toml` sans écraser un fichier existant |
| **Supprimer** | retire l'entrée de la bibliothèque après confirmation |

Une norme importée reste une **norme interne** : elle est proposée à la
création d'un projet comme les normes livrées. Le nom de la copie et le
bouton d'enregistrement créent une nouvelle entrée à partir des réglages
courants.

Quand une norme est appliquée au document, son nom est retenu dans
`norme.txt`, à côté de `mise-en-page.toml`. Le panneau présente donc toujours
ce fichier comme la norme du document, même après une retouche des marges ou
d'un autre réglage : il affiche alors « Modification de … ». Appliquer des
normes personnalisées sans nom retire l'association. Supprimer une norme de
la bibliothèque retire aussi l'association du document qui la portait, sans
toucher à ses réglages déjà écrits.

## Les champs numériques

Les champs numériques se règlent à la **molette** ou aux **flèches** ▲▼. La
valeur garde son unité : `11pt` devient `12pt`, `2cm` devient `3cm`. Une
mesure Typst est acceptée partout : `2cm`, `1in`, `24pt`, `0.65em`.

## Voir aussi

- [Les normes](../normes.md)
- [Page](page.md)
- [Plugins](plugins.md)
