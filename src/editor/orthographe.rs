//! Correcteur orthographique léger en français et en anglais.
//!
//! Fonctionne hors ligne à partir de lexiques intégrés (complétés
//! automatiquement par les dictionnaires Hunspell du système s'ils sont
//! présents) et d'un dictionnaire personnel enregistré dans le dossier de
//! données de l'application (`dictionnaire.txt`).

use std::collections::{BTreeSet, HashSet};
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

/// Langues vérifiées par le correcteur orthographique.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LangueOrthographe {
    Francais,
    Anglais,
    #[default]
    LesDeux,
}

impl LangueOrthographe {
    pub const TOUTES: [Self; 3] = [Self::Francais, Self::Anglais, Self::LesDeux];

    pub fn libelle(self) -> &'static str {
        match self {
            Self::Francais => "Français",
            Self::Anglais => "Anglais",
            Self::LesDeux => "Français et anglais",
        }
    }

    pub fn inclut_fr(self) -> bool {
        matches!(self, Self::Francais | Self::LesDeux)
    }

    pub fn inclut_en(self) -> bool {
        matches!(self, Self::Anglais | Self::LesDeux)
    }

    pub fn code_wiktionnaire(self) -> &'static str {
        match self {
            Self::Anglais => "en",
            Self::Francais | Self::LesDeux => "fr",
        }
    }
}

impl std::fmt::Display for LangueOrthographe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.libelle())
    }
}

/// Réglages persistants du correcteur orthographique (niveau application).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReglagesOrthographe {
    #[serde(default = "vrai_par_defaut")]
    pub actif: bool,
    #[serde(default)]
    pub langue: LangueOrthographe,
    #[serde(default = "vrai_par_defaut")]
    pub verifier_repetitions: bool,
    #[serde(default = "vrai_par_defaut")]
    pub verifier_majuscules: bool,
    #[serde(default = "vrai_par_defaut")]
    pub verifier_typographie: bool,
}

fn vrai_par_defaut() -> bool {
    true
}

impl Default for ReglagesOrthographe {
    fn default() -> Self {
        Self {
            actif: true,
            langue: LangueOrthographe::default(),
            verifier_repetitions: true,
            verifier_majuscules: true,
            verifier_typographie: true,
        }
    }
}

/// Catégorie d'une anomalie, utilisée pour la couleur du soulignement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypeErreurOrthographe {
    /// Mot inconnu ou faute d'orthographe.
    Orthographe,
    /// Mot répété immédiatement (« le le »).
    Repetition,
    /// Majuscule attendue en début de phrase.
    Majuscule,
    /// Règle typographique française (espace avant `; ? !`, double espace).
    Typographie,
}

impl TypeErreurOrthographe {
    pub fn libelle(self) -> &'static str {
        match self {
            Self::Orthographe => "Orthographe",
            Self::Repetition => "Mot répété",
            Self::Majuscule => "Majuscule",
            Self::Typographie => "Typographie",
        }
    }

    /// Couleur discrète de soulignement dérivée du thème actif.
    pub fn couleur(self, palette: &crate::ui::theme::Palette) -> iced::Color {
        let base = match self {
            Self::Orthographe => palette.danger,
            Self::Repetition => iced::Color::from_rgb8(0xD9, 0x9B, 0x26),
            Self::Majuscule => iced::Color::from_rgb8(0x3B, 0x82, 0xC4),
            Self::Typographie => iced::Color::from_rgb8(0x2E, 0x9E, 0x7A),
        };
        iced::Color { a: 0.62, ..base }
    }
}

/// Une anomalie détectée dans le tampon de l'éditeur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AnomalieOrthographe {
    /// Ligne logique (0-based).
    pub ligne: usize,
    /// Colonne de début en caractères (0-based).
    pub debut_col: usize,
    /// Colonne de fin exclusive en caractères.
    pub fin_col: usize,
    /// Offset de début en octets dans la source complète.
    pub debut_octet: usize,
    /// Offset de fin exclusive en octets dans la source complète.
    pub fin_octet: usize,
    /// Texte exact du mot (ou de la répétition) à remplacer.
    pub mot: String,
    /// Type d'anomalie.
    pub type_erreur: TypeErreurOrthographe,
    /// Propositions classées par pertinence.
    pub suggestions: Vec<String>,
}

/// Lexique partagé en mémoire (chargé une seule fois pour toute l'application).
struct Lexique {
    mots: HashSet<String>,
    /// Index par longueur en caractères pour limiter le balayage des suggestions.
    par_longueur: Vec<Vec<String>>,
}

impl Lexique {
    fn depuis_zip(octets: &'static [u8], nom_entree: &str, hunspell: &[&str]) -> Self {
        let mut mots = HashSet::with_capacity(400_000);
        if let Ok(mut archive) = zip::ZipArchive::new(Cursor::new(octets))
            && let Ok(mut entree) = archive.by_name(nom_entree)
        {
            let mut texte = String::new();
            if entree.read_to_string(&mut texte).is_ok() {
                for ligne in texte.lines() {
                    let mot = ligne.trim();
                    if !mot.is_empty() {
                        mots.insert(mot.to_string());
                    }
                }
            }
        }
        charger_hunspell(hunspell, &mut mots);

        let mut par_longueur: Vec<Vec<String>> = Vec::new();
        for mot in &mots {
            let len = mot.chars().count();
            if len >= par_longueur.len() {
                par_longueur.resize_with(len + 1, Vec::new);
            }
            par_longueur[len].push(mot.clone());
        }
        Self { mots, par_longueur }
    }
}

fn lexique_fr() -> &'static Lexique {
    static FR: OnceLock<Lexique> = OnceLock::new();
    FR.get_or_init(|| {
        Lexique::depuis_zip(
            include_bytes!("../../vendor/orthographe/fr.zip"),
            "fr.txt",
            &["fr_FR.dic", "fr_BE.dic", "fr_CA.dic", "fr_CH.dic", "fr.dic"],
        )
    })
}

fn lexique_en() -> &'static Lexique {
    static EN: OnceLock<Lexique> = OnceLock::new();
    EN.get_or_init(|| {
        Lexique::depuis_zip(
            include_bytes!("../../vendor/orthographe/en.zip"),
            "en.txt",
            &["en_US.dic", "en_GB.dic", "en_CA.dic", "en_AU.dic", "en.dic"],
        )
    })
}

/// État du correcteur orthographique en mémoire.
pub struct CorrecteurOrthographe {
    dictionnaire_personnel: BTreeSet<String>,
    mots_contexte: HashSet<String>,
    mots_ignores_session: HashSet<String>,
    chemin_dictionnaire: PathBuf,
    pub anomalies: Vec<AnomalieOrthographe>,
    revision_analysee: Option<u64>,
    reglages_analyses: Option<ReglagesOrthographe>,
    pub saisie_dictionnaire: String,
}

impl Default for CorrecteurOrthographe {
    fn default() -> Self {
        Self::charger(crate::services::stockage::dossier_donnees().join("dictionnaire.txt"))
    }
}

impl CorrecteurOrthographe {
    /// Initialise le correcteur avec un chemin explicite pour le dictionnaire personnel.
    pub fn charger(chemin_dictionnaire: PathBuf) -> Self {
        let dictionnaire_personnel = lire_dictionnaire_personnel(&chemin_dictionnaire);

        Self {
            dictionnaire_personnel,
            mots_contexte: HashSet::new(),
            mots_ignores_session: HashSet::new(),
            chemin_dictionnaire,
            anomalies: Vec::new(),
            revision_analysee: None,
            reglages_analyses: None,
            saisie_dictionnaire: String::new(),
        }
    }

    /// Met à jour les mots reconnus automatiquement depuis le projet
    /// (registre des personnes et glossaire).
    pub fn definir_mots_contexte(&mut self, mots: HashSet<String>) {
        if self.mots_contexte != mots {
            self.mots_contexte = mots;
            self.invalider();
        }
    }

    /// Ignore temporairement un mot pour la session courante, sans l'écrire
    /// dans le dictionnaire global.
    pub fn ignorer_session(&mut self, mot: &str) {
        let propre = normaliser_entree_dictionnaire(mot);
        if !propre.is_empty() && self.mots_ignores_session.insert(propre) {
            self.invalider();
        }
    }

    /// Retourne l'anomalie suivante après `offset` (boucle au début).
    pub fn anomalie_suivante(&self, offset: usize) -> Option<&AnomalieOrthographe> {
        self.anomalies
            .iter()
            .find(|a| a.debut_octet > offset)
            .or_else(|| self.anomalies.first())
    }

    /// Retourne l'anomalie précédente avant `offset` (boucle à la fin).
    pub fn anomalie_precedente(&self, offset: usize) -> Option<&AnomalieOrthographe> {
        self.anomalies
            .iter()
            .rev()
            .find(|a| a.fin_octet < offset)
            .or_else(|| self.anomalies.last())
    }

    /// Chemin du dictionnaire personnel global (commun à tous les projets).
    pub fn chemin_dictionnaire(&self) -> &Path {
        &self.chemin_dictionnaire
    }

    /// Nombre de mots enregistrés dans le dictionnaire personnel.
    pub fn nombre_mots_personnels(&self) -> usize {
        self.dictionnaire_personnel.len()
    }

    /// Mots du dictionnaire personnel triés.
    pub fn mots_personnels(&self) -> Vec<String> {
        self.dictionnaire_personnel.iter().cloned().collect()
    }

    /// Ajoute un mot au dictionnaire personnel et l'enregistre sur disque.
    pub fn ajouter_mot(&mut self, mot: &str) -> std::io::Result<bool> {
        let propre = normaliser_entree_dictionnaire(mot);
        if propre.is_empty() {
            return Ok(false);
        }
        let ajoute = self.dictionnaire_personnel.insert(propre);
        if ajoute {
            self.invalider();
            sauver_dictionnaire_personnel(&self.chemin_dictionnaire, &self.dictionnaire_personnel)?;
        }
        Ok(ajoute)
    }

    /// Retire un mot du dictionnaire personnel et met à jour le fichier sur disque.
    pub fn retirer_mot(&mut self, mot: &str) -> std::io::Result<bool> {
        let propre = normaliser_entree_dictionnaire(mot);
        let retire = self.dictionnaire_personnel.remove(&propre);
        if retire {
            self.invalider();
            sauver_dictionnaire_personnel(&self.chemin_dictionnaire, &self.dictionnaire_personnel)?;
        }
        Ok(retire)
    }

    /// Force une nouvelle analyse au prochain appel à [`Self::analyser_si_besoin`].
    pub fn invalider(&mut self) {
        self.revision_analysee = None;
    }

    /// Analyse le texte si la révision du tampon ou les réglages ont changé.
    ///
    /// Retourne `true` si la liste [`Self::anomalies`] a été recalculée.
    pub fn analyser_si_besoin(
        &mut self,
        texte: &str,
        revision: u64,
        est_tw: bool,
        reglages: &ReglagesOrthographe,
    ) -> bool {
        if self.revision_analysee == Some(revision)
            && self.reglages_analyses.as_ref() == Some(reglages)
        {
            return false;
        }

        self.revision_analysee = Some(revision);
        self.reglages_analyses = Some(reglages.clone());

        if !reglages.actif || !est_tw {
            let avait = !self.anomalies.is_empty();
            self.anomalies.clear();
            return avait;
        }

        self.anomalies = self.analyser(texte, reglages);
        true
    }

    /// Soulignements à transmettre à l'éditeur.
    pub fn soulignements(
        &self,
        palette: &crate::ui::theme::Palette,
    ) -> Vec<iced_code_editor::SoulignementDiagnostic> {
        self.anomalies
            .iter()
            .map(|a| iced_code_editor::SoulignementDiagnostic {
                ligne: a.ligne,
                debut: a.debut_col,
                fin: a.fin_col,
                couleur: a.type_erreur.couleur(palette),
            })
            .collect()
    }

    /// Retourne l'anomalie située sous un décalage en octets.
    pub fn anomalie_a(&self, offset: usize) -> Option<&AnomalieOrthographe> {
        self.anomalies
            .iter()
            .find(|a| offset >= a.debut_octet && offset <= a.fin_octet)
    }

    /// Exécute une passe complète d'analyse sur un source `.tw`.
    pub fn analyser(
        &self,
        texte: &str,
        reglages: &ReglagesOrthographe,
    ) -> Vec<AnomalieOrthographe> {
        let mut anomalies = Vec::new();
        let mut dans_bloc_brut = false;
        let mut debut_ligne_octet = 0usize;
        let mut debut_de_phrase = true;
        let mut mot_precedent: Option<(String, usize)> = None;

        for (num_ligne, tranche) in texte.split_inclusive('\n').enumerate() {
            let ligne = tranche
                .strip_suffix('\n')
                .unwrap_or(tranche)
                .strip_suffix('\r')
                .unwrap_or(tranche.strip_suffix('\n').unwrap_or(tranche));
            let trim = ligne.trim_start();

            // Blocs de code / Typst brut : ```` ``` ```` ou `$$`.
            if trim.starts_with("```") {
                dans_bloc_brut = !dans_bloc_brut;
                debut_ligne_octet += tranche.len();
                mot_precedent = None;
                continue;
            }
            if dans_bloc_brut
                || trim.starts_with("//")
                || trim.starts_with('#')
                || trim.starts_with("$$")
            {
                debut_ligne_octet += tranche.len();
                mot_precedent = None;
                continue;
            }
            if trim.is_empty() {
                debut_de_phrase = true;
                mot_precedent = None;
                debut_ligne_octet += tranche.len();
                continue;
            }

            // En tête de ligne Markdown (titre, liste, citation), on redémarre la phrase.
            if trim.starts_with('#')
                || trim.starts_with("- ")
                || trim.starts_with("* ")
                || trim.starts_with("> ")
            {
                debut_de_phrase = true;
                mot_precedent = None;
            }

            let tokens = extraire_mots_visibles(ligne);
            for tok in tokens {
                let mot_brut = &ligne[tok.debut_octet..tok.fin_octet];
                let mot_norm = retirer_elision(mot_brut);

                if tok.apres_ponctuation_forte {
                    debut_de_phrase = true;
                    mot_precedent = None;
                }

                // Ignorer mots trop courts, sigles tout en majuscules, chiffres romains.
                if a_ignorer(mot_norm) {
                    debut_de_phrase = false;
                    mot_precedent = None;
                    continue;
                }

                let mot_lower = mot_norm.to_lowercase();
                let col_debut = ligne[..tok.debut_octet].chars().count();
                let col_fin = col_debut + mot_brut.chars().count();
                let octet_debut = debut_ligne_octet + tok.debut_octet;
                let octet_fin = debut_ligne_octet + tok.fin_octet;

                // 1. Répétition immédiate (« le le », « the the »).
                if reglages.verifier_repetitions
                    && let Some((ref prec, prec_ligne)) = mot_precedent
                    && prec_ligne == num_ligne
                    && *prec == mot_brut.to_lowercase()
                    && tok.espacement_simple
                {
                    anomalies.push(AnomalieOrthographe {
                        ligne: num_ligne,
                        debut_col: col_debut,
                        fin_col: col_fin,
                        debut_octet: octet_debut,
                        fin_octet: octet_fin,
                        mot: mot_brut.to_string(),
                        type_erreur: TypeErreurOrthographe::Repetition,
                        suggestions: vec![String::new()],
                    });
                    debut_de_phrase = false;
                    mot_precedent = Some((mot_brut.to_lowercase(), num_ligne));
                    continue;
                }

                // 2. Majuscule en début de phrase.
                if reglages.verifier_majuscules
                    && debut_de_phrase
                    && let Some(premier) = mot_brut.chars().next()
                    && premier.is_lowercase()
                {
                    let mut chars = mot_brut.chars();
                    let cap = if let Some(c) = chars.next() {
                        c.to_uppercase().collect::<String>() + chars.as_str()
                    } else {
                        mot_brut.to_string()
                    };
                    let est_valide = self.mot_connu(mot_norm, reglages.langue);
                    if est_valide {
                        anomalies.push(AnomalieOrthographe {
                            ligne: num_ligne,
                            debut_col: col_debut,
                            fin_col: col_fin,
                            debut_octet: octet_debut,
                            fin_octet: octet_fin,
                            mot: mot_brut.to_string(),
                            type_erreur: TypeErreurOrthographe::Majuscule,
                            suggestions: vec![cap],
                        });
                        debut_de_phrase = false;
                        mot_precedent = Some((mot_brut.to_lowercase(), num_ligne));
                        continue;
                    }
                }

                // 3. Mot inconnu / faute d'orthographe.
                if !self.mot_connu(mot_norm, reglages.langue) {
                    // Si le mot est composé avec un tiret, vérifier chaque partie.
                    let parties_ok = mot_norm.contains('-')
                        && mot_norm.split('-').all(|p| {
                            p.is_empty() || a_ignorer(p) || self.mot_connu(p, reglages.langue)
                        });

                    if !parties_ok {
                        let offset_elision = mot_brut.len() - mot_norm.len();
                        let col_elision = mot_brut[..offset_elision].chars().count();
                        let suggestions = self.suggerer(mot_norm, reglages.langue, 6);
                        anomalies.push(AnomalieOrthographe {
                            ligne: num_ligne,
                            debut_col: col_debut + col_elision,
                            fin_col: col_fin,
                            debut_octet: octet_debut + offset_elision,
                            fin_octet: octet_fin,
                            mot: mot_norm.to_string(),
                            type_erreur: TypeErreurOrthographe::Orthographe,
                            suggestions,
                        });
                    }
                }

                debut_de_phrase = tok.finit_phrase;
                mot_precedent = if tok.finit_phrase {
                    None
                } else {
                    Some((mot_lower, num_ligne))
                };
            }

            if ligne.trim_end().ends_with(['.', '!', '?']) {
                debut_de_phrase = true;
                mot_precedent = None;
            }
            if reglages.verifier_typographie && reglages.langue.inclut_fr() {
                detecter_typographie_fr(ligne, num_ligne, debut_ligne_octet, &mut anomalies);
            }
            debut_ligne_octet += tranche.len();
        }

        anomalies
    }

    /// Vérifie si un mot (hors élision) est connu dans les langues actives,
    /// le dictionnaire personnel, le contexte du projet ou la liste ignorée.
    pub fn mot_connu(&self, mot: &str, langue: LangueOrthographe) -> bool {
        let lower = mot.to_lowercase();
        if self.dictionnaire_personnel.contains(&lower)
            || self.mots_contexte.contains(&lower)
            || self.mots_ignores_session.contains(&lower)
        {
            return true;
        }
        // Contraction anglaise (`don't`, `author's`, etc.).
        let base_en = retirer_contraction_en(&lower);

        if langue.inclut_fr() && est_connu_fr(&lower, &lexique_fr().mots) {
            return true;
        }
        if langue.inclut_en() && est_connu_en(base_en, &lexique_en().mots) {
            return true;
        }
        false
    }

    /// Propose jusqu'à `max` corrections classées par proximité orthographique.
    pub fn suggerer(&self, mot: &str, langue: LangueOrthographe, max: usize) -> Vec<String> {
        let cible = mot.to_lowercase();
        let cible_pliee = plier_accents(&cible);
        let len_cible = cible.chars().count();
        let min_len = len_cible.saturating_sub(2);
        let max_len = len_cible.saturating_add(2);
        let mut candidats: Vec<(usize, String)> = Vec::new();
        let mut vus = HashSet::new();

        let mut examiner = |lexique: &Lexique| {
            let borne_sup = max_len.min(lexique.par_longueur.len().saturating_sub(1));
            for len in min_len..=borne_sup {
                for cand in &lexique.par_longueur[len] {
                    if len == len_cible && plier_accents(cand) == cible_pliee {
                        if *cand != cible && vus.insert(cand.clone()) {
                            candidats.push((0, cand.clone()));
                        }
                        continue;
                    }
                    let d = damerau_levenshtein(&cible, cand, 2);
                    if d <= 2 && d > 0 && vus.insert(cand.clone()) {
                        candidats.push((d, cand.clone()));
                    }
                }
            }
        };

        if langue.inclut_fr() {
            examiner(lexique_fr());
        }
        if langue.inclut_en() {
            examiner(lexique_en());
        }
        for mot_perso in &self.dictionnaire_personnel {
            let len_cand = mot_perso.chars().count();
            if len_cand.abs_diff(len_cible) <= 2 {
                let d = damerau_levenshtein(&cible, mot_perso, 2);
                if d <= 2 && d > 0 && vus.insert(mot_perso.clone()) {
                    candidats.push((d, mot_perso.clone()));
                }
            }
        }

        let premiere_cible = cible.chars().next();
        let mut lettres_cible: Vec<char> = cible.chars().collect();
        lettres_cible.sort_unstable();
        candidats.sort_by(|a, b| {
            let cle = |d: usize, s: &str| {
                let mut ls: Vec<char> = s.chars().collect();
                let meme_longueur = ls.len().abs_diff(len_cible);
                let meme_premiere = usize::from(s.chars().next() != premiere_cible);
                ls.sort_unstable();
                let pas_anagramme = usize::from(ls != lettres_cible);
                (d, pas_anagramme, meme_premiere, meme_longueur)
            };
            cle(a.0, &a.1)
                .cmp(&cle(b.0, &b.1))
                .then_with(|| a.1.cmp(&b.1))
        });
        candidats
            .into_iter()
            .take(max)
            .map(|(_, s)| appliquer_casse(mot, &s))
            .collect()
    }
}

/// Remplace toutes les occurrences entières d'un mot dans le texte.
pub fn remplacer_toutes_occurrences(texte: &str, mot: &str, remplacement: &str) -> String {
    if mot.is_empty() {
        return texte.to_string();
    }
    let mut sortie = String::with_capacity(texte.len());
    let mut curseur = 0;
    while let Some(rel) = texte[curseur..].find(mot) {
        let debut = curseur + rel;
        let fin = debut + mot.len();
        let avant_ok = texte[..debut]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphabetic());
        let apres_ok = texte[fin..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphabetic());
        sortie.push_str(&texte[curseur..debut]);
        if avant_ok && apres_ok {
            sortie.push_str(remplacement);
        } else {
            sortie.push_str(&texte[debut..fin]);
        }
        curseur = fin;
    }
    sortie.push_str(&texte[curseur..]);
    sortie
}

/// Détecte les oublis d'espace fine/insécable avant `;`, `?`, `!` en prose
/// française et les doubles espaces hors indentation.
fn detecter_typographie_fr(
    ligne: &str,
    num_ligne: usize,
    debut_ligne_octet: usize,
    anomalies: &mut Vec<AnomalieOrthographe>,
) {
    let mut dans_code = false;
    let mut dans_balise = 0usize;
    let mut i = 0usize;
    let bytes = ligne.as_bytes();
    let debut_contenu = ligne.len() - ligne.trim_start().len();

    while i < bytes.len() {
        if ligne[i..].starts_with("{{") {
            dans_balise += 1;
            i += 2;
            continue;
        }
        if dans_balise > 0 && ligne[i..].starts_with("}}") {
            dans_balise -= 1;
            i += 2;
            continue;
        }
        let ch = ligne[i..].chars().next().unwrap();
        if ch == '`' || ch == '$' {
            dans_code = !dans_code;
            i += ch.len_utf8();
            continue;
        }
        if dans_code || dans_balise > 0 {
            i += ch.len_utf8();
            continue;
        }
        // Double espace après l'indentation (hors tableaux Markdown).
        if i >= debut_contenu
            && !ligne.trim_start().starts_with('|')
            && ch == ' '
            && ligne[i + 1..].starts_with(' ')
        {
            let mut fin = i;
            while fin < bytes.len() && bytes[fin] == b' ' {
                fin += 1;
            }
            let col_debut = ligne[..i].chars().count();
            let col_fin = col_debut + (fin - i);
            anomalies.push(AnomalieOrthographe {
                ligne: num_ligne,
                debut_col: col_debut,
                fin_col: col_fin,
                debut_octet: debut_ligne_octet + i,
                fin_octet: debut_ligne_octet + fin,
                mot: "  ".to_string(),
                type_erreur: TypeErreurOrthographe::Typographie,
                suggestions: vec![" ".to_string()],
            });
            i = fin;
            continue;
        }
        // Ponctuation double française collée à une lettre (`mot?`, `mot!`, `mot;`).
        if matches!(ch, ';' | '?' | '!')
            && let Some(prec) = ligne[..i].chars().next_back()
            && prec.is_alphabetic()
        {
            let col_debut = ligne[..i].chars().count();
            anomalies.push(AnomalieOrthographe {
                ligne: num_ligne,
                debut_col: col_debut,
                fin_col: col_debut + 1,
                debut_octet: debut_ligne_octet + i,
                fin_octet: debut_ligne_octet + i + ch.len_utf8(),
                mot: ch.to_string(),
                type_erreur: TypeErreurOrthographe::Typographie,
                suggestions: vec![format!("\u{00A0}{ch}")],
            });
        }
        i += ch.len_utf8();
    }
}

/// Construit l'URL de recherche Wiktionnaire pour un mot donné.
pub fn url_wiktionnaire(mot: &str, langue: LangueOrthographe) -> String {
    let code = langue.code_wiktionnaire();
    let mut encode = String::new();
    for b in mot.trim().bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encode.push(b as char);
            }
            _ => encode.push_str(&format!("%{b:02X}")),
        }
    }
    format!("https://{code}.wiktionary.org/wiki/{encode}")
}

struct TokenMot {
    debut_octet: usize,
    fin_octet: usize,
    apres_ponctuation_forte: bool,
    finit_phrase: bool,
    espacement_simple: bool,
}

/// Extrait les mots de prose visibles d'une ligne `.tw`, en ignorant la syntaxe
/// (code inline, formules, balises canoniques, URL, citations `@clé`).
fn extraire_mots_visibles(ligne: &str) -> Vec<TokenMot> {
    let bytes = ligne.as_bytes();
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut apres_ponctuation_forte = false;
    let mut dernier_fin_mot: Option<usize> = None;

    while i < bytes.len() {
        let ch = ligne[i..].chars().next().unwrap();

        // Ignorer code inline `...` et formules `$...$`.
        if ch == '`' || ch == '$' {
            let delim = ch;
            i += ch.len_utf8();
            while i < bytes.len() {
                let c = ligne[i..].chars().next().unwrap();
                i += c.len_utf8();
                if c == delim {
                    break;
                }
            }
            dernier_fin_mot = None;
            continue;
        }

        // Ignorer balises canoniques `{{...}}` (sauf simple texte après `|` dans `{{c color|...}}` ?).
        if ligne[i..].starts_with("{{") {
            let mut profondeur = 1usize;
            i += 2;
            while i < bytes.len() && profondeur > 0 {
                if ligne[i..].starts_with("{{") {
                    profondeur += 1;
                    i += 2;
                } else if ligne[i..].starts_with("}}") {
                    profondeur -= 1;
                    i += 2;
                } else {
                    i += ligne[i..].chars().next().unwrap().len_utf8();
                }
            }
            dernier_fin_mot = None;
            continue;
        }

        // Ignorer citations `@cle` ou `@cle[...]`.
        if ch == '@' {
            i += 1;
            while i < bytes.len() {
                let c = ligne[i..].chars().next().unwrap();
                if c.is_alphanumeric() || c == '_' || c == '-' || c == ':' {
                    i += c.len_utf8();
                } else {
                    break;
                }
            }
            dernier_fin_mot = None;
            continue;
        }

        // Ignorer URLs (`http://`, `https://`, `www.`).
        if ligne[i..].starts_with("http://")
            || ligne[i..].starts_with("https://")
            || ligne[i..].starts_with("www.")
        {
            while i < bytes.len() {
                let c = ligne[i..].chars().next().unwrap();
                if c.is_whitespace() || matches!(c, ')' | ']' | '>' | '"' | '»') {
                    break;
                }
                i += c.len_utf8();
            }
            dernier_fin_mot = None;
            continue;
        }

        if matches!(ch, '.' | '!' | '?') {
            apres_ponctuation_forte = true;
            i += ch.len_utf8();
            continue;
        }

        if ch.is_alphabetic() {
            let debut = i;
            let espacement_simple =
                dernier_fin_mot.is_some_and(|fin| ligne[fin..debut].chars().all(|c| c == ' '));
            while i < bytes.len() {
                let c = ligne[i..].chars().next().unwrap();
                if c.is_alphabetic() || c == '-' || c == '\'' || c == '’' {
                    i += c.len_utf8();
                } else {
                    break;
                }
            }
            // Retirer apostrophe/tiret final éventuel.
            let mut fin = i;
            while fin > debut {
                let c = ligne[..fin].chars().next_back().unwrap();
                if c == '-' || c == '\'' || c == '’' {
                    fin -= c.len_utf8();
                } else {
                    break;
                }
            }
            // Ignorer les emails (`mot@domaine`).
            if fin < bytes.len() && ligne[fin..].starts_with('@') {
                while i < bytes.len() {
                    let c = ligne[i..].chars().next().unwrap();
                    if c.is_whitespace() {
                        break;
                    }
                    i += c.len_utf8();
                }
                dernier_fin_mot = None;
                continue;
            }
            if fin > debut {
                let reste = ligne[fin..].trim_start();
                let finit_phrase = reste.starts_with(['.', '!', '?']);
                tokens.push(TokenMot {
                    debut_octet: debut,
                    fin_octet: fin,
                    apres_ponctuation_forte,
                    finit_phrase,
                    espacement_simple,
                });
                apres_ponctuation_forte = false;
                dernier_fin_mot = Some(fin);
            }
            continue;
        }

        if !ch.is_whitespace() && !matches!(ch, '«' | '"' | '(' | '[') {
            dernier_fin_mot = None;
        }
        i += ch.len_utf8();
    }

    tokens
}

fn retirer_elision(mot: &str) -> &str {
    const PREFIXES: &[&str] = &[
        "aujourd'hui",
        "jusqu'",
        "jusqu’",
        "lorsqu'",
        "lorsqu’",
        "puisqu'",
        "puisqu’",
        "presqu'",
        "presqu’",
        "quelqu'",
        "quelqu’",
        "quoiqu'",
        "quoiqu’",
        "qu'",
        "qu’",
        "d'",
        "d’",
        "l'",
        "l’",
        "n'",
        "n’",
        "s'",
        "s’",
        "c'",
        "c’",
        "j'",
        "j’",
        "m'",
        "m’",
        "t'",
        "t’",
    ];
    let lower = mot.to_lowercase();
    for p in PREFIXES {
        if *p == "aujourd'hui" {
            if lower == *p {
                return mot;
            }
            continue;
        }
        if lower.starts_with(p) {
            // `mot` et `lower` peuvent différer en octets sur certains caractères Unicode :
            // on compte le nombre de caractères du préfixe.
            let n = p.chars().count();
            if let Some((idx, _)) = mot.char_indices().nth(n) {
                return &mot[idx..];
            }
        }
    }
    mot
}

fn retirer_contraction_en(lower: &str) -> &str {
    for suf in [
        "'s", "’s", "'t", "’t", "'re", "’re", "'ve", "’ve", "'ll", "’ll", "'d", "’d", "'m", "’m",
    ] {
        if let Some(stem) = lower.strip_suffix(suf) {
            return stem;
        }
    }
    lower
}

fn a_ignorer(mot: &str) -> bool {
    let nb = mot.chars().count();
    if nb <= 1 {
        return true;
    }
    if mot.chars().all(|c| c.is_ascii_uppercase() || c == '-') {
        return true;
    }
    if mot.chars().any(|c| c.is_ascii_digit()) {
        return true;
    }
    false
}

fn est_connu_fr(lower: &str, dico: &HashSet<String>) -> bool {
    if dico.contains(lower) {
        return true;
    }
    // Pluriels et accords simples.
    for suf in ["s", "x", "e", "es", "és", "ée", "ées", "ant", "ment"] {
        if let Some(base) = lower.strip_suffix(suf)
            && base.chars().count() >= 3
            && (dico.contains(base)
                || dico.contains(&format!("{base}e"))
                || dico.contains(&format!("{base}er")))
        {
            return true;
        }
    }
    false
}

fn est_connu_en(lower: &str, dico: &HashSet<String>) -> bool {
    if dico.contains(lower) {
        return true;
    }
    for suf in ["s", "es", "ed", "ing", "ly", "er", "ers"] {
        if let Some(base) = lower.strip_suffix(suf)
            && base.chars().count() >= 3
            && (dico.contains(base) || dico.contains(&format!("{base}e")))
        {
            return true;
        }
    }
    if let Some(base) = lower.strip_suffix("ies")
        && base.chars().count() >= 2
        && dico.contains(&format!("{base}y"))
    {
        return true;
    }
    if let Some(base) = lower.strip_suffix("ied")
        && base.chars().count() >= 2
        && dico.contains(&format!("{base}y"))
    {
        return true;
    }
    false
}

fn plier_accents(s: &str) -> String {
    s.chars()
        .map(|c| match c {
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
        .collect()
}

fn appliquer_casse(modele: &str, suggestion: &str) -> String {
    if modele.chars().next().is_some_and(char::is_uppercase) {
        let mut chars = suggestion.chars();
        match chars.next() {
            Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
            None => String::new(),
        }
    } else {
        suggestion.to_string()
    }
}

/// Distance de Damerau-Levenshtein bornée à `max` (retourne `max + 1` au-delà).
fn damerau_levenshtein(a: &str, b: &str, max: usize) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let (n, m) = (a.len(), b.len());
    if n.abs_diff(m) > max {
        return max + 1;
    }
    let mut dp = vec![vec![0usize; m + 1]; n + 1];
    for (i, row) in dp.iter_mut().enumerate() {
        row[0] = i;
    }
    for (j, cell) in dp[0].iter_mut().enumerate() {
        *cell = j;
    }
    for i in 1..=n {
        let mut min_ligne = usize::MAX;
        for j in 1..=m {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut v = (dp[i - 1][j] + 1)
                .min(dp[i][j - 1] + 1)
                .min(dp[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                v = v.min(dp[i - 2][j - 2] + 1);
            }
            dp[i][j] = v;
            min_ligne = min_ligne.min(v);
        }
        if min_ligne > max {
            return max + 1;
        }
    }
    dp[n][m]
}

fn normaliser_entree_dictionnaire(mot: &str) -> String {
    retirer_elision(mot.trim()).to_lowercase()
}

fn lire_dictionnaire_personnel(chemin: &Path) -> BTreeSet<String> {
    let Ok(contenu) = std::fs::read_to_string(chemin) else {
        return BTreeSet::new();
    };
    contenu
        .lines()
        .map(normaliser_entree_dictionnaire)
        .filter(|m| !m.is_empty())
        .collect()
}

fn sauver_dictionnaire_personnel(chemin: &Path, mots: &BTreeSet<String>) -> std::io::Result<()> {
    if let Some(parent) = chemin.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let contenu = mots.iter().cloned().collect::<Vec<_>>().join("\n");
    crate::services::stockage::ecrire_atomique(chemin, &contenu)
}

fn charger_hunspell(noms: &[&str], cible: &mut HashSet<String>) {
    let mut dossiers = vec![
        PathBuf::from("/usr/local/share/hunspell"),
        PathBuf::from("/usr/share/hunspell"),
        PathBuf::from("/usr/share/myspell"),
        PathBuf::from("/usr/share/myspell/dicts"),
    ];
    if let Ok(home) = std::env::var("HOME") {
        dossiers.insert(0, PathBuf::from(home).join(".local/share/hunspell"));
    }

    for dossier in dossiers {
        for nom in noms {
            let chemin = dossier.join(nom);
            let Ok(contenu) = std::fs::read_to_string(&chemin) else {
                continue;
            };
            for ligne in contenu.lines().skip(1) {
                let mot = ligne.split('/').next().unwrap_or("").trim();
                if mot.chars().count() >= 2 && mot.chars().all(|c| c.is_alphabetic() || c == '-') {
                    cible.insert(mot.to_lowercase());
                }
            }
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn correcteur_test() -> CorrecteurOrthographe {
        let dir = std::env::temp_dir().join(format!(
            "tw-ortho-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        CorrecteurOrthographe::charger(dir.join("dictionnaire.txt"))
    }

    #[test]
    fn detecte_fautes_repetitions_et_majuscules_en_fr_et_en() {
        let c = correcteur_test();
        let reglages = ReglagesOrthographe::default();
        let anomalies = c.analyser("bonjour le le exmple. This is a teh test.", &reglages);

        assert!(
            anomalies
                .iter()
                .any(|a| a.type_erreur == TypeErreurOrthographe::Majuscule && a.mot == "bonjour"),
            "{anomalies:?}"
        );
        assert!(
            anomalies
                .iter()
                .any(|a| a.type_erreur == TypeErreurOrthographe::Repetition && a.mot == "le"),
            "{anomalies:?}"
        );
        assert!(
            anomalies
                .iter()
                .any(|a| a.type_erreur == TypeErreurOrthographe::Orthographe
                    && a.mot == "exmple"
                    && a.suggestions.iter().any(|s| s == "exemple")),
            "{anomalies:?}"
        );
        assert!(
            anomalies
                .iter()
                .any(|a| a.type_erreur == TypeErreurOrthographe::Orthographe
                    && a.mot == "teh"
                    && a.suggestions.iter().any(|s| s == "the")),
            "{anomalies:?}"
        );
    }

    #[test]
    fn ignore_le_balisage_tw_et_les_accents_valides() {
        let c = correcteur_test();
        let reglages = ReglagesOrthographe {
            langue: LangueOrthographe::Francais,
            ..Default::default()
        };
        let anomalies = c.analyser(
            "L'église et la théologie selon @dupont2023 et {{p augustin|image}} avec `code_brut` et https://example.org.",
            &reglages,
        );
        assert!(anomalies.is_empty(), "faux positifs : {anomalies:?}");
    }

    #[test]
    fn dictionnaire_personnel_ajoute_et_persiste() {
        let dir = std::env::temp_dir().join(format!("tw-dico-test-{}", std::process::id()));
        let chemin = dir.join("dictionnaire.txt");
        let mut c = CorrecteurOrthographe::charger(chemin.clone());
        let reglages = ReglagesOrthographe::default();

        assert!(!c.analyser("Motinconnu.", &reglages).is_empty());
        assert!(c.ajouter_mot("Motinconnu").unwrap());
        assert!(c.analyser("Motinconnu.", &reglages).is_empty());

        let relu = CorrecteurOrthographe::charger(chemin.clone());
        assert!(relu.analyser("Motinconnu.", &reglages).is_empty());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn reconnait_une_prose_francaise_et_anglaise_riche_sans_faux_positifs() {
        let c = correcteur_test();
        let reglages = ReglagesOrthographe::default();
        let texte = "Pendant la rédaction de notre dissertation, nous approfondissons systématiquement les interprétations herméneutiques et historiques des manuscrits médiévaux. Nevertheless, scholarly research continuously emphasizes methodological precision and contextual understanding.";
        let anomalies = c.analyser(texte, &reglages);
        assert!(
            anomalies.is_empty(),
            "aucun mot correct ne doit être signalé : {anomalies:?}"
        );
    }

    #[test]
    fn contexte_session_typographie_remplacement_et_navigation() {
        let mut c = correcteur_test();
        let reglages = ReglagesOrthographe::default();

        // Mot inconnu ignoré via le contexte projet (personnes / glossaire).
        assert!(!c.analyser("Augustinopolis.", &reglages).is_empty());
        c.definir_mots_contexte(["augustinopolis".to_string()].into_iter().collect());
        assert!(c.analyser("Augustinopolis.", &reglages).is_empty());

        // Ignoré pour la session uniquement.
        assert!(!c.analyser("Termeunique.", &reglages).is_empty());
        c.ignorer_session("Termeunique");
        assert!(c.analyser("Termeunique.", &reglages).is_empty());

        // Typographie française : double espace et ponctuation collée.
        let typo = c.analyser("Bonjour  monde?", &reglages);
        assert!(
            typo.iter()
                .filter(|a| a.type_erreur == TypeErreurOrthographe::Typographie)
                .count()
                == 2,
            "{typo:?}"
        );

        // Remplacement global sans toucher aux sous-chaînes d'autres mots.
        assert_eq!(
            remplacer_toutes_occurrences("Un exmple et un autre exmple.", "exmple", "exemple"),
            "Un exemple et un autre exemple."
        );

        // Navigation suivante / précédente.
        c.anomalies = typo;
        let p = c.anomalie_suivante(0).unwrap();
        let d = c.anomalie_precedente(p.fin_octet + 100).unwrap();
        assert!(d.debut_octet >= p.debut_octet);
    }

    #[test]
    fn url_wiktionnaire_encode_correctement_les_accents() {
        assert_eq!(
            url_wiktionnaire("théologie", LangueOrthographe::Francais),
            "https://fr.wiktionary.org/wiki/th%C3%A9ologie"
        );
        assert_eq!(
            url_wiktionnaire("theology", LangueOrthographe::Anglais),
            "https://en.wiktionary.org/wiki/theology"
        );
    }
}
