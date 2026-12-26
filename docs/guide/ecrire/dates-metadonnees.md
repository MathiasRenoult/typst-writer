# Dates et métadonnées

## Dates

Une date se déclare dans le texte ; l'application la compose selon les
normes du document :

```text
{{d 1789.07.14}}
{{d 1789.07.14 "dddd d MMMM yyyy"}}
{{d XIXs}}
{{d XIXs?}}
{{d -IVs?}}
{{d aujourd'hui}}
{{d maintenant}}
```

- `1789.07.14` est une date pleine ; le format entre guillemets est
  facultatif.
- `XIXs` désigne le siècle, `XIXs?` le siècle avec la marque du doute.
- `-IVs?` désigne un siècle avant J.-C.
- `aujourd'hui` et `maintenant` sont évalués au moment de la composition,
  pas à chaque frappe.

Le format par défaut, la langue, les mots « siècle » et « millénaire », les
formes « ap. J.-C. » et « av. J.-C. » se règlent dans
**Normes → Figures et dates**. `SOURCE_DATE_EPOCH` fixe l'horloge pour une
composition reproductible.

## Métadonnées

Une métadonnée du projet s'appelle par `{{m clé}}` :

```text
{{m auteur}}
{{m directeur}}
{{m université}}
```

La clé est le nom de la variable. Les valeurs vivent dans
`metadonnees.toml`, à la racine du projet ; l'onglet **Métadonnées** de
**Normes & Plugins** les édite (en copie de travail : **Appliquer** écrit les
modifications), et la palette les propose aussi sous « Métadonnée · clé ».
Les métadonnées peuvent alimenter la page de titre et les en-têtes/pieds.

L'onglet **Métadonnées** permet de :

- ajouter, modifier et supprimer des paires clé → valeur ;
- enregistrer et activer des **profils** (par exemple « mémoire » et
  « thèse ») ;
- remplacer les balises `{{m clé}}` du texte par leurs valeurs ;
- retrouver les variables dans l'en-tête et le pied.

Une clé de métadonnée ne peut pas reprendre un nom de balise réservé
(`c`, `d`, `g`, `b`, `p`, `m`, `t`, etc.). Une valeur vide n'est pas
affichée.

## Voir aussi

- [Normes — figures et dates](../normes/figures-dates.md)
- [Normes — métadonnées](../normes/metadonnees.md)
- [Pages de garde et placement](pages-garde-placement.md)
