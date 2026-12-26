# Encadrés (callouts)

Un encadré met en valeur une citation sans la recopier. La balise se pose devant le
bloc de citation :

```text
{{callout note "À retenir"}}
> Une distinction utile pour la suite.
```

Le premier mot après `callout` est le ton : `citation` (neutre), `note`,
`important`, `attention` ou `astuce`. Le titre, entre guillemets, est
facultatif ; sans lui, le cadre garde sa couleur mais n'a pas de bande de
titre.

## Forme sur une ligne

Un encadré peut aussi porter son contenu dans la balise :

```text
{{e type=note titre="À retenir"|Une distinction utile.}}
```

`type` choisit le ton, `titre` le titre, et le texte après la barre est le
contenu. C'est la forme utilisée par le bouton **Insérer un callout** quand
le curseur n'est pas déjà dans une citation.

## Le panneau

Le bouton **Insérer un callout** ouvre le panneau : ton, titre, puis
« Encadrer cette citation » si le curseur est déjà dans une citation ; sinon
« Insérer le callout » pose une citation vide et y place le curseur. Le texte
reste toujours dans le document — le panneau ne le recopie pas.

## Les tons et les mesures

Les cinq tons sobres sont fournis par l'application. Le type inconnu retombe
sur `note`, jamais sur une erreur de compilation. Les mesures du décor —
couleur de bordure, épaisseur, rayon, marge, remplissage — viennent des
[normes](../normes/couleurs-decor.md). Un callout peut les surcharger :

```text
{{callout attention "Vigilance" bordure=#112233 epaisseur=2pt largeur=80% rupture=false}}
> Une citation.
```

Les propriétés reconnues sont `bordure`, `fond`, `titre-fond` (ou `titre_fond`),
`titre-texte` (ou `titre_texte`), `corps-texte` (ou `corps_texte`), `epaisseur`,
`rayon`, `marge-x` (ou `marge_x`), `marge-y` (ou `marge_y`), `largeur`,
`bordure-style` (ou `bordure_style` : `continu`/`solid`, `tirets`/`dashed`,
`pointilles`/`dotted`), `alignement` (`gauche`/`left`, `centre`/`center`,
`droite`/`right`), `gras` et `rupture` (`oui`/`vrai`/`true` ou `false`).

## L'onglet Encadrés

L'onglet **Encadrés** de **Normes & Plugins → Plugins** montre les préréglages
du document. Les cinq tons livrés — `citation`, `note`, `important`,
`attention`, `astuce` — sont des entrées que l'on peut modifier, dupliquer
ou supprimer. Chaque préréglage porte une clé stable, un nom, un titre, des
couleurs (bordure, fond, fond du titre, texte du titre, texte du corps), des
mesures (épaisseur, rayon, marges, largeur), un style de bordure
(`continu`/`solid`, `tirets`/`dashed`, `pointilles`/`dotted`), un alignement et
les options gras/rupture.

Une valeur invalide est refusée avec son nom : elle n'entre jamais dans le
Typst. Le bouton **Écraser « … »** de la barre supérieure partagée (avec
confirmation) enregistre les préréglages dans le modèle de normes chargé ;
**Appliquer** écrit le tout dans le document. La source peut surcharger un
préréglage avec les propriétés vues plus haut.

## Exemples

Une note :

```text
{{callout note "Note de lecture"}}
> Le terme « scolastique » est pris ici au sens médiéval.
```

Une citation neutre :

```text
{{callout citation}}
> Une phrase citée, sans titre.
```

Un avertissement :

```text
{{callout attention "Attention"}}
> Cette édition omet le verset 7.
```

Les callouts utilisent le paquet Typst
[showybox](https://typst.app/universe/package/showybox), vendu avec
l'application et installé localement.

## Voir aussi

- [Citations et références](../ecrire/citations.md)
- [Normes — couleurs et décor](../normes/couleurs-decor.md)
- [La palette](../palette.md)
