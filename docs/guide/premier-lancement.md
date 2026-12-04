# Le premier lancement

À la première ouverture, une carte d'accueil se pose sur l'espace de travail.
Elle dit ce qu'est Typst Writer, comment un document se compose, et propose
deux métadonnées pour commencer.

## Ce que dit l'accueil

- **Le texte reste simple.** Vous écrivez dans `document.tw`, un fichier
  texte lisible par n'importe quel éditeur.
- **La page est composée par Typst.** Marges, notes, citations, références
  bibliques et pagination viennent du moteur ; l'aperçu montre le PDF réel,
  pas une approximation.
- **Tout reste local.** Aucun compte, aucun serveur, aucun envoi de vos
  travaux.

Trois étapes résument le geste :

1. **Écrire** — une ligne est un paragraphe ; les titres, notes, citations et
   références bibliques restent dans le fil du texte.
2. **Régler** — les marges, polices et styles vivent dans les normes du
   document, pas dans le texte.
3. **Composer et exporter** — l'aperçu est le PDF final ; PDF, Markdown et
   DOCX sont disponibles quand le document est prêt.

## Les premières métadonnées

La carte propose deux champs facultatifs :

| Champ | Ce qu'il devient |
| --- | --- |
| **Titre du document** | la valeur `titre` de `metadonnees.toml`, utilisée par la page de titre et les en-têtes |
| **Votre nom** | la valeur `auteur` de `metadonnees.toml`, utilisée par la page de titre et les en-têtes |

**Commencer à écrire** enregistre les valeurs non vides et ouvre le document.
**Plus tard** ferme l'accueil sans écrire de métadonnées. `Échap` fait la même
chose que **Plus tard**. Rien n'est obligatoire : les deux champs peuvent
rester vides.

Les valeurs se retrouvent ensuite dans **Normes → Métadonnées**, où elles se
modifient comme les autres quick parts. Le `titre` est tenu par la page de
titre et ne s'affiche pas dans la liste des quick parts visibles ; `auteur`
reste une quick part ordinaire, disponible aussi dans les en-têtes.

## Le projet

Au premier démarrage, l'application crée un projet nommé `mon-travail` pour
que l'espace soit immédiatement utilisable. Le projet se renomme depuis le
panneau des projets ; l'accueil, lui, n'impose pas de nom.

L'accueil ne revient pas à chaque lancement : la session retient qu'il a été
vu. Les premiers pas restent accessibles dans **Aide** (`F1`), et le guide
d'écriture détaille chaque geste.

## Voir aussi

- [Prise en main](prise-en-main.md)
- [Écrire](ecrire.md)
- [Les normes — métadonnées](normes/metadonnees.md)
- [La palette](palette.md)
