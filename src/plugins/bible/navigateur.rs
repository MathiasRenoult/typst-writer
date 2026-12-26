//! Navigateur biblique : lecture par livre/chapitre, saut rapide, recherche
//! plein texte avec surlignage, sélection de versets, choix du format de
//! citation, comparaison multi-versions avec diff visuel, favoris/récents et
//! statistiques de citation par projet ou par étagère.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use super::domaine::{
    LivreConnu, Reference, Traduction, chapitres_du_livre, depuis_texte, livres, reference_au,
    versets,
};

/// Format d'insertion d'une citation depuis le navigateur biblique.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FormatCitationBiblique {
    ReferenceSeule,
    #[default]
    InlineGuillemets,
    CitationBloc,
    ComparaisonTableau,
}

impl FormatCitationBiblique {
    pub const TOUS: [Self; 4] = [
        Self::ReferenceSeule,
        Self::InlineGuillemets,
        Self::CitationBloc,
        Self::ComparaisonTableau,
    ];

    pub fn libelle(self) -> &'static str {
        match self {
            Self::ReferenceSeule => "Référence seule",
            Self::InlineGuillemets => "Entre guillemets",
            Self::CitationBloc => "Citation en bloc",
            Self::ComparaisonTableau => "Tableau comparatif",
        }
    }
}

impl std::fmt::Display for FormatCitationBiblique {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.libelle())
    }
}

/// Onglet affiché dans le panneau latéral droit du navigateur biblique.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OngletDroitNavigateur {
    #[default]
    Statistiques,
    CitationsProjet,
    Strongs,
}

/// Ordre d'affichage des citations dans l'onglet Projet du navigateur.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TriCitationsProjet {
    #[default]
    OrdreAppel,
    Canonique,
}

/// Portée de la recherche textuelle dans le navigateur biblique.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PorteeRechercheBiblique {
    #[default]
    Chapitre,
    LivreCourant,
    TouteLaBible,
    AncienTestament,
    NouveauTestament,
}

impl PorteeRechercheBiblique {
    pub const TOUTES: [Self; 5] = [
        Self::Chapitre,
        Self::LivreCourant,
        Self::TouteLaBible,
        Self::AncienTestament,
        Self::NouveauTestament,
    ];

    pub fn libelle(self) -> &'static str {
        match self {
            Self::Chapitre => "Ce chapitre",
            Self::LivreCourant => "Ce livre",
            Self::TouteLaBible => "Toute la Bible",
            Self::AncienTestament => "Ancien Testament",
            Self::NouveauTestament => "Nouveau Testament",
        }
    }
}

impl std::fmt::Display for PorteeRechercheBiblique {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.libelle())
    }
}

/// Élément du sélecteur déroulant des chapitres.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChoixChapitre(pub u32);

impl std::fmt::Display for ChoixChapitre {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Chapitre {}", self.0)
    }
}

/// Résultat d'une recherche plein texte dans la Bible.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResultatRechercheBiblique {
    pub livre_osis: String,
    pub livre_nom: String,
    pub chapitre: u32,
    pub verset: u32,
    pub texte: String,
}

/// Portée des statistiques de citation d'un verset.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum PorteeStatsBiblique {
    #[default]
    ProjetCourant,
    Etagere(String),
    TousProjets,
}

impl PorteeStatsBiblique {
    pub fn libelle(&self) -> String {
        match self {
            Self::ProjetCourant => "Projet courant".to_string(),
            Self::Etagere(nom) => format!("Étagère : {nom}"),
            Self::TousProjets => "Tous les projets".to_string(),
        }
    }
}

impl std::fmt::Display for PorteeStatsBiblique {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.libelle())
    }
}

/// Détail des citations d'un verset dans un document donné.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OccurrenceProjet {
    pub projet: String,
    pub projet_dir: PathBuf,
    pub fichier: String,
    pub chemin_fichier: PathBuf,
    pub citations_verset: usize,
    pub citations_chapitre: usize,
}

/// Statistiques calculées pour la sélection courante.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StatsVerset {
    pub citations_verset: usize,
    pub citations_chapitre: usize,
    pub citations_livre: usize,
    pub documents_analyses: usize,
    pub details: Vec<OccurrenceProjet>,
}

/// Une référence biblique déjà citée dans le projet courant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CitationProjet {
    pub reference: Reference,
    pub fichier: String,
    pub chemin_fichier: PathBuf,
    pub occurrences: usize,
}

/// État de la fenêtre du navigateur biblique.
#[derive(Debug, Clone)]
pub struct NavigateurBiblique {
    pub livre_osis: String,
    pub chapitre: u32,
    pub selection_debut: Option<u32>,
    pub selection_fin: Option<u32>,
    /// Passages accumulés dans la session (`Tab` ou bouton Ajouter) pour envoi
    /// vers l'utilitaire de citation (`BiblePanneau`).
    pub panier: Vec<Reference>,
    pub inclure_deuterocanoniques: bool,
    pub filtre_livre: String,
    pub filtre_verset: String,
    pub portee_recherche: PorteeRechercheBiblique,
    pub resultats_recherche: Vec<ResultatRechercheBiblique>,
    pub saut_rapide: String,
    pub format_citation: FormatCitationBiblique,
    pub comparer: bool,
    pub portee_stats: PorteeStatsBiblique,
    pub stats: StatsVerset,
    pub citations_projet: Vec<CitationProjet>,
    /// Citations agrégées sur la portée choisie dans l'onglet Stats
    /// (`ProjetCourant`, `Etagere` ou `TousProjets`).
    pub citations_portee: Vec<CitationProjet>,
    pub onglet_droit: OngletDroitNavigateur,
    pub tri_citations_projet: TriCitationsProjet,
    pub afficher_strongs: bool,
    pub afficher_gloses_strongs: bool,
    pub strong_recherche: String,
    pub strong_selection: Option<String>,
    pub strong_morph: Option<String>,
    pub strong_entree: Option<super::strongs::EntreeStrong>,
    pub strong_codes_lies: Vec<String>,
    pub strong_distribution: Vec<(String, String, usize)>,
    pub strong_filtre_livre: Option<String>,
    pub strong_resultats_dict: Vec<super::strongs::EntreeStrong>,
    pub strong_total_occurrences: usize,
    pub strong_occurrences: Vec<super::strongs::OccurrenceStrong>,
    pub favoris: Vec<Reference>,
    pub recents: Vec<Reference>,
}

impl Default for NavigateurBiblique {
    fn default() -> Self {
        Self {
            livre_osis: "John".to_string(),
            chapitre: 3,
            selection_debut: Some(16),
            selection_fin: Some(16),
            panier: Vec::new(),
            inclure_deuterocanoniques: false,
            filtre_livre: String::new(),
            filtre_verset: String::new(),
            portee_recherche: PorteeRechercheBiblique::Chapitre,
            resultats_recherche: Vec::new(),
            saut_rapide: String::new(),
            format_citation: FormatCitationBiblique::InlineGuillemets,
            comparer: false,
            portee_stats: PorteeStatsBiblique::ProjetCourant,
            stats: StatsVerset::default(),
            citations_projet: Vec::new(),
            citations_portee: Vec::new(),
            onglet_droit: OngletDroitNavigateur::Statistiques,
            tri_citations_projet: TriCitationsProjet::OrdreAppel,
            afficher_strongs: false,
            afficher_gloses_strongs: true,
            strong_recherche: String::new(),
            strong_selection: None,
            strong_morph: None,
            strong_entree: None,
            strong_codes_lies: Vec::new(),
            strong_distribution: Vec::new(),
            strong_filtre_livre: None,
            strong_resultats_dict: Vec::new(),
            strong_total_occurrences: 0,
            strong_occurrences: Vec::new(),
            favoris: Vec::new(),
            recents: Vec::new(),
        }
    }
}

impl NavigateurBiblique {
    /// Référence correspondant à la sélection courante (ou au chapitre entier).
    pub fn reference_selection(&self) -> Reference {
        match (self.selection_debut, self.selection_fin) {
            (Some(a), Some(b)) => {
                let (debut, fin) = (a.min(b), a.max(b));
                if debut == fin {
                    Reference::verset(&self.livre_osis, self.chapitre, debut)
                } else {
                    Reference::plage(&self.livre_osis, self.chapitre, debut, fin)
                }
            }
            (Some(a), None) | (None, Some(a)) => {
                Reference::verset(&self.livre_osis, self.chapitre, a)
            }
            (None, None) => Reference::chapitres(&self.livre_osis, self.chapitre, self.chapitre),
        }
    }

    /// Sélectionne un verset (ou étend la plage si `etendre` est vrai).
    pub fn choisir_verset(&mut self, verset: u32, etendre: bool) {
        if etendre && let Some(debut) = self.selection_debut {
            self.selection_fin = Some(verset);
            if verset < debut {
                self.selection_debut = Some(verset);
                self.selection_fin = Some(debut);
            }
        } else {
            self.selection_debut = Some(verset);
            self.selection_fin = Some(verset);
        }
    }

    /// Indique si un numéro de verset appartient à la sélection active.
    pub fn est_selectionne(&self, verset: u32) -> bool {
        match (self.selection_debut, self.selection_fin) {
            (Some(a), Some(b)) => verset >= a.min(b) && verset <= a.max(b),
            (Some(a), None) | (None, Some(a)) => verset == a,
            (None, None) => false,
        }
    }

    /// Mémorise la référence courante dans l'historique récent (max 8 entrées).
    pub fn enregistrer_recent(&mut self, reference: Reference) {
        self.recents.retain(|r| {
            !(r.livre == reference.livre
                && r.chapitre == reference.chapitre
                && r.verset_debut == reference.verset_debut
                && r.verset_fin == reference.verset_fin)
        });
        self.recents.insert(0, reference);
        self.recents.truncate(8);
    }

    /// Ajoute ou retire la référence courante des favoris.
    pub fn basculer_favori(&mut self, reference: Reference) {
        if let Some(pos) = self.favoris.iter().position(|r| {
            r.livre == reference.livre
                && r.chapitre == reference.chapitre
                && r.verset_debut == reference.verset_debut
                && r.verset_fin == reference.verset_fin
        }) {
            self.favoris.remove(pos);
        } else {
            self.favoris.insert(0, reference);
        }
    }

    /// Ajoute une référence au panier de la session (sans doublon exact).
    pub fn ajouter_au_panier(&mut self, reference: Reference) -> bool {
        let deja = self.panier.iter().any(|r| {
            r.livre == reference.livre
                && r.chapitre == reference.chapitre
                && r.chapitre_fin == reference.chapitre_fin
                && r.verset_debut == reference.verset_debut
                && r.verset_fin == reference.verset_fin
        });
        if deja {
            return false;
        }
        self.panier.push(reference);
        true
    }

    /// Retire un passage du panier par son index.
    pub fn retirer_du_panier(&mut self, index: usize) {
        if index < self.panier.len() {
            self.panier.remove(index);
        }
    }

    /// Références à pré-remplir dans l'utilitaire de citation (`BiblePanneau`).
    pub fn references_pour_panneau(&self) -> Vec<Reference> {
        if self.panier.is_empty() {
            vec![self.reference_selection()]
        } else {
            self.panier.clone()
        }
    }

    /// Nombre de citations explicites (versets précis, hors chapitres entiers)
    /// déjà présentes dans le projet courant pour un verset donné.
    pub fn citations_du_verset(&self, osis: &str, chapitre: u32, verset: u32) -> usize {
        self.citations_projet
            .iter()
            .filter(|c| {
                !est_chapitre_entier(&c.reference)
                    && c.reference.livre == osis
                    && c.reference.chapitre == chapitre
                    && c.reference.chapitre_fin == chapitre
                    && c.reference.verset_debut <= verset
                    && c.reference.verset_fin >= verset
            })
            .map(|c| c.occurrences)
            .sum()
    }

    /// Nombre de citations explicites (versets précis, hors chapitres entiers)
    /// déjà présentes dans la portée sélectionnée dans l'onglet Stats.
    pub fn citations_du_verset_portee(&self, osis: &str, chapitre: u32, verset: u32) -> usize {
        let source = if self.citations_portee.is_empty() {
            &self.citations_projet
        } else {
            &self.citations_portee
        };
        source
            .iter()
            .filter(|c| {
                !est_chapitre_entier(&c.reference)
                    && c.reference.livre == osis
                    && c.reference.chapitre == chapitre
                    && c.reference.chapitre_fin == chapitre
                    && c.reference.verset_debut <= verset
                    && c.reference.verset_fin >= verset
            })
            .map(|c| c.occurrences)
            .sum()
    }

    /// Nombre de mentions du chapitre entier dans la portée sélectionnée.
    pub fn citations_du_chapitre_entier(&self, osis: &str, chapitre: u32) -> usize {
        let source = if self.citations_portee.is_empty() {
            &self.citations_projet
        } else {
            &self.citations_portee
        };
        source
            .iter()
            .filter(|c| {
                est_chapitre_entier(&c.reference)
                    && c.reference.livre == osis
                    && c.reference.chapitre <= chapitre
                    && c.reference.chapitre_fin >= chapitre
            })
            .map(|c| c.occurrences)
            .sum()
    }

    /// Indique si une référence fait partie des favoris.
    pub fn est_favori(&self, reference: &Reference) -> bool {
        self.favoris.iter().any(|r| {
            r.livre == reference.livre
                && r.chapitre == reference.chapitre
                && r.verset_debut == reference.verset_debut
                && r.verset_fin == reference.verset_fin
        })
    }
}

/// Retourne le texte d'une référence dans toutes les versions disponibles.
pub fn comparer_versets(reference: &Reference) -> Vec<(Traduction, Vec<(u32, String)>)> {
    Traduction::toutes()
        .into_iter()
        .map(|traduction| {
            let lignes = versets(reference, traduction);
            (traduction, lignes)
        })
        .collect()
}

/// Interprète une saisie de saut rapide (`"119"`, `"rm 8 28"`, `"Jn 3.16"`).
pub fn parser_saut_rapide(
    saisie: &str,
    livre_courant: &str,
    traduction: Traduction,
) -> Option<(String, u32, Option<u32>)> {
    let propre = saisie.trim();
    if propre.is_empty() {
        return None;
    }
    if let Ok(ch) = propre.parse::<u32>() {
        let (trad_eff, _) = traduction_effective(livre_courant, traduction);
        let disponibles = chapitres_du_livre(livre_courant, trad_eff);
        if disponibles.contains(&ch) {
            return Some((livre_courant.to_string(), ch, Some(1)));
        }
        return None;
    }
    // Tolérer `"rm 8 28"` en remplaçant le dernier espace par `.`.
    let normalisee = {
        let parties: Vec<&str> = propre.split_whitespace().collect();
        if parties.len() == 3
            && parties[1].chars().all(|c| c.is_ascii_digit())
            && parties[2].chars().all(|c| c.is_ascii_digit())
        {
            format!("{} {}.{}", parties[0], parties[1], parties[2])
        } else {
            propre.to_string()
        }
    };
    let r = depuis_texte(&normalisee)?;
    let verset = (r.verset_debut > 0).then_some(r.verset_debut);
    Some((r.livre, r.chapitre, verset))
}

/// Indique si un livre appartient à l'Ancien Testament (les 39 premiers livres du canon).
fn est_ancien_testament(osis: &str) -> bool {
    const AT: &[&str] = &[
        "Gen", "Exod", "Lev", "Num", "Deut", "Josh", "Judg", "Ruth", "1Sam", "2Sam", "1Kgs",
        "2Kgs", "1Chr", "2Chr", "Ezra", "Neh", "Esth", "Job", "Ps", "Prov", "Eccl", "Song", "Isa",
        "Jer", "Lam", "Ezek", "Dan", "Hos", "Joel", "Amos", "Obad", "Jonah", "Mic", "Nah", "Hab",
        "Zeph", "Hag", "Zech", "Mal",
    ];
    AT.contains(&osis)
}

/// Liste des livres affichés selon le réglage deutérocanonique/apocryphe.
pub fn livres_navigateur(traduction: Traduction, inclure_deutero: bool) -> Vec<LivreConnu> {
    livres(traduction)
        .into_iter()
        .filter(|l| inclure_deutero || !crate::langage::references::est_hors_canon(&l.osis))
        .collect()
}

/// Retourne la traduction effective à utiliser pour un livre donné.
/// Si la traduction préférée ne contient pas ce livre (ex. LSG pour un
/// deutérocanonique), bascule automatiquement sur Crampon (français) pour les
/// deutérocanoniques ou sur KJVA (anglais, 14 apocryphes complets), puis sur
/// toute autre version installée qui le contient.
pub fn traduction_effective(livre_osis: &str, preferee: Traduction) -> (Traduction, bool) {
    if !chapitres_du_livre(livre_osis, preferee).is_empty() {
        return (preferee, false);
    }
    for candidate in [Traduction::Crampon, Traduction::LxxGiguet, Traduction::Kjva] {
        if candidate != preferee && !chapitres_du_livre(livre_osis, candidate).is_empty() {
            return (candidate, true);
        }
    }
    for candidate in Traduction::toutes() {
        if candidate != preferee && !chapitres_du_livre(livre_osis, candidate).is_empty() {
            return (candidate, true);
        }
    }
    (preferee, false)
}

/// Recense toutes les citations bibliques sur la portée sélectionnée dans
/// l'onglet Stats (`ProjetCourant`, `Etagere` ou `TousProjets`).
pub fn citations_dans_portee(
    portee: &PorteeStatsBiblique,
    projet_courant: &Path,
    projets_connus: &[PathBuf],
    etageres: &std::collections::BTreeMap<String, String>,
) -> Vec<CitationProjet> {
    let cibles: Vec<PathBuf> = match portee {
        PorteeStatsBiblique::ProjetCourant => vec![projet_courant.to_path_buf()],
        PorteeStatsBiblique::Etagere(nom_etagere) => projets_connus
            .iter()
            .filter(|dir| {
                let cle = dir.to_string_lossy();
                etageres
                    .get(cle.as_ref())
                    .or_else(|| {
                        dir.file_name()
                            .and_then(|n| n.to_str())
                            .and_then(|n| etageres.get(n))
                    })
                    .is_some_and(|e| e == nom_etagere)
            })
            .cloned()
            .collect(),
        PorteeStatsBiblique::TousProjets => projets_connus.to_vec(),
    };
    let mut toutes = Vec::new();
    for dossier in cibles {
        toutes.extend(citations_du_projet(&dossier));
    }
    toutes
}

/// Recense de façon exhaustive toutes les citations bibliques du projet courant.
pub fn citations_du_projet(projet_dir: &Path) -> Vec<CitationProjet> {
    let mut index: Vec<CitationProjet> = Vec::new();
    for fichier in collecter_fichiers_texte(projet_dir) {
        let Ok(contenu) = std::fs::read_to_string(&fichier) else {
            continue;
        };
        let rel = fichier
            .strip_prefix(projet_dir)
            .unwrap_or(&fichier)
            .display()
            .to_string();
        let mut curseur = 0usize;
        while let Some(ouverture) = contenu[curseur..].find("{{") {
            let debut = curseur + ouverture;
            let Some((_, fin, refs)) = reference_au(&contenu, debut) else {
                curseur = debut + 2;
                continue;
            };
            for r in refs {
                if let Some(exist) = index.iter_mut().find(|c| {
                    c.chemin_fichier == fichier
                        && c.reference.livre == r.livre
                        && c.reference.chapitre == r.chapitre
                        && c.reference.chapitre_fin == r.chapitre_fin
                        && c.reference.verset_debut == r.verset_debut
                        && c.reference.verset_fin == r.verset_fin
                }) {
                    exist.occurrences += 1;
                } else {
                    index.push(CitationProjet {
                        reference: r,
                        fichier: rel.clone(),
                        chemin_fichier: fichier.clone(),
                        occurrences: 1,
                    });
                }
            }
            curseur = fin;
        }
    }
    index
}

/// Recherche plein texte (insensible à la casse et aux accents) dans la Bible.
pub fn rechercher_dans_bible(
    requete: &str,
    traduction: Traduction,
    portee: PorteeRechercheBiblique,
    livre_courant: &str,
    inclure_deutero: bool,
    max: usize,
) -> Vec<ResultatRechercheBiblique> {
    let aiguille = plier_pour_recherche(requete.trim());
    if aiguille.chars().count() < 2 || portee == PorteeRechercheBiblique::Chapitre {
        return Vec::new();
    }

    let mut resultats = Vec::new();
    let liste_livres = livres_navigateur(traduction, inclure_deutero);
    for livre in liste_livres {
        if portee == PorteeRechercheBiblique::LivreCourant && livre.osis != livre_courant {
            continue;
        }
        let est_at = est_ancien_testament(&livre.osis);
        if portee == PorteeRechercheBiblique::AncienTestament && !est_at {
            continue;
        }
        if portee == PorteeRechercheBiblique::NouveauTestament && est_at {
            continue;
        }
        let (trad_eff, _) = traduction_effective(&livre.osis, traduction);
        for ch in chapitres_du_livre(&livre.osis, trad_eff) {
            let ref_ch = Reference::chapitres(&livre.osis, ch, ch);
            for (v, texte) in versets(&ref_ch, trad_eff) {
                if plier_pour_recherche(&texte).contains(&aiguille) {
                    resultats.push(ResultatRechercheBiblique {
                        livre_osis: livre.osis.clone(),
                        livre_nom: livre.nom.clone(),
                        chapitre: ch,
                        verset: v,
                        texte,
                    });
                    if resultats.len() >= max {
                        return resultats;
                    }
                }
            }
        }
    }
    resultats
}

/// Découpe `texte` en segments `(morceau, est_surligne)` selon `requete`
/// (insensible à la casse et aux accents).
pub fn segments_surlignes(texte: &str, requete: &str) -> Vec<(String, bool)> {
    let aiguille = plier_pour_recherche(requete.trim());
    if aiguille.is_empty() {
        return vec![(texte.to_string(), false)];
    }

    let mut plie = String::with_capacity(texte.len());
    let mut bornes: Vec<(usize, usize)> = Vec::new();
    for (idx, ch) in texte.char_indices() {
        let next = idx + ch.len_utf8();
        for pc in plier_char(ch) {
            let debut_p = plie.len();
            plie.push(pc);
            let fin_p = plie.len();
            let _ = (debut_p, fin_p);
            bornes.push((idx, next));
        }
    }
    let plie_chars: Vec<char> = plie.chars().collect();
    let aiguille_chars: Vec<char> = aiguille.chars().collect();
    if aiguille_chars.is_empty() || aiguille_chars.len() > plie_chars.len() {
        return vec![(texte.to_string(), false)];
    }

    let mut segments = Vec::new();
    let mut dernier_octet = 0usize;
    let mut i = 0usize;
    while i + aiguille_chars.len() <= plie_chars.len() {
        if plie_chars[i..i + aiguille_chars.len()] == aiguille_chars[..] {
            let debut_o = bornes[i].0;
            let fin_o = bornes[i + aiguille_chars.len() - 1].1;
            if debut_o > dernier_octet {
                segments.push((texte[dernier_octet..debut_o].to_string(), false));
            }
            segments.push((texte[debut_o..fin_o].to_string(), true));
            dernier_octet = fin_o;
            i += aiguille_chars.len();
        } else {
            i += 1;
        }
    }
    if dernier_octet < texte.len() {
        segments.push((texte[dernier_octet..].to_string(), false));
    }
    if segments.is_empty() {
        vec![(texte.to_string(), false)]
    } else {
        segments
    }
}

/// Retourne les mots de `autre` avec un drapeau indiquant ceux absents de `reference`.
pub fn diff_mots(reference: &str, autre: &str) -> Vec<(String, bool)> {
    let mots_ref: HashSet<String> = reference
        .split(|c: char| !c.is_alphanumeric())
        .filter(|m| !m.is_empty())
        .map(plier_pour_recherche)
        .collect();

    let mut segments = Vec::new();
    let mut i = 0usize;
    let bytes = autre.as_bytes();
    while i < bytes.len() {
        let ch = autre[i..].chars().next().unwrap();
        if ch.is_alphanumeric() {
            let debut = i;
            while i < bytes.len() && autre[i..].chars().next().unwrap().is_alphanumeric() {
                i += autre[i..].chars().next().unwrap().len_utf8();
            }
            let mot = &autre[debut..i];
            let different = !mots_ref.contains(&plier_pour_recherche(mot));
            segments.push((mot.to_string(), different));
        } else {
            let debut = i;
            while i < bytes.len() && !autre[i..].chars().next().unwrap().is_alphanumeric() {
                i += autre[i..].chars().next().unwrap().len_utf8();
            }
            segments.push((autre[debut..i].to_string(), false));
        }
    }
    segments
}

/// Construit le texte de citation selon le format choisi.
pub fn citation_formatee(
    reference: &Reference,
    traduction: Traduction,
    normes: &crate::mise_en_page::modele::References,
    format: FormatCitationBiblique,
) -> String {
    let mut ref_sans_version = reference.clone();
    ref_sans_version.traduction = None;
    let code = super::domaine::afficher(&ref_sans_version, normes);
    let balise = format!("{{{{{code}}}}}");

    match format {
        FormatCitationBiblique::ReferenceSeule => balise,
        FormatCitationBiblique::InlineGuillemets => {
            let lignes = versets(reference, traduction);
            if lignes.is_empty() {
                return balise;
            }
            let corps = lignes
                .into_iter()
                .map(|(_, t)| t.trim().to_string())
                .collect::<Vec<_>>()
                .join(" ");
            format!("« {corps} » {balise}")
        }
        FormatCitationBiblique::CitationBloc => {
            let lignes = versets(reference, traduction);
            if lignes.is_empty() {
                return balise;
            }
            let corps = lignes
                .into_iter()
                .map(|(_, t)| t.trim().to_string())
                .collect::<Vec<_>>()
                .join(" ");
            format!("> {corps}\n> — {balise}")
        }
        FormatCitationBiblique::ComparaisonTableau => {
            let mut out = format!("| Version | {code} |\n| --- | --- |\n");
            for (version, lignes) in comparer_versets(reference) {
                let texte = if lignes.is_empty() {
                    "—".to_string()
                } else {
                    lignes
                        .into_iter()
                        .map(|(_, t)| t.trim().replace('|', "\\|"))
                        .collect::<Vec<_>>()
                        .join(" ")
                };
                out.push_str(&format!("| {} | {texte} |\n", version.abreviation()));
            }
            out
        }
    }
}

/// Calcule les statistiques de citation d'une référence sur un projet, une
/// étagère ou l'ensemble des projets connus.
pub fn calculer_stats_verset(
    reference: &Reference,
    portee: &PorteeStatsBiblique,
    projet_courant: &Path,
    projets_connus: &[PathBuf],
    etageres: &std::collections::BTreeMap<String, String>,
) -> StatsVerset {
    let cibles: Vec<PathBuf> = match portee {
        PorteeStatsBiblique::ProjetCourant => vec![projet_courant.to_path_buf()],
        PorteeStatsBiblique::Etagere(nom_etagere) => projets_connus
            .iter()
            .filter(|dir| {
                let cle = dir.to_string_lossy();
                etageres
                    .get(cle.as_ref())
                    .or_else(|| {
                        dir.file_name()
                            .and_then(|n| n.to_str())
                            .and_then(|n| etageres.get(n))
                    })
                    .is_some_and(|e| e == nom_etagere)
            })
            .cloned()
            .collect(),
        PorteeStatsBiblique::TousProjets => projets_connus.to_vec(),
    };

    let mut stats = StatsVerset::default();
    for dossier in cibles {
        let nom_projet = dossier
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Projet")
            .to_string();
        for fichier in collecter_fichiers_texte(&dossier) {
            let Ok(contenu) = std::fs::read_to_string(&fichier) else {
                continue;
            };
            stats.documents_analyses += 1;
            let (cv, cc, cl) = compter_occurrences(&contenu, reference);
            stats.citations_verset += cv;
            stats.citations_chapitre += cc;
            stats.citations_livre += cl;
            if cv > 0 || cc > 0 {
                let rel = fichier
                    .strip_prefix(&dossier)
                    .unwrap_or(&fichier)
                    .display()
                    .to_string();
                stats.details.push(OccurrenceProjet {
                    projet: nom_projet.clone(),
                    projet_dir: dossier.clone(),
                    fichier: rel,
                    chemin_fichier: fichier,
                    citations_verset: cv,
                    citations_chapitre: cc,
                });
            }
        }
    }

    stats.details.sort_by(|a, b| {
        b.citations_verset
            .cmp(&a.citations_verset)
            .then_with(|| b.citations_chapitre.cmp(&a.citations_chapitre))
            .then_with(|| a.projet.cmp(&b.projet))
    });
    stats
}

fn plier_char(c: char) -> impl Iterator<Item = char> {
    c.to_lowercase().map(|lc| match lc {
        'à' | 'â' | 'ä' | 'á' | 'ã' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' | 'ì' | 'í' => 'i',
        'ô' | 'ö' | 'ò' | 'ó' | 'õ' => 'o',
        'ù' | 'û' | 'ü' | 'ú' => 'u',
        'ç' => 'c',
        'ÿ' => 'y',
        'ñ' => 'n',
        other => other,
    })
}

fn plier_pour_recherche(s: &str) -> String {
    s.chars().flat_map(plier_char).collect()
}

/// Indique si une référence vise un ou plusieurs chapitres entiers (sans versets précis).
pub fn est_chapitre_entier(reference: &Reference) -> bool {
    reference.verset_fin == u32::MAX || reference.est_plage_de_chapitres()
}

fn compter_occurrences(texte: &str, cible: &Reference) -> (usize, usize, usize) {
    let mut verset = 0usize;
    let mut chapitre = 0usize;
    let mut livre = 0usize;
    let mut curseur = 0usize;
    while let Some(ouverture) = texte[curseur..].find("{{") {
        let debut = curseur + ouverture;
        let Some((_, fin, references)) = reference_au(texte, debut) else {
            curseur = debut + 2;
            continue;
        };
        for r in references {
            if r.livre != cible.livre {
                continue;
            }
            livre += 1;
            if r.chapitre <= cible.chapitre_fin && r.chapitre_fin >= cible.chapitre {
                chapitre += 1;
                if !est_chapitre_entier(&r)
                    && r.chapitre == cible.chapitre
                    && r.chapitre_fin == cible.chapitre
                    && r.verset_debut <= cible.verset_fin
                    && r.verset_fin >= cible.verset_debut
                {
                    verset += 1;
                }
            }
        }
        curseur = fin;
    }
    (verset, chapitre, livre)
}

fn collecter_fichiers_texte(racine: &Path) -> Vec<PathBuf> {
    // Dans un projet moderne, `document.tw` est l'unique source d'écriture :
    // parcourir tout le dossier comptait en double les exports (`<projet>.tw`)
    // ou les archives héritées conservées dans le projet.
    let document = racine.join("document.tw");
    if document.is_file() {
        return vec![document];
    }

    let mut fichiers = Vec::new();
    let mut pile = vec![racine.to_path_buf()];
    while let Some(dossier) = pile.pop() {
        let Ok(entrees) = std::fs::read_dir(&dossier) else {
            continue;
        };
        for entree in entrees.flatten() {
            let chemin = entree.path();
            if chemin.is_dir() {
                let nom = chemin.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if !nom.starts_with('.') && nom != "target" {
                    pile.push(chemin);
                }
            } else if matches!(
                chemin.extension().and_then(|e| e.to_str()),
                Some("tw" | "typ" | "md")
            ) {
                fichiers.push(chemin);
            }
        }
    }
    fichiers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_plage_et_comparaison_multi_versions() {
        let mut nav = NavigateurBiblique::default();
        nav.choisir_verset(16, false);
        nav.choisir_verset(18, true);
        let r = nav.reference_selection();
        assert_eq!(r.livre, "John");
        assert_eq!(r.chapitre, 3);
        assert_eq!(r.verset_debut, 16);
        assert_eq!(r.verset_fin, 18);
        assert!(nav.est_selectionne(17));
        assert!(!nav.est_selectionne(19));

        let comp = comparer_versets(&Reference::verset("John", 3, 16));
        assert!(comp.len() >= 2, "LSG et DARBY au minimum");
        assert!(
            comp.iter().all(|(t, lignes)| matches!(
                *t,
                Traduction::LxxGiguet | Traduction::Wlc | Traduction::Lxx
            ) || !lignes.is_empty()),
            "les versions AT/LXX ne couvrent pas le Nouveau Testament"
        );
    }

    #[test]
    fn surlignage_et_diff_multi_versions() {
        let segs = segments_surlignes("Car Dieu a tant aimé le monde", "aime");
        assert!(
            segs.iter().any(|(t, hi)| *hi && t == "aimé"),
            "le surlignage doit ignorer les accents : {segs:?}"
        );

        let diff = diff_mots(
            "Car Dieu a tant aimé le monde",
            "Car Dieu a tellement aimé le monde",
        );
        assert!(
            diff.iter().any(|(w, d)| *d && w == "tellement"),
            "le mot différent doit être marqué : {diff:?}"
        );
    }

    #[test]
    fn formats_citation_et_saut_rapide() {
        let r = Reference::verset("John", 3, 16);
        let normes = crate::mise_en_page::modele::References::default();
        let ref_seule = citation_formatee(
            &r,
            Traduction::Lsg,
            &normes,
            FormatCitationBiblique::ReferenceSeule,
        );
        assert_eq!(ref_seule, "{{Jn 3.16}}");

        let bloc = citation_formatee(
            &r,
            Traduction::Lsg,
            &normes,
            FormatCitationBiblique::CitationBloc,
        );
        assert!(bloc.starts_with("> ") && bloc.contains("\n> — {{Jn 3.16}}"));

        let tableau = citation_formatee(
            &r,
            Traduction::Lsg,
            &normes,
            FormatCitationBiblique::ComparaisonTableau,
        );
        assert!(tableau.contains("| Version | Jn 3.16 |") && tableau.contains("| LSG |"));

        assert_eq!(
            parser_saut_rapide("119", "Ps", Traduction::Lsg),
            Some(("Ps".to_string(), 119, Some(1)))
        );
        assert_eq!(
            parser_saut_rapide("rm 8 28", "John", Traduction::Lsg),
            Some(("Rom".to_string(), 8, Some(28)))
        );
    }

    #[test]
    fn recherche_plein_texte_et_favoris() {
        let res = rechercher_dans_bible(
            "tant aimé le monde",
            Traduction::Lsg,
            PorteeRechercheBiblique::NouveauTestament,
            "John",
            false,
            10,
        );
        assert!(
            res.iter()
                .any(|r| r.livre_osis == "John" && r.chapitre == 3 && r.verset == 16),
            "{res:?}"
        );

        let res_livre = rechercher_dans_bible(
            "tant aimé le monde",
            Traduction::Lsg,
            PorteeRechercheBiblique::LivreCourant,
            "Rom",
            false,
            10,
        );
        assert!(res_livre.is_empty(), "Romains ne contient pas Jn 3.16");

        let mut nav = NavigateurBiblique::default();
        let r = Reference::verset("John", 3, 16);
        assert!(nav.ajouter_au_panier(r.clone()));
        assert!(!nav.ajouter_au_panier(r.clone()), "pas de doublon");
        let r2 = Reference::verset("Rom", 8, 28);
        assert!(nav.ajouter_au_panier(r2));
        assert_eq!(nav.references_pour_panneau().len(), 2);
        nav.retirer_du_panier(0);
        assert_eq!(nav.panier.len(), 1);

        let canon = livres_navigateur(Traduction::Lsg, false);
        let tous = livres_navigateur(Traduction::Lsg, true);
        assert!(tous.len() > canon.len(), "les deutérocanoniques s'ajoutent");

        let mut nav = NavigateurBiblique::default();
        let r = Reference::verset("John", 3, 16);
        nav.basculer_favori(r.clone());
        assert!(nav.est_favori(&r));
        nav.basculer_favori(r.clone());
        assert!(!nav.est_favori(&r));
    }

    #[test]
    fn statistiques_par_projet_et_par_etagere() {
        let base = std::env::temp_dir().join(format!(
            "tw-bible-stats-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let p1 = base.join("cours-jean");
        let p2 = base.join("autre-cours");
        std::fs::create_dir_all(&p1).unwrap();
        std::fs::create_dir_all(&p2).unwrap();
        std::fs::write(p1.join("document.tw"), "Voir {{Jn 3.16}} et {{Jn 3.17}}.").unwrap();
        // Copie exportée homonyme : ne doit pas être comptée en double.
        std::fs::write(p1.join("cours-jean.tw"), "Voir {{Jn 3.16}} et {{Jn 3.17}}.").unwrap();
        std::fs::write(p2.join("document.tw"), "Aussi {{Jn 3.16}} et {{Rm 8.28}}.").unwrap();

        let liste_p1 = citations_du_projet(&p1);
        assert_eq!(
            liste_p1.len(),
            2,
            "aucun doublon depuis cours-jean.tw : {liste_p1:?}"
        );

        let mut etageres = std::collections::BTreeMap::new();
        etageres.insert(
            p1.to_string_lossy().to_string(),
            "Nouveau Testament".to_string(),
        );
        etageres.insert(p2.to_string_lossy().to_string(), "Autre".to_string());

        let cible = Reference::verset("John", 3, 16);
        let s_proj = calculer_stats_verset(
            &cible,
            &PorteeStatsBiblique::ProjetCourant,
            &p1,
            &[p1.clone(), p2.clone()],
            &etageres,
        );
        assert_eq!(s_proj.citations_verset, 1);
        assert_eq!(s_proj.citations_chapitre, 2);

        let s_etag = calculer_stats_verset(
            &cible,
            &PorteeStatsBiblique::Etagere("Nouveau Testament".to_string()),
            &p2,
            &[p1.clone(), p2.clone()],
            &etageres,
        );
        assert_eq!(s_etag.citations_verset, 1);

        let s_tous = calculer_stats_verset(
            &cible,
            &PorteeStatsBiblique::TousProjets,
            &p1,
            &[p1.clone(), p2],
            &etageres,
        );
        assert_eq!(s_tous.citations_verset, 2);
        let _ = std::fs::remove_dir_all(base);
    }

    #[test]
    fn chapitres_entiers_ne_sont_pas_comptes_comme_citations_de_verset() {
        let nav = NavigateurBiblique {
            citations_projet: vec![
                CitationProjet {
                    reference: Reference::chapitres("John", 3, 3),
                    fichier: "document.tw".to_string(),
                    chemin_fichier: PathBuf::from("document.tw"),
                    occurrences: 2,
                },
                CitationProjet {
                    reference: Reference::verset("John", 3, 16),
                    fichier: "document.tw".to_string(),
                    chemin_fichier: PathBuf::from("document.tw"),
                    occurrences: 1,
                },
            ],
            ..Default::default()
        };

        assert!(est_chapitre_entier(&Reference::chapitres("John", 3, 3)));
        assert!(est_chapitre_entier(&Reference::chapitres("John", 3, 5)));
        assert!(!est_chapitre_entier(&Reference::verset("John", 3, 16)));
        assert_eq!(nav.citations_du_verset("John", 3, 1), 0);
        assert_eq!(nav.citations_du_verset("John", 3, 16), 1);
        assert_eq!(nav.citations_du_chapitre_entier("John", 3), 2);

        let (v, c, l) = compter_occurrences(
            "Voir {{Jn 3}} et {{Jn 3.16}}.",
            &Reference::verset("John", 3, 16),
        );
        assert_eq!(v, 1);
        assert_eq!(c, 2);
        assert_eq!(l, 2);
    }
}
