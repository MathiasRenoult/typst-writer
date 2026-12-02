# Exporter

Le document peut sortir en PDF, en Markdown, en DOCX, en `.tw` unique ou en
archive de projet. Chaque export a ses limites ; elles sont dites avant le
geste quand elles peuvent surprendre.

## PDF

`Ctrl+E` ouvre la boîte d'enregistrement du PDF ; le nom proposé est
`export.pdf`. L'export suit les normes du document
— papier, marges, typographie, décor — et la bibliographie s'y imprime selon
le style du projet.

## Markdown

**Exporter en Markdown…** écrit le document au canonique. Les notes `^[…]` et
les citations `@clé[…]` restent lisibles, quoique non standard. Les blocs
Typst bruts restent ce qu'ils sont : le Markdown n'est pas un rendu Typst.

## DOCX

**Exporter en DOCX…** passe par LibreOffice. Titres, tableaux, citations et
images y survivent ; **les notes deviennent du texte `[note: …]`** — une
confirmation le rappelle avant de choisir la destination. Sans LibreOffice,
le geste propose son remède : installer LibreOffice, ou exporter en Markdown.

## Projet `.tw` unique

**Exporter le projet en `.tw` unique** rassemble la source et ses dépendances
dans un seul fichier transportable. L'import reconstruit un projet.

## Archive de projet

**Exporter le projet (archive)…** écrit une archive unique : la source, les
normes, les styles, les bibliographies et les ressources, avec un manifeste
qui dit l'inventaire et ce qui manque déjà (les images appelées mais absentes,
par exemple). Si des versions bibliques sont installées, une question propose
de les joindre : **Oui** les copie avec leur empreinte, **Non** laisse
l'archive au projet seul. Les textes joints ne doivent être transportés que si
vous détenez les droits.

**Importer une sauvegarde…** restitue le projet, octet pour octet. Rien n'est
écrasé sans choix : une collision pose la question, et ce qui est remplacé
part à la corbeille. Un import interrompu laisse la destination exacte comme
avant.

## Exports en série

Dans la bibliothèque, une sélection de projets donne accès aux exports PDF,
`.tw`, normes, Markdown et DOCX. Ils vont dans un dossier choisi, un fichier
par document, et n'écrasent jamais un fichier existant.

## Vérifier

Un export n'est pas une garantie de composition : vérifiez le PDF final,
surtout pour les notes, les tableaux irréguliers et les images. Pour un projet
lié à Zotero, synchronisez la collection avant l'export.

## Voir aussi

- [Les fichiers](fichiers.md)
- [La bibliographie](plugins/bibliographie.md)
- [Erreurs de compilation](ecrire/diagnostic-compilation.md)
