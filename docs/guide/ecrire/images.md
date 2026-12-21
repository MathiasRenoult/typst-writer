# Images et figures

```text
![La légende de la planche](figs/planche.png)
![](planche.png)
```

Une image avec légende compose une **figure numérotée** ; sans légende, c'est
l'image seule. Le chemin est relatif au projet.

## Légende et description

L'alt et la légende peuvent se séparer par une barre :

```text
![description](figs/planche.png | La vraie légende)
```

C'est la légende après la barre qui paraît dans la figure numérotée. Sans
barre, l'alt sert de légende. Une image sans légende n'est pas une figure
numérotée ; elle reste une image, avec une ancre de page disponible.

## Import et doublons

Lorsqu'une image extérieure est importée depuis l'application — par le menu
**Insérer → Image…** ou par **glisser-déposer** du fichier (`.png`, `.jpg`,
`.jpeg`, `.gif`, `.svg`, `.webp`) sur la fenêtre — elle est copiée dans
`images/`. Si un fichier porte déjà ce nom, la copie reçoit un suffixe
(`figure-2.png`, par exemple) plutôt que de remplacer l'image existante. Le
chemin écrit dans le document suit le nom réel.

## Numérotation et renvois

Le libellé, le style et la numérotation des figures se règlent dans
**Normes → Figures et dates**. Une figure avec légende reçoit une ancre
stable et peut être citée :

```text
[[figure-planche|"figure"]]
[[figure-planche|la planche]]
```

Voir [Liens et renvois](liens.md) et
[Normes — figures et dates](../normes/figures-dates.md).

## Voir aussi

- [Tableaux](tableaux.md)
- [La palette](../palette.md)
