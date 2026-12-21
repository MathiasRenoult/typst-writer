//! Autocomplétion intelligente en ligne pour les balises de personnes (`{{p …`).
//!
//! L'auteur écrit directement `{{p aug`, `{{p saint thomas`, `{{p barth` ou
//! `{{p eveque hippone` dans l'éditeur : la liste se filtre en temps réel sur
//! le registre du projet (prioritaire) et les 2 000 fiches du catalogue livré,
//! sans jamais voler la frappe à l'éditeur. `Tab` ou `Entrée` remplace la
//! balise par `{{p cle}}` et enregistre automatiquement la fiche choisie dans
//! `personnes.toml` si elle n'y figure pas encore.

use std::collections::HashSet;
use std::sync::OnceLock;

use crate::base::texte::normaliser_recherche;
use crate::mise_en_page::modele::FormeDatesPersonne;
use crate::plugins::personnes::catalogue;
use crate::project::personnes::EntreePersonne;

/// Nombre maximal de suggestions retenues par requête.
pub const MAX_SUGGESTIONS: usize = 30;

/// Contexte d'une balise de personne en cours de saisie au curseur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextePersonne {
    /// Début de `{{` dans le document (en octets).
    pub debut: usize,
    /// Fin de la partie clé/requête à remplacer (avant `|`, `}}` ou curseur).
    pub fin: usize,
    /// Nom exact de la balise tapée (`"p"`, `"personne"` ou `"personnes"`).
    pub balise: String,
    /// Requête normalisable saisie après `{{p `.
    pub requete: String,
    /// Vrai si `}}` suit immédiatement `fin`.
    pub deja_fermee: bool,
    /// Vrai si `|` suit immédiatement `fin` (une expression personnalisée suit).
    pub a_expression: bool,
}

impl ContextePersonne {
    /// Texte et plage exacte `(debut, fin_remplacement, texte)` pour insérer
    /// `cle` à la place de la saisie courante.
    pub fn remplacement_pour(&self, cle: &str) -> (usize, usize, String) {
        if self.a_expression {
            (self.debut, self.fin, format!("{{{{{} {cle}", self.balise))
        } else if self.deja_fermee {
            (
                self.debut,
                self.fin + 2,
                format!("{{{{{} {cle}}}}}", self.balise),
            )
        } else {
            (
                self.debut,
                self.fin,
                format!("{{{{{} {cle}}}}}", self.balise),
            )
        }
    }
}

/// Une suggestion proposée par l'autocomplétion de personne.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuggestionPersonne {
    /// Fiche complète (prête à être enregistrée dans `personnes.toml`).
    pub entree: EntreePersonne,
    /// Vrai si cette clé existe déjà dans le registre du projet courant.
    pub dans_projet: bool,
    /// Dates formatées (ex. `354-430`, `1955-`, `† 335`).
    pub dates: String,
}

/// État actif de la bulle d'autocomplétion des balises de personnes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonneCompletion {
    /// Emplacement et requête détectés dans le document.
    pub contexte: ContextePersonne,
    /// Suggestions classées par pertinence décroissante.
    pub suggestions: Vec<SuggestionPersonne>,
    /// Nombre total de correspondances (avant troncature à [`MAX_SUGGESTIONS`]).
    pub total: usize,
    /// Rang sélectionné au clavier (`0..suggestions.len()`).
    pub selection: usize,
}

impl PersonneCompletion {
    /// Déplace la sélection sans déborder.
    pub fn deplacer(&mut self, delta: isize) {
        if self.suggestions.is_empty() {
            self.selection = 0;
            return;
        }
        let max = (self.suggestions.len() - 1) as isize;
        self.selection = (self.selection as isize + delta).clamp(0, max) as usize;
    }

    /// Suggestion actuellement sélectionnée.
    pub fn choisie(&self) -> Option<&SuggestionPersonne> {
        self.suggestions.get(self.selection)
    }
}

/// Détecte si le curseur se trouve dans la partie clé/recherche d'une balise
/// `{{p …`, `{{personne …` ou `{{personnes …` sur la ligne courante.
///
/// Renvoie `None` dans une bande de code, si la balise est déjà fermée avant
/// le curseur, ou si le curseur est passé après `|` (expression personnalisée).
pub fn contexte_balise_personne(texte: &str, offset: usize) -> Option<ContextePersonne> {
    let offset = offset.min(texte.len());
    if !texte.is_char_boundary(offset) {
        return None;
    }
    if crate::langage::citation::dans_une_bande_opaque(texte, offset) {
        return None;
    }

    let avant = &texte[..offset];
    let debut_ligne = avant.rfind('\n').map_or(0, |i| i + 1);
    let prefixe_ligne = &avant[debut_ligne..];
    let pos_rel = prefixe_ligne.rfind("{{")?;
    let debut = debut_ligne + pos_rel;

    let apres_ouvrant = &texte[debut + 2..offset];
    // Déjà fermée avant le curseur, ou déjà dans la partie `|expression`.
    if apres_ouvrant.contains("}}") || apres_ouvrant.contains('|') || apres_ouvrant.contains('\n') {
        return None;
    }

    // Extraire le mot-clé de balise : il doit être suivi d'au moins un espace
    // pour ne pas se déclencher sur `{{page}}` ou `{{pause}}`.
    let trim_start = apres_ouvrant.trim_start_matches([' ', '\t']);
    let fin_mot = trim_start.find(|c: char| c.is_whitespace())?;
    let balise = &trim_start[..fin_mot];
    if !matches!(balise, "p" | "personne" | "personnes") {
        return None;
    }

    let requete = trim_start[fin_mot..].trim_start_matches([' ', '\t']);

    // Vérifier ce qui suit le curseur sur la même ligne (édition en place d'une
    // balise existante comme `{{p aug}}` ou `{{p aug|l'évêque}}`).
    let apres = &texte[offset..];
    let fin_ligne = apres.find('\n').unwrap_or(apres.len());
    let reste_ligne = &apres[..fin_ligne];

    let mut fin = offset;
    let mut deja_fermee = false;
    let mut a_expression = false;

    for (rel, ch) in reste_ligne.char_indices() {
        if ch == '|' {
            fin = offset + rel;
            a_expression = true;
            break;
        }
        if reste_ligne[rel..].starts_with("}}") {
            fin = offset + rel;
            deja_fermee = true;
            break;
        }
        if ch == '{' {
            break;
        }
    }

    // Ne jamais absorber du texte libre hors balise si la balise n'est pas
    // fermée sur cette ligne.
    if !deja_fermee && !a_expression {
        fin = offset;
    }

    Some(ContextePersonne {
        debut,
        fin,
        balise: balise.to_string(),
        requete: requete.to_string(),
        deja_fermee,
        a_expression,
    })
}

/// Index pré-normalisé d'une entrée pour une recherche sous-milliseconde.
struct EntreeIndexee {
    cle: String,
    nom: String,
    nom_simple: String,
    alias: String,
    tri: String,
    variantes: Vec<String>,
    tout: String,
}

impl EntreeIndexee {
    fn depuis(entree: &EntreePersonne) -> Self {
        let cle = normaliser_recherche(&entree.cle);
        let nom = normaliser_recherche(&entree.nom);
        let nom_simple = entree
            .nom_simple
            .as_deref()
            .map(normaliser_recherche)
            .unwrap_or_default();
        let alias = entree
            .alias
            .as_deref()
            .map(normaliser_recherche)
            .unwrap_or_default();
        let tri = entree
            .tri
            .as_deref()
            .map(normaliser_recherche)
            .unwrap_or_default();
        let variantes: Vec<String> = entree
            .variantes
            .iter()
            .map(|v| normaliser_recherche(v))
            .filter(|v| !v.is_empty())
            .collect();
        let qualite = entree
            .qualite
            .as_deref()
            .map(normaliser_recherche)
            .unwrap_or_default();
        let dates_brutes = entree
            .dates_pour(FormeDatesPersonne::NaissanceMort)
            .unwrap_or_default();
        let dates = normaliser_recherche(&dates_brutes);

        let mut parties = vec![
            cle.as_str(),
            nom.as_str(),
            nom_simple.as_str(),
            alias.as_str(),
            tri.as_str(),
            qualite.as_str(),
            dates.as_str(),
        ];
        for v in &variantes {
            parties.push(v.as_str());
        }
        let tout = parties
            .into_iter()
            .filter(|p| !p.is_empty())
            .collect::<Vec<_>>()
            .join(" ");

        Self {
            cle,
            nom,
            nom_simple,
            alias,
            tri,
            variantes,
            tout,
        }
    }

    /// Calcule le rang de pertinence (plus petit = meilleur), ou `None` si la
    /// fiche ne correspond pas à tous les mots de la requête.
    fn score(&self, requete_norm: &str, mots: &[&str], dans_projet: bool) -> Option<i32> {
        let bonus_projet = if dans_projet { -40 } else { 0 };

        if mots.is_empty() {
            return Some(100 + bonus_projet);
        }

        // Tous les mots doivent apparaître dans la fiche (ordre indifférent).
        let tous_contenus = mots.iter().all(|mot| self.tout.contains(mot));
        if !tous_contenus {
            // Repli souple (sous-séquence sur la clé ou le nom) pour tolérer
            // une abréviation ou une lettre manquante (ex. `augstn`, `thmaq`).
            if mots.len() == 1
                && requete_norm.len() >= 3
                && (est_sous_sequence(requete_norm, &self.cle)
                    || est_sous_sequence(requete_norm, &self.nom)
                    || (!self.nom_simple.is_empty()
                        && est_sous_sequence(requete_norm, &self.nom_simple))
                    || (!self.alias.is_empty() && est_sous_sequence(requete_norm, &self.alias)))
            {
                return Some(90 + bonus_projet);
            }
            return None;
        }

        let base = if self.cle == requete_norm
            || self.nom == requete_norm
            || (!self.nom_simple.is_empty() && self.nom_simple == requete_norm)
            || (!self.alias.is_empty() && self.alias == requete_norm)
        {
            0
        } else if self.cle.starts_with(requete_norm) {
            10
        } else if self.nom.starts_with(requete_norm)
            || (!self.nom_simple.is_empty() && self.nom_simple.starts_with(requete_norm))
            || (!self.alias.is_empty() && self.alias.starts_with(requete_norm))
            || (!self.tri.is_empty() && self.tri.starts_with(requete_norm))
        {
            15
        } else if self.variantes.iter().any(|v| v.starts_with(requete_norm)) {
            20
        } else if mots.iter().all(|mot| {
            mot_debute_champ(mot, &self.nom)
                || mot_debute_champ(mot, &self.nom_simple)
                || mot_debute_champ(mot, &self.alias)
                || mot_debute_champ(mot, &self.cle)
                || self.variantes.iter().any(|v| mot_debute_champ(mot, v))
        }) {
            28
        } else if mots.iter().all(|mot| {
            self.nom.contains(mot)
                || self.nom_simple.contains(mot)
                || self.alias.contains(mot)
                || self.cle.contains(mot)
                || self.variantes.iter().any(|v| v.contains(mot))
        }) {
            45
        } else {
            // Correspondance via qualité ou dates (ex. « pape », « évêque », « 354 »).
            70
        };

        Some(base + bonus_projet)
    }
}

fn mot_debute_champ(mot: &str, champ: &str) -> bool {
    !champ.is_empty()
        && champ
            .split(|c: char| !c.is_alphanumeric())
            .any(|segment| segment.starts_with(mot))
}

fn est_sous_sequence(aiguille: &str, botte: &str) -> bool {
    let mut it = botte.chars();
    for c in aiguille.chars() {
        if !it.any(|b| b == c) {
            return false;
        }
    }
    true
}

/// Index pré-calculé une seule fois pour les 2 000 entrées du catalogue livré.
static INDEX_CATALOGUE: OnceLock<Vec<EntreeIndexee>> = OnceLock::new();

fn index_catalogue() -> &'static [EntreeIndexee] {
    INDEX_CATALOGUE.get_or_init(|| {
        catalogue::toutes()
            .iter()
            .map(EntreeIndexee::depuis)
            .collect()
    })
}

/// Construit l'état de complétion pour le contexte donné, en fusionnant le
/// registre du projet (prioritaire) et le catalogue embarqué.
pub fn construire(
    contexte: ContextePersonne,
    entrees_projet: &[EntreePersonne],
    precedente_cle: Option<&str>,
) -> PersonneCompletion {
    let requete_norm = normaliser_recherche(contexte.requete.trim());
    let mots: Vec<&str> = requete_norm.split_whitespace().collect();

    let mut candidats: Vec<(i32, String, SuggestionPersonne)> = Vec::new();
    let mut cles_vues: HashSet<&str> = HashSet::new();

    // 1. Registre du projet courant en priorité.
    for entree in entrees_projet {
        cles_vues.insert(entree.cle.as_str());
        let indexee = EntreeIndexee::depuis(entree);
        if let Some(score) = indexee.score(&requete_norm, &mots, true) {
            let dates = entree
                .dates_pour(FormeDatesPersonne::NaissanceMort)
                .unwrap_or_default();
            let tri = entree.cle_de_tri().to_lowercase();
            candidats.push((
                score,
                tri,
                SuggestionPersonne {
                    entree: entree.clone(),
                    dans_projet: true,
                    dates,
                },
            ));
        }
    }

    // 2. Catalogue embarqué (2 000 personnes, pré-indexé une seule fois).
    let toutes = catalogue::toutes();
    let index = index_catalogue();
    for (entree, indexee) in toutes.iter().zip(index.iter()) {
        if cles_vues.contains(entree.cle.as_str()) {
            continue;
        }
        if let Some(score) = indexee.score(&requete_norm, &mots, false) {
            let dates = entree
                .dates_pour(FormeDatesPersonne::NaissanceMort)
                .unwrap_or_default();
            let tri = entree.cle_de_tri().to_lowercase();
            candidats.push((
                score,
                tri,
                SuggestionPersonne {
                    entree: entree.clone(),
                    dans_projet: false,
                    dates,
                },
            ));
        }
    }

    candidats.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    let total = candidats.len();
    let suggestions: Vec<SuggestionPersonne> = candidats
        .into_iter()
        .take(MAX_SUGGESTIONS)
        .map(|(_, _, s)| s)
        .collect();

    // Conserver la sélection précédente si la même personne reste en tête de liste.
    let selection = precedente_cle
        .and_then(|cle| suggestions.iter().position(|s| s.entree.cle == cle))
        .unwrap_or(0);

    PersonneCompletion {
        contexte,
        suggestions,
        total,
        selection,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detecte_une_balise_personne_ouverte_avec_requete() {
        let texte = "Comme l'écrit {{p saint aug";
        let ctx = contexte_balise_personne(texte, texte.len()).expect("contexte détecté");
        assert_eq!(ctx.debut, "Comme l'écrit ".len());
        assert_eq!(ctx.fin, texte.len());
        assert_eq!(ctx.balise, "p");
        assert_eq!(ctx.requete, "saint aug");
        assert!(!ctx.deja_fermee);
        assert!(!ctx.a_expression);
    }

    #[test]
    fn ne_se_declenche_pas_sur_une_autre_balise_ni_apres_pipe_ni_dans_code() {
        assert!(contexte_balise_personne("{{page", 6).is_none());
        assert!(contexte_balise_personne("{{p", 3).is_none());
        assert!(contexte_balise_personne("{{p augustin}} suite", 18).is_none());
        assert!(contexte_balise_personne("{{p augustin|l'évêque", 21).is_none());
        assert!(contexte_balise_personne("`{{p aug`", 8).is_none());
    }

    #[test]
    fn gere_une_balise_deja_fermee_ou_avec_expression() {
        let fermee = "Voir {{p aug}} ici.";
        let offset = "Voir {{p aug".len();
        let ctx = contexte_balise_personne(fermee, offset).expect("balise fermée");
        assert!(ctx.deja_fermee);
        assert_eq!(
            ctx.remplacement_pour("augustin"),
            (
                "Voir ".len(),
                "Voir {{p aug}}".len(),
                "{{p augustin}}".into()
            )
        );

        let avec_expr = "Voir {{p aug|l'évêque}} ici.";
        let ctx2 = contexte_balise_personne(avec_expr, offset).expect("balise avec expression");
        assert!(ctx2.a_expression);
        assert_eq!(
            ctx2.remplacement_pour("augustin"),
            ("Voir ".len(), offset, "{{p augustin".into())
        );
    }

    #[test]
    fn trouve_intelligemment_dans_le_catalogue_et_priorise_le_projet() {
        let ctx = contexte_balise_personne("{{p barth", 9).unwrap();
        let comp = construire(ctx, &[], None);
        assert!(
            comp.suggestions
                .iter()
                .any(|s| s.entree.cle == "karl-barth"),
            "Karl Barth doit ressortir sur 'barth'"
        );
        assert_eq!(comp.suggestions[0].entree.cle, "karl-barth");

        // Recherche par qualité / mots dans n'importe quel ordre sans accents.
        let ctx2 = contexte_balise_personne("{{p eveque hippone", 18).unwrap();
        let comp2 = construire(ctx2, &[], None);
        assert!(
            comp2.suggestions.iter().any(|s| s.entree.cle == "augustin"),
            "Augustin d'Hippone doit ressortir sur 'eveque hippone'"
        );

        // Priorité au registre du projet.
        let locale = EntreePersonne {
            cle: "mon_theologien".into(),
            nom: "Jean Théologien".into(),
            qualite: Some("Théologien contemporain".into()),
            ..Default::default()
        };
        let ctx3 = contexte_balise_personne("{{p theologien", 14).unwrap();
        let comp3 = construire(ctx3, &[locale], None);
        assert_eq!(comp3.suggestions[0].entree.cle, "mon_theologien");
        assert!(comp3.suggestions[0].dans_projet);
    }
}
