//! Le plugin biblique : son domaine et son état de vue.

pub mod domaine;
pub mod etat;
pub mod navigateur;
pub mod strongs;

pub use domaine::*;
pub use navigateur::{NavigateurBiblique, PorteeStatsBiblique};

/// Lecture rapide d'un passage précis, sans basculer de vue ni toucher aux
/// normes. Une plage de chapitres n'est pas un aperçu de quelques versets.
pub(super) fn proposer(
    state: &crate::app::State,
    recherche: &str,
) -> Option<crate::app::palette::Item> {
    use crate::app::palette::{Categorie, Icone, Item, ItemAction};
    if recherche.len() > 128 || !recherche.contains(['.', ':', ',']) {
        return None;
    }
    let reference = depuis_texte(recherche)?;
    if reference.chapitre_fin != reference.chapitre
        || reference.verset_debut == 0
        || reference.verset_fin.checked_sub(reference.verset_debut)? >= 10
    {
        return None;
    }
    let version = reference
        .traduction
        .unwrap_or(state.plugins.bible.traduction);
    let lignes = versets(&reference, version);
    if lignes.first()?.0 != reference.verset_debut || lignes.last()?.0 != reference.verset_fin {
        return None;
    }
    let nom = afficher(&reference, &state.reglages.references);
    let description = lignes
        .into_iter()
        .map(|(n, texte)| format!("{n}  {texte}"))
        .collect::<Vec<_>>()
        .join("\n");
    Some(Item {
        titre: format!("{nom} · {}", version.nom()),
        description,
        alias: String::new(),
        categorie: Categorie::Insertion,
        icone: Icone::Bible,
        raccourci: None,
        action: ItemAction::Extrait(Box::new(crate::app::Message::BiblePassage(format!(
            "{{{{{nom}}}}}"
        )))),
    })
}
pub use etat::{BibleEtat, BiblePanneau, EditionEntree, ReferenceCliquee, TriReferences};
