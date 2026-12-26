//! Le générateur : Document structuré → Typst.
//!
//! C'est la traduction qui alimente le moteur de rendu existant
//! (`crate::typst::render`), qu'on réutilise tel quel. Le résultat est le
//! **corps d'un chapitre** : l'assemblage (`main.typ`) garde l'en-tête de mise
//! en page et la bibliographie, et `#include` ce texte. Un chapitre n'a donc
//! pas à réimporter les normes — le faire les appliquerait deux fois.
//!
//! Le Typst reste le maître du rendu final : tout ce que le langage ne sait
//! pas exprimer passe par un bloc brut, inséré tel quel.
//!
//! Le texte est **échappé** : une astérisque dans une phrase reste une
//! astérisque, elle n'ouvre pas de gras. C'est la contrepartie du texte nu que
//! le sérialiseur produit.

use super::schema::{Bloc, Document, Inline, Reference};
use super::typographie::{Regles, appliquer_dans};

/// La respiration d'une ligne vide volontaire, en Typst.
///
/// Une ligne de texte ordinaire vaut environ `1em` : la respiration garde
/// la même échelle, sans dépendre de la police choisie.
const RESPIRATION: &str = "1em";

/// Génère le corps Typst d'un document, sans règle de langue.
#[allow(dead_code)] // Raccourci des tests et de la migration.
pub fn generer(document: &Document) -> String {
    generer_avec(
        document,
        &Regles::aucune(),
        &crate::mise_en_page::modele::Decor::default(),
    )
}

/// Génère le corps Typst d'un document, en appliquant les règles de
/// typographie des normes.
///
/// Les littéraux (`\\x` dans la syntaxe) ne reçoivent **aucune** règle :
/// c'est la porte de sortie universelle, promise par la grammaire.
pub fn generer_avec(
    document: &Document,
    regles: &Regles,
    decor: &crate::mise_en_page::modele::Decor,
) -> String {
    let document = super::liens::resoudre(document);
    let document = document.as_ref();
    let mut out = String::new();

    // L'index des citations est recalculé à chaque rendu : il lit les
    // références du document, comme la table des matières lit les titres.
    let index = if document.blocs.iter().any(contient_index) {
        crate::langage::index_citations::IndexBiblique::construire(
            document,
            &regles.references,
            &regles.index,
        )
    } else {
        crate::langage::index_citations::IndexBiblique::default()
    };
    let index_personnes = if document.blocs.iter().any(contient_index_personnes) {
        crate::langage::index_personnes::IndexPersonnes::construire(
            document,
            &regles.personnes,
            &regles.index_personnes,
        )
    } else {
        crate::langage::index_personnes::IndexPersonnes::default()
    };

    // primaviz, pour les balises `{{ch}` et les anciens `{{gr}` —
    // le paquet est vendu avec l'application et installé avant le rendu.
    if document.blocs.iter().any(contient_chart) {
        out.push_str("#import \"@local/primaviz:0.12.1\": *\n\n");
    }

    // showybox, pour les callouts — même contrat : le paquet est embarqué.
    if document.blocs.iter().any(contient_callout) {
        out.push_str("#import \"@local/showybox:2.0.4\": showybox\n\n");
    }

    let mut compteur_liens = crate::langage::liens::CompteurLiens::default();
    let mut personnes_vues = std::collections::HashSet::new();
    for bloc in &document.blocs {
        generer_bloc(
            bloc,
            &mut out,
            regles,
            decor,
            &index,
            &index_personnes,
            &mut personnes_vues,
            &mut compteur_liens,
        );
    }

    out
}

/// Le document porte-t-il au moins une page de garde ?
pub fn a_des_pages_de_garde(document: &Document) -> bool {
    document
        .blocs
        .iter()
        .any(|bloc| matches!(bloc, Bloc::Garde(_)))
}

/// Génère le contenu Typst des pages de garde, hors du corps du document.
///
/// Il est injecté dans `document.garde.typ` : le gabarit le compose avant le sommaire,
/// dans une page sans numéro et avec `heading(outlined: false)` pour que ses
/// titres ne descendent pas dans la table des matières. Plusieurs blocs
/// `{{garde}}` sont séparés par un saut de page : chacun commence sur sa page.
pub fn generer_front_matter(
    document: &Document,
    regles: &Regles,
    decor: &crate::mise_en_page::modele::Decor,
) -> String {
    let document = super::liens::resoudre(document);
    let document = document.as_ref();
    let pages: Vec<&Vec<Bloc>> = document
        .blocs
        .iter()
        .filter_map(|bloc| match bloc {
            Bloc::Garde(contenu) => Some(contenu),
            _ => None,
        })
        .collect();

    if pages.is_empty() {
        return String::new();
    }

    let mut out = String::new();

    // Les imports des graphiques et des callouts valent aussi pour les pages
    // de garde : ils sont dans un fichier Typst distinct du corps.
    if pages
        .iter()
        .any(|contenu| contenu.iter().any(contient_chart))
    {
        out.push_str("#import \"@local/primaviz:0.12.1\": *\n\n");
    }
    if pages
        .iter()
        .any(|contenu| contenu.iter().any(contient_callout))
    {
        out.push_str("#import \"@local/showybox:2.0.4\": showybox\n\n");
    }

    let index = if pages
        .iter()
        .any(|contenu| contenu.iter().any(contient_index))
    {
        crate::langage::index_citations::IndexBiblique::construire(
            document,
            &regles.references,
            &regles.index,
        )
    } else {
        crate::langage::index_citations::IndexBiblique::default()
    };
    let index_personnes = if document.blocs.iter().any(contient_index_personnes) {
        crate::langage::index_personnes::IndexPersonnes::construire(
            document,
            &regles.personnes,
            &regles.index_personnes,
        )
    } else {
        crate::langage::index_personnes::IndexPersonnes::default()
    };

    let mut compteur_liens = crate::langage::liens::CompteurLiens::default();
    let mut personnes_vues = std::collections::HashSet::new();
    for (rang, contenu) in pages.iter().enumerate() {
        if rang > 0 {
            out.push_str("#pagebreak()\n\n");
        }
        for bloc in *contenu {
            generer_bloc(
                bloc,
                &mut out,
                regles,
                decor,
                &index,
                &index_personnes,
                &mut personnes_vues,
                &mut compteur_liens,
            );
        }
    }

    // Les ancres d'une page de garde ne doivent jamais entrer en collision
    // avec celles du corps : deux titres identiques y sont légitimes.
    out = out
        .replace("<titre-", "<garde-titre-")
        .replace("<figure-", "<garde-figure-")
        .replace("<tableau-", "<garde-tableau-");
    out
}

/// Le document contient-il un index biblique, même sous un décor ?
fn contient_index(bloc: &Bloc) -> bool {
    match bloc {
        Bloc::IndexBiblique => true,
        Bloc::Décor { bloc, .. } | Bloc::Canonique(bloc) => contient_index(bloc),
        Bloc::Place { contenu, .. } | Bloc::Garde(contenu) => contenu.iter().any(contient_index),
        _ => false,
    }
}

/// Le document contient-il un index des personnes, même sous un décor ?
fn contient_index_personnes(bloc: &Bloc) -> bool {
    match bloc {
        Bloc::IndexPersonnes => true,
        Bloc::Décor { bloc, .. } | Bloc::Canonique(bloc) => contient_index_personnes(bloc),
        Bloc::Place { contenu, .. } | Bloc::Garde(contenu) => {
            contenu.iter().any(contient_index_personnes)
        }
        _ => false,
    }
}

/// Le document contient-il un graphique primaviz, même sous un décor ?
fn contient_chart(bloc: &Bloc) -> bool {
    match bloc {
        Bloc::Chart(_) | Bloc::Graphique { .. } => true,
        Bloc::Décor { bloc, .. } | Bloc::Canonique(bloc) => contient_chart(bloc),
        Bloc::Place { contenu, .. } | Bloc::Garde(contenu) => contenu.iter().any(contient_chart),
        _ => false,
    }
}

/// Le document contient-il un callout, même sous un autre décor ?
fn contient_callout(bloc: &Bloc) -> bool {
    match bloc {
        Bloc::Décor { proprietes, bloc } => {
            crate::langage::callout::est_callout(proprietes) || contient_callout(bloc)
        }
        Bloc::Canonique(bloc) => contient_callout(bloc),
        Bloc::Place { contenu, .. } | Bloc::Garde(contenu) => contenu.iter().any(contient_callout),
        _ => false,
    }
}

/// Génère un bloc, suivi d'une ligne vide — la séparation de blocs de Typst.
/// Le premier caractère qui vient du **texte** : les littéraux et les
/// codes sont sautés, car ils ne posent jamais l'espace d'un signe.
fn premier_texte(inline: &[Inline]) -> Option<char> {
    for element in inline {
        let trouve = match element {
            Inline::Texte(texte) => texte.chars().next(),
            Inline::Gras(contenu)
            | Inline::Italique(contenu)
            | Inline::GrasItalique(contenu)
            | Inline::Note(contenu)
            | Inline::Couleur { contenu, .. }
            | Inline::Personne { contenu, .. } => premier_texte(contenu),
            Inline::Canonique(interne) => premier_texte(std::slice::from_ref(interne.as_ref())),
            Inline::Lien { texte, .. } => premier_texte(texte),
            Inline::LienInterne { texte, .. } => premier_texte(texte),
            _ => None,
        };

        if trouve.is_some() {
            return trouve;
        }
    }

    None
}

/// Le premier caractère logique d'une suite d'éléments — à travers le
/// balisage, jusqu'au texte.
///
/// Une citation, qui n'a pas de texte, vaut un caractère : ce qui la suit
/// mérite l'espace d'un mot, pas celle du vide.
fn premier_caractere(inline: &[Inline]) -> Option<char> {
    for element in inline {
        let trouve = match element {
            Inline::Texte(texte)
            | Inline::Litteral(texte)
            | Inline::Code(texte)
            | Inline::Formule(texte) => texte.chars().next(),
            Inline::Bible(elements) => crate::langage::references::afficher_elements(
                elements,
                &crate::mise_en_page::modele::References::default(),
            )
            .chars()
            .next(),
            Inline::BibleForme { elements, forme } => {
                crate::langage::references::afficher_elements_forme(
                    elements,
                    &crate::mise_en_page::modele::References::default(),
                    Some(*forme),
                )
                .chars()
                .next()
            }
            Inline::Gras(contenu)
            | Inline::Italique(contenu)
            | Inline::GrasItalique(contenu)
            | Inline::Souligne(contenu)
            | Inline::Barre(contenu)
            | Inline::Note(contenu)
            | Inline::Couleur { contenu, .. } => premier_caractere(contenu),
            Inline::Lien { texte, .. } => premier_caractere(texte),
            Inline::LienInterne { texte, .. } => premier_caractere(texte),
            // Une citation est un mot pour la typographie. Le glyphe de
            // renvoi n'est pas un guillemet : le prendre pour l'un ouvrait
            // une fausse citation et collait un `‹` devant `@clé`.
            Inline::Citation(_) => Some('a'),
            // Une date vaut un mot : ce qui la suit mérite l'espace d'un.
            Inline::Date(_) => Some('1'),
            // Une métadonnée rend une valeur : elle vaut un mot.
            Inline::Meta(_) => Some('m'),
            // Un terme du glossaire rend un mot — sa forme courte.
            Inline::Glo { .. } => Some('t'),
            // Une personne rend son nom ou sa forme explicite : un mot.
            Inline::Personne { contenu, .. } => premier_caractere(contenu).or(Some('p')),
            Inline::Canonique(interne) => premier_caractere(std::slice::from_ref(interne.as_ref())),
        };

        if trouve.is_some() {
            return trouve;
        }
    }

    None
}

// Le générateur porte déjà les règles, le décor et les deux index ; les
// personnes vues s'ajoutent à cette chaîne de rendu, pas à l'état du
// document. Un regroupement en structure déplacerait le problème sans le
// résoudre, et rendrait les appels récursifs moins lisibles.
#[allow(clippy::too_many_arguments)]
fn generer_bloc(
    bloc: &Bloc,
    out: &mut String,
    regles: &Regles,
    decor: &crate::mise_en_page::modele::Decor,
    index: &crate::langage::index_citations::IndexBiblique,
    index_personnes: &crate::langage::index_personnes::IndexPersonnes,
    personnes_vues: &mut std::collections::HashSet<String>,
    compteur_liens: &mut crate::langage::liens::CompteurLiens,
) {
    // La typographie court sur **tout le bloc** : le niveau des guillemets
    // et les espaces traversent les éléments, jamais isolés.
    let mut contexte = crate::langage::typographie::Contexte::neuf();
    match bloc {
        Bloc::Titre { niveau, contenu } => {
            out.push_str(&"=".repeat(*niveau as usize));
            out.push(' ');
            generer_inline(contenu, out, false, regles, &mut contexte, personnes_vues);
            let ancre = compteur_liens.titre(&crate::langage::schema::inline_texte_nu(contenu));
            out.push_str(&format!(" <{ancre}>"));
            out.push_str("\n\n");
        }
        Bloc::Paragraphe(contenu) => {
            generer_inline(contenu, out, true, regles, &mut contexte, personnes_vues);
            out.push_str("\n\n");
        }
        Bloc::Citation(contenu) => {
            out.push_str("#quote(block: true)[");
            generer_inline(contenu, out, false, regles, &mut contexte, personnes_vues);
            out.push_str("]\n\n");
        }
        Bloc::ListePuce(items) => {
            for item in items {
                out.push_str(&"  ".repeat(item.niveau));
                out.push_str("- ");
                generer_inline(
                    &item.contenu,
                    out,
                    false,
                    regles,
                    &mut contexte,
                    personnes_vues,
                );
                out.push('\n');
            }

            out.push('\n');
        }
        Bloc::ListeNumero(items) => {
            // Typst numérote avec `+`, et non avec un chiffre : il suit l'ordre
            // autant que l'usure des listes réordonnées.
            for item in items {
                out.push_str(&"  ".repeat(item.niveau));
                out.push_str("+ ");
                generer_inline(
                    &item.contenu,
                    out,
                    false,
                    regles,
                    &mut contexte,
                    personnes_vues,
                );
                out.push('\n');
            }

            out.push('\n');
        }
        Bloc::Brut(texte) => {
            out.push_str(texte);
            out.push_str("\n\n");
        }
        Bloc::Tableau {
            entete,
            lignes,
            alignements,
            titre,
        } => {
            // Le tableau Typst : ses colonnes, ses alignements, son
            // en-tête, puis les lignes — cellule à cellule. Il est construit
            // dans une chaîne locale pour pouvoir être le corps d'une figure
            // quand un titre lui donne une légende numérotée.
            let mut tableau = String::new();
            tableau.push_str("table(columns: ");
            tableau.push_str(&entete.len().to_string());
            tableau.push_str(", align: (");

            for (rang, alignement) in alignements.iter().enumerate() {
                if rang > 0 {
                    tableau.push_str(", ");
                }

                tableau.push_str(match alignement {
                    crate::langage::schema::Alignement::Gauche => "left",
                    crate::langage::schema::Alignement::Centre => "center",
                    crate::langage::schema::Alignement::Droite => "right",
                });
            }

            tableau.push_str("), table.header(");

            for (rang, cellule) in entete.iter().enumerate() {
                if rang > 0 {
                    tableau.push_str(", ");
                }

                tableau.push('[');
                generer_inline(
                    cellule,
                    &mut tableau,
                    false,
                    regles,
                    &mut contexte,
                    personnes_vues,
                );
                tableau.push(']');
            }

            tableau.push(')');

            for ligne in lignes {
                for cellule in ligne {
                    tableau.push_str(", [");
                    generer_inline(
                        cellule,
                        &mut tableau,
                        false,
                        regles,
                        &mut contexte,
                        personnes_vues,
                    );
                    tableau.push(']');
                }
            }

            tableau.push(')');

            let ancre = compteur_liens.tableau(titre.trim());

            if titre.trim().is_empty() {
                // Sans titre : un tableau nu, mais avec une ancre de rang
                // pour rester référençable.
                out.push('#');
                out.push_str(&tableau);
                out.push_str(&format!(" <{ancre}>\n\n"));
            } else {
                // Avec titre : une figure de type « table », avec son propre
                // compteur et son ancre, exactement comme une image légendée.
                out.push_str("#figure(\n  ");
                out.push_str(&tableau);
                out.push_str(",\n  caption: [");
                echapper_texte(titre.trim(), out, false);
                out.push_str("],\n  kind: \"table\",\n  supplement: [Tableau]");
                if !regles.numerotation_figures.is_empty() {
                    out.push_str(",\n  numbering: \"");
                    out.push_str(&regles.numerotation_figures);
                    out.push('"');
                }
                out.push_str(&format!(",\n) <{ancre}>\n\n"));
            }
        }
        Bloc::Formule(texte) => {
            // La formule est une équation à part : ses dollars la bornent,
            // et le contenu est du math Typst, mot pour mot.
            out.push_str("$\n");
            out.push_str(texte.trim());
            out.push_str("\n$\n\n");
        }
        Bloc::Separateur => {
            // Le séparateur horizontal Typst : `#line(length: 100%)`.
            out.push_str("#line(length: 100%)\n\n");
        }
        Bloc::Commentaire(_) => {
            // Un commentaire ne se rend pas : il vit dans le .tw seulement.
        }
        Bloc::LigneVide => {
            // Une ligne blanche volontaire : la même respiration qu'une
            // ligne de texte, sans paragraphe vide qui décalerait les
            // compteurs de titres ou de notes.
            out.push_str(&format!("#v({RESPIRATION})\n\n"));
        }
        Bloc::SautDePage => {
            out.push_str("#pagebreak()\n\n");
        }
        Bloc::Garde(_) => {
            // Les pages de garde ne passent pas par le corps : elles sont
            // composées avant le sommaire, par `generer_front_matter`.
        }
        Bloc::Place {
            proprietes,
            contenu,
        } => {
            // Un groupe entier, plusieurs blocs compris. Sans position
            // valable, il reste dans le flux : une source douteuse ne doit
            // jamais empêcher la composition du reste.
            let Some(placement) = placement_de(proprietes) else {
                for bloc in contenu {
                    generer_bloc(
                        bloc,
                        out,
                        regles,
                        decor,
                        index,
                        index_personnes,
                        personnes_vues,
                        compteur_liens,
                    );
                }
                return;
            };

            out.push_str("#place(");
            out.push_str(&placement);
            out.push_str(")[\n");

            let largeur = proprietes
                .obtenir("largeur")
                .filter(|valeur| crate::mise_en_page::modele::longueur_valide(valeur));
            if let Some(largeur) = largeur {
                out.push_str(&format!("#block(width: {largeur})[\n"));
            }

            for bloc in contenu {
                generer_bloc(
                    bloc,
                    out,
                    regles,
                    decor,
                    index,
                    index_personnes,
                    personnes_vues,
                    compteur_liens,
                );
            }

            if largeur.is_some() {
                out.push_str("]\n");
            }
            out.push_str("]\n\n");
        }
        Bloc::Image { légende, cible } => {
            // Une légende fait une figure numérotée ; sans elle, l'image
            // seule — pas de vide à composer. Dans les deux cas, l'élément
            // reçoit l'ancre qui le rend linkable.
            let ancre = compteur_liens.figure(&crate::langage::liens::texte_figure(légende, cible));

            if légende.is_empty() {
                out.push_str("#image(\"");
            } else {
                out.push_str("#figure(image(\"");
            }

            echapper_chaine(cible, out);

            if légende.is_empty() {
                out.push_str(&format!("\") <{ancre}>\n\n"));
            } else {
                out.push_str("\"), caption: [");
                generer_inline(légende, out, false, regles, &mut contexte, personnes_vues);
                out.push(']');
                // La forme de la numérotation, si les normes la choisissent.
                if !regles.numerotation_figures.is_empty() {
                    out.push_str(", numbering: \"");
                    out.push_str(&regles.numerotation_figures);
                    out.push('"');
                }
                out.push_str(&format!(") <{ancre}>\n\n"));
            }
        }
        Bloc::Décor { proprietes, bloc } => {
            // Un callout n'est pas un `#block` : showybox prend le relais et
            // reçoit le corps déjà généré, typographie comprise.
            if crate::langage::callout::est_callout(proprietes) {
                let mut interieur = String::new();
                generer_bloc(
                    bloc,
                    &mut interieur,
                    regles,
                    decor,
                    index,
                    index_personnes,
                    personnes_vues,
                    compteur_liens,
                );
                let rendu = crate::langage::callout::rendre_avec(
                    crate::langage::callout::type_de(proprietes),
                    crate::langage::callout::titre_de(proprietes),
                    interieur.trim_end(),
                    &regles.callouts.presets,
                    proprietes,
                );
                if let Some(placement) = placement_de(proprietes) {
                    out.push_str("#place(");
                    out.push_str(&placement);
                    out.push_str(")[\n");
                    out.push_str(rendu.trim_end());
                    out.push_str("\n]\n\n");
                } else {
                    out.push_str(&rendu);
                }
                return;
            }

            // Le manteau : `#block(...)` autour de ce que le bloc génère.
            // Les propriétés deviennent les arguments du bloc Typst — c'est
            // tout le décor, des bordures aux dégradés.
            let mut interieur = String::new();
            generer_bloc(
                bloc,
                &mut interieur,
                regles,
                decor,
                index,
                index_personnes,
                personnes_vues,
                compteur_liens,
            );
            let enveloppe = envelopper_proprietes_typst(proprietes, interieur.trim_end());

            let mut args_bloc = String::new();
            ecrire_proprietes_typst(proprietes, decor, &mut args_bloc);
            let rendu = if args_bloc.is_empty() {
                enveloppe
            } else {
                format!("#block({args_bloc})[\n{enveloppe}\n]")
            };

            if let Some(placement) = placement_de(proprietes) {
                out.push_str("#place(");
                out.push_str(&placement);
                out.push_str(")[\n");
                out.push_str(&rendu);
                out.push_str("\n]\n\n");
            } else {
                out.push_str(&rendu);
                out.push_str("\n\n");
            }
        }
        Bloc::Glossaire { tout } => {
            // La liste finale : glossarium ne montre que les termes
            // référencés, sauf `{{gs tout}}`. Le registre
            // `tw-glossaire` est posé en tête du document généré par
            // l'assemblage.
            if *tout {
                out.push_str("#print-glossary(tw-glossaire, show-all: true)\n\n");
            } else {
                out.push_str("#print-glossary(tw-glossaire)\n\n");
            }
        }
        Bloc::Sommaire => {
            // La table des matières : Typst la compose, avec son titre
            // dans la langue du document (bug-report-10, 1.3).
            out.push_str("#outline()\n\n");
        }
        Bloc::Bibliographie => {
            // La section bibliographie, à cette place — le branchement du
            // pipeline y pose les vrais fichiers (bug-report-9). Ni `full`
            // ni style ici : les normes décident si la liste porte toutes
            // les notices ou seulement les œuvres citées, et le style s'y
            // ajoute ensuite. Un `full: true` écrit en dur imprimait tout
            // un export Zotero, même les notices jamais citées.
            out.push_str("#bibliography(\"references.bib\")\n\n");
        }
        Bloc::IndexBiblique => {
            out.push_str(&index.rendre_typst());
        }
        Bloc::IndexPersonnes => {
            out.push_str(&index_personnes.rendre_typst());
        }
        Bloc::Chart(chart) => match crate::langage::chart::rendre(chart) {
            Ok(code) => out.push_str(&code),
            Err(erreur) => out.push_str(&format!("// graphique invalide : {erreur}\n\n")),
        },
        Bloc::Graphique {
            type_,
            titre,
            donnees,
        } => {
            // Les anciens `{{gr}` passent aussi par primaviz : un seul
            // moteur de graphiques, et les documents existants continuent de
            // se composer sans cetz.
            let type_ = match type_.as_str() {
                "ligne" | "line" => "line",
                "secteur" | "pie" => "pie",
                _ => "bar",
            };
            let donnees = donnees
                .iter()
                .map(|(label, valeur)| format!("\"{}\",{valeur}", label.replace('"', "\"\"")))
                .collect::<Vec<_>>()
                .join("\n");
            let chart = crate::langage::schema::Chart {
                type_: type_.to_string(),
                titre: titre.clone(),
                valeurs: false,
                donnees,
                ..crate::langage::schema::Chart::default()
            };
            match crate::langage::chart::rendre(&chart) {
                Ok(code) => out.push_str(&code),
                Err(erreur) => out.push_str(&format!("// graphique invalide : {erreur}\n\n")),
            }
        }
        Bloc::Canonique(interne) => {
            generer_bloc(
                interne,
                out,
                regles,
                decor,
                index,
                index_personnes,
                personnes_vues,
                compteur_liens,
            );
        }
    }
}

/// Génère une suite d'éléments inline.
///
/// `debut_de_ligne` dit que le premier caractère écrit tombe en tête de ligne :
/// une `-`, un `+`, un `=` ou un `/` y ouvrirait une liste ou un titre, et doit
/// donc être échappé.
fn generer_inline(
    inline: &[Inline],
    out: &mut String,
    debut_de_ligne: bool,
    regles: &Regles,
    contexte: &mut crate::langage::typographie::Contexte,
    personnes_vues: &mut std::collections::HashSet<String>,
) {
    generer_inline_dans(
        inline,
        out,
        debut_de_ligne,
        regles,
        contexte,
        false,
        personnes_vues,
    );
}

/// Le même générateur, avec le savoir « suis-je dans une note ? ». Les
/// citations d'une note portent un repère distinct : l'index peut alors
/// marquer leur page d'un `n`, comme `6n`.
fn generer_inline_dans(
    inline: &[Inline],
    out: &mut String,
    debut_de_ligne: bool,
    regles: &Regles,
    contexte: &mut crate::langage::typographie::Contexte,
    dans_note: bool,
    personnes_vues: &mut std::collections::HashSet<String>,
) {
    let mut en_tete = debut_de_ligne;

    for (rang, element) in inline.iter().enumerate() {
        // Ce qui suit, à travers le balisage : la fin d'un élément n'est
        // pas la fin du texte.
        contexte.suivant = premier_caractere(&inline[rang + 1..]);
        contexte.suivant_texte = premier_texte(&inline[rang + 1..]);
        contexte.suivant_citation = matches!(inline.get(rang + 1), Some(Inline::Citation(_)));

        match element {
            Inline::Bible(elements) => {
                out.push_str(&crate::langage::references::afficher_elements_typst(
                    elements,
                    &regles.references,
                    None,
                ));
                out.push_str(&crate::langage::index_citations::reperes_typst(
                    elements, dans_note,
                ));
            }
            Inline::BibleForme { elements, forme } => {
                out.push_str(&crate::langage::references::afficher_elements_typst(
                    elements,
                    &regles.references,
                    Some(*forme),
                ));
                out.push_str(&crate::langage::index_citations::reperes_typst(
                    elements, dans_note,
                ));
            }
            Inline::Texte(texte) => {
                // La typographie de la langue d'abord, l'échappement Typst
                // ensuite — et l'insécable devient `~`. Un tilde tapé, lui,
                // a été échappé : il reste un tilde.
                let compose = appliquer_dans(texte, regles, contexte);
                // Les siècles se **déclarent** maintenant (`{{d XIXs}}`) —
                // la recherche hasardeuse est partie (2026-11-03).
                let mut echappe = String::new();
                echapper_texte(&compose, &mut echappe, en_tete);
                // Les marqueurs de siècles deviennent leur code APRÈS
                // l'échappement — avant, le `#` mourait dans le texte.
                out.push_str(&super::typographie::substituer_siecles(
                    &echappe.replace('\u{A0}', "~"),
                ));

                if compose.chars().any(|c| !c.is_whitespace()) {
                    en_tete = false;
                }
            }
            Inline::Litteral(texte) => {
                contexte.precedent = texte.chars().last().or(contexte.precedent);
                contexte.venant_du_guillemet = false;
                // Un littéral est la promesse de la grammaire : aucune
                // interprétation, ni syntaxique, ni typographique.
                echapper_texte(texte, out, en_tete);

                if texte.chars().any(|c| !c.is_whitespace()) {
                    en_tete = false;
                }
            }
            Inline::Gras(contenu) => {
                out.push('*');
                generer_inline_dans(
                    contenu,
                    out,
                    false,
                    regles,
                    contexte,
                    dans_note,
                    personnes_vues,
                );
                out.push('*');
                en_tete = false;
            }
            Inline::Italique(contenu) => {
                out.push('_');
                generer_inline_dans(
                    contenu,
                    out,
                    false,
                    regles,
                    contexte,
                    dans_note,
                    personnes_vues,
                );
                out.push('_');
                en_tete = false;
            }
            Inline::GrasItalique(contenu) => {
                out.push_str("*_");
                generer_inline_dans(
                    contenu,
                    out,
                    false,
                    regles,
                    contexte,
                    dans_note,
                    personnes_vues,
                );
                out.push_str("_*");
                en_tete = false;
            }
            Inline::Souligne(contenu) => {
                out.push_str("#underline[");
                generer_inline_dans(
                    contenu,
                    out,
                    false,
                    regles,
                    contexte,
                    dans_note,
                    personnes_vues,
                );
                out.push(']');
                en_tete = false;
            }
            Inline::Barre(contenu) => {
                out.push_str("#strike[");
                generer_inline_dans(
                    contenu,
                    out,
                    false,
                    regles,
                    contexte,
                    dans_note,
                    personnes_vues,
                );
                out.push(']');
                en_tete = false;
            }
            Inline::Code(texte) => {
                out.push('`');
                out.push_str(texte);
                out.push('`');
                en_tete = false;
                contexte.precedent = texte.chars().last().or(contexte.precedent);
                contexte.venant_du_guillemet = false;
            }
            Inline::Date(spec) => {
                // La date se compose avec les mots des normes, puis
                // traverse l'échappement comme le texte — les marqueurs de
                // petite capitale et d'exposant y survivent.
                let compose = crate::langage::dates::analyser(spec)
                    .map(|date| crate::langage::dates::rendre(&date, &regles.dates))
                    .unwrap_or_default();
                let mut echappe = String::new();
                echapper_texte(&compose, &mut echappe, false);
                out.push_str(&super::typographie::substituer_siecles(&echappe));
            }
            Inline::Meta(cle) => {
                // Même source que les quick parts de l'en-tête : la valeur
                // vient de `metadonnees.toml`, passée en `sys.inputs` à la
                // compilation. Une clé absente ne casse pas le document.
                out.push_str("#sys.inputs.at(\"");
                echapper_chaine(cle, out);
                out.push_str("\", default: \"\")");
                en_tete = false;
                contexte.precedent = None;
                contexte.venant_du_guillemet = false;
            }
            Inline::Glo {
                cle,
                majuscule,
                pluriel,
            } => {
                // Le terme du glossaire appelle glossarium — la fonction
                // porte la majuscule et le pluriel. La clé est un
                // identifiant (le parseur l'a dit), elle ne s'échappe pas.
                let fonction = match (*majuscule, *pluriel) {
                    (false, false) => "gls",
                    (false, true) => "glspl",
                    (true, false) => "Gls",
                    (true, true) => "Glspl",
                };
                out.push_str(&format!("#{fonction}(\"{cle}\")"));
                en_tete = false;
                contexte.precedent = None;
                contexte.venant_du_guillemet = false;
            }
            Inline::Personne { cle, contenu } => {
                // Le corps de la balise est une petite expression de rendu :
                // vide ou `auto` = règles de première mention et de reprise,
                // mot réservé = forme nommée, jetons séparés par `+` = champs
                // choisis, `image` = portrait associé à la fiche.
                // Le suivi de première mention est propre au texte de cette
                // génération : afficher le portrait ne consomme pas la première
                // mention nominative.
                use crate::langage::index_personnes::{
                    EtatImagePersonne, ExpressionPersonne, entree_ou_catalogue,
                    resoudre_image_personne,
                };

                let expression = crate::langage::index_personnes::expression_personne(contenu);

                if let ExpressionPersonne::Image {
                    largeur,
                    hauteur,
                    legende,
                } = expression
                {
                    let entree = entree_ou_catalogue(&regles.personnes, cle);
                    match resoudre_image_personne(regles.racine_projet.as_deref(), entree, cle) {
                        EtatImagePersonne::Locale(relatif) => {
                            let mut appel = String::from("image(\"");
                            echapper_chaine(&relatif, &mut appel);
                            appel.push('"');
                            if let Some(l) = &largeur {
                                appel.push_str(", width: ");
                                appel.push_str(l);
                            }
                            if let Some(h) = &hauteur {
                                appel.push_str(", height: ");
                                appel.push_str(h);
                            }
                            appel.push(')');

                            if let Some(cap) = &legende {
                                out.push_str("#figure(");
                                out.push_str(&appel);
                                out.push_str(", caption: [");
                                echapper_texte(cap, out, false);
                                out.push(']');
                                if !regles.numerotation_figures.is_empty() {
                                    out.push_str(", numbering: \"");
                                    out.push_str(&regles.numerotation_figures);
                                    out.push('"');
                                }
                                out.push(')');
                            } else {
                                out.push('#');
                                out.push_str(&appel);
                            }
                        }
                        EtatImagePersonne::EnAttenteUrl { nom, .. } => {
                            out.push_str("#text(style: \"italic\")[");
                            echapper_texte(
                                &format!("[image de {nom} — téléchargement…]"),
                                out,
                                false,
                            );
                            out.push(']');
                        }
                        EtatImagePersonne::ManquanteLocale { nom, chemin } => {
                            out.push_str("#text(style: \"italic\")[");
                            echapper_texte(
                                &format!("[image introuvable : {nom} ({chemin})]"),
                                out,
                                false,
                            );
                            out.push(']');
                        }
                        EtatImagePersonne::Absente { nom } => {
                            out.push_str("#text(style: \"italic\")[");
                            echapper_texte(&format!("[aucune image : {nom}]"), out, false);
                            out.push(']');
                        }
                    }

                    out.push_str(&crate::langage::index_personnes::reperes_typst(
                        cle, dans_note,
                    ));
                    en_tete = false;
                    contexte.precedent = Some('p');
                    contexte.venant_du_guillemet = false;
                    continue;
                }

                let entree = regles.personnes.entree(cle);
                let auto = matches!(expression, ExpressionPersonne::Auto);
                let premiere = personnes_vues.insert(cle.clone());

                let expression = match expression {
                    ExpressionPersonne::Auto => {
                        let forme = if premiere {
                            regles.index_personnes.forme_premiere
                        } else {
                            regles.index_personnes.forme_suivantes
                        };
                        ExpressionPersonne::Forme(forme)
                    }
                    autre => autre,
                };

                match expression {
                    ExpressionPersonne::Simple => {
                        let nom = entree
                            .map(|entree| entree.nom_simple_affiche())
                            .unwrap_or(cle);
                        echapper_texte(nom, out, false);
                    }
                    ExpressionPersonne::Forme(forme) => {
                        let nom = entree.map(|entree| entree.nom_pour(forme)).unwrap_or(cle);
                        echapper_texte(nom, out, false);
                    }
                    ExpressionPersonne::Champs(champs) => {
                        if let Some(entree) = entree {
                            let texte = crate::langage::index_personnes::rendre_champs(
                                &champs,
                                entree,
                                &regles.index_personnes,
                            );
                            echapper_texte(&texte, out, false);
                        } else {
                            echapper_texte(cle, out, false);
                        }
                    }
                    ExpressionPersonne::Texte => {
                        generer_inline_dans(
                            contenu,
                            out,
                            false,
                            regles,
                            contexte,
                            dans_note,
                            personnes_vues,
                        );
                    }
                    ExpressionPersonne::Auto | ExpressionPersonne::Image { .. } => {
                        unreachable!("auto et image sont résolus avant")
                    }
                }

                // Les dates ne s'ajoutent automatiquement qu'avec la règle
                // `auto` ; `nom+dates` les demande explicitement.
                if auto
                    && regles.index_personnes.afficher_dates
                    && (premiere || !regles.index_personnes.dates_premiere_seulement)
                    && let Some(entree) = entree
                    && let Some(dates) = entree.dates_pour(regles.index_personnes.dates_forme)
                {
                    out.push_str(" (");
                    echapper_texte(&dates, out, false);
                    out.push(')');
                }

                out.push_str(&crate::langage::index_personnes::reperes_typst(
                    cle, dans_note,
                ));
                en_tete = false;
                contexte.precedent = Some('p');
                contexte.venant_du_guillemet = false;
            }
            Inline::Couleur { couleur, contenu } => {
                out.push_str("#text(fill: ");
                out.push_str(&expression_couleur(couleur));
                out.push_str(")[");
                generer_inline_dans(
                    contenu,
                    out,
                    false,
                    regles,
                    contexte,
                    dans_note,
                    personnes_vues,
                );
                out.push(']');
                en_tete = false;
            }
            Inline::Citation(references) => {
                if dans_note && regles.citations_en_notes {
                    generer_citation_dans_note(references, regles, out);
                } else {
                    generer_citation(references, out);
                }
                // Une citation est un mot pour la typographie : sans cela,
                // un guillemet fermant qui suit immédiatement croyait que le
                // dernier caractère était encore une espace et n'ajoutait
                // pas son insécable.
                contexte.precedent = Some('a');
                contexte.venant_du_guillemet = false;
                en_tete = false;
            }
            Inline::Note(contenu) => {
                // Une note qui n'est **que** la citation — éventuellement
                // suivie de sa ponctuation : c'est la citation qui porte la
                // note. La laisser à Typst donne exactement la forme de note
                // du style — auteur, titre, **localisateur compris** — là où
                // une notice ne saurait pas appliquer la forme du `.csl`.
                //
                // La ponctuation finale sort de la note : elle appartient à
                // la phrase, et c'est aussi ce qui permet à la citation de
                // rester seule dans sa note.
                if regles.citations_en_notes
                    && let Some((references, ponctuation)) = citation_seule(contenu)
                {
                    generer_citation(references, out);

                    if !ponctuation.is_empty() {
                        echapper_texte(ponctuation, out, false);
                    }

                    contexte.precedent = Some('a');
                    contexte.venant_du_guillemet = false;
                } else {
                    out.push_str("#footnote[");
                    generer_inline_dans(
                        contenu,
                        out,
                        false,
                        regles,
                        contexte,
                        true,
                        personnes_vues,
                    );
                    out.push(']');
                }
                en_tete = false;
            }
            Inline::Formule(texte) => {
                out.push('$');
                out.push_str(texte);
                out.push('$');
            }
            Inline::Lien { texte, cible } => {
                out.push_str("#link(\"");
                echapper_chaine(cible, out);
                out.push_str("\")[");
                generer_inline_dans(
                    texte,
                    out,
                    false,
                    regles,
                    contexte,
                    dans_note,
                    personnes_vues,
                );
                out.push(']');
                en_tete = false;
            }
            Inline::LienInterne {
                texte, reference, ..
            } => {
                out.push_str("#link(<");
                out.push_str(reference);
                out.push_str(">)[");
                if let Some(affichage) = super::liens::affichage_du_lien(texte) {
                    match affichage {
                        super::liens::AffichageLien::Chapitre => {
                            out.push_str("chapitre #context counter(heading)");
                        }
                        super::liens::AffichageLien::Figure => {
                            let prefixe = regles.legende_prefixe.trim();
                            out.push_str(if prefixe.is_empty() {
                                "Figure"
                            } else {
                                prefixe
                            });
                            out.push_str(" #context counter(figure.where(kind: \"image\"))");
                        }
                        super::liens::AffichageLien::Tableau => {
                            out.push_str("Tableau #context counter(figure.where(kind: \"table\"))");
                        }
                        super::liens::AffichageLien::Page => {
                            out.push_str("page #context counter(page)");
                        }
                    }
                    out.push_str(&format!(".display(at: <{reference}>)"));
                } else {
                    generer_inline_dans(
                        texte,
                        out,
                        false,
                        regles,
                        contexte,
                        dans_note,
                        personnes_vues,
                    );
                }
                out.push(']');
                en_tete = false;
            }
            Inline::Canonique(interne) => {
                generer_inline_dans(
                    std::slice::from_ref(interne.as_ref()),
                    out,
                    en_tete,
                    regles,
                    contexte,
                    dans_note,
                    personnes_vues,
                );
                en_tete = false;
            }
        }
    }
}

/// Génère un appel de citation.
///
/// Une seule référence s'écrit `@clé[p. 45]` : elle rend elle-même sa note.
/// Plusieurs références partagent **une** note, et c'est là que tout se joue :
/// le style de notes regroupe les appels `#cite` **qui se suivent, séparés par
/// un espace** — un point-virgule entre eux serait avalé —, alors que des
/// `@clé` juxtaposés donneraient autant de notes que de références. Mesuré sur
/// le compilateur : c'est toute la raison de cette forme.
pub fn generer_citation(references: &[Reference], out: &mut String) {
    if references.len() == 1 {
        let reference = &references[0];
        out.push('@');
        out.push_str(&reference.cle);

        if let Some(page) = &reference.page {
            out.push('[');
            echapper_texte(page, out, false);
            out.push(']');
        }

        return;
    }

    for (index, reference) in references.iter().enumerate() {
        if index > 0 {
            out.push(' ');
        }

        out.push_str("#cite(<");
        out.push_str(&reference.cle);
        out.push('>');

        if let Some(page) = &reference.page {
            out.push_str(", supplement: [");
            echapper_texte(page, out, false);
            out.push(']');
        }

        out.push(')');
    }
}

/// Génère un appel bibliographique **déjà dans une note de bas de page**.
///
/// Un `@clé` ordinaire demande au style de notes de créer une note. Le placer
/// dans `#footnote[…]` créerait donc une note dans la note. La forme `full`
/// affiche directement la notice — auteur, titre, éditeur, année — sans
/// nouvelle note.
///
/// La notice suit la mise en page **bibliographique** du style, qui n'a pas
/// d'emplacement de localisateur : la page écrite par l'auteur ne peut donc
/// pas traverser le style. Elle suit la notice après une virgule, **telle
/// que l'auteur l'a écrite** : l'application n'ajoute aucun mot — c'est le
/// fichier `.csl` qui dicte la forme des citations, et lui seul. La forme
/// bibliographique d'un style de notes ne finit pas par un point — mesuré sur
/// les styles de notes du moteur —, la virgule ne double donc jamais la
/// ponctuation de la notice.
fn generer_citation_dans_note(references: &[Reference], regles: &Regles, out: &mut String) {
    for (index, reference) in references.iter().enumerate() {
        if index > 0 {
            out.push_str(" ; ");
        }

        out.push_str("#cite(<");
        out.push_str(&reference.cle);
        out.push('>');

        match regles.style_note_inline.as_deref() {
            // Le style dérivé : sa mise en page bibliographique **est** celle
            // des citations. La note reçoit donc la forme du `.csl` —
            // localisateur compris — et la page y entre comme supplément,
            // pour que le style la compose lui-même.
            Some(style) => {
                out.push_str(", form: \"full\", style: \"");
                echapper_chaine(style, out);
                out.push('"');

                if let Some(page) = &reference.page {
                    out.push_str(", supplement: [");
                    echapper_texte(page, out, false);
                    out.push(']');
                }

                out.push(')');
            }
            // Sans dérivation, la mise en page bibliographique ne connaît pas
            // le localisateur : la page le suit telle qu'écrite.
            None => {
                out.push_str(", form: \"full\")");

                if let Some(page) = &reference.page {
                    out.push_str(", ");
                    echapper_texte(page, out, false);
                }
            }
        }
    }
}

/// Une note qui n'est qu'une citation, suivie de sa ponctuation.
///
/// Rend la citation et la ponctuation à écrire **après** la note — la phrase
/// garde son point, et la note reste la citation seule, que le style compose.
fn citation_seule(contenu: &[Inline]) -> Option<(&[Reference], &str)> {
    match contenu {
        [Inline::Citation(references)] => Some((references, "")),
        [Inline::Citation(references), Inline::Texte(ponctuation)]
            if !ponctuation.is_empty() && est_ponctuation(ponctuation) =>
        {
            Some((references, ponctuation))
        }
        _ => None,
    }
}

/// La ponctuation qui peut suivre une note sans en changer le sens.
fn est_ponctuation(texte: &str) -> bool {
    texte.chars().all(|caractere| {
        caracteres_ponctuation(caractere) || matches!(caractere, '.' | ',' | ';' | ':')
    })
}

/// Les caractères de ponctuation fermante et les points de suspension.
fn caracteres_ponctuation(caractere: char) -> bool {
    matches!(
        caractere,
        '!' | '?' | ')' | ']' | '»' | '…' | '"' | '\'' | '’'
    )
}

/// Écrit du texte en échappant ce que Typst lirait comme du balisage.
pub(crate) fn echapper_texte(texte: &str, out: &mut String, debut_de_ligne: bool) {
    // La tête de ligne tient jusqu'au premier caractère utile : un
    // marqueur après un blanc l'est tout autant qu'au premier rang, et
    // Typst en ferait une liste ou un titre.
    let mut tete = debut_de_ligne;

    for caractere in texte.chars() {
        let echappe = match caractere {
            '\\' | '#' | '*' | '_' | '`' | '$' | '@' | '^' | '<' | '>' | '[' | ']' | '~' => true,
            // En tête de ligne seulement : ailleurs, ces signes sont du texte.
            '-' | '+' | '=' | '/' => tete,
            _ => false,
        };

        if echappe {
            out.push('\\');
        }

        out.push(caractere);

        if !caractere.is_whitespace() {
            tete = false;
        }
    }
}

/// Écrit une cible de lien dans une chaîne Typst.
///
/// Une chaîne n'a que deux escapements — la barre oblique et le guillemet —,
/// mais les deux y sont obligés : une cible qui en porterait un romprait la
/// chaîne, et le document ne compilerait plus.
/// Les propriétés deviennent les arguments d'un bloc Typst.
///
/// **Les noms prennent leurs mesures dans les normes du document** :
/// `encadré` y trouve sa couleur, son épaisseur, son rayon et sa marge ;
/// `plein` y trouve son remplissage. Une mesure explicite passe par-dessus
/// — l'exception est possible, mais elle n'est pas la règle.
///
/// Une clé que la table ne connaît pas passe telle quelle : le Typst reste
/// le maître du rendu, et c'est lui qui dira s'il la comprend.
/// La position d'un groupe placé sur la page, telle que `{{place …}}`.
///
/// Les valeurs sont volontairement peu nombreuses et **sémantiques** : le
/// placement se choisit dans la source, les mesures restent aux normes. Une
/// valeur inconnue ne produit aucun `#place` : elle reste dans le `.tw` sans
/// empêcher la composition.
fn placement_de(proprietes: &crate::langage::schema::Proprietes) -> Option<String> {
    let position = proprietes
        .obtenir("position")
        .and_then(crate::langage::schema::Proprietes::position_canonique);
    let x = proprietes
        .obtenir("x")
        .filter(|valeur| crate::mise_en_page::modele::longueur_valide(valeur));
    let y = proprietes
        .obtenir("y")
        .filter(|valeur| crate::mise_en_page::modele::longueur_valide(valeur));

    if position.is_none() && x.is_none() && y.is_none() {
        return None;
    }

    // Sans position nommée, les coordonnées se lisent depuis le coin
    // supérieur gauche. C'est le repère le moins surprenant pour un auteur
    // qui écrit `x=` et `y=` sans autre intention.
    let ancre = match position.unwrap_or("haut-gauche") {
        "haut" => "top + center",
        "centre" => "horizon + center",
        "bas" => "bottom + center",
        "gauche" => "horizon + left",
        "droite" => "horizon + right",
        "haut-gauche" => "top + left",
        "haut-droite" => "top + right",
        "bas-gauche" => "bottom + left",
        "bas-droite" => "bottom + right",
        _ => return None,
    };

    let mut arguments = vec![ancre.to_string()];
    if let Some(x) = x {
        arguments.push(format!("dx: {x}"));
    }
    if let Some(y) = y {
        arguments.push(format!("dy: {y}"));
    }

    Some(arguments.join(", "))
}

fn est_booleen_vrai(valeur: &str) -> Option<bool> {
    match valeur.trim().to_ascii_lowercase().as_str() {
        "true" | "oui" | "vrai" | "1" => Some(true),
        "false" | "non" | "faux" | "0" => Some(false),
        _ => None,
    }
}

fn envelopper_proprietes_typst(
    proprietes: &crate::langage::schema::Proprietes,
    contenu: &str,
) -> String {
    let mut texte_args: Vec<String> = Vec::new();
    let mut par_args: Vec<String> = Vec::new();
    let mut alignement: Option<&str> = None;
    let mut colonnes: Option<String> = None;
    let mut gouttiere: Option<String> = None;
    let mut rotation: Option<String> = None;
    let mut echelle: Option<String> = None;

    for nom in &proprietes.noms {
        match nom.as_str() {
            "centré" | "centre" => alignement = Some("center"),
            "droite" => alignement = Some("right"),
            "gauche" => alignement = Some("left"),
            "justifié" | "justifie" => par_args.push("justify: true".to_string()),
            "italique" => texte_args.push("style: \"italic\"".to_string()),
            "gras" => texte_args.push("weight: \"bold\"".to_string()),
            _ => {}
        }
    }

    for (cle, valeur) in &proprietes.paires {
        match cle.as_str() {
            "alignement" | "align" => {
                alignement = match valeur.trim().to_ascii_lowercase().as_str() {
                    "gauche" | "left" => Some("left"),
                    "centre" | "centré" | "center" => Some("center"),
                    "droite" | "right" => Some("right"),
                    _ => None,
                };
            }
            "police" | "font" => {
                let mut echap = String::new();
                echapper_chaine(valeur.trim().trim_matches('"'), &mut echap);
                texte_args.push(format!("font: \"{echap}\""));
            }
            "taille" | "size" => texte_args.push(format!("size: {}", valeur.trim())),
            "couleur" | "color" => {
                texte_args.push(format!("fill: {}", couleur_en_typst(valeur)));
            }
            "interligne" | "leading" => par_args.push(format!("leading: {}", valeur.trim())),
            "retrait" => par_args.push(format!("first-line-indent: {}", valeur.trim())),
            "espacement_par" => par_args.push(format!("spacing: {}", valeur.trim())),
            "justifie" | "justifié" | "justify" => {
                let b = est_booleen_vrai(valeur).unwrap_or(true);
                par_args.push(format!("justify: {b}"));
            }
            "colonnes" | "columns" => colonnes = Some(valeur.trim().to_string()),
            "gouttiere" | "gouttière" | "gutter" => gouttiere = Some(valeur.trim().to_string()),
            "rotation" | "angle" => rotation = Some(valeur.trim().to_string()),
            "echelle" | "échelle" | "scale" => echelle = Some(valeur.trim().to_string()),
            _ => {}
        }
    }

    let mut resultat = contenu.to_string();

    if !texte_args.is_empty() {
        resultat = format!("#text({})[{resultat}]", texte_args.join(", "));
    }
    if !par_args.is_empty() {
        resultat = format!("#par({})[{resultat}]", par_args.join(", "));
    }
    if let Some(n) = colonnes {
        if let Some(g) = gouttiere {
            resultat = format!("#columns({n}, gutter: {g})[\n{resultat}\n]");
        } else {
            resultat = format!("#columns({n})[\n{resultat}\n]");
        }
    }
    if let Some(align) = alignement {
        resultat = format!("#align({align})[\n{resultat}\n]");
    }
    if let Some(e) = echelle {
        resultat = format!("#scale({e})[{resultat}]");
    }
    if let Some(r) = rotation {
        resultat = format!("#rotate({r})[{resultat}]");
    }

    resultat
}

fn ecrire_proprietes_typst(
    proprietes: &crate::langage::schema::Proprietes,
    decor: &crate::mise_en_page::modele::Decor,
    out: &mut String,
) {
    // Les arguments résolus, dans l'ordre : les noms d'abord.
    let mut arguments: Vec<(&str, String)> = Vec::new();

    for nom in &proprietes.noms {
        match nom.as_str() {
            "encadré" | "encadre" => {
                arguments.push((
                    "stroke",
                    format!(
                        "(paint: {}, thickness: {})",
                        couleur_en_typst(&decor.couleur),
                        decor.epaisseur
                    ),
                ));
                arguments.push(("radius", decor.rayon.clone()));
                arguments.push(("inset", decor.marge.clone()));
            }
            "plein" => arguments.push(("fill", couleur_en_typst(&decor.remplissage))),
            "insécable" | "insecable" | "non-secable" => {
                arguments.push(("breakable", "false".to_string()));
            }
            "collant" => arguments.push(("sticky", "true".to_string())),
            "rogné" | "rogne" => arguments.push(("clip", "true".to_string())),
            "ombre" => {
                arguments.push(("fill", "luma(250)".to_string()));
                arguments.push(("stroke", "0.5pt + luma(200)".to_string()));
                arguments.push(("radius", "4pt".to_string()));
                arguments.push(("inset", "10pt".to_string()));
            }
            // Un nom géré ailleurs (alignement, style de texte) ou inconnu
            // n'ajoute rien à `#block(...)`.
            _ => {}
        }
    }

    // Les paires libres : la valeur d'une couleur se compose, le reste
    // est du Typst et ne bouge pas.
    for (cle, valeur) in &proprietes.paires {
        // Propriétés de page (`position`/`x`/`y`) ou d'enveloppe typographique.
        if matches!(
            cle.as_str(),
            "position"
                | "x"
                | "y"
                | "alignement"
                | "align"
                | "police"
                | "font"
                | "taille"
                | "size"
                | "couleur"
                | "color"
                | "interligne"
                | "leading"
                | "retrait"
                | "espacement_par"
                | "justifie"
                | "justifié"
                | "justify"
                | "colonnes"
                | "columns"
                | "gouttiere"
                | "gouttière"
                | "gutter"
                | "rotation"
                | "angle"
                | "echelle"
                | "échelle"
                | "scale"
        ) {
            continue;
        }

        let (argument, valeur_typst) = match cle.as_str() {
            "largeur" => ("width", valeur.clone()),
            "hauteur" => ("height", valeur.clone()),
            "bordure" => ("stroke", couleur_en_typst(valeur)),
            "remplissage" | "fond" => ("fill", couleur_en_typst(valeur)),
            "rayon" => ("radius", valeur.clone()),
            "marge" | "marge_int" => ("inset", valeur.clone()),
            "marge_ext" => ("outset", valeur.clone()),
            "espace" => ("spacing", valeur.clone()),
            "espace_avant" | "avant" => ("above", valeur.clone()),
            "espace_apres" | "après" | "apres" => ("below", valeur.clone()),
            "coupure" | "rupture" | "secable" | "sécable" => (
                "breakable",
                est_booleen_vrai(valeur)
                    .map(|b| b.to_string())
                    .unwrap_or_else(|| valeur.clone()),
            ),
            "rognage" => (
                "clip",
                est_booleen_vrai(valeur)
                    .map(|b| b.to_string())
                    .unwrap_or_else(|| valeur.clone()),
            ),
            "collant" => (
                "sticky",
                est_booleen_vrai(valeur)
                    .map(|b| b.to_string())
                    .unwrap_or_else(|| valeur.clone()),
            ),
            autre => (autre, valeur.clone()),
        };

        // La mesure explicite remplace la résolue : l'exception gagne.
        match arguments.iter_mut().find(|(nom, _)| *nom == argument) {
            Some(place) => place.1 = valeur_typst,
            None => arguments.push((argument, valeur_typst)),
        }
    }

    for (position, (nom, valeur)) in arguments.iter().enumerate() {
        if position > 0 {
            out.push_str(", ");
        }

        out.push_str(nom);
        out.push_str(": ");
        out.push_str(valeur);
    }
}

fn echapper_chaine(texte: &str, out: &mut String) {
    for caractere in texte.chars() {
        if matches!(caractere, '\\' | '"') {
            out.push('\\');
        }

        out.push(caractere);
    }
}

/// La couleur, telle que Typst la veut dans une expression.
///
/// La syntaxe écrit `#ff0000` : c'est du texte pour Typst, dont `rgb()`
/// est la seule voie. Les expressions déjà faites — `rgb(255, 0, 0)` — et
/// les noms — `red` — passent tels quels.
fn expression_couleur(couleur: &str) -> String {
    let nu = couleur.trim();

    if nu.starts_with('#') {
        return format!("rgb(\"{nu}\")");
    }

    nu.to_string()
}

/// Une couleur, en Typst.
///
/// Un hexadécimal nu — `#1e1e2e` — est invalide dans le code Typst : le
/// `#` y ouvre un appel. Il devient `rgb("#1e1e2e")`. Une expression —
/// `rgb(...)`, un dégradé — est déjà du Typst, et ne bouge pas.
fn couleur_en_typst(valeur: &str) -> String {
    let valeur = valeur.trim();

    if valeur.starts_with('#') {
        return format!("rgb(\"{valeur}\")");
    }

    match valeur.to_lowercase().as_str() {
        "noir" => "black",
        "blanc" => "white",
        "gris" => "gray",
        "argent" => "silver",
        "rouge" => "red",
        "bordeaux" => "maroon",
        "orange" => "orange",
        "jaune" => "yellow",
        "vert" => "green",
        "citron" => "lime",
        "sarcelle" => "teal",
        "cyan" => "aqua",
        "bleu" => "blue",
        "marine" => "navy",
        "violet" => "purple",
        "magenta" => "fuchsia",
        _ => valeur,
    }
    .to_string()
}

#[cfg(test)]
mod tests {

    /// Un marqueur de bloc après un blanc est un marqueur : Typst en
    /// ferait une liste. Le rempart tient toute la tête de ligne.
    /// Le bloc se génère tout entier, contexte compris — la porte de la
    /// sonde typographique.
    fn generer_inline_en_clair(
        bloc: &[Inline],
        regles: &crate::langage::typographie::Regles,
    ) -> String {
        let mut out = String::new();
        let mut contexte = crate::langage::typographie::Contexte::neuf();
        super::generer_inline(
            bloc,
            &mut out,
            false,
            regles,
            &mut contexte,
            &mut std::collections::HashSet::new(),
        );
        out
    }

    /// Les cinq défauts nommés par la feuille de route (phase 2, point 2.3) :
    /// le traitement typographique court sur tout le bloc, et chaque forme
    /// attendue doit sortir du générateur.
    #[test]
    fn le_traitement_typographique_tient_ses_cinq_defauts() {
        let regles = crate::langage::typographie::Regles::francaise();
        let texte = |mot: &str| Inline::Texte(mot.to_string());

        // 1. L'insécable aux frontières d'éléments : le point-virgule ouvre
        //    un élément de mise en forme, et l'espace le précède encore.
        let sortie =
            generer_inline_en_clair(&[texte("a"), Inline::Gras(vec![texte("; b")])], &regles);
        assert_eq!(sortie, "a*~; b*", "l'insécable tient la frontière");

        // 2. Les espaces autour des signes de ponctuation.
        let sortie = generer_inline_en_clair(&[texte("a: b")], &regles);
        assert_eq!(sortie, "a~: b", "les deux points prennent leur insécable");
        let sortie = generer_inline_en_clair(&[texte("a;b")], &regles);
        assert_eq!(sortie, "a~; b", "le point-virgule se pose de même");

        // 3. L'imbrication des guillemets : les paires suivent le niveau.
        let sortie =
            generer_inline_en_clair(&[texte("\u{AB} un \u{AB} deux \u{BB} fin \u{BB}")], &regles);
        assert_eq!(
            sortie, "\u{AB}~un \u{2039}~deux~\u{203A} fin~\u{BB}",
            "les guillemets s'imbriquent par niveau"
        );

        // 4. La continuité du contexte entre éléments : l'ouvrant est dans
        //    un élément, le fermant dans un autre.
        let sortie = generer_inline_en_clair(
            &[
                Inline::Gras(vec![texte("\u{AB} ouverture")]),
                texte(" milieu "),
                Inline::Italique(vec![texte("fermeture \u{BB}")]),
            ],
            &regles,
        );
        assert_eq!(
            sortie, "*\u{AB}~ouverture* milieu _fermeture~\u{BB}_",
            "le contexte traverse les éléments"
        );

        // 5. L'échappement Typst : l'insécable devient `~`, et survit.
        let sortie = generer_inline_en_clair(&[texte("a; b")], &regles);
        assert_eq!(sortie, "a~; b", "l'insécable survit à l'échappement");
    }

    #[test]
    fn le_repart_de_tete_tient_apres_un_blanc() {
        use super::super::schema::{Bloc, Document, Inline};

        let document = Document {
            blocs: vec![Bloc::Paragraphe(vec![
                Inline::Litteral(" ".to_string()),
                Inline::Texte("- x".to_string()),
            ])],
        };

        let typst = generer(&document);
        assert!(
            typst.contains("\\- x"),
            "le tiret après un blanc doit être protégé : {typst}"
        );

        // Et le document compile sans devenir une liste.
        let outcome = compiler(&typst);
        assert!(outcome.errors.is_empty(), "vu : {:?}", outcome.errors);
    }

    /// La typographie traverse les éléments : l'espace avant un signe, et
    /// le niveau des guillemets, ne se perdent pas aux frontières.
    #[test]
    fn la_typographie_traverse_les_elements() {
        // Le cas de l'audit : le `;` suit un gras, et son insécable se
        // perdait — la règle ne voyait que l'élément isolé.
        let document = crate::langage::parse("La foi *x* ; suite\n");
        let typst = generer_avec(
            &document,
            &Regles::francaise(),
            &crate::mise_en_page::modele::Decor::default(),
        );
        assert!(
            typst.contains("~; suite"),
            "l'insécable traverse le gras : {typst}"
        );

        // L'espace après un point en fin d'élément se pose devant la suite.
        let document = crate::langage::parse("Suite. *Et plus*\n");
        let typst = generer_avec(
            &document,
            &Regles::francaise(),
            &crate::mise_en_page::modele::Decor::default(),
        );
        assert!(
            typst.contains("Suite. "),
            "l'espace après le point se pose : {typst}"
        );
    }

    /// Les guillemets droits d'un paragraphe reçoivent l'espace de la norme,
    /// même quand la citation est longue : c'est le cas du devoir
    /// d'apologétique, où ils sortaient collés au texte.
    #[test]
    fn les_guillemets_droits_d_un_paragraphe_prennent_leur_espace() {
        let document = crate::langage::parse("Le \"problème du Mal\" n'est pas nouveau.\n");
        let typst = generer_avec(
            &document,
            &Regles::francaise(),
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(
            typst.contains("«~problème du Mal~»"),
            "les guillemets droits deviennent des guillemets français espacés : {typst}"
        );
    }

    /// Seul `===` produit un vrai saut de page ; trois lignes vides ne
    /// déclenchent plus de saut de page automatique.
    #[test]
    fn les_sauts_de_page_se_composent() {
        let document = parse("Un\n===\nDeux\n");
        let typst = generer(&document);
        assert!(
            typst.contains("#pagebreak()"),
            "le saut de page est généré pour === : {typst}"
        );
        let outcome = compiler(&typst);
        assert!(outcome.errors.is_empty(), "vu : {:?}", outcome.errors);

        let document_vides = parse("Un\n\n\nDeux\n");
        let typst_vides = generer(&document_vides);
        assert!(
            !typst_vides.contains("#pagebreak()"),
            "trois lignes vides ne doivent plus produire de saut de page : {typst_vides}"
        );
    }

    /// Une ligne vide volontaire se compose comme une respiration, sans
    /// créer de paragraphe vide dans les compteurs.
    #[test]
    fn une_ligne_vide_se_compose_en_espace() {
        let document = parse("Un\n\nDeux\n");
        let typst = generer(&document);

        assert!(
            typst.contains("#v(1em)"),
            "la ligne vide devient une respiration : {typst}"
        );
        assert_eq!(
            typst.matches("#v(1em)").count(),
            1,
            "une seule respiration pour une ligne vide : {typst}"
        );

        let outcome = compiler(&typst);
        assert!(outcome.errors.is_empty(), "vu : {:?}", outcome.errors);
    }

    /// La couleur hex s'écrit `#ff0000` et doit compiler : c'est du texte
    /// pour Typst, dont `rgb()` est la seule voie.
    #[test]
    fn la_couleur_hex_compile() {
        let document = crate::langage::parse("{{c #ff0000|en rouge}}");
        let typst = generer(&document);

        assert!(
            typst.contains("rgb(\"#ff0000\")"),
            "la couleur hex devient une expression : {typst}"
        );

        let outcome = compiler(&typst);
        assert!(outcome.errors.is_empty(), "vu : {:?}", outcome.errors);
    }

    /// Une couleur exprimée ou nommée passe telle quelle.
    #[test]
    fn la_couleur_exprimee_passe_telle_quelle() {
        assert_eq!(expression_couleur("red"), "red");
        assert_eq!(expression_couleur("rgb(255, 0, 0)"), "rgb(255, 0, 0)");
        assert_eq!(expression_couleur("#00ff00"), "rgb(\"#00ff00\")");
    }

    use super::*;
    use crate::langage::parse::parse;
    use std::path::PathBuf;
    use typst::foundations::NativeElement;
    use typst::introspection::Introspector;

    /// Compile un texte généré par le vrai moteur Typst.
    ///
    /// C'est la seule preuve qui vaille pour un générateur : le texte peut être
    /// bien formé et refusé, ou l'inverse. On compile l'assemblage minimal —
    /// un `#include` du chapitre — avec le texte en mémoire.
    pub(crate) fn compiler(typst: &str) -> crate::typst::render::CompileOutcome {
        let root = PathBuf::from("/projet");
        let entry = "#include \"chapitre.typ\"\n".to_string();
        let overrides = vec![(root.join("chapitre.typ"), typst.to_string())];

        crate::typst::render::compile(&root, &entry, &overrides)
    }

    /// Les trois défauts nommés par la feuille de route (phase 2, point 2.4) :
    /// la chaîne produite ne suffit pas — le Typst embarqué doit la compiler.
    #[test]
    fn la_generation_se_compile_sur_les_defauts_nommes() {
        // 1. Couleur hexadécimale ; 2. caractères spéciaux ; 3. échappement
        //    selon la position (un marqueur en tête de ligne).
        let document = Document {
            blocs: vec![
                Bloc::Paragraphe(vec![
                    Inline::Couleur {
                        couleur: "#ff0000".to_string(),
                        contenu: vec![Inline::Texte("rouge".to_string())],
                    },
                    Inline::Texte(" et des spéciaux : ".to_string()),
                    Inline::Litteral("{}[]#@".to_string()),
                ]),
                Bloc::Paragraphe(vec![
                    Inline::Litteral("-".to_string()),
                    Inline::Texte(" puce en tête de ligne".to_string()),
                ]),
            ],
        };
        let typst = generer_avec(
            &document,
            &Regles::francaise(),
            &crate::mise_en_page::modele::Decor::default(),
        );
        let sortie = compiler(&typst);
        assert!(
            sortie.errors.is_empty(),
            "le Typst embarqué compile la génération : {:?} ({typst:?})",
            sortie.errors
        );
    }

    /// La correspondance de positions (feuille de route, phase 2, point 2.5) :
    /// le générateur garde les numéros de ligne du document source — c'est
    /// ce qui rend la position du fichier généré valable dans le `.tw`.
    #[test]
    fn le_generateur_garde_les_numeros_de_ligne() {
        for source in [
            "# Titre\n\nUn paragraphe.\n\n- puce\n- deux\n",
            "Texte *gras* et `code`.\n\n> citation\n",
            "1. un\n2. deux\n\n| a | b |\n| - | - |\n| 1 | 2 |\n",
        ] {
            let document = crate::langage::parse(source);
            let typst = generer(&document);
            let lignes_source = source.split('\n').count();
            let lignes_typst = typst.split('\n').count();
            assert!(
                lignes_typst >= lignes_source - 1 && lignes_typst <= lignes_source + 1,
                "la structure de lignes tient : {lignes_source} vs {lignes_typst} ({typst:?})"
            );
        }
    }

    /// Le document généré compile sans erreur.
    #[test]
    fn le_texte_genere_compile() {
        let texte = "# Titre\n\n## Sous-titre\n\nUn paragraphe avec du **gras**, de l'*italique*, du `code`, du ***gras italique***, un [lien](https://exemple.fr) et du {red:texte rouge} et une note ^[une précision].\n\n> Une citation de bloc.\n\n- une puce\n- une autre\n\n1. un élément\n2. un autre\n\n```typst\n#let repère = 1\n```\n";

        let document = parse(texte);
        let outcome = compiler(&generer(&document));

        assert!(
            outcome.errors.is_empty(),
            "le Typst généré doit compiler : {:?}",
            outcome
                .errors
                .iter()
                .map(|erreur| erreur.message.clone())
                .collect::<Vec<_>>()
        );
    }

    /// L'échappement Typst, éprouvé **par contexte**.
    ///
    /// Chaque contexte a ses pièges : le code est pris au mot, la cible d'un
    /// lien est une chaîne, une couleur est une expression, une note est un
    /// bloc de contenu, un bloc brut est du Typst nu. Le compilateur est le
    /// seul juge — et la forme écrite se relit telle quelle.
    #[test]
    fn l_echappement_est_eprouve_par_contexte() {
        // Le code est littéral : ses signes Typst ne sont pas du balisage,
        // et un crochet y est un crochet.
        let document = Document {
            blocs: vec![Bloc::Paragraphe(vec![Inline::Code(
                "#f(x) * y]".to_string(),
            )])],
        };
        let typst = generer(&document);
        assert!(typst.contains("`#f(x) * y]`"), "{typst}");
        assert!(compiler(&typst).errors.is_empty(), "le code doit compiler");

        // La cible d'un lien est une **chaîne** : le guillemet et la barre
        // oblique y sont échappés, sans quoi la chaîne rompt.
        let document = Document {
            blocs: vec![Bloc::Paragraphe(vec![Inline::Lien {
                texte: vec![Inline::Texte("lien".to_string())],
                cible: "https://x.y/a\"b\\c".to_string(),
            }])],
        };
        let typst = generer(&document);
        assert!(
            typst.contains("#link(\"https://x.y/a\\\"b\\\\c\")"),
            "{typst}"
        );
        assert!(compiler(&typst).errors.is_empty(), "la chaîne doit tenir");

        // Une couleur est une expression Typst ; son contenu est du texte
        // échappé — ses signes ne sont pas du balisage.
        let document = Document {
            blocs: vec![Bloc::Paragraphe(vec![Inline::Couleur {
                couleur: "red".to_string(),
                contenu: vec![Inline::Texte("2 * 3 et #x et ] ici".to_string())],
            }])],
        };
        let typst = generer(&document);
        assert!(
            compiler(&typst).errors.is_empty(),
            "la couleur doit compiler"
        );

        // Une note est un bloc de contenu : son texte s'échappe, et un code
        // qui y porte un crochet ne le referme pas.
        let document = Document {
            blocs: vec![Bloc::Paragraphe(vec![Inline::Note(vec![
                Inline::Texte("2 * 3 et ".to_string()),
                Inline::Code("a]b".to_string()),
                Inline::Texte(" ici".to_string()),
            ])])],
        };
        let typst = generer(&document);
        assert!(compiler(&typst).errors.is_empty(), "la note doit compiler");

        // Un bloc brut est du Typst nu : pris au mot, sans échappement.
        let document = Document {
            blocs: vec![Bloc::Brut("#let mystère = 2\n#let suite = 3".to_string())],
        };
        let typst = generer(&document);
        assert!(typst.starts_with("#let mystère = 2"), "{typst}");
        assert!(compiler(&typst).errors.is_empty(), "le brut doit compiler");
    }

    /// Le texte qui ressemble à du balisage ne devient pas du balisage.
    ///
    /// Sans échappement, « 2 * 3 » ouvrirait un italique jamais fermé, et
    /// « # » en tête de paragraphe ferait une erreur de compilation.
    #[test]
    fn un_texte_qui_ressemble_a_un_marqueur_reste_du_texte() {
        let texte = "Un calcul : 2 * 3 * 4 = 24, et un # en tête.\n\n# Un titre\n";

        let document = parse(texte);
        let outcome = compiler(&generer(&document));

        assert!(
            outcome.errors.is_empty(),
            "le texte nu doit être échappé : {:?}",
            outcome
                .errors
                .iter()
                .map(|erreur| erreur.message.clone())
                .collect::<Vec<_>>()
        );

        assert_eq!(
            outcome
                .document
                .as_deref()
                .map(crate::typst::render::page_count),
            Some(1)
        );
    }

    /// Les blocs deviennent le Typst attendu.
    #[test]
    fn les_blocs_deviennent_le_typst_attendu() {
        let document = parse(
            "# Titre\n\nUn **gras** et un *italique*.\n\n> Une citation.\n\n- une puce\n\n1. un\n",
        );

        let typst = generer(&document);

        assert!(typst.contains("= Titre <titre-titre>\n\n"), "{typst}");
        assert!(typst.contains("*gras*"), "{typst}");
        assert!(typst.contains("_italique_"), "{typst}");
        assert!(
            typst.contains("#quote(block: true)[Une citation.]"),
            "{typst}"
        );
        assert!(typst.contains("- une puce"), "{typst}");
        assert!(typst.contains("+ un\n"), "{typst}");
    }

    /// Une citation bibliographique se génère en référence Typst.
    #[test]
    fn une_citation_bibliographique_devient_une_reference() {
        let document = parse("Voir @dupont2023.\n");

        assert!(generer(&document).contains("@dupont2023"));
    }

    /// Une citation bibliographique **dans une note** affiche directement la
    /// notice, sans créer une seconde note ; la page de l'auteur la suit.
    #[test]
    fn une_citation_dans_une_note_rend_le_contenu_sans_nouvelle_note() {
        let document = parse("Une note^[Voir @dupont2023[p. 45].]\n");
        let typst = generer(&document);

        assert!(
            typst.contains("#cite(<dupont2023>, form: \"full\"), p. 45"),
            "la notice est composée directement : {typst}"
        );
        assert!(
            !typst.contains("@dupont2023"),
            "aucun appel de note dans la note : {typst}"
        );
    }

    /// Une note qui n'est que l'appel — même suivie de son point — laisse la
    /// citation porter la note et le `.csl` composer le localisateur.
    #[test]
    fn un_point_apres_l_appel_ne_fabrique_pas_de_notice() {
        let typst = generer(&parse("Un fait^[@dupont2023[649].] notoire.\n"));

        assert!(
            typst.contains("@dupont2023[649]."),
            "la citation porte la note, le point la suit : {typst}"
        );
        assert!(
            !typst.contains("#footnote["),
            "aucune note n'est écrite à la main : {typst}"
        );
        assert!(
            !typst.contains("form: \"full\""),
            "la notice bibliographique n'est pas employée : {typst}"
        );
    }

    /// La preuve par le moteur : le localisateur d'une note suit le `.csl` —
    /// ici, le style écrit « p. » devant la page, et le point reste dehors.
    #[test]
    fn le_localisateur_d_une_note_suit_le_style() {
        let root =
            std::env::temp_dir().join(format!("typst-writer-note-csl-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("racine du projet");
        std::fs::write(root.join("references.bib"), BIB).expect("bibliographie d'essai");
        std::fs::write(root.join("essai.csl"), STYLE_LOCALISATEUR).expect("style d'essai");

        let entree =
            "#bibliography(\"references.bib\", style: \"essai.csl\")\n#include \"chapitre.typ\"\n";
        let genere = generer(&parse("Voir^[@dupont2023[649].]\n"));
        let outcome =
            crate::typst::render::compile(&root, entree, &[(root.join("chapitre.typ"), genere)]);

        assert!(
            outcome.errors.is_empty(),
            "le document doit compiler : {:?}",
            outcome
                .errors
                .iter()
                .map(|erreur| erreur.message.clone())
                .collect::<Vec<_>>()
        );

        let document = outcome.document.as_deref().expect("document compilé");
        let notes = document
            .introspector()
            .query(&typst::model::FootnoteElem::ELEM.select());
        assert_eq!(notes.len(), 1, "une note, une seule");

        let page = composed_text(document);
        assert!(
            page.contains("p. 649"),
            "le localisateur porte la forme du style : {page}"
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    /// Un style de notes qui écrit « p. » devant le localisateur du citation.
    const STYLE_LOCALISATEUR: &str = r#"<?xml version="1.0" encoding="utf-8"?>
<style xmlns="http://purl.org/net/xbiblio/csl" class="note" version="1.0">
  <info>
    <title>Essai localisateur</title>
    <id>http://example.com/essai-localisateur</id>
    <updated>2024-01-01T00:00:00+00:00</updated>
  </info>
  <citation>
    <layout>
      <names variable="author"><name and="text" name-as-sort-order="first"/></names>
      <text variable="title" prefix=", " font-style="italic"/>
      <text variable="issued" prefix=", "/>
      <group prefix=", "><text variable="locator" prefix="p. "/></group>
    </layout>
  </citation>
  <bibliography>
    <layout>
      <names variable="author"><name name-as-sort-order="first"/></names>
      <text variable="title" prefix=". " font-style="italic"/>
      <text variable="issued" prefix=", "/>
    </layout>
  </bibliography>
</style>
"#;

    /// Une note qui n'est que l'appel ne fabrique pas de `#footnote` : la
    /// citation porte la note elle-même, donc le style compose sa forme de
    /// note — et non une notice.
    #[test]
    fn une_note_qui_n_est_que_la_citation_laisse_le_style_la_composer() {
        let typst = generer(&parse("Un fait^[@dupont2023[p. 45]] notoire.\n"));

        assert!(
            typst.contains("@dupont2023[p. 45]"),
            "la citation porte la note : {typst}"
        );
        assert!(
            !typst.contains("#footnote["),
            "aucune note n'est écrite à la main : {typst}"
        );
    }

    /// La page traverse **telle quelle** : l'application n'ajoute ni « p. »
    /// ni « pp. » — la forme des citations appartient au style `.csl`.
    #[test]
    fn la_page_traverse_telle_quelle_sans_etiquette_ajoutee() {
        let typst = generer(&parse(
            "Voir @dupont2023[649] et une note^[Voir @dupont2023[649].] et @dupont2023[649-651]; @martin2020.\n",
        ));

        assert!(
            typst.contains("@dupont2023[649]"),
            "l'appel du corps garde la page écrite : {typst}"
        );
        assert!(
            typst.contains("form: \"full\"), 649"),
            "la note garde la page écrite : {typst}"
        );
        assert!(
            typst.contains("supplement: [649-651]"),
            "une plage reste telle quelle : {typst}"
        );
        assert!(
            !typst.contains("p. 649") && !typst.contains("pp. 649"),
            "aucune étiquette n'est ajoutée : {typst}"
        );
    }

    /// Sous un style auteur-date ou numérique, l'appel garde sa forme
    /// normale : ces styles ne créent aucune note, donc rien ne s'imbrique,
    /// et c'est le style qui place la page dans la citation.
    #[test]
    fn une_citation_dans_une_note_suit_un_style_sans_notes() {
        let document = parse("Une note^[Voir @dupont2023[p. 45].]\n");
        let mut regles = Regles::aucune();
        regles.citations_en_notes = false;
        let typst = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(
            typst.contains("#footnote[Voir @dupont2023[p. 45].]"),
            "l'appel garde la forme du style : {typst}"
        );
        assert!(
            !typst.contains("form: \"full\""),
            "aucune notice ne remplace l'appel : {typst}"
        );
    }

    /// Le balisage inline traverse la note : gras, italique, couleur et lien
    /// restent des éléments typographiques, jamais du texte échappé.
    #[test]
    fn les_balises_vivent_dans_une_note() {
        let document = parse(
            "Une note^[Voir **gras**, *italique*, {{c rouge|rouge}} et un [lien](https://exemple.fr).]\n",
        );
        let typst = generer(&document);

        assert!(typst.contains("#footnote["), "{typst}");
        assert!(
            typst.contains("*gras*"),
            "le gras vit dans la note : {typst}"
        );
        assert!(
            typst.contains("_italique_"),
            "l'italique vit dans la note : {typst}"
        );
        assert!(
            typst.contains("#text(fill:"),
            "la couleur vit dans la note : {typst}"
        );
        assert!(
            typst.contains("#link(\"https://exemple.fr\")"),
            "le lien vit dans la note : {typst}"
        );
    }

    /// L'ancien `{{gr}` passe désormais par primaviz, pas par cetz.
    #[test]
    fn un_ancien_graphique_passe_par_primaviz() {
        let typst = generer(&parse(
            "{{gr type=barre titre=\"Ventes\"}}\nNord | 30\nSud | 70\n",
        ));

        assert!(
            typst.contains("#import \"@local/primaviz:0.12.1\": *"),
            "le paquet primaviz est importé : {typst}"
        );
        assert!(
            typst.contains("bar-chart("),
            "le graphique est composé : {typst}"
        );
        assert!(!typst.contains("cetz"), "cetz n'est plus là : {typst}");
    }

    /// Le corps généré n'importe pas l'en-tête : l'assemblage s'en charge, et
    /// l'importer deux fois appliquerait les normes deux fois.
    #[test]
    fn le_corps_genere_n_importe_pas_l_entete() {
        let typst = generer(&parse("Bonjour.\n"));

        assert!(!typst.contains("#import"), "{typst}");
        assert!(!typst.contains("#show"), "{typst}");
        assert!(!typst.contains("#bibliography"), "{typst}");
    }

    /// Une citation collée au mot et suivie d'un point ne doit ni avaler les
    /// espaces du paragraphe, ni sortir en texte échappé.
    #[test]
    fn une_citation_collee_en_fin_de_phrase_garde_la_phrase() {
        let source = "D'un point de vue général, le Larousse dit \"les liens ne sont pas rompus\"@n2022petit[p. 50].";
        let typst = generer(&parse(source));

        assert!(
            typst.contains("D'un point de vue général"),
            "les espaces du paragraphe restent : {typst:?}"
        );
        assert!(
            typst.contains("@n2022petit[p. 50]"),
            "la citation reste une citation Typst : {typst:?}"
        );
        assert!(
            !typst.contains("\\@"),
            "le @ ne se réfugie pas en texte : {typst:?}"
        );
        assert!(
            !typst.contains("‹@"),
            "un faux guillemet ne précède pas la citation : {typst:?}"
        );
    }

    /// Une citation entre un mot et un guillemet fermant dans un texte
    /// séparé ne doit ni perdre l'espace avant `»`, ni ouvrir une fausse
    /// citation : le guillemet ferme l'élément précédent, à travers la
    /// citation.
    #[test]
    fn un_guillemet_fermant_apres_une_citation_garde_son_espace() {
        let regles = crate::langage::typographie::Regles::francaise();
        let sortie = generer_inline_en_clair(
            &[
                Inline::Texte("une famille".to_string()),
                Inline::Citation(vec![
                    crate::langage::schema::Reference::new("grudemwaynea2023theologie")
                        .avec_page("p. 981"),
                ]),
                Inline::Texte(" ». La suite.".to_string()),
            ],
            &regles,
        );

        assert!(
            sortie.contains("@grudemwaynea2023theologie[p. 981]~»"),
            "le guillemet ferme après la citation, avec son insécable : {sortie:?}"
        );
        assert!(
            sortie.contains("une famille"),
            "les mots restent espacés : {sortie:?}"
        );
        assert!(!sortie.contains("‹"), "aucune fausse citation : {sortie:?}");
    }

    #[test]
    fn une_citation_sans_page_avant_un_guillemet_garde_son_espace() {
        let source = "Trevor Burke dit : « L’adoption est un terme juridique. Dieu.@burketrevorjadopted » Cette définition continue.";
        let typst = generer_avec(
            &crate::langage::parse(source),
            &crate::langage::typographie::Regles::francaise(),
            &crate::mise_en_page::modele::Decor::default(),
        );
        assert!(typst.contains("@burketrevorjadopted~»"), "{typst:?}");
    }

    /// Une citation biblique ne laisse aucune espace avant la ponctuation qui
    /// la suit : le repère d'index est un label Typst collé, pas un mot de
    /// plus. Le défaut se voyait dans le texte composé : `(Jn 3.16 ), suite`.
    #[test]
    fn une_citation_biblique_ne_colle_pas_d_espace_a_la_ponctuation() {
        let source = "Voir ({{b Jn 3.16}}), suite.\n";
        let typst = generer_avec(
            &parse(source),
            &crate::langage::typographie::Regles::francaise(),
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(
            typst.contains("<tw-citation>), suite."),
            "le repère ne doit pas poser d'espace : {typst:?}"
        );

        let outcome = compiler(&typst);
        assert!(
            outcome.errors.is_empty(),
            "la citation ne compile pas : {:?}",
            outcome.errors
        );
        let document = outcome.document.as_deref().expect("document compilé");
        let page = composed_text(document);
        assert!(
            page.contains("(Jn 3.16), suite."),
            "le texte composé garde un espace parasite : {page:?}"
        );
    }

    /// Le devoir d'apologétique : les guillemets droits du paragraphe
    /// prennent l'espace intérieure de la norme, même autour d'une citation
    /// biblique et de ses crochets échappés.
    #[test]
    fn les_guillemets_d_apologetique_gardent_leur_espace() {
        let source = "En effet, l'Écriture enseigne clairement que \"nul ne vient au père que par [Jésus-Christ]\" ({{b Jn 14.6}}) et en même temps \"(...) le Seigneur connaît ceux qui lui appartiennent\" ({{b 2Tm 2.19}}).\n";
        let typst = generer_avec(
            &parse(source),
            &crate::langage::typographie::Regles::francaise(),
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(
            typst.contains("«~nul ne vient au père que par \\[Jésus-Christ\\]~» (Jn 14.6"),
            "l'espace intérieure manque : {typst:?}"
        );
        assert!(
            typst.contains("«~(..."),
            "l'espace après le guillemet ouvrant manque : {typst:?}"
        );
        assert!(
            typst.contains("appartiennent~» (2Tm 2.19"),
            "l'espace avant le guillemet fermant manque : {typst:?}"
        );
    }

    /// Les apostrophes du titre, du corps et de la note prennent toutes la
    /// forme typographique : le même glyphe, à la même hauteur.
    #[test]
    fn les_apostrophes_sont_typographiques_partout() {
        let source = "= L'apostrophe du titre\n\nL'apostrophe du corps.\n\nUne note^[L'apostrophe de la note.]\n";
        let typst = generer_avec(
            &parse(source),
            &crate::langage::typographie::Regles::francaise(),
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(
            typst.contains("= L’apostrophe du titre"),
            "l'apostrophe du titre reste droite : {typst:?}"
        );
        assert!(
            typst.contains("L’apostrophe du corps."),
            "l'apostrophe du corps reste droite : {typst:?}"
        );
        assert!(
            typst.contains("L’apostrophe de la note."),
            "l'apostrophe de la note reste droite : {typst:?}"
        );
        assert!(
            !typst.contains("L'apostrophe"),
            "une apostrophe droite subsiste : {typst:?}"
        );

        let outcome = compiler(&typst);
        assert!(
            outcome.errors.is_empty(),
            "le titre et la note ne composent pas : {:?}",
            outcome.errors
        );
        let page = composed_text(outcome.document.as_deref().expect("document compilé"));
        assert!(
            page.contains("L’apostrophe du titre")
                && page.contains("L’apostrophe du corps.")
                && page.contains("L’apostrophe de la note."),
            "les trois apostrophes ne sont pas composées : {page:?}"
        );
    }

    /// Les points de suspension reçoivent l'espace de fin de phrase, sauf
    /// dans une parenthèse, un crochet ou une accolade.
    #[test]
    fn les_points_de_suspension_suivent_la_norme_dans_le_texte() {
        let typst = generer_avec(
            &parse("Il hésite… Puis il part. (peut-être…) et [vraiment...] et {ainsi...}.\n"),
            &crate::langage::typographie::Regles::francaise(),
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(
            typst.contains("Il hésite… Puis il part."),
            "la fin de phrase perd son espace : {typst:?}"
        );
        assert!(
            typst.contains("(peut-être…) et \\[vraiment...\\] et {ainsi...}"),
            "une fermeture reçoit une espace : {typst:?}"
        );
    }

    /// Un groupe placé compose un vrai `#place` autour de **plusieurs**
    /// blocs, avec les décalages et la largeur demandés.
    #[test]
    fn un_groupe_place_compose_plusieurs_blocs() {
        let typst = generer(&parse(
            "{{place haut gauche x=1cm y=2cm largeur=8cm}}\n# Titre\n\nUn paragraphe.\n{{/place}}\n",
        ));

        assert!(
            typst.contains("#place(top + left, dx: 1cm, dy: 2cm)["),
            "le placement et les décalages manquent : {typst:?}"
        );
        assert!(
            typst.contains("#block(width: 8cm)["),
            "la largeur manque : {typst:?}"
        );
        assert!(typst.contains("= Titre"), "{typst:?}");
        assert!(typst.contains("Un paragraphe."), "{typst:?}");

        let outcome = compiler(&typst);
        assert!(
            outcome.errors.is_empty(),
            "le groupe placé ne compile pas : {:?}",
            outcome.errors
        );
    }

    /// Un appel groupé s'écrit en appels `#cite` qui se suivent, séparés par
    /// un espace — la seule forme que le style de notes réunit en une note.
    #[test]
    fn un_appel_groupe_genere_les_appels_qui_se_suivent() {
        let typst = generer(&parse("Voir @dupont2023[p. 45]; @martin2020.\n"));

        assert!(
            typst.contains("#cite(<dupont2023>, supplement: [p. 45]) #cite(<martin2020>)"),
            "{typst}"
        );
    }

    /// Un appel groupé rend **une** note de bas de page qui les réunit.
    ///
    /// C'est la preuve décisive, lue sur le rendu : deux `@clé` juxtaposés
    /// donneraient deux notes, et une note explicite imbriquerait les notes
    /// dans les notes. Le texte composé sur la page dit ce que le lecteur
    /// verra — les deux références, et la page, dans une seule note.
    #[test]
    fn un_appel_groupe_devient_une_seule_note() {
        let root =
            std::env::temp_dir().join(format!("typst-writer-groupe-note-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("racine du projet");
        std::fs::write(root.join("references.bib"), BIB).expect("bibliographie d'essai");

        let entree = "#bibliography(\"references.bib\", style: \"chicago-notes\")\n#include \"chapitre.typ\"\n";
        let genere = generer(&parse("Voir @dupont2023[p. 45]; @martin2020.\n"));
        let outcome =
            crate::typst::render::compile(&root, entree, &[(root.join("chapitre.typ"), genere)]);

        assert!(
            outcome.errors.is_empty(),
            "le groupe doit compiler : {:?}",
            outcome
                .errors
                .iter()
                .map(|erreur| erreur.message.clone())
                .collect::<Vec<_>>()
        );

        let document = outcome.document.as_deref().expect("document compilé");
        let notes = document
            .introspector()
            .query(&typst::model::FootnoteElem::ELEM.select());

        assert_eq!(notes.len(), 1, "un seul appel groupé = une seule note");

        let page = composed_text(document);

        assert!(
            page.contains("p. 45"),
            "la page se lit dans la note : {page}"
        );
        assert!(
            page.contains("Dupont") && page.contains("Martin"),
            "les deux références s'y retrouvent : {page}"
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    /// Une seule référence avec sa page rend une seule note, avec sa page —
    /// la forme courte `@clé[p. 45]`, sans les appels groupés.
    #[test]
    fn une_reference_avec_sa_page_rend_sa_note() {
        let root =
            std::env::temp_dir().join(format!("typst-writer-note-page-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("racine du projet");
        std::fs::write(root.join("references.bib"), BIB).expect("bibliographie d'essai");

        let entree = "#bibliography(\"references.bib\", style: \"chicago-notes\")\n#include \"chapitre.typ\"\n";
        let genere = generer(&parse("Voir @dupont2023[p. 45].\n"));
        let outcome =
            crate::typst::render::compile(&root, entree, &[(root.join("chapitre.typ"), genere)]);

        assert!(outcome.errors.is_empty(), "la page doit compiler");

        let document = outcome.document.as_deref().expect("document compilé");
        let notes = document
            .introspector()
            .query(&typst::model::FootnoteElem::ELEM.select());

        assert_eq!(notes.len(), 1, "une référence = une note");

        let page = composed_text(document);

        assert!(
            page.contains("p. 45"),
            "la page se lit dans la note : {page}"
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    /// La bibliographie d'essai des deux tests ci-dessus.
    const BIB: &str = "@article{dupont2023,
      title = {Un ouvrage de référence},
      author = {Dupont, Alice},
      year = {2023},
    }
    @book{martin2020,
      title = {Un autre ouvrage},
      author = {Martin, Bernard},
      year = {2020},
    }
    ";

    /// Le texte réellement composé sur les pages d'un document.
    ///
    /// Descend dans les groupes : le texte d'une page est rangé dans des
    /// sous-cadres, et s'arrêter au premier niveau ne lirait rien.
    fn composed_text(document: &typst_layout::PagedDocument) -> String {
        fn frame_text(frame: &typst::layout::Frame, out: &mut String) {
            for (_, item) in frame.items() {
                match item {
                    typst::layout::FrameItem::Text(text) => out.push_str(&text.text),
                    typst::layout::FrameItem::Group(group) => frame_text(&group.frame, out),
                    _ => {}
                }
            }
        }

        let mut texte = String::new();

        for page in document.pages() {
            frame_text(&page.frame, &mut texte);
        }

        texte
    }
}

// ==================== EXPÉRIENCE DOCX/MARKDOWN (R8) ====================
// Une sonde, pas du code livré : elle mesure ce que la chaîne
// DOCX/LibreOffice rend vraiment — titres, tableaux, notes, citations,
// images, aller-retour — avant toute décision de livraison. Le PDF reste
// la référence de rendu.

#[cfg(test)]
mod experience_docx {
    use crate::langage::parse::parse;
    use std::process::Command;

    pub(super) const PNG: [u8; 70] = [
        137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 6,
        0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 218, 99, 100, 96, 248, 95, 15,
        0, 2, 135, 1, 128, 235, 71, 186, 146, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130,
    ];

    const FIXTURE: &str = "\
# Titre un\n\
\n\
Un paragraphe avec du texte et une note^[la note attachée] et une citation @dupont2023[p. 45].\n\
\n\
## Titre deux\n\
\n\
| Colonne A | Colonne B |\n\
| --- | --- |\n\
| cellule A1 | cellule B1 |\n\
| cellule A2 | cellule B2 |\n\
\n\
![la légende de la figure](images/fig.png)\n";

    /// La fixture devient le HTML que la chaîne DOCX mangera. Ce mapping est
    /// volontairement simple : ce qui se perd ici se perd pour de bon.
    fn vers_html(source: &str) -> String {
        let mut html = String::from("<html><body>\n<meta charset=\"utf-8\">\n");
        let mut lignes = source.lines().peekable();
        while let Some(ligne) = lignes.next() {
            let nu = ligne.trim();
            if nu.is_empty() {
                continue;
            }
            if let Some(reste) = nu.strip_prefix("## ") {
                html.push_str(&format!("<h2>{reste}</h2>\n"));
            } else if let Some(reste) = nu.strip_prefix("# ") {
                html.push_str(&format!("<h1>{reste}</h1>\n"));
            } else if nu.starts_with('|') {
                // Le tableau, entier.
                html.push_str("<table>\n");
                let rangee = |ligne: &str, entete: bool| {
                    let cellules: Vec<&str> =
                        ligne.trim_matches('|').split('|').map(str::trim).collect();
                    let ouvrant = if entete { "th" } else { "td" };
                    let mut r = String::from("<tr>");
                    for cellule in &cellules {
                        r.push_str(&format!("<{ouvrant}>{cellule}</{ouvrant}>"));
                    }
                    r.push_str("</tr>\n");
                    r
                };
                html.push_str(&rangee(nu, true));
                while let Some(suite) = lignes.peek() {
                    let s = suite.trim();
                    if !s.starts_with('|') {
                        break;
                    }
                    if !s.contains("---") {
                        html.push_str(&rangee(s, false));
                    }
                    lignes.next();
                }
                html.push_str("</table>\n");
            } else if nu.starts_with("![") {
                let (legende, cible) = decouper_image(nu);
                html.push_str(&format!(
                    "<figure><img src=\"{cible}\"/><figcaption>{legende}</figcaption></figure>\n"
                ));
            } else {
                // Le paragraphe, ses notes en texte marqué.
                let avec_notes = remplacer_notes(nu);
                html.push_str(&format!("<p>{avec_notes}</p>\n"));
            }
        }
        html.push_str("</body></html>\n");
        html
    }

    fn decouper_image(ligne: &str) -> (String, String) {
        let sans = ligne.trim_start_matches("![").trim_end_matches(']');
        if let Some(ouvrante) = sans.find("](") {
            (
                sans[..ouvrante].to_string(),
                sans[ouvrante + 2..].to_string(),
            )
        } else {
            (String::new(), sans.to_string())
        }
    }

    fn remplacer_notes(paragraphe: &str) -> String {
        let mut sorti = String::new();
        let mut reste = paragraphe;
        while let Some(ouvrante) = reste.find("^[") {
            sorti.push_str(&reste[..ouvrante]);
            reste = &reste[ouvrante + 2..];
            match reste.find(']') {
                Some(fermante) => {
                    sorti.push_str("<span class=\"note\">[note: ");
                    sorti.push_str(&reste[..fermante]);
                    sorti.push_str("]</span>");
                    reste = &reste[fermante + 1..];
                }
                None => break,
            }
        }
        sorti.push_str(reste);
        sorti
    }

    /// LibreOffice, d'un format à l'autre — profil jetable, sinon deux
    /// conversions parallèles se marchent dessus.
    fn soffice(
        entree: &std::path::Path,
        conversion: &str,
        entree_filtre: Option<&str>,
        sortie: &std::path::Path,
    ) -> Result<(), String> {
        let profil = sortie.join("profil");
        std::fs::create_dir_all(&profil).map_err(|e| e.to_string())?;
        let mut commande = Command::new("soffice");
        commande
            .arg(format!("-env:UserInstallation=file://{}", profil.display()))
            .arg("--headless");
        if let Some(filtre) = entree_filtre {
            commande.arg(format!("--infilter={filtre}"));
        }
        let resultat = commande
            .arg("--convert-to")
            .arg(conversion)
            .arg("--outdir")
            .arg(sortie)
            .arg(entree)
            .output()
            .map_err(|e| format!("soffice: {e}"))?;
        if !resultat.status.success() {
            return Err(format!(
                "soffice a refusé : {}",
                String::from_utf8_lossy(&resultat.stderr)
            ));
        }
        Ok(())
    }

    #[test]
    #[ignore = "expérience DOCX : LibreOffice exigé, mesures à la sonde"]
    fn experience_docx_aller_retour() {
        if Command::new("soffice").arg("--version").output().is_err() {
            println!("expérience DOCX : LibreOffice absent, test sauté");
            return;
        }

        let dir = std::env::temp_dir().join(format!("tw-experience-docx-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("images")).expect("dossier");
        std::fs::write(dir.join("images/fig.png"), PNG).expect("image");

        // La vérité de départ, dans le document structuré.
        let document = parse(FIXTURE);
        let mut titres = 0;
        let mut cellules = 0;
        let mut notes = 0;
        let mut citations = 0;
        let mut images = 0;
        for bloc in &document.blocs {
            match bloc {
                crate::langage::schema::Bloc::Titre { .. } => titres += 1,
                crate::langage::schema::Bloc::Tableau { entete, lignes, .. } => {
                    cellules += entete.len() + lignes.iter().map(|l| l.len()).sum::<usize>();
                }
                crate::langage::schema::Bloc::Image { .. } => images += 1,
                crate::langage::schema::Bloc::Paragraphe(inlines) => {
                    for inline in inlines {
                        match inline {
                            crate::langage::schema::Inline::Note(_) => notes += 1,
                            crate::langage::schema::Inline::Citation(_) => citations += 1,
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
        }
        println!(
            "SOURCE : {titres} titres, {cellules} cellules, {notes} note(s), {citations} citation(s), {images} image(s)"
        );

        // L'aller : .tw → HTML → DOCX. Chaque étape a SON dossier : le HTML
        // de retour ne doit jamais écraser celui du départ — sinon le relevé
        // se lit lui-même.
        let html = vers_html(FIXTURE);
        std::fs::create_dir_all(dir.join("aller")).expect("aller");
        let fichier_html = dir.join("aller/fixture.html");
        std::fs::write(&fichier_html, &html).expect("html");
        if let Err(e) = soffice(
            &fichier_html,
            "docx:Office Open XML Text",
            Some("HTML (StarWriter)"),
            &dir.join("aller"),
        ) {
            println!("aller html→docx impossible : {e}");
            return;
        }
        let docx = dir.join("aller/fixture.docx");
        println!("ALLER : docx écrit = {}", docx.is_file());

        // Le retour : DOCX → HTML, et ce qu'il en reste.
        std::fs::create_dir_all(dir.join("retour")).expect("retour");
        if let Err(e) = soffice(&docx, "html:HTML (StarWriter)", None, &dir.join("retour")) {
            println!("retour docx→html impossible : {e}");
            return;
        }
        let retour = std::fs::read_to_string(dir.join("retour/fixture.html")).unwrap_or_default();
        println!("RETOUR : lu {} octets de fixture.html", retour.len());

        // Le relevé des pertes, axe par axe.
        let presente = |aiguille: &str| retour.contains(aiguille);
        println!("RETOUR DOCX→HTML :");
        println!(
            "  titres : texte présent = {}, balises de titre = {}",
            presente("Titre un") && presente("Titre deux"),
            retour.matches("<h1").count() + retour.matches("<h2").count()
        );
        println!(
            "  tableau : cellules A1/B2 présentes = {}, <table> = {}, <td>/<th> = {}",
            presente("cellule A1") && presente("cellule B2"),
            retour.matches("<table").count(),
            retour.matches("<td").count() + retour.matches("<th").count()
        );
        // Aiguilles sans diacritiques ni blancs : le HTML revenu peut
        // ré-encoder les accents et couper les lignes au milieu d'une
        // phrase, et une mesure qui les porterait confondrait habillage et
        // perte.
        let replat = retour.split_whitespace().collect::<String>();
        let present_sans_blancs =
            |aiguille: &str| replat.contains(&aiguille.split_whitespace().collect::<String>());
        println!(
            "  note : texte pr\u{e9}sent = {}, marqu\u{e9}e comme note = {}",
            present_sans_blancs("la note attachée"),
            retour.contains("class=\"note\"") || retour.contains("footnote")
        );
        println!(
            "  citation : chaîne intacte = {}",
            presente("@dupont2023[p. 45]")
        );
        println!(
            "  image : <img> pr\u{e9}sent = {}, l\u{e9}gende pr\u{e9}sente = {}",
            retour.contains("<img"),
            presente("gende de la figure")
        );

        // Et l'aller inverse : le HTML revenu redonne-t-il un .tw lisible ?
        let revu = retour
            .lines()
            .filter(|l| !l.trim_start().starts_with('<') || l.contains("<p") || l.contains("<h"))
            .count();
        println!(
            "HTML revenu : {} lignes de contenu, {} octets",
            revu,
            retour.len()
        );
    }
}

#[cfg(test)]
mod tests_dates_generees {
    use super::*;

    /// La balise `{{d ...}}` traverse le parse et la génération, avec les
    /// mots des normes (2026-11-03) — la nouvelle méthode, déclarée.
    #[test]
    fn une_date_se_declare_et_se_genere() {
        let document = crate::langage::parse(
            "En {{d XIXs?}}, la révolution du {{d 1789.07.14 \"dd/MM/yyyy\"}}.",
        );
        let mut regles = Regles::aucune();
        regles.dates.epoque_apres = "EC".to_string();
        let sortie = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );
        assert!(
            sortie.contains("#smallcaps[XIX]#super[e] siècle EC"),
            "la période longue : {sortie}"
        );
        assert!(sortie.contains("14/07/1789"), "la date pleine : {sortie}");

        // Le court : le romain seul, en petite capitale et exposant.
        let document = crate::langage::parse("Le {{d XIXs}} siècle.");
        let sortie = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );
        assert!(
            sortie.contains("#smallcaps[XIX]#super[e]"),
            "la période courte : {sortie}"
        );
    }

    #[test]
    fn les_dates_dynamiques_traversent_la_generation() {
        let document =
            crate::langage::parse("Le {{d aujourd'hui}}, à {{d maintenant \"HH:mm\"}}.\n");
        let sortie = generer_avec(
            &document,
            &Regles::aucune(),
            &crate::mise_en_page::modele::Decor::default(),
        );
        assert!(!sortie.contains("aujourd'hui"), "{sortie}");
        assert!(sortie.contains(':'), "l'heure est composée : {sortie}");
    }
}

/// Le glossaire rendu : les appels glossarium, et la liste à sa place.
#[cfg(test)]
mod tests_glossaire {
    use super::super::parse::parse;
    use super::generer;

    /// Chaque forme de terme appelle la fonction glossarium qui lui
    /// répond — jamais une imitation.
    #[test]
    fn un_terme_du_glossaire_devient_un_appel_glossarium() {
        let document = parse(
            "Les {{g sdo}}, les {{g sdo pluriel}}, {{g sdo majuscule}} et {{g sdo majuscule pluriel}}.\n",
        );
        let typst = generer(&document);
        assert!(typst.contains("#gls(\"sdo\")"), "{typst}");
        assert!(typst.contains("#glspl(\"sdo\")"), "{typst}");
        assert!(typst.contains("#Gls(\"sdo\")"), "{typst}");
        assert!(typst.contains("#Glspl(\"sdo\")"), "{typst}");
    }

    /// La liste finale se pose où l'auteur l'a posée, dans sa variante.
    #[test]
    fn la_liste_du_glossaire_se_place_ou_l_auteur_l_a_mise() {
        let document = parse("{{gs}}\n");
        let typst = generer(&document);
        assert!(typst.contains("#print-glossary(tw-glossaire)"), "{typst}");
        assert!(!typst.contains("show-all"), "{typst}");

        let document = parse("{{gs tout}}\n");
        let typst = generer(&document);
        assert!(
            typst.contains("#print-glossary(tw-glossaire, show-all: true)"),
            "{typst}"
        );
    }
}

#[cfg(test)]
mod tests_de_l_index_des_citations {
    use super::*;
    use crate::langage::typographie::Regles;
    use crate::mise_en_page::modele::{Decor, SystemeAbreviation};
    /// L'index suit la forme de livre choisie pour le document, et non une
    /// abréviation figée dans le générateur.
    #[test]
    fn l_index_suit_la_forme_des_livres() {
        let document = crate::langage::parse::parse("{{Jn 3:16}}\n\n{{idx}}\n");
        let mut regles = Regles::aucune();
        regles.references.livre = SystemeAbreviation::FrancaiseLongue;

        let typst = generer_avec(&document, &regles, &Decor::default());

        assert!(typst.contains("- Jean 3.16"), "{typst}");
        assert!(!typst.contains("- Jn 3:16"), "{typst}");
    }

    /// Le texte libre d'une citation est rendu comme du texte : un `#` ou
    /// un `*` ne doit jamais devenir une commande Typst.
    #[test]
    fn le_texte_libre_ne_devient_pas_du_balisage() {
        let document = crate::langage::parse("{{Jn 3.16 ; \"cf. #aussi\"}}\n");
        let typst = generer_avec(&document, &Regles::aucune(), &Decor::default());

        assert!(typst.contains("cf. \\#aussi"), "{typst}");
        assert!(!typst.contains("cf. #aussi"), "{typst}");
    }

    /// Un index paginé pose ses repères et sa requête Typst : le tout doit
    /// réellement compiler, pages comprises.
    #[test]
    fn l_index_pagine_se_compile() {
        let document = crate::langage::parse("{{Jn 3.16 ; Gn 1.1}}\n\n{{idx}}\n");
        let mut regles = Regles::aucune();
        regles.index = crate::mise_en_page::modele::IndexCitations {
            afficher_pages: true,
            regrouper_par_livre: true,
            forme: Some(crate::mise_en_page::modele::SystemeAbreviation::FrancaiseLongue),
            ..Default::default()
        };
        let typst = generer_avec(&document, &regles, &Decor::default());

        assert!(
            typst.contains("#metadata(\"John|3|3|16|16\")<tw-citation>"),
            "{typst}"
        );
        assert!(typst.contains("[Genèse :]"), "{typst}");
        assert!(typst.contains("[Jean :]"), "{typst}");
        let sortie = super::tests::compiler(&typst);
        assert!(
            sortie.errors.is_empty(),
            "l'index paginé ne compile pas : {:?} ({typst:?})",
            sortie.errors
        );
    }

    /// Une citation en note porte le repère `tw-citation-note` : sa page
    /// sera écrite `6n` dans l'index.
    #[test]
    fn une_citation_en_note_porte_son_repere() {
        let document = crate::langage::parse("Une note ^[{{Jn 3.16}}].\n\n{{idx}}\n");
        let mut regles = Regles::aucune();
        regles.index = crate::mise_en_page::modele::IndexCitations {
            afficher_pages: true,
            ..Default::default()
        };
        let typst = generer_avec(&document, &regles, &Decor::default());

        assert!(
            typst.contains("#metadata(\"John|3|3|16|16\")<tw-citation-note>"),
            "{typst}"
        );
        assert!(
            typst.contains("sorted(key: p => p.at(0))"),
            "les pages doivent être rangées dans l'ordre : {typst}"
        );
        assert!(
            typst.contains("if p.at(1) { \"n\" }"),
            "une citation en note doit porter le suffixe n : {typst}"
        );
        let sortie = super::tests::compiler(&typst);
        assert!(
            sortie.errors.is_empty(),
            "l'index avec une note ne compile pas : {:?} ({typst:?})",
            sortie.errors
        );
    }

    /// Un index en colonnes compile : la disposition est demandée à Typst.
    #[test]
    fn l_index_en_colonnes_se_compile() {
        let document = crate::langage::parse("{{Jn 3.16 ; Gn 1.1}}\n\n{{idx}}\n");
        let mut regles = Regles::aucune();
        regles.index = crate::mise_en_page::modele::IndexCitations {
            colonnes: 2,
            regrouper_par_livre: true,
            ..Default::default()
        };
        let typst = generer_avec(&document, &regles, &Decor::default());

        assert!(typst.contains("#columns(2)["), "{typst}");
        let sortie = super::tests::compiler(&typst);
        assert!(
            sortie.errors.is_empty(),
            "l'index en colonnes ne compile pas : {:?} ({typst:?})",
            sortie.errors
        );
    }

    /// Une traduction écrite dans la citation est rendue, et seulement elle.
    #[test]
    fn une_traduction_explicite_est_dans_le_rendu() {
        let document = crate::langage::parse("{{Jn 3.16|darby}}\n");
        let typst = generer_avec(&document, &Regles::aucune(), &Decor::default());

        assert!(typst.contains("Jn 3.16 (DARBY)"), "{typst}");
        assert!(!typst.contains("Jn 3.16 (LSG)"), "{typst}");
    }
}

#[cfg(test)]
mod tests_des_callouts {
    use super::*;
    use crate::mise_en_page::modele::Decor;

    /// Un callout importe showybox une seule fois, et rend le bloc de
    /// citation dans le cadre du ton choisi.
    #[test]
    fn un_callout_importe_showybox_et_rend_le_ton() {
        let document = crate::langage::parse(
            "{{callout attention \"Vigilance\"}}\n> Ne pas confondre les deux sens.\n",
        );
        let typst = generer_avec(&document, &Regles::aucune(), &Decor::default());

        assert_eq!(
            typst.matches("#import \"@local/showybox:2.0.4\"").count(),
            1,
            "un seul import : {typst}"
        );
        assert!(typst.contains("#showybox("), "le cadre est posé : {typst}");
        assert!(typst.contains("title: \"Vigilance\""), "{typst}");
        assert!(typst.contains("border-color: rgb(\"#b23b36\")"), "{typst}");
        assert!(
            typst.contains("#quote(block: true)[Ne pas confondre les deux sens.]"),
            "la citation reste une citation : {typst}"
        );
        assert!(
            !typst.contains("#block("),
            "showybox remplace le bloc : {typst}"
        );
    }

    /// Un callout sans type prend le ton `note` ; la source, elle, ne change
    /// pas.
    #[test]
    fn un_callout_sans_type_prend_le_ton_note() {
        let document = crate::langage::parse("{{callout}}\n> Une remarque.\n");
        let typst = generer_avec(&document, &Regles::aucune(), &Decor::default());

        assert!(typst.contains("border-color: rgb(\"#3b6ea5\")"), "{typst}");
        assert!(typst.contains("title: \"\""), "{typst}");
    }
}

/// L'index des personnes : le nom vient du registre, les repères Typst
/// portent la clé stable, et le tout compile.
#[cfg(test)]
mod tests_personnes {
    use super::*;
    use crate::mise_en_page::modele::IndexPersonnes as Configuration;
    use crate::project::personnes::{EntreePersonne, Personnes};

    fn registre() -> Personnes {
        let mut personnes = Personnes::default();
        personnes.definir(EntreePersonne {
            cle: "augustin".into(),
            nom: "Augustin d'Hippone".into(),
            nom_simple: Some("Augustin".into()),
            alias: Some("Saint Augustin".into()),
            tri: Some("Augustin".into()),
            dates: Some("354-430".into()),
            naissance: Some("354".into()),
            mort: Some("430".into()),
            qualite: Some("évêque d'Hippone".into()),
            ..Default::default()
        });
        personnes
    }

    #[test]
    fn une_personne_affiche_son_nom_et_son_repere() {
        let mut regles = crate::langage::typographie::Regles::francaise();
        regles.personnes = registre();
        let document = crate::langage::parse::parse("{{p augustin}} a écrit.\n");

        let typst = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(typst.contains("Augustin"), "{typst}");
        assert!(!typst.contains("Augustin d'Hippone"), "{typst}");
        assert!(
            typst.contains("#metadata(\"augustin\")<tw-personne>"),
            "{typst}"
        );
        assert!(
            super::tests::compiler(&typst).errors.is_empty(),
            "compilation : {:?}",
            super::tests::compiler(&typst).errors
        );
    }

    #[test]
    fn l_index_des_personnes_compile_avec_ses_pages() {
        let mut regles = crate::langage::typographie::Regles::francaise();
        regles.personnes = registre();
        regles.index_personnes = Configuration::default();
        let document = crate::langage::parse::parse("{{p augustin}} a écrit.\n\n{{ip}}\n");

        let typst = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );
        let outcome = super::tests::compiler(&typst);

        assert!(
            outcome.errors.is_empty(),
            "sortie :\n{typst}\nerreurs : {:?}",
            outcome.errors
        );
        assert!(typst.contains("Index des personnes"), "{typst}");
        assert!(typst.contains("query(<tw-personne>)"), "{typst}");
    }

    #[test]
    fn un_index_de_personnes_a_deux_colonnes_compile() {
        let mut regles = crate::langage::typographie::Regles::francaise();
        regles.personnes = registre();
        regles.index_personnes = Configuration {
            colonnes: 2,
            ..Default::default()
        };
        let document = crate::langage::parse::parse("{{p augustin}} et {{p aquin}}.\n\n{{ip}}\n");
        let typst = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );
        let outcome = super::tests::compiler(&typst);

        assert!(outcome.errors.is_empty(), "{typst}\n{:?}", outcome.errors);
        assert!(typst.contains("#columns(2)["), "{typst}");
    }

    #[test]
    fn plusieurs_mentions_nues_compilent_sans_boucle() {
        let mut regles = crate::langage::typographie::Regles::francaise();
        regles.personnes = registre();
        regles.index_personnes.forme_premiere = crate::mise_en_page::modele::FormePersonne::Complet;
        regles.index_personnes.afficher_dates = false;
        let document = crate::langage::parse::parse(
            "{{p augustin}} écrit, puis {{p augustin}} encore, et {{p augustin}}.\n",
        );
        let typst = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert_eq!(typst.matches("Augustin d'Hippone").count(), 1, "{typst}");
        assert_eq!(typst.matches("Augustin#metadata").count(), 2, "{typst}");
        assert!(
            super::tests::compiler(&typst).errors.is_empty(),
            "{:?}",
            super::tests::compiler(&typst).errors
        );
    }

    #[test]
    fn une_forme_simple_explicite_ne_suit_pas_la_premiere_mention() {
        let mut regles = crate::langage::typographie::Regles::francaise();
        regles.personnes = registre();
        regles.index_personnes.forme_premiere = crate::mise_en_page::modele::FormePersonne::Complet;
        let document = crate::langage::parse::parse("{{p augustin|simple}}.\n");
        let typst = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(typst.contains("Augustin#metadata"), "{typst}");
        assert!(!typst.contains("d'Hippone"), "{typst}");
        assert!(!typst.contains("(354-430)"), "{typst}");
    }

    #[test]
    fn une_balise_nue_suit_la_forme_parametree() {
        let mut regles = crate::langage::typographie::Regles::francaise();
        regles.personnes = registre();
        regles.index_personnes.forme_premiere = crate::mise_en_page::modele::FormePersonne::Complet;
        regles.index_personnes.afficher_dates = false;
        let document = crate::langage::parse::parse("{{p augustin}} a écrit.\n");
        let typst = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(typst.contains("Augustin d'Hippone"), "{typst}");
        assert!(!typst.contains("Augustin#metadata"), "{typst}");
    }

    #[test]
    fn la_premiere_mention_donne_le_nom_complet_et_les_dates() {
        let mut regles = crate::langage::typographie::Regles::francaise();
        regles.personnes = registre();
        regles.index_personnes.forme_premiere = crate::mise_en_page::modele::FormePersonne::Complet;
        let document =
            crate::langage::parse::parse("{{p augustin}} a écrit, puis {{p augustin}} encore.\n");
        let typst = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(typst.contains("Augustin d'Hippone (354-430)"), "{typst}");
        assert!(typst.contains("puis Augustin"), "{typst}");
        assert!(!typst.contains("puis Augustin d'Hippone"), "{typst}");
        assert_eq!(typst.matches("(354-430)").count(), 1, "{typst}");
    }

    #[test]
    fn les_reprises_peuvent_prendre_l_alias_et_les_dates_peuvent_suivre() {
        let mut regles = crate::langage::typographie::Regles::francaise();
        regles.personnes = registre();
        regles.index_personnes.forme_premiere = crate::mise_en_page::modele::FormePersonne::Complet;
        regles.index_personnes.forme_suivantes = crate::mise_en_page::modele::FormePersonne::Alias;
        regles.index_personnes.dates_premiere_seulement = false;
        regles.index_personnes.dates_forme = crate::mise_en_page::modele::FormeDatesPersonne::Mort;
        let document = crate::langage::parse::parse("{{p augustin}} puis {{p augustin}}.\n");
        let typst = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(typst.contains("Augustin d'Hippone (430)"), "{typst}");
        assert!(typst.contains("puis Saint Augustin (430)"), "{typst}");
    }

    #[test]
    fn une_forme_explicite_ne_perd_pas_les_dates_de_la_premiere_mention() {
        let mut regles = crate::langage::typographie::Regles::francaise();
        regles.personnes = registre();
        let document = crate::langage::parse::parse("{{p augustin|nom_complet+dates}}.\n");
        let typst = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(typst.contains("Augustin d'Hippone (354-430)"), "{typst}");
    }

    #[test]
    fn une_personne_dans_une_note_porte_le_repere_de_note() {
        let regles = crate::langage::typographie::Regles::francaise();
        let document = crate::langage::parse::parse("Texte^[Voir {{p augustin}}.]\n\n{{ip}}\n");
        let typst = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(typst.contains("<tw-personne-note>"), "{typst}");
        assert!(super::tests::compiler(&typst).errors.is_empty(), "{typst}");
    }

    #[test]
    fn une_forme_nommee_est_courte_et_un_texte_libre_reste_libre() {
        let mut regles = crate::langage::typographie::Regles::francaise();
        regles.personnes = registre();
        let document = crate::langage::parse::parse(
            "{{p augustin|complet}} {{p augustin|complet}} {{p augustin|alias}}\n",
        );
        let typst = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(typst.contains("Augustin d'Hippone"), "{typst}");
        assert!(!typst.contains("(354-430)"), "{typst}");
        assert!(typst.contains("Saint Augustin"), "{typst}");
    }

    #[test]
    fn une_liste_de_champs_choisit_exactement_ce_qui_est_affiche() {
        let mut regles = crate::langage::typographie::Regles::francaise();
        regles.personnes = registre();
        let document = crate::langage::parse::parse("{{p augustin|nom_simple+naissance+mort}}.\n");
        let typst = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(typst.contains("Augustin 354 430"), "{typst}");
        assert!(!typst.contains("d'Hippone"), "{typst}");
    }

    #[test]
    fn nom_plus_dates_est_la_forme_courte_des_champs() {
        let mut regles = crate::langage::typographie::Regles::francaise();
        regles.personnes = registre();
        let document = crate::langage::parse::parse("{{p augustin|nom+dates}}.\n");
        let typst = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(typst.contains("Augustin d'Hippone (354-430)"), "{typst}");
    }

    #[test]
    fn une_expression_reecrite_reste_un_choix_de_champs() {
        let mut regles = crate::langage::typographie::Regles::francaise();
        regles.personnes = registre();
        let document = crate::langage::parse::parse("{{p augustin|nom_simple+dates}}\n");
        let relu = crate::langage::parse::parse(&crate::langage::serialiser::serialiser(&document));
        let typst = generer_avec(
            &relu,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(typst.contains("Augustin (354-430)"), "{typst}");
    }

    #[test]
    fn une_forme_explicite_est_conservee_sans_registre() {
        let regles = crate::langage::typographie::Regles::francaise();
        let document = crate::langage::parse::parse("{{p augustin|Augustin}}.\n");
        let typst = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(typst.contains("Augustin"), "{typst}");
        assert!(
            typst.contains("#metadata(\"augustin\")<tw-personne>"),
            "{typst}"
        );
        assert!(!typst.contains("Ad Augustin"));
    }

    #[test]
    fn les_proprietes_de_mise_en_page_enrichies_generent_le_typst() {
        let regles = crate::langage::typographie::Regles::francaise();
        let document = crate::langage::parse::parse(
            "{{encadre fond=#f5f5f5 coupure=non alignement=centre taille=10pt}}\nTexte mis en valeur\n",
        );
        let typst = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(typst.contains("fill: rgb(\"#f5f5f5\")"), "{typst}");
        assert!(typst.contains("breakable: false"), "{typst}");
        assert!(typst.contains("#align(center)["), "{typst}");
        assert!(typst.contains("#text(size: 10pt)["), "{typst}");
    }

    #[test]
    fn les_colonnes_et_l_interligne_s_appliquent_sans_bloc_vide() {
        let regles = crate::langage::typographie::Regles::francaise();
        let document = crate::langage::parse::parse(
            "{{colonnes=2 gouttiere=12pt interligne=0.9em justifie=oui}}\nTexte en deux colonnes\n",
        );
        let typst = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(!typst.contains("#block("), "{typst}");
        assert!(typst.contains("#columns(2, gutter: 12pt)["), "{typst}");
        assert!(typst.contains("leading: 0.9em"), "{typst}");
        assert!(typst.contains("justify: true"), "{typst}");
    }

    #[test]
    fn les_presets_insecable_et_ombre_s_appliquent() {
        let regles = crate::langage::typographie::Regles::francaise();
        let document = crate::langage::parse::parse("{{insecable ombre}}\nBloc protégé\n");
        let typst = generer_avec(
            &document,
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(typst.contains("breakable: false"), "{typst}");
        assert!(typst.contains("luma(250)"), "{typst}");
    }

    #[test]
    fn balise_personne_image_compile_en_typst_sans_consommer_la_premiere_mention() {
        let root =
            std::env::temp_dir().join(format!("tw-personne-image-compile-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("images/personnes")).unwrap();
        std::fs::write(
            root.join("images/personnes/augustin.png"),
            super::experience_docx::PNG,
        )
        .unwrap();

        let mut personnes = crate::project::personnes::Personnes::default();
        personnes.definir(crate::project::personnes::EntreePersonne {
            cle: "augustin".into(),
            nom: "Augustin d'Hippone".into(),
            nom_simple: Some("Augustin".into()),
            image: Some("images/personnes/augustin.png".into()),
            ..Default::default()
        });
        personnes.sauver(&root).unwrap();

        let mut regles = crate::langage::typographie::Regles::francaise();
        regles.personnes = personnes;
        regles.racine_projet = Some(root.clone());
        regles.index_personnes.forme_premiere = crate::mise_en_page::modele::FormePersonne::Complet;
        regles.index_personnes.forme_suivantes = crate::mise_en_page::modele::FormePersonne::Simple;

        let source = "{{p augustin|image}}\n\nPremière prose : {{p augustin}}. Seconde : {{p augustin}}.\n\n{{p augustin|image largeur=4cm legende=\"Portrait\"}}\n";
        let typst = generer_avec(
            &crate::langage::parse::parse(source),
            &regles,
            &crate::mise_en_page::modele::Decor::default(),
        );

        assert!(
            typst.contains("#image(\"images/personnes/augustin.png\")"),
            "{typst}"
        );
        assert!(
            typst.contains(
                "#figure(image(\"images/personnes/augustin.png\", width: 4cm), caption: [Portrait])"
            ),
            "{typst}"
        );
        assert!(
            typst.contains("Augustin d'Hippone"),
            "le portrait ne doit pas consommer la première mention nominative : {typst}"
        );
        assert!(typst.contains("Seconde~: Augustin"), "{typst}");

        let (entry, overrides) = crate::langage::pipeline::compilation_unit(&root, "", source);
        let outcome = crate::typst::render::compile(&root, &entry, &overrides);
        assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn balise_personne_image_distante_non_telechargee_reste_sure_a_la_compilation() {
        let root =
            std::env::temp_dir().join(format!("tw-personne-image-attente-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();

        let mut personnes = crate::project::personnes::Personnes::default();
        personnes.definir(crate::project::personnes::EntreePersonne {
            cle: "testurl".into(),
            nom: "Jean Test".into(),
            image: Some("https://upload.wikimedia.org/exemple.jpg".into()),
            ..Default::default()
        });
        personnes.sauver(&root).unwrap();

        let source = "{{p testurl|image}}\n";
        let (entry, overrides, diagnostics) =
            crate::langage::pipeline::compilation_unit_avec_diagnostics_explicite(
                &root, "", source,
            );
        assert!(
            !diagnostics.is_empty(),
            "l'image en attente remonte un diagnostic informatif"
        );
        let outcome = crate::typst::render::compile(&root, &entry, &overrides);
        assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);

        let _ = std::fs::remove_dir_all(&root);
    }
}
