//! La grammaire de l'éditeur `.tw`.
//!
//! Le markdown de la couche simple — titres, emphases, listes, citations de
//! bloc, liens, code —, et tout ce que le langage y ajoute : les notes
//! `^[…]`, les citations `@clé[p. 45]`, les balises `{{…}}`, les sauts de
//! page `===`, les échappements `\x`, et les formules `$…$` / `$$…$$`.
//!
//! Les marqueurs du `.tw` vivent dans un contexte unique (`marqueurs-tw`),
//! employé par prototype dans le markdown et repris dans le corps d'une
//! note : une note peut citer, échapper ou ouvrir une formule, et le crochet
//! d'un localisateur ne la ferme pas.
//!
//! Le corps d'une formule est du math Typst : il se colore comme un tout, et
//! ne ferme rien du voisinage.

/// La définition `sublime-syntax`, enregistrée sous l'extension `tw`.
///
/// Le markdown de la couche simple est inclus tel quel — c'est lui qui
/// colore le texte, les titres, les listes. Les formules, elles, sont
/// portées par un **prototype** : ces règles suivent le texte jusque dans
/// les contextes du markdown, et y voient `$…$` et `$$…$$` là où le
/// markdown ne verrait que du texte. Une formule est une bande opaque :
/// ce qui s'y trouve ne ferme rien du voisinage.
pub const GRAMMAIRE_TW: &str = r#"%YAML 1.2
---
# La langue de l'éditeur : le markdown de la couche simple, ses marqueurs,
# et ce que le `.tw` ajoute — notes, citations, balises, sauts de page,
# formules. Les marqueurs vivent dans `marqueurs-tw`, employé à la fois par
# le markdown (par prototype, donc partout) et par le corps d'une note.
name: TW
file_extensions: [tw]
scope: text.tw
contexts:
  main:
    - match: '(?=.)'
      push: corps
      with_prototype:
        - include: marqueurs-tw

  corps:
    - include: scope:text.html.markdown

  # Les marqueurs du `.tw` : essayés partout dans le markdown, et dans le
  # corps d'une note.
  marqueurs-tw:
    # Les formules : des bandes opaques, en ligne et à part.
    - match: '^\$\$\s*$'
      scope: punctuation.definition.math.begin.tw
      push: corps-math-a-part
    - match: '\$'
      scope: punctuation.definition.math.begin.tw
      push: corps-math

    # L'échappement : la barre oblique inverse rend le caractère suivant
    # littéral — il ne commence donc rien.
    - match: '\\[\\`*_{}\[\]()#+\-.!@$~|^]'
      scope: constant.character.escape.tw

    # Le saut de page : `===` seul sur sa ligne.
    - match: '^===\s*$'
      scope: markup.other.pagebreak.tw

    # Une note de bas de page : `^[…]`, crochets imbriqués compris.
    - match: '\^\['
      scope: punctuation.definition.note.begin.tw
      push: note-tw

    # Une citation bibliographique : la clé, puis son localisateur. Le
    # localisateur n'existe que collé à la clé — un crochet isolé reste un
    # crochet, et un lien markdown garde son sens.
    - match: '(@)([[:alnum:]_][[:alnum:]_./:+#$%&?~<>-]*)(\[)'
      captures:
        1: punctuation.definition.citation.tw
        2: entity.name.label.citation.tw
        3: punctuation.definition.citation.locator.begin.tw
      push: localisateur-tw
    - match: '(@)([[:alnum:]_][[:alnum:]_./:+#$%&?~<>-]*)'
      captures:
        1: punctuation.definition.citation.tw
        2: entity.name.label.citation.tw

    # Une balise : `{{…}}`.
    - match: '(\{\{)(/?[[:alpha:]/]*)'
      captures:
        1: punctuation.definition.tag.begin.tw
        2: entity.name.tag.tw
      push: balise-tw

  # Le corps d'une note : du texte teinté, où les marqueurs gardent leur
  # couleur — une citation dans une note se colore comme ailleurs.
  note-tw:
    - meta_scope: meta.note.tw
    - match: '\^\['
      scope: punctuation.definition.note.begin.tw
      push: note-tw
    - match: '\]'
      scope: punctuation.definition.note.end.tw
      pop: true
    - include: marqueurs-tw
    - match: '[^\]^${@\\]+'
      scope: markup.other.note.tw

  # Le localisateur d'une citation : `p. 45`, `chap. 2`, `649`.
  localisateur-tw:
    - meta_scope: meta.citation.locator.tw
    - match: '\]'
      scope: punctuation.definition.citation.locator.end.tw
      pop: true
    - match: '[^\]\n]+'
      scope: constant.other.citation.locator.tw

  # Une balise : son nom, ses paramètres, ses chaînes — et son texte.
  balise-tw:
    - meta_scope: meta.tag.tw
    - match: '\}\}'
      scope: punctuation.definition.tag.end.tw
      pop: true
    - match: '\|'
      scope: punctuation.separator.tag.tw
    - match: '[[:alpha:]-]+='
      scope: variable.parameter.tag.tw
    - match: '"[^"\n]*"'
      scope: string.quoted.double.tw
    # L'espace se consomme sans couleur : sans cette règle, il ouvrirait le
    # texte de la balise et masquerait le paramètre qui le suit.
    - match: '\s+'
      scope: source.tw.tag
    # Le texte de la balise : la couleur du document, sans teinte propre.
    - match: '[^}\s=|"\n]+'
      scope: source.tw.tag

  corps-math:
    - match: '\$'
      scope: punctuation.definition.math.end.tw
      pop: true
    - match: '[^$\n]+'
      scope: markup.math.tw

  corps-math-a-part:
    - match: '^\$\$\s*$'
      scope: punctuation.definition.math.end.tw
      pop: true
    - match: '.+'
      scope: markup.math.tw
"#;

#[cfg(test)]
mod tests {
    use syntect::parsing::{ScopeStack, SyntaxSet};

    fn ensemble() -> SyntaxSet {
        let mut constructeur = two_face::syntax::extra_newlines().into_builder();

        constructeur.add(
            syntect::parsing::SyntaxDefinition::load_from_str(super::GRAMMAIRE_TW, true, None)
                .expect("la grammaire se charge"),
        );

        constructeur.build()
    }

    /// Les formules se colorent, en ligne et à part — et le reste du
    /// markdown se colore toujours.
    #[test]
    fn les_formules_se_colorent() {
        let ensemble = ensemble();
        let definition = ensemble
            .find_syntax_by_extension("tw")
            .expect("la grammaire tw est là");

        let portees = |ligne: &str| -> String {
            let mut pile = ScopeStack::new();
            let mut vues = String::new();

            for (_, operation) in syntect::parsing::ParseState::new(definition)
                .parse_line(ligne, &ensemble)
                .expect("la ligne se parse")
            {
                let _ = pile.apply(&operation);
                vues.push_str(&pile.to_string());
                vues.push(' ');
            }

            vues
        };

        assert!(
            portees("Soit $x^2$ dans le texte.").contains("math"),
            "la formule en ligne est colorée : {}",
            portees("Soit $x^2$ dans le texte.")
        );

        assert!(
            portees("$$").contains("math"),
            "le bloc à part est annoncé : {}",
            portees("$$")
        );

        // Le markdown se colore toujours : un titre reste un titre.
        assert!(
            portees("# Titre").contains("heading"),
            "le markdown survit : {}",
            portees("# Titre")
        );
    }

    /// Les constructions propres au `.tw` se colorent : une note, une
    /// citation et son localisateur, une balise, un échappement, un saut de
    /// page.
    #[test]
    fn les_constructions_du_tw_se_colorent() {
        let ensemble = ensemble();
        let definition = ensemble
            .find_syntax_by_extension("tw")
            .expect("la grammaire tw est là");

        let portees = |ligne: &str| -> String {
            let mut pile = ScopeStack::new();
            let mut vues = String::new();

            for (_, operation) in sintect_parse(definition, &ensemble, ligne) {
                let _ = pile.apply(&operation);
                vues.push_str(&pile.to_string());
                vues.push(' ');
            }

            vues
        };

        let note = portees("Une note^[le texte de la note] ensuite.");
        assert!(note.contains("note.begin"), "la note s'ouvre : {note}");
        assert!(note.contains("note.end"), "la note se ferme : {note}");
        assert!(
            note.contains("markup.other.note"),
            "le corps de la note se teinte : {note}"
        );

        let citation = portees("Voir @dupont2023[p. 45] pour cela.");
        assert!(
            citation.contains("entity.name.label.citation"),
            "la clé se colore : {citation}"
        );
        assert!(
            citation.contains("constant.other.citation.locator"),
            "le localisateur se colore : {citation}"
        );
        assert!(
            citation.contains("citation.locator.end"),
            "le localisateur se referme : {citation}"
        );

        // Une citation dans une note garde sa couleur, et le crochet du
        // localisateur ne ferme pas la note.
        let note_citee = portees("Une note^[Voir @dupont2023[p. 45].] ensuite.");
        assert!(
            note_citee.contains("entity.name.label.citation"),
            "la citation dans la note se colore : {note_citee}"
        );
        assert!(
            note_citee.contains("note.end"),
            "la note se ferme à son propre crochet : {note_citee}"
        );

        let balise_parametree = portees("{{e type=note titre=\"Essai\"|Le texte}}");
        assert!(
            balise_parametree.contains("variable.parameter.tag"),
            "les paramètres de la balise se colorent : {balise_parametree}"
        );
        assert!(
            balise_parametree.contains("string.quoted.double"),
            "les chaînes de la balise se colorent : {balise_parametree}"
        );
        assert!(
            balise_parametree.contains("punctuation.separator.tag"),
            "le séparateur de la balise se voit : {balise_parametree}"
        );

        let balise = portees("{{b Jean 3:16}}");
        assert!(
            balise.contains("entity.name.tag"),
            "la balise se nomme : {balise}"
        );
        assert!(
            balise.contains("tag.end"),
            "la balise se ferme : {balise}"
        );

        let echappe = portees("Un astérisque \\* littéral.");
        assert!(
            echappe.contains("constant.character.escape"),
            "l'échappement se colore : {echappe}"
        );

        // Une balise fermante garde son nom.
        assert!(
            portees("{{/place}}").contains("entity.name.tag"),
            "la balise fermante se nomme : {}",
            portees("{{/place}}")
        );

        let saut = portees("===");
        assert!(
            saut.contains("markup.other.pagebreak"),
            "le saut de page se voit : {saut}"
        );
    }

    /// Les constructions du markdown restent intactes : un lien n'est pas un
    /// localisateur, un crochet isolé reste du texte.
    #[test]
    fn le_markdown_garde_ses_formes() {
        let ensemble = ensemble();
        let definition = ensemble
            .find_syntax_by_extension("tw")
            .expect("la grammaire tw est là");

        let portees = |ligne: &str| -> String {
            let mut pile = ScopeStack::new();
            let mut vues = String::new();

            for (_, operation) in sintect_parse(definition, &ensemble, ligne) {
                let _ = pile.apply(&operation);
                vues.push_str(&pile.to_string());
                vues.push(' ');
            }

            vues
        };

        let lien = portees("Un [texte](https://exemple.org) ici.");
        assert!(
            lien.contains("markup.underline.link"),
            "le lien garde sa portée : {lien}"
        );

        let gras = portees("Du **gras** ici.");
        assert!(gras.contains("markup.bold"), "le gras reste gras : {gras}");

        let crochet = portees("Un crochet [isolé] ici.");
        assert!(
            !crochet.contains("citation"),
            "un crochet isolé n'est pas un localisateur : {crochet}"
        );
    }

    /// Une ligne se parse avec la définition `.tw`.
    fn sintect_parse(
        definition: &syntect::parsing::SyntaxReference,
        ensemble: &syntect::parsing::SyntaxSet,
        ligne: &str,
    ) -> Vec<(usize, syntect::parsing::ScopeStackOp)> {
        syntect::parsing::ParseState::new(definition)
            .parse_line(ligne, ensemble)
            .expect("la ligne se parse")
    }
}
