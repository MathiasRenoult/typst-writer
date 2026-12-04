# Les fichiers

## Le projet

Chaque projet vit dans son dossier, sous `~/.typst-writer/projets/`
(sous Windows : `%APPDATA%\typst-writer\projets\`) :

    mon-travail/
    ├── mon-travail.tw         LE projet, en un seul fichier — écrit à la sauvegarde
    ├── document.tw            ce que vous écrivez
    ├── main.typ               l'assemblage, et ses réglages Typst
    ├── mise-en-page.toml      les normes et le paramétrage des plugins
    ├── mise-en-page.typ       leur traduction pour Typst — générée
    ├── norme.txt              la norme de bibliothèque associée au document
    ├── references.bib         la bibliographie locale
    ├── references.json        le relevé des références bibliques citées
    ├── glossaire.toml         les termes du glossaire
    ├── personnes.toml         le registre des personnes citées
    ├── styles/                les styles CSL importés
    ├── miniatures/            la couverture choisie (couverture.png)
    ├── .miniatures/           le cache des premières pages (supprimable)
    ├── references-zotero.bib  l'export de la collection Zotero liée
    ├── zotero.json            la collection Zotero liée au projet
    ├── sauvegardes/           les versions précédentes des documents
    └── chapitres/             archives `.typ` héritées (compatibilité)

`document.tw` et `references.bib` sont les vôtres ; `mise-en-page.typ` et
`norme.txt` sont générés (la traduction Typst et l'association de norme). Les
fichiers `.typ` importés y restent — une migration ne détruit rien de ce qui
existe.

## Le projet, en un seul fichier

`mon-travail.tw`, à la racine du dossier, contient **tout le projet** : le
texte, les métadonnées, les normes, les styles CSL, la bibliographie, le
glossaire, le registre Zotero et les ressources — les images y voyagent en
base64, pour que le fichier reste du texte. C'est l'équivalent du `.docx` de
Word : copier ce seul fichier suffit à emporter le travail.

Il est réécrit **à chaque sauvegarde**, au plus une fois par minute pendant
l'écriture, et tout de suite après un enregistrement explicite. Le dossier
reste la zone de travail de l'application ; le fichier en est la forme
complète et relisible. **Importer un .tw unique…** le reconstruit pièce pour
pièce, images comprises.

Un fichier de ce nom qui n'est pas un instantané de typst-writer (pas de
clôture `~~~~ tw-portable:`) n'est **jamais** remplacé : l'application le dit
et laisse le fichier intact.

### Ouvrir le fichier

Un `.tw` de projet se rouvre de deux façons, et le geste est le même :

- **Importer un .tw unique…**, dans le menu Projet ;
- **depuis le système** — double-clic, « Ouvrir avec… », ou fichier déposé sur
  la fenêtre.

Dans les deux cas, le projet est **décompressé** dans
`~/.typst-writer/projets/`, sous le nom du fichier. Un fichier déjà extrait
rouvre son projet sans en créer un second ; un autre fichier du même nom reçoit
`these-2`, `these-3`… — rien ne s'écrase.

Le projet retient le fichier dont il vient (`.origine`, à la racine du
dossier) : chaque sauvegarde réécrit **ce fichier-là**. Le `.tw` ouvert reste
donc le projet, comme un document Word ; l'instantané à la racine du dossier
n'existe que pour un projet né dans l'application.

## L'application

    ~/.typst-writer/
    ├── session.json   l'état de la dernière session
    ├── normes.json    la bibliothèque des fichiers de normes
    ├── etageres.json  le classement des projets sur les étagères
    ├── etageres-ordre.json  l'ordre des étagères, y compris vides
    ├── themes/        les thèmes : livrés une fois, puis à vous
    ├── bibles/        les versions bibliques que vous avez ajoutées
    ├── corbeille/     les suppressions — rien ne part dans le vide
    └── projets/       vos projets

Les thèmes sont des fichiers TOML, modifiables à la main ou depuis
l'application ; une mise à jour ne réécrit jamais un thème à vous. Les
suppressions partent à la **corbeille** — les projets comme les thèmes —
et un geste qui défait quelque chose **demande son mot** avant de partir :
`Échap` est toujours « Annuler ».

La corbeille se lit depuis **Aide → Corbeille et suppressions…** : chaque
entrée montre sa date, sa taille et son emplacement d'origine. **Restaurer
à l'emplacement d'origine** remet le fichier ou le dossier en place ; si
l'emplacement est déjà occupé, rien n'est écrasé et l'entrée reste dans la
corbeille. Le bouton **Dossier** ouvre la corbeille dans le gestionnaire de
fichiers pour les cas plus anciens, dont l'origine n'est pas inscrite.

Les projets se classent sur des **étagères** — glisser une carte de
projet d'une étagère à l'autre. Une étagère peut rester vide : son nom et
sa place vivent dans `etageres-ordre.json`, et les flèches de la galerie
la déplacent.

Les instances récentes utilisent une ancre de verrouillage
`.verrou-natif`, qui reste dans le projet même après fermeture. Ne la
supprimez pas pendant que l'application est ouverte. Si le projet est déjà
utilisé, une autre instance l'ouvre en lecture seule.

Ne travaillez pas simultanément sur un projet avec une ancienne version de
Typst Writer : elle ne respecte pas le verrou natif. La protection a été
éprouvée sous Linux ; Windows et macOS restent à vérifier. Après un arrêt
brutal, un ancien marqueur `.verrou` peut demander une intervention :
fermez toutes les instances avant de retirer ce marqueur, jamais l'ancre
native. Conservez des copies de vos travaux importants.

## Exporter et faire voyager

Les exports PDF, Markdown, DOCX, `.tw` unique et archive de projet sont
décrits dans [Exporter](exports.md). Le PDF suit les normes du document et le
style bibliographique du projet ; les exports en série d'une sélection de
projets vont dans un dossier choisi, sans écraser un fichier existant.

Une archive contient la source, les normes, les styles, les bibliographies et
les ressources, avec un manifeste qui dit ce qui manque déjà. Les versions
bibliques ajoutées ne sont jointes que si vous le demandez et si vous détenez
les droits sur ces textes.

## Versions et changements extérieurs

Avant chaque remplacement, la version qui se trouvait sur le disque est
conservée dans le dossier `sauvegardes/` du projet, à côté du document.
Une copie porte le nom du document suivi de son heure
(`document.tw.1762000000`) ; les copies d'un même document sont espacées
d'au moins une minute. La rétention garde une histoire longue sans laisser
le dossier grossir :

- les **vingt copies les plus récentes**, à la minute près ;
- au-delà, **une copie par heure** sur les vingt-quatre dernières heures ;
- et **une copie par jour** sur les trente derniers jours.

Une suppression qui ne se voit pas tout de suite reste donc rattrapable des
semaines plus tard. Le gestionnaire de fichiers y affiche la date lisible de
chaque copie.

**Restaurer une version** :

1. Ouvrez **Aide** (`F1`), puis **Restaurer une version…** dans la section
   Récupération.
2. L'écran liste les copies du document courant avec leur date, leur taille,
   leur empreinte et le début de leur texte. Choisissez-en une.
3. Sous l'aperçu, **Différences avec le texte actuel** dit ce que la
   restauration changerait : le nombre de lignes retirées et ajoutées, puis
   les premiers blocs — `−` pour ce qu'elle retirerait, `+` pour ce qu'elle
   apporterait. Un paragraphe modifié au milieu d'un long document ne montre
   que lui ; un document très différent est résumé, et le dit.
4. **Restaurer cette version** demande confirmation ; le texte actuel est
   d'abord recopié dans `sauvegardes/`, puis la copie choisie remplace le
   document et s'ouvre dans l'éditeur.

Le dossier reste accessible par **Ouvrir les sauvegardes du projet** pour une
récupération manuelle.

Si le fichier a été modifié **hors de l'application** — synchronisation,
autre éditeur — l'application ne l'écrase jamais en silence : elle le dit,
garde vos frappes en mémoire, et demande votre décision. Confirmer écrit
votre texte et conserve la version du disque dans `sauvegardes/` ; `Échap`
laisse tout en place. Une sauvegarde impossible — permission refusée,
disque plein — n'écrit rien non plus : le texte reste dans l'application,
et la version précédente est déjà conservée.

Si l'application a été **interrompue en pleine écriture** — panne,
plantage — la version en cours se retrouve elle aussi dans `sauvegardes/`
à la réouverture du document, datée de son écriture : elle se restaure
comme les autres.
