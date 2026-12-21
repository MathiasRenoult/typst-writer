//! Les plugins natifs : métadonnées dans `base::valeurs`, état par vue,
//! un module par add-on.

pub mod bible;
pub mod bibliographie;
pub mod glossaire;
pub mod personnes;

pub use bible::BibleEtat;
pub use bibliographie::BibliographieEtat;
pub use glossaire::GlossaireEtat;
pub use personnes::PersonnesEtat;

use crate::app::{State, palette::Item};

/// Une consultation conserve son filtre tant que la requête lui appartient.
/// Seule la fiche sélectionnée est construite, jamais tout le catalogue.
#[derive(Debug, Clone)]
pub enum Lecture {
    Passage(Item),
    Sources(Box<bibliographie::Sources>),
}

impl Lecture {
    pub fn titre(&self) -> &'static str {
        match self {
            Self::Passage(_) => "Texte biblique",
            Self::Sources(_) => "Sources du projet",
        }
    }

    pub fn action(&self) -> &'static str {
        match self {
            Self::Passage(_) => "Insérer la référence",
            Self::Sources(_) => "Citer…",
        }
    }

    /// La même action pour le bouton et Tab, jamais pour une simple
    /// recherche sans correspondance dans une collection non vide.
    pub fn remede(&self, state: &State) -> Option<(&'static str, crate::app::Message)> {
        match self {
            Self::Sources(sources)
                if sources.vide()
                    && state.bibliography.is_empty()
                    && state.reglages.fonctionnalites.bibliographie
                    && crate::app::palette::extrait_inserable(state) =>
            {
                Some((
                    "Importer un fichier .bib…",
                    crate::app::Message::BibliographieImporter,
                ))
            }
            _ => None,
        }
    }

    pub fn message_vide(&self) -> &'static str {
        match self {
            Self::Sources(sources) if sources.vide() => {
                "Aucune source dans la bibliographie du projet."
            }
            Self::Sources(sources) if sources.total() == 0 => {
                "Aucune notice. Retirez un mot ou gardez seulement @ pour tout parcourir."
            }
            _ => "La sélection a changé. Relancez la recherche.",
        }
    }

    pub fn total(&self) -> usize {
        match self {
            Self::Passage(_) => 1,
            Self::Sources(sources) => sources.total(),
        }
    }

    pub fn fiche(&self, state: &State, rang: usize) -> Option<Item> {
        match self {
            Self::Passage(item) => (rang == 0
                && state.reglages.fonctionnalites.references_bibliques)
                .then(|| item.clone()),
            Self::Sources(sources) => sources.fiche(state, rang),
        }
    }
}

/// Les plugins à préfixe réservent leur recherche à Ctrl+K. Une commande
/// lancée par `/` ne doit pas retirer de texte pour ouvrir un formulaire.
struct Fournisseur {
    plugin: &'static str,
    prefixe: &'static str,
    chercher: fn(&State, &str, Option<Lecture>) -> Option<Lecture>,
}

const FOURNISSEURS: &[Fournisseur] = &[
    Fournisseur {
        plugin: crate::base::valeurs::CLE_BIBLIOGRAPHIE,
        prefixe: "@",
        chercher: bibliographie::proposer,
    },
    Fournisseur {
        plugin: crate::base::valeurs::CLE_REFERENCES_BIBLIQUES,
        prefixe: "",
        chercher: |state, recherche, _| bible::proposer(state, recherche).map(Lecture::Passage),
    },
];

pub fn proposer(
    state: &State,
    recherche: &str,
    explicite: bool,
    precedente: Option<Lecture>,
) -> Option<Lecture> {
    let fournisseur = FOURNISSEURS
        .iter()
        .find(|f| recherche.starts_with(f.prefixe))?;
    if (!explicite && !fournisseur.prefixe.is_empty())
        || !state.reglages.fonctionnalites.actif(fournisseur.plugin)
    {
        return None;
    }
    (fournisseur.chercher)(
        state,
        recherche[fournisseur.prefixe.len()..].trim(),
        precedente,
    )
}

/// L'état des plugins d'une vue.
#[derive(Debug, Clone, Default)]
pub struct Plugins {
    /// Le plugin biblique : références, survol, statistiques.
    pub bible: BibleEtat,
    /// Le plugin bibliographie : la fiche ouverte.
    pub bibliographie: BibliographieEtat,
    /// Le plugin glossaire : la fiche ouverte.
    pub glossaire: GlossaireEtat,
    /// Le plugin des personnes citées : son registre et sa fiche.
    pub personnes: PersonnesEtat,
}

impl Plugins {
    /// Les plugins d'une vue neuve, réglés par le fichier de normes du projet.
    ///
    /// Une vue doit naître avec les choix du document, comme l'interface
    /// active : sans cela, un second onglet du même projet afficherait les
    /// défauts de l'application plutôt que la traduction et l'ordre voulus.
    pub fn depuis_les_normes(normes: &crate::mise_en_page::modele::MiseEnPage) -> Self {
        let mut plugins = Self::default();
        plugins.bible.traduction = crate::plugins::bible::Traduction::depuis_code(
            &normes.parametres_plugins.biblique.traduction,
        )
        .unwrap_or_default();
        plugins.bible.tri = if normes.parametres_plugins.biblique.tri == "canonique" {
            crate::plugins::bible::TriReferences::Canonique
        } else {
            crate::plugins::bible::TriReferences::Apparition
        };
        plugins
    }

    /// Échange l'état des plugins entre une vue et l'état actif.
    ///
    /// L'ensemble voyage aussi pour un futur plugin, sans liste à compléter.
    pub fn echanger(&mut self, autre: &mut Plugins) {
        std::mem::swap(self, autre);
    }
}

#[cfg(test)]
mod epreuves {
    use super::*;

    #[test]
    fn echanger_deplace_l_etat_du_plugin() {
        let mut a = Plugins::default();
        let mut b = Plugins::default();
        a.bible.repliees = true;
        b.bible.repliees = false;
        a.echanger(&mut b);
        assert!(!a.bible.repliees);
        assert!(b.bible.repliees);
    }

    /// Une vue neuve prend la traduction et l'ordre inscrits dans les normes.
    #[test]
    fn une_vue_neuve_suit_les_normes_du_projet() {
        let mut normes = crate::mise_en_page::modele::MiseEnPage::default();
        normes.parametres_plugins.biblique.traduction = "darby".to_string();
        normes.parametres_plugins.biblique.tri = "canonique".to_string();

        let plugins = Plugins::depuis_les_normes(&normes);

        assert_eq!(
            plugins.bible.traduction,
            crate::plugins::bible::Traduction::Darby
        );
        assert_eq!(
            plugins.bible.tri,
            crate::plugins::bible::TriReferences::Canonique
        );
    }
}
