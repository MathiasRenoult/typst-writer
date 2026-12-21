//! Les outils du bureau sont indépendants du document et de ses vues.
use super::{Message, State};
use iced::keyboard::{Key, Modifiers, key::Named};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Atelier {
    Redaction,
    Recherche,
    Relecture,
    Organisation,
    Publication,
    #[default]
    #[serde(other)]
    Classique,
}

impl Atelier {
    pub const TOUS: [Self; 6] = [
        Self::Redaction,
        Self::Recherche,
        Self::Relecture,
        Self::Organisation,
        Self::Publication,
        Self::Classique,
    ];

    pub const fn nom(self) -> &'static str {
        match self {
            Self::Redaction => "Rédaction",
            Self::Recherche => "Recherche",
            Self::Relecture => "Relecture",
            Self::Organisation => "Organisation",
            Self::Publication => "Publication",
            Self::Classique => "Classique",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Redaction => "Écrire sans panneau, garder les insertions à portée de main",
            Self::Recherche => "Consulter les sources, la Bible et les registres",
            Self::Relecture => "Vérifier le texte, les notes et les termes",
            Self::Organisation => "Parcourir le plan et les projets",
            Self::Publication => "Contrôler le rendu, les normes et l’export PDF",
            Self::Classique => "Retrouver tous les modules du panneau de travail",
        }
    }

    /// Filtrer avant de construire les listes ; conserver l'ordre de l'auteur.
    pub fn montre(self, module: &str) -> bool {
        match self {
            Self::Classique | Self::Redaction => true,
            Self::Recherche => matches!(
                module,
                "bibliographie" | "bible" | "personnes" | "glossaire"
            ),
            Self::Relecture => matches!(module, "sommaire" | "glossaire" | "personnes"),
            Self::Organisation => matches!(module, "sommaire" | "projets"),
            Self::Publication => module == "sommaire",
        }
    }
}

impl std::fmt::Display for Atelier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.nom())
    }
}

/// Les positions sont sérialisées dans la session : ajouter les nouveaux
/// gestes à la fin, sans changer le rang des anciens.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Geste {
    Bureau(Atelier),
    Citer,
    Tableau,
    Insecable,
    Note,
    Bible,
    Rendu,
    Typst,
}

impl Geste {
    pub const fn nom(self) -> &'static str {
        match self {
            Self::Bureau(atelier) => atelier.nom(),
            Self::Citer => "Citation bibliographique",
            Self::Tableau => "Tableau",
            Self::Insecable => "Espace insécable",
            Self::Note => "Note de bas de page",
            Self::Bible => "Référence biblique",
            Self::Rendu => "Édition / rendu",
            Self::Typst => "Voir le Typst généré",
        }
    }

    pub fn message(self) -> Message {
        match self {
            Self::Bureau(atelier) => Message::AtelierChoisir(atelier),
            Self::Citer => Message::CitationOuvrir,
            Self::Tableau => Message::TableauOuvrir,
            Self::Insecable => Message::EspaceInsecable,
            Self::Note => Message::NoteInserer,
            Self::Bible => Message::ReferenceBibliqueInserer,
            Self::Rendu => Message::ModeBasculer,
            Self::Typst => Message::ModeTypst,
        }
    }

    pub fn actif(self, state: &State) -> bool {
        match self {
            Self::Citer => state.reglages.fonctionnalites.bibliographie,
            Self::Bible => state.reglages.fonctionnalites.references_bibliques,
            _ => true,
        }
    }
}

/// Reconnaissance exacte : pas d'AltGr, de touche de texte seule, ni de
/// raccourci de sélection ou de presse-papiers. La table associe directement
/// chaque événement à son libellé, sans deuxième liste d'indices magiques.
#[derive(Clone, Copy)]
enum Touche {
    Fonction(Named),
    Ctrl(&'static str),
    CtrlMaj(&'static str),
    CtrlMajEspace,
}

impl Touche {
    fn correspond(self, key: &Key, modifiers: Modifiers) -> bool {
        let maj = Modifiers::CTRL | Modifiers::SHIFT;
        match (self, key) {
            (Self::Fonction(f), Key::Named(n)) => modifiers.is_empty() && f == *n,
            (Self::Ctrl(c), Key::Character(k)) => {
                modifiers == Modifiers::CTRL && k.eq_ignore_ascii_case(c)
            }
            (Self::CtrlMaj(c), Key::Character(k)) => modifiers == maj && k.eq_ignore_ascii_case(c),
            (Self::CtrlMajEspace, Key::Named(Named::Space)) => modifiers == maj,
            _ => false,
        }
    }
}

const LIAISONS: [(Geste, &str, Touche); 13] = [
    (
        Geste::Bureau(Atelier::Redaction),
        "F4",
        Touche::Fonction(Named::F4),
    ),
    (
        Geste::Bureau(Atelier::Recherche),
        "F5",
        Touche::Fonction(Named::F5),
    ),
    (
        Geste::Bureau(Atelier::Relecture),
        "F6",
        Touche::Fonction(Named::F6),
    ),
    (
        Geste::Bureau(Atelier::Organisation),
        "F7",
        Touche::Fonction(Named::F7),
    ),
    (
        Geste::Bureau(Atelier::Publication),
        "F8",
        Touche::Fonction(Named::F8),
    ),
    (
        Geste::Bureau(Atelier::Classique),
        "F9",
        Touche::Fonction(Named::F9),
    ),
    (Geste::Citer, "Ctrl+Maj+J", Touche::CtrlMaj("j")),
    (Geste::Tableau, "Ctrl+Maj+M", Touche::CtrlMaj("m")),
    (Geste::Insecable, "Ctrl+Maj+Espace", Touche::CtrlMajEspace),
    (Geste::Note, "Ctrl+Maj+N", Touche::CtrlMaj("n")),
    (Geste::Bible, "Ctrl+Maj+B", Touche::CtrlMaj("b")),
    (Geste::Rendu, "Ctrl+E", Touche::Ctrl("e")),
    (Geste::Typst, "Ctrl+Maj+E", Touche::CtrlMaj("e")),
];

pub fn gestes() -> impl Iterator<Item = Geste> {
    LIAISONS.iter().map(|&(geste, _, _)| geste)
}

pub fn touches() -> [&'static str; LIAISONS.len()] {
    LIAISONS.map(|(_, touche, _)| touche)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "Vec<String>", into = "Vec<String>")]
pub struct Raccourcis([&'static str; LIAISONS.len()]);

impl Default for Raccourcis {
    fn default() -> Self {
        Self(touches())
    }
}

impl From<Vec<String>> for Raccourcis {
    fn from(noms: Vec<String>) -> Self {
        let mut clavier = Self::default();
        // Une ancienne session ne connaît que les neuf premières touches.
        // Vérifier la permutation entière avant d'en reprendre le moindre choix.
        if let Some(anciennes) = clavier.0.get(..noms.len())
            && anciennes.iter().all(|t| noms.iter().any(|n| n == t))
        {
            for (geste, nom) in gestes().zip(noms) {
                clavier.affecter(geste, &nom);
            }
        }
        clavier
    }
}

impl From<Raccourcis> for Vec<String> {
    fn from(clavier: Raccourcis) -> Self {
        clavier.0.into_iter().map(String::from).collect()
    }
}

impl Raccourcis {
    pub fn touche(&self, geste: Geste) -> &'static str {
        self.0[gestes().position(|g| g == geste).expect("geste du clavier")]
    }

    pub fn affecter(&mut self, geste: Geste, touche: &str) {
        if let (Some(i), Some(j)) = (
            gestes().position(|g| g == geste),
            self.0.iter().position(|t| *t == touche),
        ) {
            self.0.swap(i, j);
        }
    }

    pub fn titulaire(&self, touche: &str) -> Geste {
        let rang = self
            .0
            .iter()
            .position(|t| *t == touche)
            .expect("touche du clavier");
        LIAISONS[rang].0
    }
}

pub fn raccourci(state: &State, key: &Key, modifiers: Modifiers) -> Option<Message> {
    if modifiers.is_empty() && !matches!(key, Key::Named(_)) {
        return None;
    }
    let (_, touche, _) = LIAISONS
        .iter()
        .find(|(_, _, t)| t.correspond(key, modifiers))?;
    if super::pointeur_bloque(state)
        || state.palette.is_some()
        || state.balise_dialogue.is_some()
        || state.composeur.is_some()
        || state.menu_contextuel.is_some()
        || state.render.recherche_apercu.visible
    {
        return None;
    }
    let geste = state.raccourcis.titulaire(touche);
    let navigation = matches!(geste, Geste::Bureau(_) | Geste::Rendu | Geste::Typst);
    if !geste.actif(state) || (!navigation && state.mode != super::state::ModeVue::Edition) {
        return None;
    }
    Some(geste.message())
}
