//! Le volume d'un texte : les mots qui appartiennent à l'auteur, les notes,
//! les citations (en bloc et entre guillemets), les titres et les tableaux.
//!
//! Chaque mot est classé dans une catégorie disjointe, si bien que l'auteur
//! peut personnaliser son compteur en direct (inclure ou exclure notes,
//! citations, titres…) sans jamais relancer d'analyse syntaxique.
//!
//! Le calcul part de l'AST, jamais du source balisé : les marqueurs, les clés
//! de citation et les délimiteurs ne sont pas des mots.

use super::schema::{Bloc, Document, Inline};
use serde::{Deserialize, Serialize};

/// Comment un texte est découpé en mots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModeComptage {
    /// Découpage par espaces (type Word / LibreOffice : « l'homme » = 1 mot).
    #[default]
    Standard,
    /// Sépare les élisions et traits d'union (« l'homme » = 2, « c'est-à-dire » = 4).
    Decompose,
    /// Découpage par espaces, en ignorant les nombres isolés (« 2026 », « 3.16 »).
    SansNombres,
}

impl ModeComptage {
    pub const TOUS: [Self; 3] = [Self::Standard, Self::Decompose, Self::SansNombres];

    pub fn libelle(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Decompose => "Élisions & tirets",
            Self::SansNombres => "Sans nombres",
        }
    }

    pub fn exemple(self) -> &'static str {
        match self {
            Self::Standard => "« l'homme » = 1 mot · « 2026 » compté",
            Self::Decompose => "« l'homme » = 2 mots · « peut-être » = 2 mots",
            Self::SansNombres => "« l'homme » = 1 mot · nombres isolés exclus",
        }
    }
}

/// Préférences de personnalisation du compteur de mots.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct OptionsComptage {
    #[serde(default)]
    pub mode: ModeComptage,
    #[serde(default = "vrai")]
    pub inclure_citations_bloc: bool,
    #[serde(default = "vrai")]
    pub inclure_citations_guillemets: bool,
    #[serde(default)]
    pub inclure_notes: bool,
    #[serde(default = "vrai")]
    pub inclure_titres: bool,
    #[serde(default = "vrai")]
    pub inclure_tableaux_legendes: bool,
}

fn vrai() -> bool {
    true
}

impl Default for OptionsComptage {
    fn default() -> Self {
        Self {
            mode: ModeComptage::Standard,
            inclure_citations_bloc: true,
            inclure_citations_guillemets: true,
            inclure_notes: false,
            inclure_titres: true,
            inclure_tableaux_legendes: true,
        }
    }
}

impl OptionsComptage {
    /// Tous les contenus du document (notes comprises).
    pub fn tout(mode: ModeComptage) -> Self {
        Self {
            mode,
            inclure_citations_bloc: true,
            inclure_citations_guillemets: true,
            inclure_notes: true,
            inclure_titres: true,
            inclure_tableaux_legendes: true,
        }
    }

    /// Uniquement la prose originale de l'auteur (hors citations et notes).
    pub fn prose_auteur(mode: ModeComptage) -> Self {
        Self {
            mode,
            inclure_citations_bloc: false,
            inclure_citations_guillemets: false,
            inclure_notes: false,
            inclure_titres: true,
            inclure_tableaux_legendes: true,
        }
    }

    /// Indique si au moins une option diffère du réglage par défaut.
    pub fn est_personnalise(&self) -> bool {
        *self != Self::default()
    }
}

/// Les mots d'un document, séparés en catégories disjointes selon leur provenance.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Volume {
    /// Les mots du corps (notes exclues) — conservé pour compatibilité.
    pub mots: usize,

    /// Les mots des notes de bas de page, hors du volume du corps par défaut.
    pub mots_notes: usize,

    /// Les mots des citations de bloc (`>`), inclus dans `mots`.
    pub mots_citations: usize,

    /// Mots de prose courante (hors citations, titres, tableaux/légendes et notes).
    pub mots_prose: usize,

    /// Mots des citations entre guillemets (« … », “ … ”, " … ") dans le corps.
    pub mots_citations_guillemets: usize,

    /// Mots des titres (`# …`).
    pub mots_titres: usize,

    /// Mots des tableaux (titres et cellules) et légendes d'images.
    pub mots_tableaux_legendes: usize,

    /// Nombre total de caractères visibles (espaces inclus, hors balisage).
    pub caracteres: usize,

    /// Nombre de caractères visibles sans les espaces.
    pub caracteres_sans_espaces: usize,
}

impl Volume {
    /// Total des mots selon les options choisies par l'utilisateur.
    pub fn total(&self, options: &OptionsComptage) -> usize {
        let mut total = self.mots_prose;
        if options.inclure_titres {
            total += self.mots_titres;
        }
        if options.inclure_tableaux_legendes {
            total += self.mots_tableaux_legendes;
        }
        if options.inclure_citations_bloc {
            total += self.mots_citations;
        }
        if options.inclure_citations_guillemets {
            total += self.mots_citations_guillemets;
        }
        if options.inclure_notes {
            total += self.mots_notes;
        }
        total
    }

    /// Somme de toutes les catégories (notes comprises).
    pub fn tous_les_mots(&self) -> usize {
        self.mots + self.mots_notes
    }

    /// La part des citations de bloc dans le volume du corps, entre 0 et 1.
    pub fn part_des_citations(&self) -> f32 {
        if self.mots == 0 {
            0.0
        } else {
            self.mots_citations as f32 / self.mots as f32
        }
    }

    /// Temps de lecture estimé en minutes (base 200 mots/min, arrondi au supérieur).
    pub fn minutes_lecture(&self, options: &OptionsComptage) -> usize {
        let mots = self.total(options);
        if mots == 0 { 0 } else { mots.div_ceil(200) }
    }
}

/// Compte les mots d'un texte brut selon le mode choisi.
pub fn compter_mots(texte: &str, mode: ModeComptage) -> usize {
    match mode {
        ModeComptage::Standard => crate::project::count_words(texte),
        ModeComptage::Decompose => texte
            .split(|c: char| {
                c.is_whitespace() || matches!(c, '\'' | '’' | 'ʼ' | '-' | '‐' | '‑' | '–' | '—')
            })
            .filter(|segment| segment.chars().any(char::is_alphanumeric))
            .count(),
        ModeComptage::SansNombres => texte
            .split_whitespace()
            .filter(|token| token.chars().any(char::is_alphabetic))
            .count(),
    }
}

/// Mesure un document déjà analysé (en mode standard).
pub fn mesurer(document: &Document) -> Volume {
    mesurer_avec(document, ModeComptage::Standard)
}

/// Mesure un document déjà analysé selon un mode de comptage donné.
pub fn mesurer_avec(document: &Document, mode: ModeComptage) -> Volume {
    let mut volume = Volume::default();

    for bloc in &document.blocs {
        mesurer_bloc(bloc, &mut volume, Contexte::Prose, mode);
    }

    volume
}

/// Mesure un fragment de source `.tw` — utilisé dans les tests unitaires.
#[cfg(test)]
pub fn mesurer_texte(source: &str) -> Volume {
    mesurer_texte_avec(source, ModeComptage::Standard)
}

/// Mesure un fragment de source `.tw` avec le mode de comptage demandé.
pub fn mesurer_texte_avec(source: &str, mode: ModeComptage) -> Volume {
    mesurer_avec(&super::parse::parse(source), mode)
}

/// Mesure un texte brut (aperçu PDF ou fichier non-`.tw`), en détectant quand même
/// les citations entre guillemets et le nombre de caractères.
pub fn mesurer_brut_avec(texte: &str, mode: ModeComptage) -> Volume {
    let mut volume = Volume::default();
    let mut guillemet = None;
    ajouter_texte_avec_guillemets(&mut volume, texte, Contexte::Prose, mode, &mut guillemet);
    volume
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Contexte {
    Prose,
    Titre,
    TableauOuLegende,
    CitationBloc,
    Note,
}

fn mesurer_bloc(bloc: &Bloc, volume: &mut Volume, contexte: Contexte, mode: ModeComptage) {
    match bloc {
        Bloc::Paragraphe(contenu) if est_une_balise_seule(contenu) => {}
        Bloc::Titre { contenu, .. } => {
            let mut g = None;
            let ctx = if contexte == Contexte::CitationBloc {
                Contexte::CitationBloc
            } else {
                Contexte::Titre
            };
            mesurer_inline(contenu, volume, ctx, mode, &mut g);
        }
        Bloc::Paragraphe(contenu) => {
            let mut g = None;
            mesurer_inline(contenu, volume, contexte, mode, &mut g);
        }
        Bloc::Citation(contenu) => {
            let mut g = None;
            mesurer_inline(contenu, volume, Contexte::CitationBloc, mode, &mut g);
        }
        Bloc::ListePuce(items) | Bloc::ListeNumero(items) => {
            for item in items {
                let mut g = None;
                mesurer_inline(&item.contenu, volume, contexte, mode, &mut g);
            }
        }
        Bloc::Tableau {
            entete,
            lignes,
            titre,
            ..
        } => {
            let ctx = if contexte == Contexte::CitationBloc {
                Contexte::CitationBloc
            } else {
                Contexte::TableauOuLegende
            };
            let mut g = None;
            ajouter_texte_avec_guillemets(volume, titre, ctx, mode, &mut g);
            for cellule in entete.iter().chain(lignes.iter().flatten()) {
                let mut g_cell = None;
                mesurer_inline(cellule, volume, ctx, mode, &mut g_cell);
            }
        }
        Bloc::Image { légende, .. } => {
            let ctx = if contexte == Contexte::CitationBloc {
                Contexte::CitationBloc
            } else {
                Contexte::TableauOuLegende
            };
            let mut g = None;
            mesurer_inline(légende, volume, ctx, mode, &mut g);
        }
        Bloc::Décor { bloc, .. } | Bloc::Canonique(bloc) => {
            mesurer_bloc(bloc, volume, contexte, mode);
        }
        Bloc::Garde(contenu) | Bloc::Place { contenu, .. } => {
            for bloc in contenu {
                mesurer_bloc(bloc, volume, contexte, mode);
            }
        }
        // Un bloc brut, une formule ou une sortie de plugin n'est pas du texte
        // rédigé : il ne gonfle pas le compte de mots.
        Bloc::Brut(_)
        | Bloc::Formule(_)
        | Bloc::Graphique { .. }
        | Bloc::Chart(_)
        | Bloc::Glossaire { .. }
        | Bloc::Bibliographie
        | Bloc::IndexBiblique
        | Bloc::IndexPersonnes
        | Bloc::Sommaire
        | Bloc::Separateur
        | Bloc::LigneVide
        | Bloc::Commentaire(_)
        | Bloc::SautDePage => {}
    }
}

/// Une ligne qui n'est qu'une balise — même incomplète, comme un tableau
/// sans grille — ne compte pas comme des mots de l'auteur.
fn est_une_balise_seule(inline: &[Inline]) -> bool {
    let [Inline::Texte(texte)] = inline else {
        return false;
    };
    let texte = texte.trim();
    texte.starts_with("{{") && texte.ends_with("}}") && !texte[2..texte.len() - 2].contains("}}")
}

fn mesurer_inline(
    inline: &[Inline],
    volume: &mut Volume,
    contexte: Contexte,
    mode: ModeComptage,
    guillemet: &mut Option<char>,
) {
    for element in inline {
        match element {
            Inline::Texte(texte) | Inline::Litteral(texte) => {
                ajouter_texte_avec_guillemets(volume, texte, contexte, mode, guillemet);
            }
            Inline::Bible(elements) => {
                let texte = super::references::afficher_elements(
                    elements,
                    &crate::mise_en_page::modele::References::default(),
                );
                ajouter(volume, &texte, contexte, guillemet.is_some(), mode);
            }
            Inline::BibleForme { elements, forme } => {
                let texte = super::references::afficher_elements_forme(
                    elements,
                    &crate::mise_en_page::modele::References::default(),
                    Some(*forme),
                );
                ajouter(volume, &texte, contexte, guillemet.is_some(), mode);
            }
            Inline::Gras(contenu)
            | Inline::Italique(contenu)
            | Inline::GrasItalique(contenu)
            | Inline::Souligne(contenu)
            | Inline::Barre(contenu)
            | Inline::Couleur { contenu, .. } => {
                mesurer_inline(contenu, volume, contexte, mode, guillemet);
            }
            Inline::Personne { cle, contenu } => {
                if contenu.is_empty() {
                    ajouter(volume, cle, contexte, guillemet.is_some(), mode);
                } else {
                    mesurer_inline(contenu, volume, contexte, mode, guillemet);
                }
            }
            Inline::Note(contenu) => {
                let mut g_note = None;
                mesurer_inline(contenu, volume, Contexte::Note, mode, &mut g_note);
            }
            Inline::Code(texte) | Inline::Formule(texte) => {
                ajouter(volume, texte, contexte, guillemet.is_some(), mode);
            }
            Inline::Date(spec) => ajouter(volume, spec, contexte, guillemet.is_some(), mode),
            Inline::Meta(cle) | Inline::Glo { cle, .. } => {
                ajouter(volume, cle, contexte, guillemet.is_some(), mode);
            }
            Inline::Lien { texte, .. } | Inline::LienInterne { texte, .. } => {
                mesurer_inline(texte, volume, contexte, mode, guillemet);
            }
            Inline::Canonique(interne) => mesurer_inline(
                std::slice::from_ref(interne.as_ref()),
                volume,
                contexte,
                mode,
                guillemet,
            ),
            // Un appel bibliographique n'est pas un mot du texte : il se
            // compose en note, et son contenu appartient à la bibliographie.
            Inline::Citation(_) => {}
        }
    }
}

/// Découpe un segment de texte autour des guillemets (« … », “ … ”, „ … “, " … ")
/// afin de comptabiliser séparément les citations en ligne dans la prose.
fn ajouter_texte_avec_guillemets(
    volume: &mut Volume,
    texte: &str,
    contexte: Contexte,
    mode: ModeComptage,
    guillemet: &mut Option<char>,
) {
    // Hors prose (notes, citations de bloc, titres, tableaux), pas besoin de
    // sous-classer les guillemets : ils appartiennent déjà à leur catégorie.
    if contexte != Contexte::Prose {
        ajouter(volume, texte, contexte, false, mode);
        return;
    }

    let mut debut = 0;
    for (idx, ch) in texte.char_indices() {
        let bascule = match *guillemet {
            Some(fermant) => {
                if ch == fermant || (fermant == '”' && ch == '“') {
                    Some(None)
                } else {
                    None
                }
            }
            None => match ch {
                '«' => Some(Some('»')),
                '“' => Some(Some('”')),
                '„' => Some(Some('“')),
                '"' => Some(Some('"')),
                _ => None,
            },
        };

        if let Some(nouvel_etat) = bascule {
            let tranche = &texte[debut..idx];
            if !tranche.is_empty() {
                ajouter(volume, tranche, contexte, guillemet.is_some(), mode);
            }
            // Le caractère guillemet lui-même compte comme caractère visible, jamais comme mot.
            volume.caracteres += 1;
            volume.caracteres_sans_espaces += 1;
            *guillemet = nouvel_etat;
            debut = idx + ch.len_utf8();
        }
    }

    let reste = &texte[debut..];
    if !reste.is_empty() {
        ajouter(volume, reste, contexte, guillemet.is_some(), mode);
    }
}

fn ajouter(
    volume: &mut Volume,
    texte: &str,
    contexte: Contexte,
    dans_guillemets: bool,
    mode: ModeComptage,
) {
    let mots = compter_mots(texte, mode);
    volume.caracteres += texte.chars().count();
    volume.caracteres_sans_espaces += texte.chars().filter(|c| !c.is_whitespace()).count();

    match contexte {
        Contexte::Note => {
            volume.mots_notes += mots;
        }
        Contexte::CitationBloc => {
            volume.mots += mots;
            volume.mots_citations += mots;
        }
        Contexte::Titre => {
            volume.mots += mots;
            volume.mots_titres += mots;
        }
        Contexte::TableauOuLegende => {
            volume.mots += mots;
            volume.mots_tableaux_legendes += mots;
        }
        Contexte::Prose => {
            volume.mots += mots;
            if dans_guillemets {
                volume.mots_citations_guillemets += mots;
            } else {
                volume.mots_prose += mots;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_notes_sont_comptees_a_part_et_les_citations_aussi() {
        let document = super::super::parse::parse(
            "Un deux trois.\n\n> Quatre cinq six.\n\nUn mot^[une note de bas de page].\n",
        );

        let volume = mesurer(&document);

        assert_eq!(volume.mots, 8, "le corps sans la note");
        assert_eq!(volume.mots_notes, 6, "la note est mesurée à part");
        assert_eq!(volume.mots_citations, 3, "le bloc `>` est une citation");
        assert!((volume.part_des_citations() - 3.0 / 8.0).abs() < 1.0e-6);
        assert_eq!(volume.total(&OptionsComptage::default()), 8);
    }

    #[test]
    fn les_citations_entre_guillemets_et_options_se_combinent_sans_doublon() {
        let source = "# Mon titre\n\nIl dit « bonjour *mon* ami » et ajoute \"merci beaucoup\".\n\n> Bloc cité ici.\n\nSuite^[une note].\n";
        let volume = mesurer_texte(source);

        assert_eq!(volume.mots_titres, 2);
        assert_eq!(volume.mots_citations_guillemets, 5); // bonjour mon ami + merci beaucoup
        assert_eq!(volume.mots_citations, 3); // Bloc cité ici
        assert_eq!(volume.mots_prose, 5); // Il dit + et ajoute + Suite
        assert_eq!(volume.mots_notes, 2); // une note
        assert_eq!(volume.mots, 2 + 5 + 3 + 5);

        // Par défaut : tout sauf les notes.
        assert_eq!(volume.total(&OptionsComptage::default()), 15);
        // Tout compter : notes comprises.
        assert_eq!(
            volume.total(&OptionsComptage::tout(ModeComptage::Standard)),
            17
        );
        // Prose de l'auteur : sans citations bloc ni guillemets ni notes.
        assert_eq!(
            volume.total(&OptionsComptage::prose_auteur(ModeComptage::Standard)),
            7
        );
        // Sans les titres.
        let sans_titres = OptionsComptage {
            inclure_titres: false,
            ..OptionsComptage::default()
        };
        assert_eq!(volume.total(&sans_titres), 13);
    }

    #[test]
    fn les_trois_modes_de_comptage_distinguent_elisions_tirets_et_nombres() {
        let phrase = "L'homme a écrit c'est-à-dire 2026 mots.";
        assert_eq!(compter_mots(phrase, ModeComptage::Standard), 6);
        assert_eq!(compter_mots(phrase, ModeComptage::Decompose), 10);
        assert_eq!(compter_mots(phrase, ModeComptage::SansNombres), 5);
    }

    #[test]
    fn une_balise_de_tableau_seule_ne_fait_pas_tomber_le_compte() {
        let volume = mesurer_texte_avec("{{t \"Taux\"}}", ModeComptage::Standard);
        assert_eq!(volume.mots, 0);
    }

    #[test]
    fn un_document_sans_mot_ne_divise_pas_par_zero() {
        assert_eq!(mesurer_texte("").part_des_citations(), 0.0);
        assert_eq!(
            mesurer_texte("").minutes_lecture(&OptionsComptage::default()),
            0
        );
    }
}
