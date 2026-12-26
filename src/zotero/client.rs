//! Le client de l'API locale de Zotero.
//!
//! Zotero 7 expose, sur `127.0.0.1:23119`, une implémentation locale de son
//! API web : on y lit les collections, et on y exporte les notices d'une
//! collection en BibTeX. Tout est en lecture : Zotero reste le maître de sa
//! bibliothèque.
//!
//! Rien de tout cela n'est obligatoire. Zotero peut être éteint, son API
//! désactivée, sa réponse illisible : chaque cas a sa place dans
//! [`Erreur`], et jamais une panne ne devient un silence.

use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

/// L'adresse de l'API locale de Zotero.
const ADRESSE: &str = "http://127.0.0.1:23119/api";

/// Le temps au-delà duquel un Zotero qui ne répond pas est déclaré muet.
const PATIENCE: Duration = Duration::from_secs(5);

/// Ce que la liaison à Zotero peut rencontrer.
#[derive(Debug, Clone)]
pub enum Erreur {
    /// Zotero ne répond pas : éteint, ou son API désactivée.
    Injoignable(String),

    /// Zotero répond, mais son API locale est fermée : c'est un réglage,
    /// et il se reprend — même sans redémarrer.
    ApiFermee,

    /// Zotero a répondu, mais pas d'une façon qu'on puisse lire.
    ReponseInvalide(String),
}

impl std::fmt::Display for Erreur {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Erreur::Injoignable(_) => write!(
                f,
                "Zotero ne répond pas — est-il lancé ? \
                 (Réglages → Avancé → « Permettre aux autres applications de communiquer »)"
            ),
            Erreur::ApiFermee => write!(
                f,
                "L'API locale de Zotero est fermée : Réglages → Avancé → \
                 « Permettre aux autres applications sur cet ordinateur de communiquer avec Zotero ». \
                 La case prise, tout fonctionne — sans même redémarrer."
            ),
            Erreur::ReponseInvalide(motif) => {
                write!(f, "La réponse de Zotero est illisible : {motif}")
            }
        }
    }
}

/// Une collection Zotero, telle qu'il faut la montrer pour la choisir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Collection {
    /// Sa clé — l'identifiant stable, celui qui lie le projet.
    pub cle: String,

    /// Son nom.
    pub nom: String,

    /// La clé de la collection qui la contient, s'il y en a une.
    pub parent: Option<String>,

    /// Le nombre de notices qu'elle contient, directement.
    pub notices: usize,
}

/// Toutes les collections de la bibliothèque, dans l'ordre de Zotero.
pub fn collections() -> Result<Vec<Collection>, Erreur> {
    collections_depuis(ADRESSE)
}

/// Toutes les collections, depuis une adresse — celle des tests.
pub fn collections_depuis(base: &str) -> Result<Vec<Collection>, Erreur> {
    let mut collections = Vec::new();
    let mut depart = 0usize;

    // Cent par cent, tant qu'il en arrive : l'API a une limite de page,
    // et une bibliothèque de collectionneur la dépasse sans peine.
    loop {
        let chemin = format!("/users/0/collections?start={depart}&limit=100");
        let corps = requete(base, &chemin)?;
        let page: Vec<Collection> = lecture_collections(&corps)?;

        // Une page plus courte que la limite est la dernière : le compte
        // est celui des **items**, jamais celui des octets du corps.
        depart += page.len();
        let fini = page.len() < 100;
        collections.extend(page);

        if fini {
            break;
        }
    }

    Ok(collections)
}

/// Les notices d'une collection, en BibTeX : ce que le projet éprouvera.
///
/// **Nous composons nous-mêmes le BibTeX.** L'export `format=bibtex` de
/// l'API locale revient vide sur certains systèmes — le fichier écrit
/// n'est alors que du vide, et c'est BibLaTeX qui refuse le document
/// entier (bug 2 du rapport 2). Les données JSON, elles, reviennent
/// toujours : le BibTeX se compose à partir d'elles, et les titres
/// restent nus — pas d'accolades de protection autour des noms (bug 14).
pub fn bibtex_depuis(base: &str, cle: &str) -> Result<String, Erreur> {
    let mut sortie = String::new();
    let mut depart = 0usize;

    loop {
        let chemin = format!("/users/0/collections/{cle}/items?start={depart}&limit=100");
        let page = requete(base, &chemin)?;

        let notices = lecture_notices(&page)?;
        let fini = notices.len() < 100;

        for notice in &notices {
            sortie.push_str(&notice_vers_bibtex(notice));
        }

        if fini {
            break;
        }

        depart += 100;
    }

    Ok(sortie)
}

/// Une notice Zotero, les champs qui composent une entrée.
struct Notice {
    /// L'identifiant Zotero de la notice — sa mémoire : la clé de citation
    /// s'y accroche, et ne bouge plus.
    identite: String,
    genre: String,
    titre: String,
    auteurs: Vec<String>,
    annee: String,
    editeur: String,
    lieu: String,
    revue: String,
    collection: String,
    volume: String,
    pages: String,
    isbn: String,
    url: String,
    doi: String,
    edition: String,
    langue: String,
}

/// Les notices d'une réponse — les annotations, pièces jointes et notes
/// ne sont pas des ouvrages citables, et n'entrent pas dans la
/// bibliographie.
fn lecture_notices(corps: &str) -> Result<Vec<Notice>, Erreur> {
    let items: Vec<serde_json::Value> = serde_json::from_str(corps).map_err(|_| {
        Erreur::ReponseInvalide("La réponse de Zotero n'est pas de l'JSON lisible.".to_string())
    })?;

    let mut notices = Vec::new();

    for item in items {
        let Some(donnees) = item.get("data") else {
            continue;
        };

        let genre = donnees["itemType"].as_str().unwrap_or_default();

        if matches!(genre, "annotation" | "attachment" | "note") {
            continue;
        }

        let mut auteurs = Vec::new();

        for createur in donnees["creators"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default()
        {
            if createur["creatorType"].as_str() != Some("author")
                && createur["creatorType"].as_str() != Some("editor")
            {
                continue;
            }

            let nom = createur["lastName"].as_str().unwrap_or_default();
            let prenom = createur["firstName"].as_str().unwrap_or_default();

            let nom = if prenom.is_empty() {
                nom.to_string()
            } else {
                format!("{nom}, {prenom}")
            };

            if !nom.trim().is_empty() {
                auteurs.push(nom);
            }
        }

        // L'année est le début de la date : « 2013 » ou « 2013-05-12 ».
        let date = donnees["date"].as_str().unwrap_or_default();
        let annee = date
            .chars()
            .take_while(char::is_ascii_digit)
            .collect::<String>();

        notices.push(Notice {
            identite: item["key"].as_str().unwrap_or_default().to_string(),
            genre: genre.to_string(),
            titre: donnees["title"].as_str().unwrap_or_default().to_string(),
            auteurs,
            annee,
            editeur: donnees["publisher"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            lieu: donnees["place"].as_str().unwrap_or_default().to_string(),
            revue: donnees["publicationTitle"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            collection: donnees["series"].as_str().unwrap_or_default().to_string(),
            volume: donnees["volume"].as_str().unwrap_or_default().to_string(),
            pages: donnees["pages"].as_str().unwrap_or_default().to_string(),
            isbn: donnees["ISBN"].as_str().unwrap_or_default().to_string(),
            url: donnees["url"].as_str().unwrap_or_default().to_string(),
            doi: donnees["DOI"].as_str().unwrap_or_default().to_string(),
            edition: donnees["edition"].as_str().unwrap_or_default().to_string(),
            langue: donnees["language"].as_str().unwrap_or_default().to_string(),
        });
    }

    Ok(notices)
}

/// Une notice, en entrée BibTeX. La clé est celle de la notice : le
/// trousseau la stabilisera ensuite, et elle ne bougera plus.
fn notice_vers_bibtex(notice: &Notice) -> String {
    let type_bib = match notice.genre.as_str() {
        "book" => "book",
        "bookSection" | "chapter" => "incollection",
        "journalArticle" | "magazineArticle" | "newspaperArticle" => "article",
        "conferencePaper" => "inproceedings",
        "thesis" => "thesis",
        "report" => "techreport",
        _ => "misc",
    };

    let mut champs: Vec<(&str, String)> = Vec::new();

    if !notice.auteurs.is_empty() {
        champs.push(("author", notice.auteurs.join(" and ")));
    }

    champs.push(("title", notice.titre.clone()));

    if !notice.annee.is_empty() {
        champs.push(("year", notice.annee.clone()));
    }

    for (nom, valeur) in [
        ("publisher", &notice.editeur),
        ("location", &notice.lieu),
        ("journal", &notice.revue),
        ("series", &notice.collection),
        ("volume", &notice.volume),
        ("pages", &notice.pages),
        ("isbn", &notice.isbn),
        ("url", &notice.url),
        ("doi", &notice.doi),
        ("edition", &notice.edition),
        ("language", &notice.langue),
    ] {
        if !valeur.trim().is_empty() {
            champs.push((nom, valeur.trim().to_string()));
        }
    }

    // Le champ `zotero` porte l'identifiant : c'est lui que le trousseau
    // lit pour retrouver la clé attribuée — une clé attribuée ne bouge
    // plus, quoi que devienne le titre.
    champs.push(("zotero", notice.identite.clone()));

    let cle = notice.identite.clone();

    let mut sortie = format!("@{type_bib}{{{cle},\n");

    for (nom, valeur) in champs {
        // Les accolades ne protègent rien : le titre reste nu (bug 14).
        let valeur = valeur.replace(['{', '}'], "");
        sortie.push_str(&format!("  {nom} = {{{valeur}}},\n"));
    }

    sortie.push_str("}\n\n");
    sortie
}

/// Le BibTeX d'une collection, depuis l'adresse par défaut.
pub fn bibtex(cle: &str) -> Result<String, Erreur> {
    bibtex_depuis(ADRESSE, cle)
}

/// Les collections lues dans une réponse de Zotero.
fn lecture_collections(corps: &str) -> Result<Vec<Collection>, Erreur> {
    let valeur: serde_json::Value = serde_json::from_str(corps)
        .map_err(|erreur| Erreur::ReponseInvalide(format!("JSON : {erreur}")))?;

    let entrees = valeur.as_array().ok_or_else(|| {
        Erreur::ReponseInvalide("une liste de collections était attendue".to_string())
    })?;

    let mut collections = Vec::with_capacity(entrees.len());

    for entree in entrees {
        let donnees = &entree["data"];
        let Some(cle) = donnees["key"].as_str() else {
            continue;
        };
        let Some(nom) = donnees["name"].as_str() else {
            continue;
        };

        // `parentCollection` est `false` en haut, une clé sinon.
        let parent = donnees["parentCollection"]
            .as_str()
            .map(|cle| cle.to_string());

        let notices = entree["meta"]["numItems"].as_u64().unwrap_or(0) as usize;

        collections.push(Collection {
            cle: cle.to_string(),
            nom: nom.to_string(),
            parent,
            notices,
        });
    }

    Ok(collections)
}

/// Un aller simple vers l'API locale de Zotero, et son corps de réponse.
fn requete(base: &str, chemin: &str) -> Result<String, Erreur> {
    let (hote, port) = hote_et_port(base)?;

    let adresse = (hote.as_str(), port)
        .to_socket_addrs()
        .map_err(|erreur| Erreur::Injoignable(erreur.to_string()))?
        .next()
        .ok_or_else(|| Erreur::Injoignable("aucune adresse pour Zotero".to_string()))?;

    let mut flux = TcpStream::connect_timeout(&adresse, PATIENCE)
        .map_err(|erreur| Erreur::Injoignable(erreur.to_string()))?;
    flux.set_read_timeout(Some(PATIENCE))
        .map_err(|erreur| Erreur::Injoignable(erreur.to_string()))?;
    flux.set_write_timeout(Some(PATIENCE))
        .map_err(|erreur| Erreur::Injoignable(erreur.to_string()))?;

    // Le chemin de la base fait partie de la demande : une base
    // `http://hôte:port/api` demande `/api/users/…`, jamais `/users/…` —
    // c'était le 404, et les serveurs factices ne le voyaient pas.
    let racine = chemin_de_base(base);
    let chemin = format!("{racine}{chemin}");

    let demande = format!(
        "GET {chemin} HTTP/1.1\r\n\
         Host: {hote}:{port}\r\n\
         Accept: application/json, text/plain, */*\r\n\
         Connection: close\r\n\r\n"
    );
    flux.write_all(demande.as_bytes())
        .map_err(|erreur| Erreur::Injoignable(erreur.to_string()))?;

    let mut reponse = String::new();
    flux.read_to_string(&mut reponse)
        .map_err(|erreur| Erreur::Injoignable(erreur.to_string()))?;

    corps_de(&reponse)
}

/// Le chemin d'une adresse de base : `/api` pour `http://hôte:port/api`.
fn chemin_de_base(base: &str) -> &str {
    let sans_protocole = base
        .strip_prefix("http://")
        .or_else(|| base.strip_prefix("https://"))
        .unwrap_or(base);

    match sans_protocole.find('/') {
        Some(position) => &sans_protocole[position..],
        None => "",
    }
}

/// L'hôte et le port d'une adresse `http://hôte:port/…`.
fn hote_et_port(base: &str) -> Result<(String, u16), Erreur> {
    let sans_schema = base
        .strip_prefix("http://")
        .or_else(|| base.strip_prefix("https://"))
        .unwrap_or(base);

    let autorite = sans_schema.split('/').next().unwrap_or(sans_schema);

    match autorite.rsplit_once(':') {
        Some((hote, port)) => {
            let port = port
                .parse()
                .map_err(|_| Erreur::ReponseInvalide(format!("port illisible : {port}")))?;

            Ok((hote.to_string(), port))
        }
        None => Ok((autorite.to_string(), 80)),
    }
}

/// Le corps d'une réponse HTTP : statut, en-têtes, et ce qu'ils portent.
fn corps_de(reponse: &str) -> Result<String, Erreur> {
    let Some((entetes, corps)) = reponse.split_once("\r\n\r\n") else {
        return Err(Erreur::ReponseInvalide("réponse tronquée".to_string()));
    };

    let statut = entetes
        .lines()
        .next()
        .and_then(|ligne| ligne.split_whitespace().nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .ok_or_else(|| Erreur::ReponseInvalide("statut illisible".to_string()))?;

    if !(200..300).contains(&statut) {
        // Le cas du monde réel : Zotero tourne, mais son API locale est
        // un réglage, et il est éteint. Le corps le dit mot pour mot.
        if corps.contains("Local API is not enabled") || statut == 403 {
            return Err(Erreur::ApiFermee);
        }

        return Err(Erreur::ReponseInvalide(format!("statut {statut}")));
    }

    // `Connection: close` fait que le corps arrive entier ; si Zotero
    // morcelle, on remet les morceaux bout à bout.
    if entetes
        .to_ascii_lowercase()
        .contains("transfer-encoding: chunked")
    {
        return Ok(morceaux(corps));
    }

    Ok(corps.to_string())
}

/// Un corps en morceaux (RFC 9112), décodé en **octets** puis converti en UTF-8.
fn morceaux(corps: &str) -> String {
    let mut sortie = Vec::new();
    let mut reste = corps.as_bytes();

    while let Some(pos) = reste.windows(2).position(|w| w == b"\r\n") {
        let entete = &reste[..pos];
        // Une ligne de taille peut porter des extensions (`taille;ext=val`).
        let taille_hex = entete.split(|&b| b == b';').next().unwrap_or(entete);
        let Ok(taille_str) = std::str::from_utf8(taille_hex) else {
            break;
        };
        let Ok(taille) = usize::from_str_radix(taille_str.trim(), 16) else {
            break;
        };
        if taille == 0 {
            break;
        }

        let debut_donnee = pos + 2;
        if reste.len() < debut_donnee + taille {
            sortie.extend_from_slice(&reste[debut_donnee..]);
            break;
        }
        sortie.extend_from_slice(&reste[debut_donnee..debut_donnee + taille]);
        let suite = &reste[debut_donnee + taille..];
        reste = suite.strip_prefix(b"\r\n").unwrap_or(suite);
    }

    String::from_utf8_lossy(&sortie).into_owned()
}

#[cfg(test)]
mod tests {
    #[test]
    fn morceaux_decode_utf8_en_octets() {
        let morceau1 = "{\"titre\":\"Théologie & exégèse — ";
        let morceau2 = "écrits d'à-propos, leçon\"}";
        let flux = format!(
            "{:x}\r\n{morceau1}\r\n{:x};ext=1\r\n{morceau2}\r\n0\r\n\r\n",
            morceau1.len(),
            morceau2.len()
        );
        assert_eq!(morceaux(&flux), format!("{morceau1}{morceau2}"));
    }

    /// Le vrai Zotero, quand il tourne : la base `/api` doit s'y trouver.
    #[test]
    #[ignore]
    fn le_vrai_zotero_repond() {
        match collections() {
            Ok(collections) => println!("{} collection(s)", collections.len()),
            Err(erreur) => panic!("le vrai Zotero : {erreur}"),
        }
    }

    /// Le cas du monde réel : Zotero tourne, son API locale est fermée.
    /// Le remède se dit, pas un statut nu.
    #[test]
    fn une_api_fermee_dit_comment_l_ouvrir() {
        let base = serveur2(
            "HTTP/1.1 403 Forbidden\r\nConnection: close\r\n\r\n",
            "Local API is not enabled",
        );

        let erreur = collections_depuis(&base).expect_err("fermée");

        assert!(matches!(erreur, Erreur::ApiFermee), "vu : {erreur:?}");
        assert!(
            erreur
                .to_string()
                .contains("Permettre aux autres applications"),
            "le remède se dit : {erreur}"
        );
    }

    use super::*;
    use std::io::Write;
    use std::net::TcpListener;

    /// Un serveur qui répond une fois, puis s'arrête : l'API de Zotero,
    /// telle qu'un test peut la fabriquer.
    #[allow(dead_code)] // Utilisé par les épreuves du client.
    fn serveur(reponse: &'static str) -> String {
        let auditeur = TcpListener::bind("127.0.0.1:0").expect("écoute");
        let adresse = auditeur.local_addr().expect("adresse");

        std::thread::spawn(move || {
            if let Ok((mut flux, _)) = auditeur.accept() {
                let mut demande = [0u8; 4096];
                let _ = std::io::Read::read(&mut flux, &mut demande);
                let _ = flux.write_all(reponse.as_bytes());
            }
        });

        format!("http://{}", adresse)
    }

    const REPONSE: &str =
        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n";

    /// Les collections se lisent, avec leur nom, leur parent et leurs notices.
    #[test]
    fn les_collections_se_lisent() {
        let corps = r#"[
            {"key": "AAAA1111", "meta": {"numItems": 12},
             "data": {"key": "AAAA1111", "name": "Thèse", "parentCollection": false}},
            {"key": "BBBB2222", "meta": {"numItems": 3},
             "data": {"key": "BBBB2222", "name": "Chapitre 2", "parentCollection": "AAAA1111"}}
        ]"#;
        let base = serveur2(REPONSE, corps);

        let collections = collections_depuis(&base).expect("collections");

        assert_eq!(collections.len(), 2);
        assert_eq!(collections[0].nom, "Thèse");
        assert_eq!(collections[0].parent, None);
        assert_eq!(collections[0].notices, 12);
        assert_eq!(collections[1].parent.as_deref(), Some("AAAA1111"));
    }

    /// Une bibliothèque plus large que la page : on lit la suite.
    #[test]
    fn les_collections_se_paginent() {
        // Cent-une collections : la première page seule ne suffit pas.
        let mut premiere = String::from("[");
        for numero in 0..100 {
            if numero > 0 {
                premiere.push(',');
            }
            premiere.push_str(&format!(
                r#"{{"key": "K{numero:04}", "meta": {{"numItems": 0}}, "data": {{"key": "K{numero:04}", "name": "n{numero}", "parentCollection": false}}}}"#
            ));
        }
        premiere.push(']');

        let suite = r#"[{"key": "KDERN", "meta": {"numItems": 7}, "data": {"key": "KDERN", "name": "Dernière", "parentCollection": false}}]"#;

        let auditeur = TcpListener::bind("127.0.0.1:0").expect("écoute");
        let adresse = auditeur.local_addr().expect("adresse");

        std::thread::spawn(move || {
            for corps in [premiere, suite.to_string()] {
                let Ok((mut flux, _)) = auditeur.accept() else {
                    return;
                };
                let mut demande = [0u8; 4096];
                let _ = std::io::Read::read(&mut flux, &mut demande);
                let entete = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    corps.len()
                );
                let _ = flux.write_all(entete.as_bytes());
                let _ = flux.write_all(corps.as_bytes());
            }
        });

        let collections = collections_depuis(&format!("http://{}", adresse)).expect("collections");
        assert_eq!(collections.len(), 101);
        assert_eq!(collections[100].nom, "Dernière");
    }

    /// Zotero éteint n'est pas une erreur de code : c'est un état, et le
    /// message dit ce qu'il en est.
    #[test]
    fn un_zotero_eteint_se_reconnait() {
        // Un port qu'on tient fermé : la connexion est refusée.
        let auditeur = TcpListener::bind("127.0.0.1:0").expect("écoute");
        let adresse = auditeur.local_addr().expect("adresse");
        drop(auditeur);

        let erreur = collections_depuis(&format!("http://{}", adresse)).expect_err("éteint");

        assert!(matches!(erreur, Erreur::Injoignable(_)), "vu : {erreur:?}");
        assert!(erreur.to_string().contains("Zotero ne répond pas"));
    }

    /// Une réponse qui n'est pas du JSON se dit, sans emporter le reste.
    #[test]
    fn une_reponse_invalide_se_dit() {
        let base = serveur2(
            "HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n",
            "pas du json",
        );
        let erreur = collections_depuis(&base).expect_err("illisible");
        assert!(matches!(erreur, Erreur::ReponseInvalide(_)));

        let base = serveur2("HTTP/1.1 500 Panne\r\nConnection: close\r\n\r\n", "");
        let erreur = collections_depuis(&base).expect_err("statut 500");
        assert!(erreur.to_string().contains("statut 500"));
    }

    /// Un corps morcelé se remet entier.
    #[test]
    fn un_corps_morcelle_se_remet() {
        let reponse = "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n\
                       4\r\n{\"a\"\r\n4\r\n: 1}\r\n0\r\n\r\n";
        let base = serveur2(reponse, "");
        let corps = requete(&base, "/users/0/collections").expect("corps");
        assert_eq!(corps, "{\"a\": 1}");
    }

    /// Un serveur qui répond à la fois l'en-tête et le corps donnés.
    fn serveur2(entete: &str, corps: &str) -> String {
        let auditeur = TcpListener::bind("127.0.0.1:0").expect("écoute");
        let adresse = auditeur.local_addr().expect("adresse");
        let reponse = format!("{entete}{corps}");

        std::thread::spawn(move || {
            if let Ok((mut flux, _)) = auditeur.accept() {
                let mut demande = [0u8; 4096];
                let _ = std::io::Read::read(&mut flux, &mut demande);
                let _ = flux.write_all(reponse.as_bytes());
            }
        });

        format!("http://{}", adresse)
    }

    /// Le BibTeX d'une collection se compose **nous-mêmes** depuis les
    /// données JSON — l'export `format=bibtex` revient vide sur certains
    /// systèmes, et un fichier vide, c'est BibLaTeX qui refuse le document
    /// entier (bug 2 du rapport 2).
    #[test]
    fn le_bibtex_se_compose_depuis_les_donnees() {
        if std::process::Command::new("typst")
            .arg("--version")
            .output()
            .is_err()
        {
            println!("typst n'est pas installé : test sauté");
            return;
        }
        let corps = r#"[{"key": "ABCD1234", "data": {"key": "ABCD1234", "itemType": "book", "title": "Un titre {Protégé}", "creators": [{"firstName": "N. T.", "lastName": "Wright", "creatorType": "author"}], "date": "2013-05-12", "publisher": "Fortress Press", "place": "Minneapolis", "series": "Christian Origins"}}]"#;

        let base = serveur2(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n",
            corps,
        );

        let bibtex = bibtex_depuis(&base, "AAAA1111").expect("bibtex");

        assert!(
            bibtex.contains("@book{ABCD1234,"),
            "la notice y est : {bibtex}"
        );
        assert!(
            bibtex.contains("author = {Wright, N. T.}"),
            "l'auteur s'y trouve : {bibtex}"
        );
        assert!(
            bibtex.contains("year = {2013}"),
            "l'année est celle de la date : {bibtex}"
        );
        assert!(
            bibtex.contains("zotero = {ABCD1234}"),
            "l'identifiant y est : {bibtex}"
        );

        // Le titre reste nu : pas d'accolades de protection autour des
        // noms (bug 14 du rapport 2).
        assert!(
            bibtex.contains("title = {Un titre Protégé}"),
            "le titre est nu : {bibtex}"
        );

        // Et le fichier se compile : c'est le compilateur qui juge.
        let dossier = std::env::temp_dir().join("typst-writer-epreuve-zotero");
        let _ = std::fs::create_dir_all(&dossier);
        std::fs::write(dossier.join("references-zotero.bib"), &bibtex).expect("écrit");
        std::fs::write(
            dossier.join("document.typ"),
            "#set text(lang: \"fr\")\n#bibliography(\"references-zotero.bib\")\nUn test @ABCD1234.\n",
        )
        .expect("écrit");

        let rendu = std::process::Command::new("typst")
            .args(["compile", dossier.join("document.typ").to_str().unwrap()])
            .output()
            .expect("typst s'exécute");

        assert!(
            rendu.status.success(),
            "le bib se compile toujours : {}",
            String::from_utf8_lossy(&rendu.stderr)
        );
    }
}
