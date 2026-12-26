//! Analyse biblique par codes Strong's (grec et hébreu) :
//! - Dictionnaires Strong's embarqués (`G1`–`G5624`, `H1`–`H8674`)
//! - Découpage mot à mot du texte original (GNT grec / WLC hébreu) avec
//!   code Strong's, morphologie et glose
//! - Concordance complète des occurrences dans le texte original
//! - Décodage lisible en français des codes morphologiques courants

use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::sync::OnceLock;

use serde::Deserialize;

use crate::langage::references::{Traduction, nom_du_livre};

/// Une entrée du dictionnaire Strong's (grec ou hébreu).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntreeStrong {
    pub code: String,
    pub lemma: String,
    pub transliteration: String,
    pub prononciation: String,
    pub derivation: String,
    pub definition: String,
    pub usage: String,
}

impl EntreeStrong {
    pub fn est_grec(&self) -> bool {
        self.code.starts_with('G')
    }

    pub fn langue_libelle(&self) -> &'static str {
        if self.est_grec() { "Grec" } else { "Hébreu" }
    }
}

/// Un mot individuel du texte original annoté d'un code Strong's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MotStrong {
    pub texte: String,
    pub code: String,
    pub morphologie: String,
    pub glose: String,
}

/// Une occurrence d'un code Strong's dans le texte original (GNT ou WLC).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OccurrenceStrong {
    pub livre_osis: String,
    pub livre_nom: String,
    pub chapitre: u32,
    pub verset: u32,
    pub mot: String,
    pub morphologie: String,
    pub contexte: String,
}

#[derive(Deserialize)]
struct EntreeBrute {
    #[serde(default)]
    l: String,
    #[serde(default)]
    x: String,
    #[serde(default)]
    p: String,
    #[serde(default)]
    e: String,
    #[serde(default)]
    d: String,
    #[serde(default)]
    k: String,
}

type MotBrut = (String, String, String, String);

#[derive(Deserialize)]
struct ChapitreStrong {
    livre: String,
    chapitre: u32,
    versets: Vec<(u32, Vec<MotBrut>)>,
}

type DictMap = HashMap<String, EntreeStrong>;
type TableStrongs = HashMap<(String, u32), HashMap<u32, Vec<MotStrong>>>;

fn lire_zip(archive: &'static [u8], nom: &str) -> Vec<u8> {
    let cursor = Cursor::new(archive);
    let mut zip = zip::ZipArchive::new(cursor).expect("archive Strong's valide");
    let mut fichier = zip.by_name(nom).expect("entrée Strong's présente");
    let mut out = Vec::new();
    fichier
        .read_to_end(&mut out)
        .expect("lecture archive Strong's");
    out
}

fn charger_dict(archive: &'static [u8], entree: &str) -> DictMap {
    let brut = lire_zip(archive, entree);
    let map: HashMap<String, EntreeBrute> =
        serde_json::from_slice(&brut).expect("dictionnaire Strong's JSON valide");
    map.into_iter()
        .map(|(code, b)| {
            (
                code.clone(),
                EntreeStrong {
                    code,
                    lemma: b.l,
                    transliteration: b.x,
                    prononciation: b.p,
                    derivation: b.e,
                    definition: b.d,
                    usage: b.k,
                },
            )
        })
        .collect()
}

fn dict_grec() -> &'static DictMap {
    static DICT: OnceLock<DictMap> = OnceLock::new();
    DICT.get_or_init(|| {
        charger_dict(
            include_bytes!("../../../vendor/strongs/strongs-greek.zip"),
            "strongs-greek.json",
        )
    })
}

fn dict_hebreu() -> &'static DictMap {
    static DICT: OnceLock<DictMap> = OnceLock::new();
    DICT.get_or_init(|| {
        charger_dict(
            include_bytes!("../../../vendor/strongs/strongs-hebrew.zip"),
            "strongs-hebrew.json",
        )
    })
}

fn charger_table_strongs(archive: &'static [u8], entree: &str) -> TableStrongs {
    let brut = lire_zip(archive, entree);
    let mut table: TableStrongs = HashMap::new();
    for ligne in brut.split(|b| *b == b'\n') {
        if ligne.is_empty() {
            continue;
        }
        let ch: ChapitreStrong =
            serde_json::from_slice(ligne).expect("ligne JSONL Strong's valide");
        let mut versets = HashMap::with_capacity(ch.versets.len());
        for (num, toks) in ch.versets {
            let mots = toks
                .into_iter()
                .map(|(texte, code, morphologie, glose)| MotStrong {
                    texte,
                    code,
                    morphologie,
                    glose,
                })
                .collect();
            versets.insert(num, mots);
        }
        table.insert((ch.livre, ch.chapitre), versets);
    }
    table
}

fn table_gnt() -> &'static TableStrongs {
    static T: OnceLock<TableStrongs> = OnceLock::new();
    T.get_or_init(|| {
        charger_table_strongs(
            include_bytes!("../../../vendor/bible-orig/GNT.zip"),
            "GNT-strongs.jsonl",
        )
    })
}

fn table_wlc() -> &'static TableStrongs {
    static T: OnceLock<TableStrongs> = OnceLock::new();
    T.get_or_init(|| {
        charger_table_strongs(
            include_bytes!("../../../vendor/bible-orig/WLC.zip"),
            "WLC-strongs.jsonl",
        )
    })
}

/// Normalise une saisie en code Strong's canonique (`"g0025"` → `"G25"`, `"H0430G"` → `"H430"`).
pub fn normaliser_code(saisie: &str) -> Option<String> {
    let s = saisie.trim().to_ascii_uppercase();
    let s = s.strip_prefix('#').unwrap_or(&s);
    let mut chars = s.chars();
    let prefixe = chars.next()?;
    if prefixe != 'G' && prefixe != 'H' {
        return None;
    }
    let digits: String = chars.take_while(|c| c.is_ascii_digit()).collect();
    let num: u32 = digits.parse().ok()?;
    if num == 0 {
        return None;
    }
    Some(format!("{prefixe}{num}"))
}

/// Retourne l'entrée du dictionnaire Strong's pour `code` (`G25`, `H7225`, etc.).
pub fn entree_dictionnaire(code: &str) -> Option<EntreeStrong> {
    let norm = normaliser_code(code)?;
    if norm.starts_with('G') {
        dict_grec().get(&norm).cloned()
    } else {
        dict_hebreu().get(&norm).cloned()
    }
}

/// Recherche dans les dictionnaires Strong's grec et hébreu par code, lemme,
/// translittération ou mot-clé de définition.
pub fn rechercher_dictionnaire(requete: &str, max: usize) -> Vec<EntreeStrong> {
    let q = requete.trim();
    if q.is_empty() {
        return Vec::new();
    }

    if let Some(norm) = normaliser_code(q)
        && let Some(e) = entree_dictionnaire(&norm)
    {
        return vec![e];
    }

    let q_low = q.to_lowercase();
    let mut resultats = Vec::new();

    // Prioriser les correspondances exactes/préfixes sur le lemme ou la translittération.
    for dict in [dict_grec(), dict_hebreu()] {
        for entry in dict.values() {
            if entry.lemma.to_lowercase().contains(&q_low)
                || entry.transliteration.to_lowercase().contains(&q_low)
                || entry.definition.to_lowercase().contains(&q_low)
                || entry.usage.to_lowercase().contains(&q_low)
            {
                resultats.push(entry.clone());
            }
        }
    }

    resultats.sort_by(|a, b| {
        let score = |e: &EntreeStrong| -> u8 {
            if e.transliteration.eq_ignore_ascii_case(q) || e.lemma == q {
                0
            } else if e.transliteration.to_lowercase().starts_with(&q_low)
                || e.lemma.to_lowercase().starts_with(&q_low)
            {
                1
            } else if e.usage.to_lowercase().contains(&q_low) {
                2
            } else {
                3
            }
        };
        score(a).cmp(&score(b)).then_with(|| a.code.cmp(&b.code))
    });
    resultats.truncate(max);
    resultats
}

/// Retourne les mots annotés Strong's d'un verset donné.
/// Pour `Gnt` ou `Wlc`, lit directement la traduction demandée ; pour une
/// traduction moderne, sélectionne automatiquement `Gnt` (NT) ou `Wlc` (AT).
pub fn mots_du_verset(
    traduction: Traduction,
    osis: &str,
    chapitre: u32,
    verset: u32,
) -> Vec<MotStrong> {
    let table = match traduction {
        Traduction::Gnt => table_gnt(),
        Traduction::Wlc => table_wlc(),
        _ => {
            if let Some(m) = table_gnt()
                .get(&(osis.to_string(), chapitre))
                .and_then(|c| c.get(&verset))
            {
                return m.clone();
            }
            table_wlc()
        }
    };
    table
        .get(&(osis.to_string(), chapitre))
        .and_then(|c| c.get(&verset))
        .cloned()
        .unwrap_or_default()
}

/// Compte et retourne les occurrences d'un code Strong's dans le texte original
/// (`G*` dans le NT grec, `H*` dans l'AT hébreu), avec filtre optionnel par livre
/// et répartition complète par livre.
#[cfg(test)]
pub fn trouver_occurrences(code: &str, max: usize) -> (usize, Vec<OccurrenceStrong>) {
    let (total, occ, _) = analyser_occurrences(code, None, max);
    (total, occ)
}

/// Analyse complète d'un code Strong's (style STEP Bible / levangile.com) :
/// total des occurrences, liste (éventuellement filtrée par livre) et
/// répartition décroissante par livre `(osis, nom_fr, nb)`.
pub fn analyser_occurrences(
    code: &str,
    filtre_livre: Option<&str>,
    max: usize,
) -> (usize, Vec<OccurrenceStrong>, Vec<(String, String, usize)>) {
    let Some(norm) = normaliser_code(code) else {
        return (0, Vec::new(), Vec::new());
    };
    let table = if norm.starts_with('G') {
        table_gnt()
    } else {
        table_wlc()
    };

    let mut cles: Vec<&(String, u32)> = table.keys().collect();
    cles.sort_by(|a, b| {
        rang_livre(&a.0)
            .cmp(&rang_livre(&b.0))
            .then_with(|| a.1.cmp(&b.1))
    });

    let mut total = 0usize;
    let mut par_livre: HashMap<String, usize> = HashMap::new();
    let mut resultats = Vec::new();
    for cle in cles {
        let Some(versets) = table.get(cle) else {
            continue;
        };
        let mut nums: Vec<u32> = versets.keys().copied().collect();
        nums.sort_unstable();
        for num in nums {
            let Some(mots) = versets.get(&num) else {
                continue;
            };
            for m in mots {
                if m.code == norm {
                    total += 1;
                    *par_livre.entry(cle.0.clone()).or_insert(0) += 1;
                    if filtre_livre.is_some_and(|f| f != cle.0) {
                        continue;
                    }
                    if resultats.len() < max {
                        let contexte = mots
                            .iter()
                            .map(|tok| tok.texte.as_str())
                            .collect::<Vec<_>>()
                            .join(" ");
                        let livre_nom = nom_du_livre(
                            &cle.0,
                            crate::langage::references::FormeLivre::FrancaiseLongue,
                        );
                        resultats.push(OccurrenceStrong {
                            livre_osis: cle.0.clone(),
                            livre_nom,
                            chapitre: cle.1,
                            verset: num,
                            mot: m.texte.clone(),
                            morphologie: m.morphologie.clone(),
                            contexte,
                        });
                    }
                }
            }
        }
    }

    let mut distribution: Vec<(String, String, usize)> = par_livre
        .into_iter()
        .map(|(osis, nb)| {
            let nom = nom_du_livre(
                &osis,
                crate::langage::references::FormeLivre::FrancaiseCourte,
            );
            (osis, nom, nb)
        })
        .collect();
    distribution.sort_by_key(|a| rang_livre(&a.0));

    (total, resultats, distribution)
}

/// Extrait les codes Strong's (`G####` / `H####`) cités dans une définition ou
/// une étymologie, afin de naviguer de racine en racine en un clic.
pub fn extraire_codes_lies(entree: &EntreeStrong) -> Vec<String> {
    let source = format!("{} {}", entree.derivation, entree.definition);
    let mut codes = Vec::new();
    let bytes = source.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        if (b == b'G' || b == b'H')
            && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric())
            && i + 1 < bytes.len()
            && bytes[i + 1].is_ascii_digit()
        {
            let debut = i;
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            if let Some(norm) = normaliser_code(&source[debut..i])
                && norm != entree.code
                && !codes.contains(&norm)
                && entree_dictionnaire(&norm).is_some()
            {
                codes.push(norm);
                if codes.len() >= 8 {
                    break;
                }
            }
        } else {
            i += 1;
        }
    }
    codes
}

/// Formate une fiche Strong's concise prête à être insérée dans l'éditeur.
pub fn formater_insertion_strong(entree: &EntreeStrong, morphologie: Option<&str>) -> String {
    let mut out = format!("{} ({}", entree.lemma, entree.code);
    if !entree.transliteration.is_empty() {
        out.push_str(&format!(", *{}*", entree.transliteration));
    }
    out.push(')');
    if let Some(m) = morphologie {
        let lisible = libelle_morphologie(m);
        if !lisible.is_empty() {
            out.push_str(&format!(" [{lisible}]"));
        }
    }
    let desc = if !entree.definition.is_empty() {
        entree.definition.as_str()
    } else {
        entree.usage.as_str()
    };
    if !desc.is_empty() {
        out.push_str(&format!(" : {desc}"));
    }
    out
}

pub fn rang_livre(osis: &str) -> usize {
    const ORDRE: &[&str] = &[
        "Gen", "Exod", "Lev", "Num", "Deut", "Josh", "Judg", "Ruth", "1Sam", "2Sam", "1Kgs",
        "2Kgs", "1Chr", "2Chr", "Ezra", "Neh", "Esth", "Job", "Ps", "Prov", "Eccl", "Song", "Isa",
        "Jer", "Lam", "Ezek", "Dan", "Hos", "Joel", "Amos", "Obad", "Jonah", "Mic", "Nah", "Hab",
        "Zeph", "Hag", "Zech", "Mal", "Matt", "Mark", "Luke", "John", "Acts", "Rom", "1Cor",
        "2Cor", "Gal", "Eph", "Phil", "Col", "1Thess", "2Thess", "1Tim", "2Tim", "Titus", "Phlm",
        "Heb", "Jas", "1Pet", "2Pet", "1John", "2John", "3John", "Jude", "Rev",
    ];
    ORDRE.iter().position(|o| *o == osis).unwrap_or(99)
}

/// Décode en français lisible les principaux codes morphologiques grecs (TAGNT)
/// et hébreux (TAHOT).
pub fn libelle_morphologie(code: &str) -> String {
    let propre = code.trim();
    if propre.is_empty() {
        return String::new();
    }
    // Codes grecs (ex. N-NSF, V-AAI-3S, A-GSM, R-DSF)
    if let Some((pos, reste)) = propre.split_once('-') {
        let cat = match pos {
            "N" => "Nom",
            "V" => "Verbe",
            "A" => "Adjectif",
            "R" => "Pronom relatif",
            "D" => "Pronom démonstratif",
            "P" => "Pronom personnel",
            "T" => "Article",
            "C" => "Conjonction",
            "PREP" => "Préposition",
            "ADV" => "Adverbe",
            "PRT" => "Particule",
            "INJ" => "Interjection",
            _ => return propre.to_string(),
        };
        if pos == "V" {
            let mut parties = vec![cat.to_string()];
            let mut chars = reste.chars();
            if let Some(t) = chars.next() {
                parties.push(
                    match t {
                        'P' => "présent",
                        'I' => "imparfait",
                        'F' => "futur",
                        'A' => "aoriste",
                        'R' => "parfait",
                        'L' => "plus-que-parfait",
                        _ => "",
                    }
                    .to_string(),
                );
            }
            if let Some(v) = chars.next() {
                parties.push(
                    match v {
                        'A' => "actif",
                        'M' => "moyen",
                        'P' => "passif",
                        'E' | 'D' => "moyen/passif",
                        _ => "",
                    }
                    .to_string(),
                );
            }
            if let Some(m) = chars.next() {
                parties.push(
                    match m {
                        'I' => "indicatif",
                        'S' => "subjonctif",
                        'O' => "optatif",
                        'M' => "impératif",
                        'N' => "infinitif",
                        'P' => "participe",
                        _ => "",
                    }
                    .to_string(),
                );
            }
            return parties
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" · ");
        }
        return format!("{cat} ({reste})");
    }

    // Codes hébreux TAHOT (ex. HNcmpa, HVqp3ms)
    if let Some(h) = propre.strip_prefix('H') {
        let mut chars = h.chars();
        return match chars.next() {
            Some('V') => "Verbe (hébreu)".to_string(),
            Some('N') => "Nom (hébreu)".to_string(),
            Some('A') => "Adjectif (hébreu)".to_string(),
            Some('P') => "Pronom (hébreu)".to_string(),
            Some('R') => "Préposition (hébreu)".to_string(),
            Some('C') => "Conjonction (hébreu)".to_string(),
            Some('D') => "Adverbe (hébreu)".to_string(),
            Some('T') => "Particule (hébreu)".to_string(),
            _ => propre.to_string(),
        };
    }

    propre.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalise_les_codes_strongs() {
        assert_eq!(normaliser_code("g0976").as_deref(), Some("G976"));
        assert_eq!(normaliser_code("G25").as_deref(), Some("G25"));
        assert_eq!(normaliser_code("H0430G").as_deref(), Some("H430"));
        assert_eq!(normaliser_code("  #h7225 ").as_deref(), Some("H7225"));
        assert_eq!(normaliser_code("abc"), None);
    }

    #[test]
    fn lit_les_dictionnaires_grec_et_hebreu() {
        let logos = entree_dictionnaire("G3056").expect("G3056 λόγος");
        assert!(logos.lemma.contains("λόγος"));
        assert!(logos.est_grec());

        let bereshit = entree_dictionnaire("H7225").expect("H7225 רֵאשִׁית");
        assert!(!bereshit.est_grec());
        assert!(!bereshit.definition.is_empty());

        let hits = rechercher_dictionnaire("agap", 10);
        assert!(hits.iter().any(|e| e.code == "G25" || e.code == "G26"));
    }

    #[test]
    fn lit_les_mots_strongs_et_les_occurrences() {
        let jn1 = mots_du_verset(Traduction::Gnt, "John", 1, 1);
        assert!(jn1.iter().any(|m| m.code == "G3056"), "λόγος dans Jn 1:1");

        let gn1 = mots_du_verset(Traduction::Wlc, "Gen", 1, 1);
        assert!(gn1.iter().any(|m| m.code == "H7225"), "בְּרֵאשִׁית dans Gn 1:1");

        let (total_g, occ_g) = trouver_occurrences("G3056", 5);
        assert!(
            total_g > 200,
            "λόγος apparaît >200 fois dans le NT grec (trouvé {total_g})"
        );
        assert_eq!(occ_g.len(), 5);

        let (total_h, occ_h) = trouver_occurrences("H7225", 5);
        assert!(
            total_h >= 40,
            "רֵאשִׁית apparaît >=40 fois dans l'AT hébreu (trouvé {total_h})"
        );
        assert_eq!(occ_h.len(), 5);
    }

    #[test]
    fn decode_la_morphologie() {
        assert_eq!(
            libelle_morphologie("V-AAI-3S"),
            "Verbe · aoriste · actif · indicatif"
        );
        assert_eq!(libelle_morphologie("N-NSF"), "Nom (NSF)");
        assert_eq!(libelle_morphologie("HVqp3ms"), "Verbe (hébreu)");
    }

    #[test]
    fn repartition_liens_croises_et_insertion_strong() {
        let (total, occ_jn, dist) = analyser_occurrences("G3056", Some("John"), 100);
        assert!(total > 200);
        assert!(!occ_jn.is_empty());
        assert!(occ_jn.iter().all(|o| o.livre_osis == "John"));
        assert!(!dist.is_empty());

        let logos = entree_dictionnaire("G3056").expect("G3056");
        let lies = extraire_codes_lies(&logos);
        assert!(
            lies.contains(&"G3004".to_string()),
            "G3056 renvoie vers G3004 : {lies:?}"
        );

        let fiche = formater_insertion_strong(&logos, Some("N-NSM"));
        assert!(fiche.contains("G3056") && fiche.contains("Nom (NSM)"));
    }
}
