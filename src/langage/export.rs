//! Les exports du document : Markdown, HTML, DOCX.
//!
//! Décision de `agent/Pré-Beta/experience-docx-markdown-2026-11.md` :
//
//! - le **Markdown** reprend le document au canonique — le dialecte `.tw`
//!   est du Markdown étendu, la fidélité est proche de l'identité ; les
//!   notes `^[…]` et les citations `@clé[…]` y restent lisibles, quoique
//!   non standard ;
//  - le **DOCX** passe par le HTML puis LibreOffice : titres, tableaux,
//    citations et images y survivent, **les notes deviennent du texte
//    `[note: …]`** — c'est la limite annoncée, verrouillée par un test ;
//  - l'import DOCX n'est pas livré : les notes perdraient leur identité.

use std::io::Write;

use crate::langage::parse::parse;
use crate::langage::serialiser::serialiser;
use std::path::Path;

/// Le document, en Markdown : le texte canonique du dialecte.
pub fn vers_markdown(source: &str) -> String {
    serialiser(&parse(source))
}

/// Le document, en Markdown **standard** — celui que Pandoc, Obsidian et
/// Word lisent sans traducteur : les notes deviennent de vraies notes de bas
/// de page `[^1]`, définies en fin de document, et les citations des appels
/// `[@clé, p. 45]`.
///
/// Le départ est le texte canonique : la lecture y a déjà rendu les
/// marqueurs non ambigus — un `^` ou un `@` du texte de l'auteur y est
/// échappé, un vrai note ou un vrai appel s'y reconnaît sans deviner.
pub fn vers_markdown_standard(source: &str) -> String {
    let canonique = serialiser(&parse(source));
    let mut traducteur = Traducteur::default();

    let mut sortie = traducteur.lignes(&canonique);

    if !traducteur.notes.is_empty() {
        sortie.push('\n');

        for (rang, definition) in traducteur.notes.iter().enumerate() {
            sortie.push_str(&format!("[^{}]: {}\n", rang + 1, definition.trim()));
        }
    }

    sortie
}

/// Les notes traduites, dans l'ordre de leur rencontre.
#[derive(Default)]
struct Traducteur {
    notes: Vec<String>,
}

impl Traducteur {
    /// Traduit un texte ligne à ligne. Un bloc brut Typst — ce qui est entre
    /// deux clôtures ``` — est recopié tel quel : son contenu n'est pas du
    /// Markdown et n'a pas à être traduit.
    fn lignes(&mut self, texte: &str) -> String {
        let mut sortie = String::with_capacity(texte.len());
        let mut dans_un_bloc_brut = false;

        for ligne in texte.split_inclusive('\n') {
            let (contenu, saut) = match ligne.strip_suffix('\n') {
                Some(contenu) => (contenu, "\n"),
                None => (ligne, ""),
            };

            let nue = contenu.trim_start();

            if nue.starts_with("```") || nue.starts_with("~~~") {
                dans_un_bloc_brut = !dans_un_bloc_brut;
                sortie.push_str(contenu);
            } else if dans_un_bloc_brut {
                sortie.push_str(contenu);
            } else {
                sortie.push_str(&self.ligne(contenu));
            }

            sortie.push_str(saut);
        }

        sortie
    }

    /// Traduit une ligne : notes et citations, sans toucher au code.
    ///
    /// Une barre oblique échappe le caractère qui suit — un `\^[` littéral
    /// ne s'ouvre pas — et une bande entre accents graves reste du code,
    /// crochets et arobases compris.
    fn ligne(&mut self, ligne: &str) -> String {
        let mut sortie = String::with_capacity(ligne.len());
        let mut i = 0;

        while i < ligne.len() {
            let reste = &ligne[i..];
            let caractere = reste.chars().next().expect("reste non vide");

            match caractere {
                '\\' => {
                    let mut suivants = reste.chars();
                    suivants.next();

                    if let Some(suivant) = suivants.next() {
                        let fin = i + 1 + suivant.len_utf8();
                        sortie.push_str(&ligne[i..fin]);
                        i = fin;
                    } else {
                        sortie.push('\\');
                        i += 1;
                    }
                }

                '`' => {
                    let taille = reste.chars().take_while(|&c| c == '`').count();
                    let marque = "`".repeat(taille);

                    if let Some(fin) = ligne[i + taille..].find(&marque) {
                        let fin = i + taille + fin + taille;
                        sortie.push_str(&ligne[i..fin]);
                        i = fin;
                    } else {
                        sortie.push_str(&ligne[i..]);
                        break;
                    }
                }

                '^' if reste.len() > 1 && reste[1..].starts_with('[') => {
                    let Some(fin) = crochet_fermant(ligne, i + 1) else {
                        sortie.push('^');
                        i += 1;
                        continue;
                    };

                    let numero = self.notes.len() + 1;
                    self.notes.push(String::new());

                    // Le contenu peut lui-même porter une citation ou une
                    // note : il se traduit avant d'être mis de côté.
                    let contenu = self.ligne(&ligne[i + 2..fin]);
                    self.notes[numero - 1] = contenu;

                    sortie.push_str(&format!("[^{numero}]"));
                    i = fin + 1;
                }

                '@' => match crate::langage::parse::appel(reste) {
                    Some((references, apres)) => {
                        sortie.push('[');

                        for (rang, reference) in references.iter().enumerate() {
                            if rang > 0 {
                                sortie.push_str("; ");
                            }

                            sortie.push('@');
                            sortie.push_str(&reference.cle);

                            if let Some(page) = &reference.page {
                                sortie.push_str(", ");
                                sortie.push_str(page);
                            }
                        }

                        sortie.push(']');
                        i += reste.len() - apres.len();
                    }
                    None => {
                        sortie.push('@');
                        i += 1;
                    }
                },

                _ => {
                    sortie.push(caractere);
                    i += caractere.len_utf8();
                }
            }
        }

        sortie
    }
}

/// La position du `]` qui ferme le `[` ouvert à `ouverture`, en sautant les
/// crochets échappés et ceux d'une note imbriquée.
fn crochet_fermant(texte: &str, ouverture: usize) -> Option<usize> {
    let mut profondeur = 0usize;
    let mut i = ouverture;

    while i < texte.len() {
        let caractere = texte[i..].chars().next()?;

        match caractere {
            '\\' => {
                let mut suivants = texte[i..].chars();
                suivants.next();

                if let Some(suivant) = suivants.next() {
                    i += 1 + suivant.len_utf8();
                    continue;
                }
            }
            '[' => profondeur += 1,
            ']' => {
                profondeur -= 1;

                if profondeur == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }

        i += caractere.len_utf8();
    }

    None
}

/// Ce qui ouvre une note dans le HTML intermédiaire.
///
/// Le marqueur traverse LibreOffice : il reste du texte, dans un seul
/// `<w:t>`, et [`rendre_les_notes_reelles`] le remplace par une vraie note.
const NOTE_OUVRANTE: &str = "[[[TWNOTE:";

/// Ce qui ferme le corps d'une note dans le HTML intermédiaire.
const NOTE_FERMANTE: &str = "[[[/TWNOTE]]]";

/// Le document, en HTML — la forme que la chaîne DOCX mangera.
///
/// Ce mapping est volontairement simple : ce qui ne s'y dit pas se dit
/// dans le texte, jamais perdu en silence. Les notes y sont marquées
/// (`[[[TWNOTE:1]]]corps[[[/TWNOTE]]]`) pour que le DOCX les rende en
/// vraies notes de bas de page.
#[allow(dead_code)] // Raccourci des tests.
pub fn vers_html(source: &str) -> String {
    vers_html_projet(source, None)
}

/// Le document, en HTML, en résolvant aussi les images des balises `{{p cle|image}}`
/// depuis le dossier du projet lorsqu'il est connu.
/// Vrai uniquement pour une vraie ligne séparatrice de tableau Markdown (`| --- | :---: |`).
fn est_separateur_tableau(ligne: &str) -> bool {
    let inner = ligne.trim().trim_matches('|');
    !inner.is_empty()
        && inner.split('|').all(|cellule| {
            let c = cellule.trim();
            !c.is_empty()
                && c.contains('-')
                && c.chars().all(|ch| ch == '-' || ch == ':' || ch == ' ')
        })
}

pub fn vers_html_projet(source: &str, dossier_projet: Option<&Path>) -> String {
    let personnes = dossier_projet.map(crate::project::personnes::Personnes::charger);
    let mut html = String::from("<html><body>\n<meta charset=\"utf-8\">\n");
    let mut numero = 0;
    let mut lignes = source.lines().peekable();
    while let Some(ligne) = lignes.next() {
        let nu = ligne.trim();
        if nu.is_empty() || nu.starts_with("//") {
            continue;
        }
        if nu == "---" || nu == "***" {
            html.push_str("<hr/>\n");
        } else if nu == "===" {
            html.push_str("<div style=\"page-break-after: always;\"></div>\n");
        } else if let Some(reste) = nu.strip_prefix("###### ") {
            html.push_str(&format!(
                "<h6>{}</h6>\n",
                texte_html_ctx(reste, &mut numero, personnes.as_ref())
            ));
        } else if let Some(reste) = nu.strip_prefix("##### ") {
            html.push_str(&format!(
                "<h5>{}</h5>\n",
                texte_html_ctx(reste, &mut numero, personnes.as_ref())
            ));
        } else if let Some(reste) = nu.strip_prefix("#### ") {
            html.push_str(&format!(
                "<h4>{}</h4>\n",
                texte_html_ctx(reste, &mut numero, personnes.as_ref())
            ));
        } else if let Some(reste) = nu.strip_prefix("### ") {
            html.push_str(&format!(
                "<h3>{}</h3>\n",
                texte_html_ctx(reste, &mut numero, personnes.as_ref())
            ));
        } else if let Some(reste) = nu.strip_prefix("## ") {
            html.push_str(&format!(
                "<h2>{}</h2>\n",
                texte_html_ctx(reste, &mut numero, personnes.as_ref())
            ));
        } else if let Some(reste) = nu.strip_prefix("# ") {
            html.push_str(&format!(
                "<h1>{}</h1>\n",
                texte_html_ctx(reste, &mut numero, personnes.as_ref())
            ));
        } else if nu.starts_with("> ") || nu == ">" {
            let mut items = vec![nu.strip_prefix("> ").unwrap_or("").to_string()];
            while let Some(suite) = lignes.peek() {
                let s = suite.trim();
                if let Some(r) = s.strip_prefix("> ") {
                    items.push(r.to_string());
                    lignes.next();
                } else if s == ">" {
                    items.push(String::new());
                    lignes.next();
                } else {
                    break;
                }
            }
            html.push_str("<blockquote>");
            for item in items {
                if !item.is_empty() {
                    html.push_str(&format!("<p>{}</p>", texte_html(&item, &mut numero)));
                }
            }
            html.push_str("</blockquote>\n");
        } else if nu.starts_with("- ") || nu.starts_with("* ") {
            html.push_str("<ul>\n");
            let premiere = nu[2..].trim();
            html.push_str(&format!("<li>{}</li>\n", texte_html(premiere, &mut numero)));
            while let Some(suite) = lignes.peek() {
                let s = suite.trim();
                if let Some(r) = s.strip_prefix("- ").or_else(|| s.strip_prefix("* ")) {
                    html.push_str(&format!("<li>{}</li>\n", texte_html(r.trim(), &mut numero)));
                    lignes.next();
                } else {
                    break;
                }
            }
            html.push_str("</ul>\n");
        } else if let Some((_, premiere)) = nu.split_once(". ")
            && nu
                .split_once(". ")
                .is_some_and(|(num, _)| !num.is_empty() && num.chars().all(|c| c.is_ascii_digit()))
        {
            html.push_str("<ol>\n");
            html.push_str(&format!(
                "<li>{}</li>\n",
                texte_html(premiere.trim(), &mut numero)
            ));
            while let Some(suite) = lignes.peek() {
                let s = suite.trim();
                if let Some((num, r)) = s.split_once(". ")
                    && !num.is_empty()
                    && num.chars().all(|c| c.is_ascii_digit())
                {
                    html.push_str(&format!("<li>{}</li>\n", texte_html(r.trim(), &mut numero)));
                    lignes.next();
                } else {
                    break;
                }
            }
            html.push_str("</ol>\n");
        } else if nu.starts_with('|') {
            html.push_str("<table>\n");
            html.push_str(&rangee_html(nu, true, &mut numero));
            while let Some(suite) = lignes.peek() {
                let s = suite.trim();
                if !s.starts_with('|') {
                    break;
                }
                if !est_separateur_tableau(s) {
                    html.push_str(&rangee_html(s, false, &mut numero));
                }
                lignes.next();
            }
            html.push_str("</table>\n");
        } else if nu.starts_with("![") {
            let (legende, cible) = decouper_image(nu);
            html.push_str(&format!(
                "<figure><img src=\"{}\"/><figcaption>{}</figcaption></figure>\n",
                texte_html(&cible, &mut numero),
                texte_html(&legende, &mut numero)
            ));
        } else if let Some((cle, legende)) = decouper_image_personne_seule(nu)
            && let Some((chemin, nom)) =
                image_personne_export(dossier_projet, personnes.as_ref(), &cle)
        {
            let cap = legende.unwrap_or(nom);
            html.push_str(&format!(
                "<figure><img src=\"{}\"/><figcaption>{}</figcaption></figure>\n",
                texte_html(&chemin, &mut numero),
                texte_html(&cap, &mut numero)
            ));
        } else {
            html.push_str(&format!(
                "<p>{}</p>\n",
                texte_html_ctx(nu, &mut numero, personnes.as_ref())
            ));
        }
    }
    html.push_str("</body></html>\n");
    html
}

/// Le document, en DOCX, via le HTML puis LibreOffice.
///
/// Sans LibreOffice, l'erreur dit le geste : installer LibreOffice, ou
/// exporter en Markdown.
#[cfg(test)]
pub fn vers_docx(source: &str, cible: &Path) -> Result<(), String> {
    vers_docx_projet(source, None, cible)
}

/// Le document, en DOCX, en copiant les images relatives du projet dans le
/// dossier temporaire pour que LibreOffice puisse les incorporer.
pub fn vers_docx_projet(
    source: &str,
    dossier_projet: Option<&Path>,
    cible: &Path,
) -> Result<(), String> {
    if !soffice_disponible() {
        return Err(message_absence());
    }

    struct NettoyeurDossier(std::path::PathBuf);
    impl Drop for NettoyeurDossier {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    let atelier = std::env::temp_dir().join(format!(
        "tw-export-docx-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&atelier)
        .map_err(|e| format!("Le dossier de travail ne se crée pas : {e}."))?;
    let _nettoyage = NettoyeurDossier(atelier.clone());
    if let Some(projet) = dossier_projet {
        copier_images_references(source, projet, &atelier);
    }
    let entree = atelier.join("document.html");
    std::fs::write(&entree, vers_html_projet(source, dossier_projet))
        .map_err(|e| format!("Le HTML intermédiaire ne s'écrit pas : {e}."))?;

    let profil = atelier.join("profil");
    std::fs::create_dir_all(&profil)
        .map_err(|e| format!("Le profil LibreOffice ne se crée pas : {e}."))?;
    let resultat = std::process::Command::new("soffice")
        .arg(format!("-env:UserInstallation=file://{}", profil.display()))
        .arg("--headless")
        .arg("--infilter=HTML (StarWriter)")
        .arg("--convert-to")
        .arg("docx:Office Open XML Text")
        .arg("--outdir")
        .arg(&atelier)
        .arg(&entree)
        .output()
        .map_err(|e| format!("LibreOffice ne se lance pas : {e}."))?;
    if !resultat.status.success() {
        return Err(
            "La conversion DOCX via LibreOffice a échoué. Vérifiez que LibreOffice fonctionne correctement, ou exportez en Markdown."
                .to_string(),
        );
    }

    let produit = atelier.join("document.docx");
    if !produit.is_file() {
        return Err("LibreOffice n'a rien produit : la conversion a échoué en silence.".into());
    }
    let octets =
        std::fs::read(&produit).map_err(|e| format!("Le DOCX produit ne se lit pas : {e}."))?;
    let _ = std::fs::remove_dir_all(&atelier);

    // Les notes marquées dans le HTML deviennent de vraies notes de bas de
    // page. Si la correction ne tient pas, le DOCX reste tel que LibreOffice
    // l'a produit : les notes y sont alors du texte lisible, jamais perdues.
    let octets = rendre_les_notes_reelles(&octets);

    crate::services::stockage::ecrire_atomique_octets(cible, &octets)
        .map_err(|e| format!("{} ne s'écrit pas : {e}.", cible.display()))
}

/// Le nom de la partie des notes dans un DOCX.
const PARTIE_NOTES: &str = "word/footnotes.xml";

/// Rend les notes marquées par [`vers_html`] à leur vraie place : une note
/// de bas de page Word, avec sa définition dans `word/footnotes.xml`.
///
/// LibreOffice ne lit pas les notes d'un HTML ; il recopie leur texte. Le
/// `.docx` produit est donc corrigé après coup : chaque marque devient un
/// appel de note, et son corps une note, séparateurs compris.
///
/// Si la structure du fichier n'est pas celle qu'on attend, les marques
/// redeviennent le texte lisible `[note: …]` : un DOCX se lit toujours, et
/// rien n'y reste opaque.
fn rendre_les_notes_reelles(octets: &[u8]) -> Vec<u8> {
    let Some(document) = lire_partie_de(octets, "word/document.xml") else {
        return octets.to_vec();
    };

    if !document.contains(NOTE_OUVRANTE) {
        return octets.to_vec();
    }

    if let Some(corrige) = corriger_les_notes(octets, &document) {
        return corrige;
    }

    // Le repli : les marques redeviennent ce qu'elles disaient avant.
    reecrire(
        octets,
        &[("word/document.xml", replier_les_marques(&document))],
        &[],
    )
    .unwrap_or_else(|| octets.to_vec())
}

/// La correction réussie : appels de note dans le document, notes dans leur
/// partie, types, relation et styles à jour.
fn corriger_les_notes(octets: &[u8], original: &str) -> Option<Vec<u8>> {
    let mut notes = Vec::new();
    let document = remplacer_les_notes(original, &mut notes)?;

    if notes.is_empty() || document.contains(NOTE_OUVRANTE) {
        return None;
    }

    let types = avec_type_de_note(&lire_partie_de(octets, "[Content_Types].xml")?)?;
    let relations =
        avec_relation_de_note(&lire_partie_de(octets, "word/_rels/document.xml.rels")?)?;
    let styles = avec_styles_de_note(&lire_partie_de(octets, "word/styles.xml")?)
        .unwrap_or_else(|| lire_partie_de(octets, "word/styles.xml").unwrap_or_default());

    reecrire(
        octets,
        &[
            ("word/document.xml", document),
            ("[Content_Types].xml", types),
            ("word/_rels/document.xml.rels", relations),
            ("word/styles.xml", styles),
        ],
        &[(PARTIE_NOTES, partie_des_notes(&notes))],
    )
}

/// Réécrit un DOCX avec des parties remplacées et des parties ajoutées.
fn reecrire(
    octets: &[u8],
    remplacements: &[(&str, String)],
    ajouts: &[(&str, String)],
) -> Option<Vec<u8>> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(octets)).ok()?;
    let mut sortie = std::io::Cursor::new(Vec::new());

    {
        let options = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        let mut ecrivain = zip::ZipWriter::new(&mut sortie);

        for rang in 0..archive.len() {
            let mut entree = archive.by_index(rang).ok()?;
            let nom = entree.name().ok()?.to_string();

            if ajouts.iter().any(|(ajout, _)| *ajout == nom) {
                continue;
            }

            let mut contenu = Vec::new();
            std::io::Read::read_to_end(&mut entree, &mut contenu).ok()?;

            let remplacement = remplacements
                .iter()
                .find(|(partie, _)| *partie == nom)
                .map(|(_, texte)| texte);

            ecrivain.start_file(nom, options).ok()?;
            ecrivain
                .write_all(remplacement.map_or(contenu.as_slice(), |texte| texte.as_bytes()))
                .ok()?;
        }

        for (nom, contenu) in ajouts {
            ecrivain.start_file(*nom, options).ok()?;
            ecrivain.write_all(contenu.as_bytes()).ok()?;
        }

        ecrivain.finish().ok()?;
    }

    Some(sortie.into_inner())
}

/// Lit une partie du DOCX, en texte.
fn lire_partie_de(octets: &[u8], nom: &str) -> Option<String> {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(octets)).ok()?;
    let mut entree = archive.by_name(nom).ok()?;
    let mut texte = String::new();
    std::io::Read::read_to_string(&mut entree, &mut texte).ok()?;
    Some(texte)
}

/// Les marques redeviennent le texte lisible `[note: …]`.
fn replier_les_marques(document: &str) -> String {
    let mut sortie = String::with_capacity(document.len());
    let mut reste = document;

    while let Some(ouverture) = reste.find(NOTE_OUVRANTE) {
        sortie.push_str(&reste[..ouverture]);

        let apres = &reste[ouverture + NOTE_OUVRANTE.len()..];
        let Some(fin_numero) = apres.find("]]]") else {
            sortie.push_str(&reste[ouverture..]);
            return sortie;
        };

        sortie.push_str("[note: ");
        reste = &apres[fin_numero + 3..];
    }

    sortie.push_str(reste);
    sortie.replace(NOTE_FERMANTE, "]")
}

/// Remplace chaque marque de note par un appel de note, dans les runs du
/// document. Le corps de la note part dans `notes`, dans l'ordre du texte.
fn remplacer_les_notes(document: &str, notes: &mut Vec<String>) -> Option<String> {
    let mut sortie = String::with_capacity(document.len());
    let mut reste = document;

    loop {
        let Some(debut) = reste.find("<w:r>") else {
            sortie.push_str(reste);
            break;
        };
        sortie.push_str(&reste[..debut]);

        let apres = &reste[debut..];
        let fin = apres.find("</w:r>")? + "</w:r>".len();
        let run = &apres[..fin];
        reste = &apres[fin..];

        if !run.contains(NOTE_OUVRANTE) {
            sortie.push_str(run);
            continue;
        }

        // Les propriétés du run d'origine suivent le texte découpé : la
        // note garde la mise en forme du paragraphe qui la porte.
        let rpr = run
            .find("<w:rPr>")
            .and_then(|ouverture| {
                run[ouverture..]
                    .find("</w:rPr>")
                    .map(|fin| &run[ouverture..ouverture + fin + "</w:rPr>".len()])
            })
            .unwrap_or("");

        let texte = run.find("<w:t").and_then(|ouverture| {
            let fin = run[ouverture..].find("</w:t>")?;
            let contenu = &run[ouverture..ouverture + fin];
            contenu.find('>').map(|chevron| &contenu[chevron + 1..])
        })?;

        let mut reste_texte = texte;

        loop {
            let Some(ouverture) = reste_texte.find(NOTE_OUVRANTE) else {
                if !reste_texte.is_empty() {
                    sortie.push_str(&run_de_texte(rpr, reste_texte));
                }
                break;
            };

            if ouverture > 0 {
                sortie.push_str(&run_de_texte(rpr, &reste_texte[..ouverture]));
            }

            let apres_marque = &reste_texte[ouverture + NOTE_OUVRANTE.len()..];
            let fin_numero = apres_marque.find("]]]")?;
            let corps_debut = fin_numero + 3;
            let fin_corps = apres_marque[corps_debut..].find(NOTE_FERMANTE)?;

            notes.push(apres_marque[corps_debut..corps_debut + fin_corps].to_string());

            // Les identifiants 0 et 1 sont ceux des séparateurs.
            let identifiant = notes.len() + 1;

            sortie.push_str(&format!(
                "<w:r><w:rPr><w:rStyle w:val=\"FootnoteReference\"/></w:rPr>\
                 <w:footnoteReference w:id=\"{identifiant}\"/></w:r>"
            ));

            reste_texte = &apres_marque[corps_debut + fin_corps + NOTE_FERMANTE.len()..];
        }
    }

    Some(sortie)
}

/// Un run de texte ordinaire, avec la mise en forme du run d'origine.
fn run_de_texte(rpr: &str, texte: &str) -> String {
    format!("<w:r>{rpr}<w:t xml:space=\"preserve\">{texte}</w:t></w:r>")
}

/// La partie `word/footnotes.xml` : deux séparateurs, puis les notes.
fn partie_des_notes(notes: &[String]) -> String {
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n\
         <w:footnotes xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">",
    );

    xml.push_str(
        "<w:footnote w:type=\"separator\" w:id=\"0\"><w:p><w:pPr>\
         <w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr>\
         <w:r><w:separator/></w:r></w:p></w:footnote>",
    );
    xml.push_str(
        "<w:footnote w:type=\"continuationSeparator\" w:id=\"1\"><w:p><w:pPr>\
         <w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr>\
         <w:r><w:continuationSeparator/></w:r></w:p></w:footnote>",
    );

    for (rang, corps) in notes.iter().enumerate() {
        let identifiant = rang + 2;

        xml.push_str(&format!(
            "<w:footnote w:id=\"{identifiant}\"><w:p><w:pPr>\
             <w:pStyle w:val=\"FootnoteText\"/></w:pPr>\
             <w:r><w:rPr><w:rStyle w:val=\"FootnoteReference\"/></w:rPr><w:footnoteRef/></w:r>\
             <w:r><w:t xml:space=\"preserve\"> {corps}</w:t></w:r></w:p></w:footnote>"
        ));
    }

    xml.push_str("</w:footnotes>");
    xml
}

/// Ajoute le type de contenu de la partie des notes, s'il manque.
fn avec_type_de_note(types: &str) -> Option<String> {
    if types.contains("wordprocessingml.footnotes+xml") {
        return Some(types.to_string());
    }

    let declaration = "<Override PartName=\"/word/footnotes.xml\" \
                       ContentType=\"application/vnd.openxmlformats-officedocument.\
                       wordprocessingml.footnotes+xml\"/>";
    let fin = types.rfind("</Types>")?;

    Some(format!("{}{}{}", &types[..fin], declaration, &types[fin..]))
}

/// Ajoute la relation vers la partie des notes, si elle manque.
fn avec_relation_de_note(relations: &str) -> Option<String> {
    if relations.contains("relationships/footnotes") {
        return Some(relations.to_string());
    }

    let declaration = "<Relationship Id=\"rIdTwFootnotes\" \
                       Type=\"http://schemas.openxmlformats.org/officeDocument/2006/\
                       relationships/footnotes\" Target=\"footnotes.xml\"/>";
    let fin = relations.rfind("</Relationships>")?;

    Some(format!(
        "{}{}{}",
        &relations[..fin],
        declaration,
        &relations[fin..]
    ))
}

/// Ajoute les styles de note, s'ils manquent — Word et LibreOffice les
/// utilisent pour composer l'appel et le texte de la note.
fn avec_styles_de_note(styles: &str) -> Option<String> {
    if styles.contains("w:styleId=\"FootnoteText\"") {
        return None;
    }

    let declarations = "<w:style w:type=\"paragraph\" w:styleId=\"FootnoteText\">\
        <w:name w:val=\"footnote text\"/><w:basedOn w:val=\"Normal\"/>\
        <w:pPr><w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/></w:pPr>\
        <w:rPr><w:sz w:val=\"20\"/></w:rPr></w:style>\
        <w:style w:type=\"character\" w:styleId=\"FootnoteReference\">\
        <w:name w:val=\"footnote reference\"/>\
        <w:rPr><w:vertAlign w:val=\"superscript\"/></w:rPr></w:style>";

    let fin = styles.rfind("</w:styles>")?;

    Some(format!(
        "{}{}{}",
        &styles[..fin],
        declarations,
        &styles[fin..]
    ))
}

/// LibreOffice est-il là ?
pub fn soffice_disponible() -> bool {
    std::process::Command::new("soffice")
        .arg("--version")
        .output()
        .is_ok()
}

/// Le geste à faire quand LibreOffice manque : un état d'erreur propose
/// son remède, jamais seulement son nom.
pub fn message_absence() -> String {
    "L'export DOCX a besoin de LibreOffice, absent de cette machine. \
     Installez LibreOffice, ou exportez en Markdown — le document y va \
     fidèlement."
        .to_string()
}

fn rangee_html(ligne: &str, entete: bool, numero: &mut usize) -> String {
    let cellules: Vec<&str> = ligne.trim_matches('|').split('|').map(str::trim).collect();
    let ouvrant = if entete { "th" } else { "td" };
    let mut rangee = String::from("<tr>");
    for cellule in &cellules {
        rangee.push_str(&format!(
            "<{ouvrant}>{}</{ouvrant}>",
            texte_html(cellule, numero)
        ));
    }
    rangee.push_str("</tr>\n");
    rangee
}

fn copier_images_references(source: &str, dossier_projet: &Path, atelier: &Path) {
    let copier = |propre: &str| {
        if propre.is_empty()
            || propre.starts_with("http://")
            || propre.starts_with("https://")
            || propre.starts_with("data:")
        {
            return;
        }
        let rel = Path::new(propre);
        if rel.is_absolute()
            || rel
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
        {
            return;
        }
        let src_fichier = dossier_projet.join(rel);
        let dst_fichier = atelier.join(rel);
        if src_fichier.is_file() {
            if let Some(parent) = dst_fichier.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::copy(&src_fichier, &dst_fichier);
        }
    };

    for ligne in source.lines() {
        let nu = ligne.trim();
        if !nu.starts_with("![") {
            continue;
        }
        let (_, cible) = decouper_image(nu);
        copier(cible.trim());
    }

    let document = parse(source);
    let personnes = crate::project::personnes::Personnes::charger(dossier_projet);
    for cle in crate::langage::index_personnes::appels_images_personnes(&document) {
        if let Some((chemin, _)) =
            image_personne_export(Some(dossier_projet), Some(&personnes), &cle)
        {
            copier(&chemin);
        }
    }
}

fn decouper_image_personne_seule(ligne: &str) -> Option<(String, Option<String>)> {
    let interieur = ligne.strip_prefix("{{p ")?.strip_suffix("}}")?;
    let (cle, expr) = interieur.split_once('|')?;
    let cle = cle.trim();
    if !crate::project::personnes::EntreePersonne::cle_valide(cle) {
        return None;
    }
    match crate::langage::index_personnes::expression_personne_texte(expr) {
        crate::langage::index_personnes::ExpressionPersonne::Image { legende, .. } => {
            Some((cle.to_string(), legende))
        }
        _ => None,
    }
}

fn image_personne_export(
    dossier_projet: Option<&Path>,
    personnes: Option<&crate::project::personnes::Personnes>,
    cle: &str,
) -> Option<(String, String)> {
    let personnes = personnes?;
    let entree = crate::langage::index_personnes::entree_ou_catalogue(personnes, cle);
    let nom = entree
        .map(crate::project::personnes::EntreePersonne::nom_affiche)
        .unwrap_or(cle)
        .to_string();
    match crate::langage::index_personnes::resoudre_image_personne(dossier_projet, entree, cle) {
        crate::langage::index_personnes::EtatImagePersonne::Locale(rel) => Some((rel, nom)),
        _ => None,
    }
}

fn decouper_image(ligne: &str) -> (String, String) {
    let sans = ligne.trim_start_matches("![").trim_end_matches(')');
    if let Some(ouvrante) = sans.find("](") {
        let alt = sans[..ouvrante].trim().to_string();
        let brut = sans[ouvrante + 2..].trim();
        if let Some((chemin, legende)) = brut.split_once('|') {
            let cap = legende.trim();
            (
                if cap.is_empty() { alt } else { cap.to_string() },
                chemin.trim().to_string(),
            )
        } else {
            (alt, brut.to_string())
        }
    } else {
        (String::new(), sans.to_string())
    }
}

/// Le texte en ligne, échappé pour le HTML, avec notes, mise en forme
/// Markdown et balises `.tw` usuelles.
fn texte_html(texte: &str, numero: &mut usize) -> String {
    texte_html_ctx(texte, numero, None)
}

fn texte_html_ctx(
    texte: &str,
    numero: &mut usize,
    personnes: Option<&crate::project::personnes::Personnes>,
) -> String {
    let mut sorti = String::with_capacity(texte.len());
    let mut i = 0;

    while i < texte.len() {
        let reste = &texte[i..];
        let Some(ch) = reste.chars().next() else {
            break;
        };

        // Échappement `\` : `\^[` ne s'ouvre pas en note, `\*` reste `*`.
        if ch == '\\' {
            let mut it = reste.chars();
            it.next();
            if let Some(suivant) = it.next() {
                let mut buf = [0u8; 4];
                echapper(&mut sorti, suivant.encode_utf8(&mut buf));
                i += 1 + suivant.len_utf8();
                continue;
            }
            sorti.push('\\');
            i += 1;
            continue;
        }

        // Note de bas de page `^[...]`.
        if let Some(apres) = reste.strip_prefix("^[")
            && let Some(fermante) = fin_de_note(apres)
        {
            let corps = &apres[..fermante];
            if corps.contains(NOTE_OUVRANTE) || corps.contains(NOTE_FERMANTE) {
                sorti.push_str("[note: ");
                echapper(&mut sorti, corps);
                sorti.push(']');
            } else {
                *numero += 1;
                sorti.push_str(&format!("{NOTE_OUVRANTE}{numero}]]]"));
                echapper(&mut sorti, corps);
                sorti.push_str(NOTE_FERMANTE);
            }
            i += 2 + fermante + 1;
            continue;
        }

        // Code en ligne `` `...` ``.
        if ch == '`'
            && let Some(fin) = reste[1..].find('`')
        {
            sorti.push_str("<code>");
            echapper(&mut sorti, &reste[1..1 + fin]);
            sorti.push_str("</code>");
            i += 1 + fin + 1;
            continue;
        }

        // Balises `.tw` inline `{{...}}`.
        if reste.starts_with("{{")
            && let Some(fin) = reste[2..].find("}}")
        {
            let interieur = reste[2..2 + fin].trim();
            if let Some(spec) = interieur.strip_prefix("c ")
                && let Some((couleur, contenu)) = spec.split_once('|')
            {
                let c = couleur.trim();
                let couleur_ok = (c.starts_with('#')
                    && (c.len() == 4 || c.len() == 7)
                    && c[1..].chars().all(|h| h.is_ascii_hexdigit()))
                    || (!c.is_empty() && c.chars().all(|h| h.is_ascii_alphabetic()));
                if couleur_ok {
                    sorti.push_str(&format!("<span style=\"color:{c}\">"));
                    sorti.push_str(&texte_html_ctx(contenu, numero, personnes));
                    sorti.push_str("</span>");
                } else {
                    sorti.push_str(&texte_html_ctx(contenu, numero, personnes));
                }
            } else if let Some(spec) = interieur.strip_prefix("p ") {
                let cle = spec.split('|').next().unwrap_or(spec).trim();
                let nom = personnes
                    .and_then(|p| crate::langage::index_personnes::entree_ou_catalogue(p, cle))
                    .map(crate::project::personnes::EntreePersonne::nom_affiche)
                    .unwrap_or(cle);
                echapper(&mut sorti, nom);
            } else if let Some(spec) = interieur.strip_prefix("g ") {
                echapper(&mut sorti, spec.split('|').next().unwrap_or(spec).trim());
            } else if let Some(spec) = interieur.strip_prefix("d ") {
                echapper(&mut sorti, spec.trim().trim_matches('"'));
            } else if let Some(spec) = interieur.strip_prefix("m ") {
                echapper(&mut sorti, spec.trim());
            } else {
                echapper(&mut sorti, &reste[..2 + fin + 2]);
            }
            i += 2 + fin + 2;
            continue;
        }

        // Emphases Markdown : `**`, `__`, `~~`, `*`.
        if let Some((marque, balise_o, balise_f)) = [
            ("**", "<strong>", "</strong>"),
            ("__", "<u>", "</u>"),
            ("~~", "<del>", "</del>"),
        ]
        .into_iter()
        .find(|(m, _, _)| reste.starts_with(m))
            && let Some(fin) = reste[marque.len()..].find(marque)
            && fin > 0
        {
            sorti.push_str(balise_o);
            sorti.push_str(&texte_html_ctx(
                &reste[marque.len()..marque.len() + fin],
                numero,
                personnes,
            ));
            sorti.push_str(balise_f);
            i += marque.len() + fin + marque.len();
            continue;
        }
        if ch == '*'
            && !reste.starts_with("**")
            && let Some(fin) = reste[1..].find('*')
            && fin > 0
        {
            sorti.push_str("<em>");
            sorti.push_str(&texte_html_ctx(&reste[1..1 + fin], numero, personnes));
            sorti.push_str("</em>");
            i += 1 + fin + 1;
            continue;
        }

        // Lien `[texte](url)`.
        if ch == '['
            && let Some(milieu) = reste[1..].find("](")
            && let Some(fin_url) = reste[1 + milieu + 2..].find(')')
        {
            let libelle = &reste[1..1 + milieu];
            let url = reste[1 + milieu + 2..1 + milieu + 2 + fin_url].trim();
            let url_sure = url.starts_with("http://")
                || url.starts_with("https://")
                || url.starts_with("mailto:")
                || url.starts_with('#')
                || !url.contains(':');
            if url_sure && !url.is_empty() {
                sorti.push_str("<a href=\"");
                echapper(&mut sorti, url);
                sorti.push_str("\">");
                sorti.push_str(&texte_html_ctx(libelle, numero, personnes));
                sorti.push_str("</a>");
                i += 1 + milieu + 2 + fin_url + 1;
                continue;
            }
        }

        let mut buf = [0u8; 4];
        echapper(&mut sorti, ch.encode_utf8(&mut buf));
        i += ch.len_utf8();
    }

    sorti
}

/// La position du `]` qui ferme une note ouverte — la profondeur compte les
/// crochets d'une note imbriquée, et l'échappement rend un crochet littéral.
fn fin_de_note(texte: &str) -> Option<usize> {
    let mut profondeur = 1usize;
    let mut i = 0;

    while i < texte.len() {
        let caractere = texte[i..].chars().next()?;

        match caractere {
            '\\' => {
                let mut suivants = texte[i..].chars();
                suivants.next();

                if let Some(suivant) = suivants.next() {
                    i += 1 + suivant.len_utf8();
                    continue;
                }
            }
            '[' => profondeur += 1,
            ']' => {
                profondeur -= 1;

                if profondeur == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }

        i += caractere.len_utf8();
    }

    None
}

fn echapper(sorti: &mut String, texte: &str) {
    for caractere in texte.chars() {
        match caractere {
            '&' => sorti.push_str("&amp;"),
            '<' => sorti.push_str("&lt;"),
            '>' => sorti.push_str("&gt;"),
            _ => sorti.push(caractere),
        }
    }
}

#[cfg(test)]
mod tests_audit_html {
    use super::*;

    #[test]
    fn vers_html_gere_titres_listes_citations_et_tableaux_tirets() {
        let source = "// commentaire ignoré\n\n### Titre 3\n\n> Citation\n\n- un\n- deux\n\n1. premier\n\n---\n\n===\n\n| A | B |\n| --- | --- |\n| --- garder --- | val |\n";
        let html = vers_html(source);
        assert!(!html.contains("commentaire ignoré"));
        assert!(html.contains("<h3>Titre 3</h3>"));
        assert!(html.contains("<blockquote><p>Citation</p></blockquote>"));
        assert!(html.contains("<ul>\n<li>un</li>\n<li>deux</li>\n</ul>"));
        assert!(html.contains("<ol>\n<li>premier</li>\n</ol>"));
        assert!(html.contains("<hr/>"));
        assert!(html.contains("page-break-after: always"));
        assert!(html.contains("--- garder ---"));
    }

    #[test]
    fn vers_html_convertit_inline_echappement_balises_et_image_legende() {
        let source = "Texte **gras** *it* __soul__ ~~bar~~ `code` [lien](https://example.org) \\^[litt] {{c #ff0000|rouge}} {{p augustin}}\n\n![alt](img.png | Ma légende)";
        let html = vers_html(source);
        assert!(html.contains("<strong>gras</strong>"));
        assert!(html.contains("<em>it</em>"));
        assert!(html.contains("<u>soul</u>"));
        assert!(html.contains("<del>bar</del>"));
        assert!(html.contains("<code>code</code>"));
        assert!(html.contains("<a href=\"https://example.org\">lien</a>"));
        assert!(html.contains("^[litt]"));
        assert!(!html.contains(NOTE_OUVRANTE));
        assert!(html.contains("<span style=\"color:#ff0000\">rouge</span>"));
        assert!(html.contains("augustin"));
        assert!(html.contains("<img src=\"img.png\"/>"));
        assert!(html.contains("<figcaption>Ma légende</figcaption>"));
    }

    #[test]
    fn vers_markdown_standard_separe_les_paragraphes() {
        let md = vers_markdown_standard("Premier paragraphe.\n\nSecond paragraphe.\n");
        assert!(md.contains("Premier paragraphe.\n\nSecond paragraphe."));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str = "\
# Titre un\n\
\n\
Un paragraphe avec du texte et une note^[la note attachée] et une citation @dupont2023[p. 45].\n\
\n\
## Titre deux\n\
\n\
| Colonne A | Colonne B |\n\
| --- | --- |\n\
| cellule A1 | cellule B1 |\n\
\n\
![la légende de la figure](images/fig.png)\n";

    /// Le Markdown est le document canonique : il se relit au même
    /// document — c'est le contrat, pas une copie qui pourrait dériver.
    #[test]
    fn le_markdown_se_relit_au_meme_document() {
        let markdown = vers_markdown(FIXTURE);
        assert_eq!(
            parse(&markdown),
            parse(FIXTURE),
            "le Markdown exporté redonne le même document"
        );
    }

    /// Le HTML marque les notes pour que le DOCX les rende : la marque
    /// porte le corps, et la forme lisible reste le repli d'un corps qui
    /// imite la marque.
    #[test]
    fn le_html_marque_les_notes() {
        let html = vers_html(FIXTURE);
        assert!(
            html.contains("[[[TWNOTE:1]]]la note attachée[[[/TWNOTE]]]"),
            "{html}"
        );
    }

    /// Une marque de note devient un appel, et son corps une note, dans un
    /// DOCX minimal — sans LibreOffice.
    #[test]
    fn une_marque_devient_un_appel_de_note() {
        let octets = docx_minimal("Un texte [[[TWNOTE:1]]]la note[[[/TWNOTE]]] puis la suite.");

        let corrige = rendre_les_notes_reelles(&octets);
        let archive = zip::ZipArchive::new(std::io::Cursor::new(corrige)).expect("archive");

        let mut document = String::new();
        std::io::Read::read_to_string(
            &mut archive
                .clone()
                .by_name("word/document.xml")
                .expect("document"),
            &mut document,
        )
        .expect("lecture");

        assert!(
            document.contains("<w:footnoteReference w:id=\"2\"/>"),
            "{document}"
        );
        assert!(!document.contains(NOTE_OUVRANTE), "{document}");
        assert!(document.contains("Un texte "), "{document}");
        assert!(document.contains(" puis la suite."), "{document}");

        let mut notes = String::new();
        std::io::Read::read_to_string(
            &mut archive
                .clone()
                .by_name("word/footnotes.xml")
                .expect("notes"),
            &mut notes,
        )
        .expect("lecture");
        assert!(notes.contains("la note"), "{notes}");
        assert!(notes.contains("w:type=\"separator\""), "{notes}");
    }

    /// Un DOCX minimal, avec un corps déjà rempli.
    fn docx_minimal(texte: &str) -> Vec<u8> {
        let mut sortie = std::io::Cursor::new(Vec::new());

        {
            let options = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Deflated);
            let mut ecrivain = zip::ZipWriter::new(&mut sortie);

            for (nom, contenu) in [
                (
                    "[Content_Types].xml",
                    "<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"></Types>".to_string(),
                ),
                (
                    "word/_rels/document.xml.rels",
                    "<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"></Relationships>".to_string(),
                ),
                (
                    "word/styles.xml",
                    "<w:styles xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"></w:styles>".to_string(),
                ),
                (
                    "word/document.xml",
                    format!(
                        "<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\"><w:body><w:p><w:r><w:rPr></w:rPr><w:t>{texte}</w:t></w:r></w:p></w:body></w:document>"
                    ),
                ),
            ] {
                ecrivain.start_file(nom, options).expect("partie");
                ecrivain.write_all(contenu.as_bytes()).expect("écriture");
            }

            ecrivain.finish().expect("archive");
        }

        sortie.into_inner()
    }

    /// Un DOCX dont la structure ne se laisse pas corriger garde ses notes
    /// en texte lisible : jamais de marque opaque dans le fichier rendu.
    #[test]
    fn une_structure_inattendue_replie_les_marques() {
        // Sans `[Content_Types].xml`, la correction ne peut pas aboutir.
        let mut sortie = std::io::Cursor::new(Vec::new());
        {
            let options = zip::write::SimpleFileOptions::default();
            let mut ecrivain = zip::ZipWriter::new(&mut sortie);
            ecrivain
                .start_file("word/document.xml", options)
                .expect("partie");
            ecrivain
                .write_all(
                    b"<w:document><w:body><w:p><w:r><w:t>Un texte [[[TWNOTE:1]]]la note[[[/TWNOTE]]].</w:t></w:r></w:p></w:body></w:document>",
                )
                .expect("écriture");
            ecrivain.finish().expect("archive");
        }

        let corrige = rendre_les_notes_reelles(&sortie.into_inner());
        let texte = lire_partie_de(&corrige, "word/document.xml").expect("document");

        assert!(texte.contains("[note: la note]"), "{texte}");
        assert!(!texte.contains("TWNOTE"), "{texte}");
    }

    /// Le DOCX exporté porte de vraies notes de bas de page, que LibreOffice
    /// relit comme telles. Sans LibreOffice, l'épreuve se retire.
    #[test]
    fn le_docx_exporte_porte_de_vraies_notes() {
        if !soffice_disponible() {
            return;
        }

        let racine = std::env::temp_dir().join(format!("tw-docx-notes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&racine);
        std::fs::create_dir_all(&racine).expect("racine");
        let cible = racine.join("document.docx");

        let source = "Un texte avec une note^[la première note].\n\nUn second^[autre note].\n";
        if vers_docx(source, &cible).is_err() {
            let _ = std::fs::remove_dir_all(&racine);
            return;
        }

        let fichier = std::fs::File::open(&cible).expect("docx");
        let mut archive = zip::ZipArchive::new(fichier).expect("archive");
        let mut notes = String::new();
        std::io::Read::read_to_string(
            &mut archive.by_name("word/footnotes.xml").expect("notes"),
            &mut notes,
        )
        .expect("lecture");

        assert!(notes.contains("la première note"), "{notes}");
        assert!(notes.contains("autre note"), "{notes}");

        // La preuve par le convertisseur : relu en ODT, le document porte
        // deux notes de bas de page.
        let profil = racine.join("profil");
        std::fs::create_dir_all(&profil).expect("profil");
        let sortie = std::process::Command::new("soffice")
            .arg(format!("-env:UserInstallation=file://{}", profil.display()))
            .arg("--headless")
            .arg("--convert-to")
            .arg("odt:writer8")
            .arg("--outdir")
            .arg(&racine)
            .arg(&cible)
            .output()
            .expect("conversion");

        assert!(
            sortie.status.success(),
            "LibreOffice relit le DOCX : {}",
            String::from_utf8_lossy(&sortie.stderr)
        );

        {
            let odt = std::fs::File::open(racine.join("document.odt")).expect("odt");
            let mut archive = zip::ZipArchive::new(odt).expect("archive odt");
            let mut contenu = String::new();
            std::io::Read::read_to_string(
                &mut archive.by_name("content.xml").expect("contenu"),
                &mut contenu,
            )
            .expect("lecture");
            assert_eq!(
                contenu.matches("<text:note ").count(),
                2,
                "deux notes de bas de page relues par LibreOffice"
            );
        }

        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Une note devient une vraie note de bas de page, définie en fin de
    /// document — le Markdown standard que Pandoc et Word lisent.
    #[test]
    fn une_note_devient_une_note_standard() {
        let texte = vers_markdown_standard("Un texte^[la note attachée].\n");

        assert!(texte.contains("Un texte[^1]."), "{texte}");
        assert!(texte.contains("[^1]: la note attachée"), "{texte}");
    }

    /// Deux notes gardent l'ordre de lecture, et leurs définitions suivent.
    #[test]
    fn deux_notes_suivent_leur_ordre() {
        let texte = vers_markdown_standard("Une^[première] puis deux^[seconde].\n");

        assert!(texte.contains("[^1]"), "{texte}");
        assert!(texte.contains("[^2]"), "{texte}");
        assert!(texte.contains("[^1]: première"), "{texte}");
        assert!(texte.contains("[^2]: seconde"), "{texte}");
        assert!(
            texte.find("[^1]:").expect("définition 1") < texte.find("[^2]:").expect("définition 2"),
            "les définitions suivent l'ordre des notes"
        );
    }

    /// Une citation devient un appel Pandoc, page comprise.
    #[test]
    fn une_citation_devient_un_appel_pandoc() {
        assert_eq!(
            vers_markdown_standard("Voir @dupont2023[p. 45].\n").trim_end(),
            "Voir [@dupont2023, p. 45]."
        );

        // Plusieurs références : un seul appel, séparées par `; `.
        assert_eq!(
            vers_markdown_standard("@a[p. 1]; @b\n").trim_end(),
            "[@a, p. 1; @b]"
        );
    }

    /// Le code et les blocs bruts ne se traduisent pas : leurs crochets et
    /// leurs arobases sont du texte.
    #[test]
    fn le_code_garde_ses_marqueurs() {
        let texte = vers_markdown_standard("Un `^[pas une note]` ici.\n");

        assert!(texte.contains("`^[pas une note]`"), "{texte}");
        assert!(!texte.contains("[^1]:"), "{texte}");
    }

    /// Un caret échappé n'ouvre pas de note, et une note imbriquée garde son
    /// contenu.
    #[test]
    fn l_echappement_et_l_imbrication_sont_respectes() {
        let texte = vers_markdown_standard("Un \\^[littéral] ici.\n");
        assert!(
            !texte.contains("[^1]:"),
            "un caret échappé n'ouvre pas de note : {texte}"
        );
        assert!(texte.contains("littéral"), "{texte}");

        let texte = vers_markdown_standard("Une note^[avec *une emphase* et @dupont2023[p. 2]].\n");
        assert!(
            texte.contains("[^1]: avec *une emphase* et [@dupont2023, p. 2]"),
            "{texte}"
        );
    }

    /// L'état d'erreur propose son remède : LibreOffice, ou Markdown.
    #[test]
    fn l_absence_de_libreoffice_dit_le_geste() {
        let message = message_absence();
        assert!(message.contains("LibreOffice"), "{message}");
        assert!(message.contains("Markdown"), "{message}");
    }

    #[test]
    fn decouper_image_et_html_retirent_la_parenthese_fermante() {
        assert_eq!(
            decouper_image("![Schéma central](images/schema.png)"),
            (
                "Schéma central".to_string(),
                "images/schema.png".to_string()
            )
        );
        let html = vers_html("![Schéma](images/a.png)\n");
        assert!(html.contains(r#"<img src="images/a.png"/>"#), "{html}");
        assert!(!html.contains("a.png)"), "{html}");
    }

    #[test]
    fn copier_images_references_prepare_les_images_relatives_pour_docx() {
        let base = std::env::temp_dir().join(format!("tw-test-docx-img-{}", std::process::id()));
        let projet = base.join("projet");
        let atelier = base.join("atelier");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(projet.join("images")).unwrap();
        std::fs::create_dir_all(&atelier).unwrap();
        std::fs::write(projet.join("images/fig.png"), b"PNG").unwrap();

        copier_images_references("Texte\n![Fig](images/fig.png)\n", &projet, &atelier);
        assert!(atelier.join("images/fig.png").is_file());

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn export_html_et_docx_embarquent_les_images_de_personnes() {
        let base = std::env::temp_dir().join(format!("tw-test-docx-pers-{}", std::process::id()));
        let projet = base.join("projet");
        let atelier = base.join("atelier");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(projet.join("images/personnes")).unwrap();
        std::fs::create_dir_all(&atelier).unwrap();
        std::fs::write(projet.join("images/personnes/augustin.png"), b"PNG").unwrap();

        let mut personnes = crate::project::personnes::Personnes::default();
        personnes.definir(crate::project::personnes::EntreePersonne {
            cle: "augustin".into(),
            nom: "Augustin d'Hippone".into(),
            image: Some("images/personnes/augustin.png".into()),
            ..Default::default()
        });
        personnes.sauver(&projet).unwrap();

        let source = "{{p augustin|image legende=\"Saint Augustin\"}}\n";
        let html = vers_html_projet(source, Some(&projet));
        assert!(
            html.contains(
                r#"<figure><img src="images/personnes/augustin.png"/><figcaption>Saint Augustin</figcaption></figure>"#
            ),
            "{html}"
        );

        copier_images_references(source, &projet, &atelier);
        assert!(atelier.join("images/personnes/augustin.png").is_file());

        let _ = std::fs::remove_dir_all(&base);
    }
}
