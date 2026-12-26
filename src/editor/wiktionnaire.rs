//! Intégration dynamique avec le Wiktionnaire (français / anglais).
//!
//! Permet d'inspecter **n'importe quel mot** du document (souligné ou non) :
//! extraction du mot sous le curseur, requête asynchrone vers l'API REST
//! officielle du Wiktionnaire, nettoyage HTML léger et affichage dans une
//! infobulle intégrée à l'éditeur (avec accès direct à la page complète).

use crate::editor::orthographe::{LangueOrthographe, url_wiktionnaire};
use serde_json::Value;
use std::time::Duration;

const MAX_CATEGORIES: usize = 4;
const MAX_DEFINITIONS_PAR_CATEGORIE: usize = 4;
const MAX_LONGUEUR_DEFINITION: usize = 260;
const USER_AGENT: &str = "TypstWriter/0.7 (https://github.com/MathiasRenoult/typst-writer)";

/// Une catégorie grammaticale et ses définitions extraites du Wiktionnaire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntreeWiktionnaire {
    pub categorie: String,
    pub definitions: Vec<String>,
}

/// Résultat structuré d'une recherche Wiktionnaire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionWiktionnaire {
    pub mot: String,
    pub langue: LangueOrthographe,
    pub url: String,
    pub entrees: Vec<EntreeWiktionnaire>,
}

/// État d'affichage de l'infobulle Wiktionnaire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EtatWiktionnaire {
    EnChargement,
    Trouve(DefinitionWiktionnaire),
    Introuvable,
    Erreur(String),
}

/// Infobulle flottante posée dans l'éditeur au point du clic.
#[derive(Debug, Clone, PartialEq)]
pub struct InfobulleWiktionnaire {
    pub mot: String,
    pub langue: LangueOrthographe,
    pub url: String,
    pub position: iced::Point,
    pub etat: EtatWiktionnaire,
    pub requete_id: u64,
}

impl InfobulleWiktionnaire {
    pub fn nouvelle(
        mot: String,
        langue: LangueOrthographe,
        position: iced::Point,
        requete_id: u64,
    ) -> Self {
        let url = url_wiktionnaire(&mot, langue);
        Self {
            mot,
            langue,
            url,
            position,
            etat: EtatWiktionnaire::EnChargement,
            requete_id,
        }
    }
}

/// Encode un mot pour un segment de chemin d'URL.
fn encoder_segment(mot: &str) -> String {
    let mut encode = String::new();
    for b in mot.trim().bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encode.push(b as char);
            }
            _ => encode.push_str(&format!("%{b:02X}")),
        }
    }
    encode
}

/// URL de l'API Wiktionnaire pour obtenir les définitions d'un mot.
///
/// L'API REST `/api/rest_v1/page/definition/` renvoie HTTP 501 sur le
/// Wiktionnaire francophone : on utilise donc l'API Action MediaWiki
/// (`prop=extracts`) pour le français, et l'API REST pour l'anglais.
pub fn url_api_wiktionnaire(mot: &str, langue: LangueOrthographe) -> String {
    let encode = encoder_segment(mot);
    match langue {
        LangueOrthographe::Francais | LangueOrthographe::LesDeux => format!(
            "https://fr.wiktionary.org/w/api.php?action=query&titles={encode}&prop=extracts&format=json&redirects=1"
        ),
        LangueOrthographe::Anglais => {
            format!("https://en.wiktionary.org/api/rest_v1/page/definition/{encode}")
        }
    }
}

fn est_caractere_mot(c: char) -> bool {
    c.is_alphabetic() || matches!(c, '\'' | '\u{2019}' | '-')
}

/// Extrait le mot situé à `offset` (en octets) dans `texte`, qu'il soit
/// souligné ou non. Retourne `None` sur un espace, un nombre ou une ponctuation.
pub fn mot_a(texte: &str, offset: usize) -> Option<String> {
    if texte.is_empty() {
        return None;
    }
    let mut pos = offset.min(texte.len());
    while pos > 0 && !texte.is_char_boundary(pos) {
        pos -= 1;
    }

    // Si le curseur est juste après la fin d'un mot, inspecter le caractère précédent.
    let mut cible = pos;
    let char_ici = texte[cible..].chars().next();
    if !char_ici.is_some_and(est_caractere_mot) {
        if let Some((prev_idx, prev_ch)) = texte[..cible].char_indices().next_back()
            && est_caractere_mot(prev_ch)
        {
            cible = prev_idx;
        } else {
            return None;
        }
    }

    let mut debut = cible;
    for (idx, ch) in texte[..cible].char_indices().rev() {
        if est_caractere_mot(ch) {
            debut = idx;
        } else {
            break;
        }
    }

    let mut fin = cible;
    for (idx, ch) in texte[cible..].char_indices() {
        if est_caractere_mot(ch) {
            fin = cible + idx + ch.len_utf8();
        } else {
            break;
        }
    }

    let brut = texte.get(debut..fin)?;
    let propre = brut.trim_matches(|c: char| matches!(c, '\'' | '\u{2019}' | '-'));
    let propre = propre.trim();
    if propre.chars().any(char::is_alphabetic) && propre.chars().count() >= 2 {
        Some(propre.to_string())
    } else {
        None
    }
}

fn interroger_api(
    terme: &str,
    langue: LangueOrthographe,
) -> Result<Option<DefinitionWiktionnaire>, String> {
    let url_wiki = url_wiktionnaire(terme, langue);
    let url_api = url_api_wiktionnaire(terme, langue);

    match ureq::get(&url_api)
        .set("User-Agent", USER_AGENT)
        .set("Accept", "application/json")
        .timeout(Duration::from_secs(8))
        .call()
    {
        Ok(reponse) => {
            let corps = reponse
                .into_string()
                .map_err(|e| format!("Lecture impossible : {e}"))?;
            let def = match langue {
                LangueOrthographe::Francais | LangueOrthographe::LesDeux => {
                    parser_extract_mediawiki_fr(terme, &url_wiki, &corps)
                }
                LangueOrthographe::Anglais => {
                    parser_definition_json(terme, langue, &url_wiki, &corps)
                }
            };
            Ok(def)
        }
        Err(ureq::Error::Status(404, _)) => Ok(None),
        Err(ureq::Error::Status(code, _)) => Err(format!("Wiktionnaire a répondu HTTP {code}.")),
        Err(e) => Err(format!("Connexion au Wiktionnaire impossible : {e}")),
    }
}

/// Interroge dynamiquement le Wiktionnaire pour `mot` dans `langue`.
pub fn chercher(
    mot: &str,
    langue: LangueOrthographe,
) -> Result<Option<DefinitionWiktionnaire>, String> {
    let terme = mot.trim();
    if terme.is_empty() {
        return Ok(None);
    }

    if let Some(def) = interroger_api(terme, langue)? {
        return Ok(Some(def));
    }

    // Certains mots capitalisés en début de phrase sont indexés en minuscules.
    let minuscule = terme.to_lowercase();
    if minuscule != terme {
        return interroger_api(&minuscule, langue);
    }

    Ok(None)
}

/// Analyse la réponse JSON de l'API Action MediaWiki (`prop=extracts`) pour le français.
pub fn parser_extract_mediawiki_fr(
    mot: &str,
    url_wiki: &str,
    corps: &str,
) -> Option<DefinitionWiktionnaire> {
    let valeur: Value = serde_json::from_str(corps).ok()?;
    let pages = valeur.get("query")?.get("pages")?.as_object()?;
    let extract = pages.values().find_map(|p| {
        if p.get("missing").is_some() {
            return None;
        }
        p.get("extract").and_then(Value::as_str)
    })?;

    // Isoler la section « Français » si présente.
    let section_fr = extraire_section_francaise(extract).unwrap_or(extract);

    let mut entrees = Vec::new();
    let mut curseur = 0usize;
    while let Some(rel_h3) = section_fr[curseur..].find("<h3") {
        if entrees.len() >= MAX_CATEGORIES {
            break;
        }
        let debut_h3 = curseur + rel_h3;
        let Some(fin_tag_h3) = section_fr[debut_h3..].find('>') else {
            break;
        };
        let debut_titre = debut_h3 + fin_tag_h3 + 1;
        let Some(rel_fin_h3) = section_fr[debut_titre..].find("</h3>") else {
            break;
        };
        let fin_titre = debut_titre + rel_fin_h3;
        let categorie = nettoyer_html(&section_fr[debut_titre..fin_titre]);
        let suite = fin_titre + "</h3>".len();
        curseur = suite;

        if categorie.is_empty() || !est_categorie_lexicale(&categorie) {
            continue;
        }

        let fin_section = section_fr[suite..]
            .find("<h3")
            .or_else(|| section_fr[suite..].find("<h2"))
            .map_or(section_fr.len(), |i| suite + i);
        let corps_section = &section_fr[suite..fin_section];

        let definitions = extraire_definitions_ol(corps_section);
        if !definitions.is_empty() {
            entrees.push(EntreeWiktionnaire {
                categorie,
                definitions,
            });
        }
    }

    if entrees.is_empty() {
        None
    } else {
        Some(DefinitionWiktionnaire {
            mot: mot.to_string(),
            langue: LangueOrthographe::Francais,
            url: url_wiki.to_string(),
            entrees,
        })
    }
}

fn extraire_section_francaise(html: &str) -> Option<&str> {
    let mut pos = 0usize;
    while let Some(rel_h2) = html[pos..].find("<h2") {
        let debut_h2 = pos + rel_h2;
        let fin_tag = debut_h2 + html[debut_h2..].find('>')? + 1;
        let fin_h2 = fin_tag + html[fin_tag..].find("</h2>")?;
        let titre = nettoyer_html(&html[fin_tag..fin_h2]);
        let debut_corps = fin_h2 + "</h2>".len();
        if titre.eq_ignore_ascii_case("français") || titre.eq_ignore_ascii_case("francais") {
            let fin_corps = html[debut_corps..]
                .find("<h2")
                .map_or(html.len(), |i| debut_corps + i);
            return Some(&html[debut_corps..fin_corps]);
        }
        pos = debut_corps;
    }
    None
}

fn est_categorie_lexicale(titre: &str) -> bool {
    let bas = titre.to_lowercase();
    !matches!(
        bas.as_str(),
        "étymologie"
            | "etymologie"
            | "prononciation"
            | "anagrammes"
            | "voir aussi"
            | "références"
            | "references"
            | "notes"
            | "synonymes"
            | "antonymes"
            | "traductions"
            | "dérivés"
            | "apparentés étymologiques"
            | "paronymes"
            | "homophones"
            | "hyperonymes"
            | "hyponymes"
            | "méronymes"
            | "holonymes"
            | "vocabulaire apparenté par le sens"
            | "composés"
            | "attestations historiques"
            | "variantes"
            | "variantes orthographiques"
            | "gentilés et adjectifs correspondants"
            | "taux de reconnaissance"
    ) && !bas.starts_with("dérivés")
        && !bas.starts_with("synonymes")
        && !bas.starts_with("vocabulaire")
}

/// Extrait les `<li>` de premier niveau d'une liste `<ol>` en ignorant les
/// sous-listes `<ul>` (exemples/citations littéraires).
fn extraire_definitions_ol(section: &str) -> Vec<String> {
    let Some(rel_ol) = section.find("<ol") else {
        return Vec::new();
    };
    let Some(fin_tag_ol) = section[rel_ol..].find('>') else {
        return Vec::new();
    };
    let debut = rel_ol + fin_tag_ol + 1;
    let fin = section[debut..]
        .find("</ol>")
        .map_or(section.len(), |i| debut + i);
    let ol = &section[debut..fin];

    let mut defs = Vec::new();
    let mut profondeur_ul = 0usize;
    let mut dans_li_principal = false;
    let mut tampon = String::new();

    let mut i = 0usize;
    while i < ol.len() && defs.len() < MAX_DEFINITIONS_PAR_CATEGORIE {
        if ol[i..].starts_with('<') {
            let Some(rel_fin) = ol[i..].find('>') else {
                break;
            };
            let balise = &ol[i..i + rel_fin + 1];
            let bas = balise.to_lowercase();
            if bas.starts_with("<ul") {
                profondeur_ul += 1;
            } else if bas.starts_with("</ul") {
                profondeur_ul = profondeur_ul.saturating_sub(1);
            } else if profondeur_ul == 0 && (bas == "<li>" || bas.starts_with("<li ")) {
                if dans_li_principal {
                    let propre = nettoyer_html(&tampon);
                    if !propre.is_empty() {
                        let court = tronquer(&propre, MAX_LONGUEUR_DEFINITION);
                        if !defs.iter().any(|d| d == &court) {
                            defs.push(court);
                        }
                    }
                    tampon.clear();
                }
                dans_li_principal = true;
            } else if profondeur_ul == 0 && bas.starts_with("</li") && dans_li_principal {
                let propre = nettoyer_html(&tampon);
                if !propre.is_empty() {
                    let court = tronquer(&propre, MAX_LONGUEUR_DEFINITION);
                    if !defs.iter().any(|d| d == &court) {
                        defs.push(court);
                    }
                }
                tampon.clear();
                dans_li_principal = false;
            } else if dans_li_principal && profondeur_ul == 0 {
                tampon.push_str(balise);
            }
            i += rel_fin + 1;
        } else {
            let next_tag = ol[i..].find('<').map_or(ol.len(), |r| i + r);
            if dans_li_principal && profondeur_ul == 0 {
                tampon.push_str(&ol[i..next_tag]);
            }
            i = next_tag;
        }
    }

    if dans_li_principal && defs.len() < MAX_DEFINITIONS_PAR_CATEGORIE {
        let propre = nettoyer_html(&tampon);
        if !propre.is_empty() {
            let court = tronquer(&propre, MAX_LONGUEUR_DEFINITION);
            if !defs.iter().any(|d| d == &court) {
                defs.push(court);
            }
        }
    }

    defs
}

/// Analyse la réponse JSON de `/api/rest_v1/page/definition/{mot}`.
pub fn parser_definition_json(
    mot: &str,
    langue: LangueOrthographe,
    url_wiki: &str,
    corps: &str,
) -> Option<DefinitionWiktionnaire> {
    let valeur: Value = serde_json::from_str(corps).ok()?;
    let code = langue.code_wiktionnaire();
    let liste = valeur.get(code)?.as_array()?;

    let mut entrees = Vec::new();
    for item in liste {
        if entrees.len() >= MAX_CATEGORIES {
            break;
        }
        let categorie = item
            .get("partOfSpeech")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("Définition")
            .to_string();

        let mut definitions = Vec::new();
        if let Some(defs) = item.get("definitions").and_then(Value::as_array) {
            for def in defs {
                if definitions.len() >= MAX_DEFINITIONS_PAR_CATEGORIE {
                    break;
                }
                let Some(html) = def.get("definition").and_then(Value::as_str) else {
                    continue;
                };
                let propre = nettoyer_html(html);
                if propre.is_empty() {
                    continue;
                }
                let court = tronquer(&propre, MAX_LONGUEUR_DEFINITION);
                if !definitions.iter().any(|d| d == &court) {
                    definitions.push(court);
                }
            }
        }

        if !definitions.is_empty() {
            entrees.push(EntreeWiktionnaire {
                categorie,
                definitions,
            });
        }
    }

    if entrees.is_empty() {
        None
    } else {
        Some(DefinitionWiktionnaire {
            mot: mot.to_string(),
            langue,
            url: url_wiki.to_string(),
            entrees,
        })
    }
}

/// Retire les balises HTML, décode les entités courantes et normalise les espaces.
pub fn nettoyer_html(html: &str) -> String {
    let mut sans_balises = String::with_capacity(html.len());
    let mut dans_balise = false;
    for ch in html.chars() {
        match ch {
            '<' => dans_balise = true,
            '>' => dans_balise = false,
            _ if !dans_balise => sans_balises.push(ch),
            _ => {}
        }
    }

    let decode = sans_balises
        .replace("&nbsp;", " ")
        .replace("&#160;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&apos;", "'")
        .replace("&laquo;", "«")
        .replace("&raquo;", "»")
        .replace("&rsquo;", "’")
        .replace("&lsquo;", "‘")
        .replace("&ndash;", "–")
        .replace("&mdash;", "—")
        .replace("&hellip;", "…");

    decode.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn tronquer(texte: &str, max_chars: usize) -> String {
    if texte.chars().count() <= max_chars {
        return texte.to_string();
    }
    let coupe: String = texte.chars().take(max_chars.saturating_sub(1)).collect();
    if let Some(pos) = coupe.rfind(' ') {
        format!("{}…", coupe[..pos].trim_end())
    } else {
        format!("{coupe}…")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extrait_un_mot_ordinaire_ou_accentue() {
        let texte = "La théologie médiévale (saint Thomas) étudie l'être.";
        let pos_theo = texte.find("théologie").unwrap() + 3;
        assert_eq!(mot_a(texte, pos_theo).as_deref(), Some("théologie"));

        let pos_fin = texte.find("Thomas").unwrap() + "Thomas".len();
        assert_eq!(mot_a(texte, pos_fin).as_deref(), Some("Thomas"));

        let pos_espace = texte.find(" (").unwrap();
        assert_eq!(mot_a(texte, pos_espace).as_deref(), Some("médiévale"));

        let pos_paren = texte.find('(').unwrap();
        assert_eq!(mot_a(texte, pos_paren), None);
        assert_eq!(mot_a(texte, pos_paren + 1).as_deref(), Some("saint"));
    }

    #[test]
    fn ignore_les_nombres_et_la_ponctuation_isolee() {
        assert_eq!(mot_a("12345", 2), None);
        assert_eq!(mot_a("   —   ", 3), None);
        assert_eq!(mot_a("a", 0), None);
    }

    #[test]
    fn construit_url_api_et_parse_json() {
        assert_eq!(
            url_api_wiktionnaire("théologie", LangueOrthographe::Francais),
            "https://fr.wiktionary.org/w/api.php?action=query&titles=th%C3%A9ologie&prop=extracts&format=json&redirects=1"
        );
        assert_eq!(
            url_api_wiktionnaire("theology", LangueOrthographe::Anglais),
            "https://en.wiktionary.org/api/rest_v1/page/definition/theology"
        );

        let json_fr = r#"{
            "query": {
                "pages": {
                    "178275": {
                        "title": "théologie",
                        "extract": "<h2><span id=\"fr\">Français</span></h2><h3>Étymologie</h3><dl><dd>Du latin.</dd></dl><h3><span>Nom commun</span></h3><ol><li><i>(Philosophie)</i> Étude des choses divines.<ul><li><q>Citation à ignorer.</q></li></ul></li><li>Doctrine religieuse&#160;enseignée.</li></ol><h2>Anglais</h2><h3>Noun</h3><ol><li>Ignored.</li></ol>"
                    }
                }
            }
        }"#;

        let def_fr = parser_extract_mediawiki_fr(
            "théologie",
            "https://fr.wiktionary.org/wiki/th%C3%A9ologie",
            json_fr,
        )
        .expect("définition FR attendue");
        assert_eq!(def_fr.entrees.len(), 1);
        assert_eq!(def_fr.entrees[0].categorie, "Nom commun");
        assert_eq!(
            def_fr.entrees[0].definitions[0],
            "(Philosophie) Étude des choses divines."
        );
        assert_eq!(
            def_fr.entrees[0].definitions[1],
            "Doctrine religieuse enseignée."
        );

        let json_en = r#"{
            "en": [
                {
                    "partOfSpeech": "Noun",
                    "definitions": [
                        { "definition": "The study of &laquo;&nbsp;God&nbsp;&raquo; and religious belief." }
                    ]
                }
            ]
        }"#;

        let def_en = parser_definition_json(
            "theology",
            LangueOrthographe::Anglais,
            "https://en.wiktionary.org/wiki/theology",
            json_en,
        )
        .expect("définition EN attendue");
        assert_eq!(def_en.entrees.len(), 1);
        assert_eq!(def_en.entrees[0].categorie, "Noun");
        assert_eq!(
            def_en.entrees[0].definitions[0],
            "The study of « God » and religious belief."
        );
    }

    #[test]
    fn nettoie_html_et_entites() {
        assert_eq!(
            nettoyer_html("<a href=\"/wiki/x\"><b>Grâce</b></a> &amp; <i>paix</i>&nbsp;!"),
            "Grâce & paix !"
        );
    }
}
