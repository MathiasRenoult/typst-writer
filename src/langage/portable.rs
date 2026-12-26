//! Le fichier `.tw` transportable : un seul fichier suffit au transfert.
//!
//! C'est la demande 3 de `bug-report-7.md` : « un fichier `.tw` unique
//! soit suffisant pour effectuer le transfert » — bibliographie, normes de
//! citation et paramètres du document **embarqués**, et, à partir du
//! seul `.tw`, tout reconstruire : ce que l'éditeur montre, ce que le
//! rendu compose.
//!
//! ## La structure
//!
//! Le document reste le texte d'always : c'est ce que l'éditeur montre,
//! au début du fichier, sans changement pour qui n'utilise pas le
//! transportable. Les pièces embarquées suivent, dans une **clôture**
//! nommée — ligne `~~~~ tw-portable:N`, sections `@nom`, ligne `~~~~` :
//!
//! ```text
//! = Mon document
//!
//! Du texte, comme toujours.
//!
//! ~~~~ tw-portable:1
//! @meta
//! titre: Ma thèse
//! auteur: Alice
//! @normes
//! <le TOML de mise-en-page.toml>
//! @bibliographie
//! @book{dupont2023, ...}
//! ~~~~
//! ```
//!
//! ## La rétrocompatibilité
//!
//! Un `.tw` sans clôture est un `.tw` d'**avant** : [`lire`] rend le
//! texte entier en `document`, aucune pièce embarquée, et rien ne bouge.
//! Un fichier écrit par une version future porte son numéro ; une
//! version qui ne connaît pas un numéro supérieur **refuse d'écrire**
//! par-dessus (elle lit ce qu'elle connaît) plutôt que de perdre les
//! pièces qu'elle ne voit pas — c'est la règle de toute la maison : une
//! donnée ne se perd jamais.

/// La version du format écrite par cette version de l'app.
pub const VERSION: u32 = 3;

/// La clôture : `~~~~ tw-portable:1` ouvre, `~~~~` ferme.
pub(crate) const OUVERTURE: &str = "~~~~ tw-portable:";
const FERMETURE: &str = "~~~~";

/// Le fichier transportable : le document et ses pièces.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FichierPortable {
    /// La version de la clôture trouvée — 0 s'il n'y en a pas.
    pub version: u32,
    /// Le document : ce que l'éditeur montre.
    pub document: String,
    /// Les métadonnées, une paire clé → valeur par ligne — dans l'ordre
    /// de l'auteur.
    pub meta: Vec<(String, String)>,
    /// Les normes de mise en page, en TOML — `mise-en-page.toml`.
    pub normes: String,
    /// La bibliographie, en BibTeX — `references.bib`.
    pub bibliographie: String,
    /// La bibliographie issue de Zotero — `references-zotero.bib`.
    pub bibliographie_zotero: String,
    /// Le glossaire, en TOML — `glossaire.toml`.
    pub glossaire: String,
    /// Les styles bibliographiques du projet, par chemin relatif — les
    /// `.csl` de `styles/`.
    pub styles: Vec<(String, String)>,
    /// Le registre Zotero du projet, tel qu'il est — `zotero.json`.
    pub zotero: String,
    /// Les ressources binaires (images), par chemin relatif, en octets.
    ///
    /// Elles voyagent en base64 dans la clôture : le `.tw` reste un fichier
    /// texte, et pourtant il porte tout le projet.
    pub ressources: Vec<(String, Vec<u8>)>,
}

impl FichierPortable {
    /// Lit un `.tw` : la clôture si elle est là, le texte entier sinon.
    pub fn lire(texte: &str) -> Self {
        let Some((document, version, corps)) = diviser(texte) else {
            return Self {
                document: texte.to_string(),
                ..Default::default()
            };
        };

        let mut document = document.trim_end().to_string();
        document = desecaper_clotures(&document);
        if !document.is_empty() {
            document.push('\n');
        }
        let mut fichier = Self {
            version,
            document,
            ..Default::default()
        };

        let mut section = String::new();
        let mut chemin = String::new();
        let mut tampon = String::new();

        for ligne in corps.lines() {
            // Le corps est indenté de deux — c'est ce qui le fait
            // **replier** par le mécanisme d'indentation de l'éditeur
            // (jalon 3). On retire l'enveloppe, pas davantage :
            // l'indentation interne des notices (BibTeX) se garde.
            let ligne = ligne.strip_prefix("  ").unwrap_or(ligne);

            if let Some((nom, chemin_lu)) = section_ouverte(ligne) {
                fichier.ajouter(&section, &chemin, &tampon);
                tampon.clear();
                section = nom;
                chemin = chemin_lu;
                continue;
            }

            match section.as_str() {
                "meta" => {
                    if let Some((cle, valeur)) = ligne.split_once(':') {
                        let cle = cle.trim().to_string();
                        // La première valeur gagne : les clés ne se
                        // doublent pas, un doublon est une erreur de main.
                        if !fichier.meta.iter().any(|(c, _)| c == &cle) {
                            fichier.meta.push((cle, valeur.trim().to_string()));
                        }
                    }
                }
                "normes"
                | "bibliographie"
                | "bibliographie-zotero"
                | "glossaire"
                | "zotero"
                | "style" => {
                    tampon.push_str(ligne);
                    tampon.push('\n');
                }
                "ressource" => {
                    // Le corps d'une ressource est du base64, une ligne par
                    // morceau ; la première porte son étiquette.
                    let contenu = ligne.strip_prefix("base64:").unwrap_or(ligne);
                    tampon.push_str(contenu.trim());
                }
                _ => {}
            }
        }

        fichier.ajouter(&section, &chemin, &tampon);

        fichier
    }

    /// Range le tampon de la section qui se ferme.
    fn ajouter(&mut self, section: &str, chemin: &str, tampon: &str) {
        use base64::Engine;

        match section {
            "normes" => self.normes = tampon.to_string(),
            "bibliographie" => self.bibliographie = tampon.to_string(),
            "bibliographie-zotero" => self.bibliographie_zotero = tampon.to_string(),
            "glossaire" => self.glossaire = tampon.to_string(),
            "zotero" => self.zotero = tampon.to_string(),
            "style" if !chemin.is_empty() => {
                self.styles.push((chemin.to_string(), tampon.to_string()));
            }
            "ressource" if !chemin.is_empty() => {
                // Un base64 abîmé n'entre pas : la ressource manquera, et
                // l'import le dira — elle ne devient jamais des octets faux.
                if let Ok(octets) = base64::engine::general_purpose::STANDARD.decode(tampon) {
                    self.ressources.push((chemin.to_string(), octets));
                }
            }
            _ => {}
        }
    }

    /// Écrit le `.tw` : le document, puis la clôture.
    pub fn ecrire(&self) -> String {
        let mut out = echapper_clotures(&self.document);
        if !out.ends_with('\n') {
            out.push('\n');
        }
        out.push('\n');
        out.push_str(OUVERTURE);
        out.push_str(&VERSION.to_string());
        out.push('\n');

        // Le corps est indenté : c'est la règle de **repli** de l'éditeur
        // (une région s'ouvre quand la ligne suivante descend) — la
        // clôture se replie d'un clic, sans rien changer au vendor.
        if !self.meta.is_empty() {
            out.push_str("  @meta\n");
            for (cle, valeur) in &self.meta {
                out.push_str("  ");
                out.push_str(cle);
                out.push_str(": ");
                out.push_str(valeur);
                out.push('\n');
            }
        }
        if !self.normes.trim().is_empty() {
            out.push_str("  @normes\n");
            for ligne in self.normes.trim_end().lines() {
                out.push_str("  ");
                out.push_str(ligne);
                out.push('\n');
            }
        }
        if !self.bibliographie.trim().is_empty() {
            out.push_str("  @bibliographie\n");
            for ligne in self.bibliographie.trim_end().lines() {
                out.push_str("  ");
                out.push_str(ligne);
                out.push('\n');
            }
        }
        if !self.bibliographie_zotero.trim().is_empty() {
            out.push_str("  @bibliographie-zotero\n");
            for ligne in self.bibliographie_zotero.trim_end().lines() {
                out.push_str("  ");
                out.push_str(ligne);
                out.push('\n');
            }
        }
        if !self.glossaire.trim().is_empty() {
            out.push_str("  @glossaire\n");
            for ligne in self.glossaire.trim_end().lines() {
                out.push_str("  ");
                out.push_str(ligne);
                out.push('\n');
            }
        }
        for (chemin, contenu) in &self.styles {
            out.push_str(&format!("  @style {chemin}\n"));
            for ligne in contenu.trim_end().lines() {
                out.push_str("  ");
                out.push_str(ligne);
                out.push('\n');
            }
        }
        if !self.zotero.trim().is_empty() {
            out.push_str("  @zotero\n");
            for ligne in self.zotero.trim_end().lines() {
                out.push_str("  ");
                out.push_str(ligne);
                out.push('\n');
            }
        }
        for (chemin, octets) in &self.ressources {
            use base64::Engine;

            out.push_str(&format!("  @ressource {chemin}\n"));
            let encode = base64::engine::general_purpose::STANDARD.encode(octets);

            for (rang, morceau) in encode.as_bytes().chunks(76).enumerate() {
                if rang == 0 {
                    out.push_str("  base64:");
                } else {
                    out.push('\n');
                    out.push_str("  ");
                }
                out.push_str(str::from_utf8(morceau).unwrap_or_default());
            }
            out.push('\n');
        }

        out.push_str(FERMETURE);
        out.push('\n');
        out
    }

    /// Un fichier écrit par le futur : on lit, mais on n'écrira pas
    /// par-dessus — les pièces qu'on ne voit pas ne se perdent pas.
    pub fn version_inconnue(&self) -> bool {
        self.version > VERSION
    }
}

/// Une ligne qui ouvre une section, avec son chemin s'il en a un.
///
/// `@book{…}` en bibliographie n'est pas une section ; `@style styles/a.csl`
/// en est une, avec son chemin.
fn section_ouverte(ligne: &str) -> Option<(String, String)> {
    let nom = ligne.strip_prefix('@')?;
    let (nom, chemin) = match nom.split_once(' ') {
        Some((nom, chemin)) => (nom.trim(), chemin.trim().to_string()),
        None => (nom.trim(), String::new()),
    };

    match nom {
        "meta" | "normes" | "bibliographie" | "bibliographie-zotero" | "glossaire" | "zotero" => {
            Some((nom.to_string(), String::new()))
        }
        "style" | "ressource" if !chemin.is_empty() => Some((nom.to_string(), chemin)),
        _ => None,
    }
}

/// Échappe les lignes commençant par `~~~~` dans le corps du document afin
/// qu'elles ne referment ni n'ouvrent prématurément la clôture portable.
fn echapper_clotures(document: &str) -> String {
    let mut out = String::with_capacity(document.len());
    for ligne in document.split_inclusive('\n') {
        if ligne.starts_with(FERMETURE) {
            out.push('\\');
        }
        out.push_str(ligne);
    }
    out
}

/// Annule [`echapper_clotures`] à la lecture d'un fichier avec clôture.
fn desecaper_clotures(document: &str) -> String {
    let mut out = String::with_capacity(document.len());
    for ligne in document.split_inclusive('\n') {
        if let Some(reste) = ligne.strip_prefix('\\')
            && reste.starts_with(FERMETURE)
        {
            out.push_str(reste);
        } else {
            out.push_str(ligne);
        }
    }
    out
}

/// Sépare le document de la clôture et en lit la version — `None` s'il
/// n'y en a pas.
fn diviser(texte: &str) -> Option<(&str, u32, &str)> {
    // La clôture s'ouvre uniquement au début d'une ligne (jamais après `\`).
    let mut position = 0usize;
    let mut debut = None;
    for ligne in texte.split_inclusive('\n') {
        if ligne.starts_with(OUVERTURE) {
            debut = Some(position);
        }
        position += ligne.len();
    }
    let debut = debut?;
    let apres = &texte[debut + OUVERTURE.len()..];
    let fin_ligne = apres.find('\n')?;
    let version = apres[..fin_ligne].trim().parse().unwrap_or(0);
    let corps = &apres[fin_ligne + 1..];
    let mut rel = 0usize;
    let mut fin = None;
    for ligne in corps.split_inclusive('\n') {
        if ligne.trim_end_matches(['\r', '\n']) == FERMETURE {
            fin = Some(rel);
            break;
        }
        rel += ligne.len();
    }
    let fin = fin?;
    Some((&texte[..debut], version, &corps[..fin]))
}

#[cfg(test)]
mod tests {
    use super::{FichierPortable, VERSION};

    /// Les pièces ajoutées par la version 3 : styles, registre Zotero et
    /// ressources binaires — le fichier reste du texte, et porte tout.
    #[test]
    fn les_clotures_et_la_bibliographie_zotero_font_l_aller_retour() {
        let fichier = FichierPortable {
            document: "= Titre\n\n~~~~\nTexte après quatre tildes\n~~~~ tw-portable:9\n"
                .to_string(),
            bibliographie_zotero: "@book{zot1,\n  title = {Zotero},\n}\n".to_string(),
            ..Default::default()
        };
        let texte = fichier.ecrire();
        let relu = FichierPortable::lire(&texte);
        assert_eq!(relu.document, fichier.document);
        assert_eq!(relu.bibliographie_zotero, fichier.bibliographie_zotero);
    }

    #[test]
    fn les_styles_le_registre_et_les_images_voyagent() {
        let mut fichier = FichierPortable {
            document: "= Le document\n".to_string(),
            styles: vec![(
                "styles/chicago.csl".to_string(),
                "<style version=\"1.0\">\n  <info>Chicago</info>\n</style>\n".to_string(),
            )],
            zotero: "{\"collection\": \"these\"}\n".to_string(),
            ressources: vec![
                (
                    "images/coupe.png".to_string(),
                    vec![0x89, b'P', b'N', b'G', 0, 255],
                ),
                ("dessins/trait.svg".to_string(), b"<svg/>".to_vec()),
            ],
            ..Default::default()
        };

        let texte = fichier.ecrire();
        assert!(texte.contains("@style styles/chicago.csl"), "{texte}");
        assert!(texte.contains("@ressource images/coupe.png"), "{texte}");
        assert!(
            texte.contains("base64:"),
            "le binaire est du texte : {texte}"
        );

        let relu = FichierPortable::lire(&texte);
        assert_eq!(relu.version, VERSION, "la version voyage");
        assert_eq!(relu.document, fichier.document);
        assert_eq!(relu.styles, fichier.styles);
        assert_eq!(relu.zotero, fichier.zotero);
        assert_eq!(relu.ressources.len(), 2);
        assert_eq!(relu.ressources[0].1, fichier.ressources[0].1);
        assert_eq!(relu.ressources[1].0, "dessins/trait.svg");

        // La bijection complète, dans l'ordre des pièces.
        fichier.version = VERSION;
        assert_eq!(relu, fichier);

        let _ = &mut fichier;
    }

    /// Le va-et-vient : ce qui s'écrit se relit, pièce pour pièce.
    #[test]
    fn un_fichier_transportable_fait_l_aller_et_le_retour() {
        let mut fichier = FichierPortable {
            document: "= Mon document\n\nDu texte.\n".to_string(),
            normes: "page_de_titre = true\n".to_string(),
            bibliographie: "@book{dupont2023,\n  title = {Un titre},\n}\n".to_string(),
            ..Default::default()
        };
        fichier
            .meta
            .push(("titre".to_string(), "Ma thèse".to_string()));

        let ecrit = fichier.ecrire();
        let relu = FichierPortable::lire(&ecrit);

        assert_eq!(relu.document, fichier.document, "le document se voit");
        assert_eq!(relu.meta, fichier.meta, "les métadonnées suivent");
        assert_eq!(relu.normes, fichier.normes, "les normes suivent");
        assert_eq!(
            relu.bibliographie, fichier.bibliographie,
            "la bibliographie suit"
        );
        assert!(!relu.version_inconnue(), "la version est connue");
    }

    /// Un `.tw` d'avant la clôture : le texte entier est le document, et
    /// rien ne bouge — la rétrocompatibilité est la règle.
    #[test]
    fn un_fichier_d_avant_lit_sans_bouger() {
        let vieux = "= Titre\n\nDu texte avec @dupont2023 et ^[une note].\n";
        let fichier = FichierPortable::lire(vieux);
        assert_eq!(fichier.document, vieux, "le texte entier est le document");
        assert_eq!(fichier.version, 0, "pas de clôture, pas de version");
        assert!(fichier.meta.is_empty(), "aucune pièce");
    }

    /// Les `@` de la bibliographie (`@book{…}`) ne sont pas des
    /// sections : seul un nom de section connu change de rubrique.
    #[test]
    fn les_arobases_de_la_bibliographie_ne_sont_pas_des_sections() {
        let texte = "Du texte.\n\n~~~~ tw-portable:1\n@bibliographie\n@book{ouvrage,\n  title = {Un},\n}\n~~~~\n";
        let fichier = FichierPortable::lire(texte);
        assert!(
            fichier.bibliographie.contains("@book{ouvrage"),
            "la notice est là"
        );
        assert!(fichier.normes.is_empty(), "pas de fuite entre sections");
    }

    /// Un fichier du futur : on lit, mais on refuse d'écrire par-dessus.
    #[test]
    fn le_futur_ne_se_perd_pas() {
        let futur = "Du texte.\n\n~~~~ tw-portable:99\n@meta\ntitre: Futur\n@inconnue\nune pièce que cette version ne voit pas\n~~~~\n";
        let fichier = FichierPortable::lire(futur);
        assert!(fichier.version_inconnue(), "on sait qu'on ne sait pas tout");
    }
}

#[cfg(test)]
mod tests_repli {
    use super::FichierPortable;

    /// La clôture a la forme que le mécanisme de **repli** de l'éditeur
    /// attend : une ligne d'en-tête à la colonne zéro, un corps plus
    /// profond, une fermeture à la colonne zéro — la région se replie
    /// d'un clic, sans rien changer au vendor (jalon 3).
    #[test]
    fn la_cloture_se_replie_par_indentation() {
        let mut fichier = FichierPortable {
            document: "Du texte.\n".to_string(),
            normes: "page_de_titre = true\n".to_string(),
            ..Default::default()
        };
        fichier
            .meta
            .push(("titre".to_string(), "Ma thèse".to_string()));

        let ecrit = fichier.ecrire();
        let lignes: Vec<&str> = ecrit.lines().collect();
        let entete = lignes
            .iter()
            .position(|l| l.starts_with("~~~~ tw-portable:"))
            .expect("l'en-tête de clôture");
        let fermeture = lignes
            .iter()
            .rposition(|l| *l == "~~~~")
            .expect("la fermeture");

        assert_eq!(
            lignes[entete].len() - lignes[entete].trim_start().len(),
            0,
            "l'en-tête est à la colonne zéro"
        );
        assert_eq!(
            lignes[fermeture].len() - lignes[fermeture].trim_start().len(),
            0,
            "la fermeture est à la colonne zéro"
        );
        assert!(
            lignes[entete + 1..fermeture]
                .iter()
                .all(|l| l.is_empty() || l.starts_with(' ')),
            "le corps est plus profond — c'est la région de repli"
        );
    }
}
