# Exporter

Le document peut sortir en PDF, en Markdown, en DOCX, en `.tw` unique ou en
archive de projet. Chaque export a ses limites ; elles sont dites avant le
geste quand elles peuvent surprendre.

## PDF

`Ctrl+K` puis « Exporter en PDF » ouvre la boîte d’enregistrement ; le nom proposé est
`export.pdf`. L'export suit les normes du document
— papier, marges, typographie, décor — et la bibliographie s'y imprime selon
le style du projet.

## Markdown

**Exporter en Markdown…** écrit le document au canonique — la forme qui se
relit dans typst-writer. Les notes `^[…]` et les citations `@clé[…]` y
restent lisibles, quoique non standard. Les blocs Typst bruts restent ce
qu'ils sont : le Markdown n'est pas un rendu Typst.

## Markdown standard

**Exporter en Markdown standard…** écrit le Markdown que Pandoc, Obsidian et
Word lisent sans traducteur :

- les notes `^[…]` deviennent de vraies notes de bas de page `[^1]`,
  définies en fin de document, dans l'ordre où elles apparaissent ;
- les citations `@clé[p. 45]` deviennent des appels `[@clé, p. 45]` — un
  appel à plusieurs références reste **un** appel : `[@a, p. 1; @b]` ;
- le code et les blocs Typst bruts ne sont jamais traduits : leurs crochets
  et leurs arobases restent du texte.

C'est la forme à choisir pour un manuscrit qui part vers Word, Obsidian ou
un traitement de bibliographie par Pandoc.

## DOCX

**Exporter en DOCX…** s'exécute en arrière-plan via LibreOffice (sans figer
l'interface). Titres 1 à 6, listes, citations, mise en forme en ligne (gras,
italique, souligné, barré, code, liens), balises courantes, tableaux et images
relatives du projet (avec leurs légendes `| légende`) y survivent, et **les
notes de bas de page restent des notes de bas de page** :
LibreOffice ne les lit pas dans le HTML intermédiaire, alors l'export les
marque puis les remet à leur place dans le `.docx` produit. Une structure de
fichier imprévue ne casse rien : les notes redeviennent alors du texte lisible
`[note: …]`, jamais perdues en silence. La composition exacte du document reste
celle du PDF.

Sans LibreOffice, le geste propose son remède : installer LibreOffice, ou
exporter en Markdown.

## Projet `.tw` unique

**Exporter le projet en `.tw` unique** rassemble le contenu courant de
l'éditeur (même non encore enregistré) et ses dépendances dans un seul fichier
transportable : normes, styles CSL, bibliographie locale, bibliographie Zotero
(`references-zotero.bib`), glossaire, registre Zotero et ressources (en
base64). Les lignes commençant par `~~~~` dans le document sont protégées de
manière réversible. L'ouvrir dans l'application (menu, ou double-clic depuis le
système) le décompresse en projet ; le projet retient alors son origine et
réécrit ce fichier à chaque sauvegarde.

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
`.tw`, normes, Markdown, Markdown standard et DOCX. Ils vont dans un dossier
choisi, un fichier par document, et n'écrasent jamais un fichier existant :
un second export écrit `these-2.md`. Le Markdown standard s'écrit
`these-standard.md`, à côté du canonique `these.md` — les deux formes d'un
même projet cohabitent sans se confondre.

## Vérifier

Un export n'est pas une garantie de composition : vérifiez le PDF final,
surtout pour les notes, les tableaux irréguliers et les images. Pour un projet
lié à Zotero, synchronisez la collection avant l'export.

## Voir aussi

- [Les fichiers](fichiers.md)
- [La bibliographie](plugins/bibliographie.md)
- [Erreurs de compilation](ecrire/diagnostic-compilation.md)
