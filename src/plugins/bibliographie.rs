//! L'état de vue de la bibliographie : sa liste, son filtre, sa notice.
//!
//! Les entrées appartiennent au projet (`.bib`) ; ici vivent ce qu'une vue
//! retient : le repli, la recherche, le survol et la fiche ouverte.

use crate::app::{
    State,
    composeur::{self, Composeur},
    palette::{Categorie, Icone, Item, ItemAction},
};

/// Le même index et le même classement que dans le composeur. La palette
/// ne l'initialise qu'au premier `@` et le lâche à la fermeture.
#[derive(Debug, Clone)]
pub struct Sources {
    projet: std::path::PathBuf,
    filtre: Composeur,
}

pub(super) fn proposer(
    state: &State,
    filtre: &str,
    precedente: Option<super::Lecture>,
) -> Option<super::Lecture> {
    use super::Lecture;
    let mut sources = match precedente {
        Some(Lecture::Sources(sources))
            if sources.projet == state.project.dir
                && sources.filtre.cles.len() == state.bibliography.len() =>
        {
            sources
        }
        _ => Box::new(Sources::ouvrir(state)),
    };
    sources.filtre.saisir(filtre.into());
    Some(Lecture::Sources(sources))
}

impl Sources {
    fn ouvrir(state: &State) -> Self {
        Self {
            projet: state.project.dir.clone(),
            filtre: Composeur::ouvert(
                composeur::cles_du_projet(state),
                state.editor.cursor_offset(),
            ),
        }
    }

    pub(super) fn vide(&self) -> bool {
        self.filtre.cles.is_empty()
    }

    pub(super) fn total(&self) -> usize {
        self.filtre.visibles().len()
    }

    pub(super) fn fiche(&self, state: &State, rang: usize) -> Option<Item> {
        if !state.reglages.fonctionnalites.bibliographie || state.project.dir != self.projet {
            return None;
        }
        let index = *self.filtre.visibles().get(rang)?;
        let entree = state.bibliography.get(index)?;
        if self.filtre.cles[index].0 != entree.key {
            return None;
        }
        let publication = [
            entree.lieu.as_deref(),
            entree.editeur.as_deref(),
            entree.annee.as_deref(),
        ]
        .into_iter()
        .flatten()
        .filter(|v| !v.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
        let description = [
            entree.noms_auteurs(),
            publication,
            format!("@{}", entree.key),
        ]
        .into_iter()
        .filter(|v| !v.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
        Some(Item {
            titre: if entree.titre.is_empty() {
                entree.key.clone()
            } else {
                entree.titre.clone()
            },
            description,
            alias: String::new(),
            categorie: Categorie::Insertion,
            icone: Icone::Citation,
            raccourci: None,
            action: ItemAction::Formulaire(Box::new(crate::app::Message::CitationDepuisPalette)),
        })
    }
}

/// Transférer l'index et la recherche au composeur sans rouvrir une citation
/// voisine. La validation du composeur reste le seul geste qui écrit.
pub(crate) fn preparer_citation(state: &mut State) -> iced::Task<crate::app::Message> {
    use crate::app::{Message, palette::extrait_inserable};
    let Some(palette) = state.palette.as_ref() else {
        return iced::Task::none();
    };
    let Some(super::Lecture::Sources(sources)) = &palette.lecture else {
        return iced::Task::none();
    };
    let rang = palette.selection;
    if !extrait_inserable(state) || sources.fiche(state, rang).is_none() {
        return iced::Task::none();
    }
    let offset = state.editor.cursor_offset();
    let texte = state.editor.content();
    if crate::langage::citation::dans_une_bande_opaque(&texte, offset)
        || crate::langage::parse::appel_autour(&texte, offset)
            .is_some_and(|(_, debut, fin)| debut < offset && offset < fin)
    {
        return iced::Task::none();
    }
    let Some(super::Lecture::Sources(mut sources)) = state.palette.take().and_then(|p| p.lecture)
    else {
        return iced::Task::none();
    };
    sources.filtre.ancre = offset;
    state.completion = None;
    state.composeur = Some(sources.filtre);
    composeur::composeur_update(state, Message::ComposeurPrendre(rang))
}

/// La notice en cours d'édition.
#[derive(Debug, Clone)]
pub struct EditionReference {
    /// La clé de citation. Immuable dans une notice — elle est citée — et
    /// libre dans une notice neuve.
    pub cle: String,
    /// Le type de document : `book`, `article`, `inproceedings`…
    pub kind: String,
    /// Le nom de l'auteur.
    pub nom: String,
    /// Son prénom.
    pub prenom: String,
    /// Le titre de l'œuvre.
    pub titre: String,
    /// Le titre court, celui des notes serrées.
    pub titre_court: String,
    /// L'année, si elle est là.
    pub annee: String,
    /// La maison d'édition.
    pub editeur: String,
    /// Le lieu de parution.
    pub lieu: String,
    /// Une notice neuve, pas encore écrite : la clé se choisit.
    pub creation: bool,
    /// La bibliographie est-elle locale ? Seule une bibliothèque locale
    /// s'écrit ; une notice Zotero se lit, jamais.
    pub locale: bool,
}

impl EditionReference {
    /// La fiche d'une notice existante, pour l'éditer sans la citer à neuf.
    ///
    /// `locale` dit si l'écriture est permise : une notice Zotero se lit,
    /// jamais ne s'écrit.
    pub fn depuis_entree(entree: &crate::project::BibliographyEntry, locale: bool) -> Self {
        let (nom, prenom) = entree
            .auteurs
            .first()
            .cloned()
            .unwrap_or((String::new(), String::new()));
        Self {
            cle: entree.key.clone(),
            kind: entree.kind.clone(),
            nom,
            prenom,
            titre: entree.titre.clone(),
            titre_court: entree.titre_court.clone().unwrap_or_default(),
            annee: entree.annee.clone().unwrap_or_default(),
            editeur: entree.editeur.clone().unwrap_or_default(),
            lieu: entree.lieu.clone().unwrap_or_default(),
            creation: false,
            locale,
        }
    }

    /// Une fiche neuve : clé libre, type `book`, champs vides.
    pub fn nouvelle(locale: bool) -> Self {
        Self {
            cle: String::new(),
            kind: "book".to_string(),
            nom: String::new(),
            prenom: String::new(),
            titre: String::new(),
            titre_court: String::new(),
            annee: String::new(),
            editeur: String::new(),
            lieu: String::new(),
            creation: true,
            locale,
        }
    }
}

/// Ce qu'une vue retient de la bibliographie.
#[derive(Debug, Clone, Default)]
pub struct BibliographieEtat {
    /// La liste des références est-elle repliée ?
    pub repliees: bool,
    /// Le filtre de la liste.
    pub filtre: String,
    /// La référence survolée — ses gestes ne paraissent qu'alors.
    pub survol: Option<String>,
    /// La recherche ne se montre que sur son icône.
    pub recherche_visible: bool,
    /// La notice ouverte, s'il y en a une.
    pub edition: Option<EditionReference>,
}
