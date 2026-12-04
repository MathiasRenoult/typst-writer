//! Les versions antérieures d'un document, telles que l'écran de
//! récupération les montre : date, taille, empreinte et aperçu.
//!
//! Le module ne décide rien : il lit `sauvegardes/` et présente. La
//! restauration elle-même passe par `State`, qui sauvegarde le texte courant
//! avant de le remplacer.

use std::path::{Path, PathBuf};

/// Une copie présente dans `sauvegardes/`.
#[derive(Debug, Clone)]
pub struct VersionSauvee {
    /// Le fichier complet.
    pub chemin: PathBuf,
    /// Son nom lisible.
    pub nom: String,
    /// La date de la copie, dans le fuseau local.
    pub date: String,
    /// Sa taille en octets.
    pub taille: u64,
    /// Son empreinte, en hexadécimal.
    pub empreinte: String,
    /// Le début du texte, pour reconnaître la version.
    pub apercu: String,
}

/// L'écran de restauration : la cible et les copies disponibles.
#[derive(Debug, Clone)]
pub struct Restauration {
    /// Le document qui serait remplacé.
    pub cible: PathBuf,
    /// Le texte actuel du document, tel qu'il serait remplacé — une copie,
    /// prise à l'ouverture de l'écran.
    pub actuel: String,
    /// Les copies, de la plus récente à la plus ancienne.
    pub versions: Vec<VersionSauvee>,
    /// La copie choisie.
    pub choisie: Option<usize>,
    /// La comparaison entre le texte actuel et la copie choisie.
    pub comparaison: Option<Comparaison>,
    /// Les copies qui n'ont pas pu être lues.
    pub illisibles: usize,
}

impl Restauration {
    /// Choisit une copie, et compare son texte au texte actuel.
    ///
    /// La comparaison se refait au choix, pas à chaque image : le geste est
    /// rare, et lire une copie pèse moins qu'un diff permanent.
    pub fn choisir(&mut self, index: usize) {
        if index >= self.versions.len() {
            return;
        }
        self.choisie = Some(index);
        self.comparaison = self
            .versions
            .get(index)
            .and_then(|version| std::fs::read(&version.chemin).ok())
            .map(|octets| String::from_utf8_lossy(&octets).into_owned())
            .map(|version| comparer(&self.actuel, &version));
    }
}

/// Le genre d'un bloc de différence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Genre {
    /// Ces lignes sont dans le texte actuel, pas dans la copie.
    Retire,
    /// Ces lignes sont dans la copie, pas dans le texte actuel.
    Ajoute,
}

/// Un bloc de lignes changées, prêt pour l'affichage.
#[derive(Debug, Clone, PartialEq)]
pub struct Changement {
    pub genre: Genre,
    /// Les lignes du bloc, bornées pour l'affichage.
    pub lignes: Vec<String>,
    /// Des lignes de ce bloc ne sont pas montrées.
    pub tronque: bool,
}

/// Ce que la restauration changerait au texte actuel.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Comparaison {
    /// Le nombre de lignes que la copie ajouterait.
    pub ajoutees: usize,
    /// Le nombre de lignes qu'elle retirerait.
    pub supprimees: usize,
    /// Les premiers blocs, pour l'affichage.
    pub changements: Vec<Changement>,
    /// Les blocs au-delà de ceux qui sont montrés.
    pub autres: usize,
    /// Le document est trop gros pour une comparaison ligne à ligne : le
    /// milieu du texte est résumé en un seul bloc.
    pub partielle: bool,
}

impl Comparaison {
    /// La copie et le texte actuel sont-ils identiques ?
    pub fn identique(&self) -> bool {
        self.ajoutees == 0 && self.supprimees == 0
    }
}

/// Le nombre de blocs montrés.
const CHANGEMENTS_MONTRES: usize = 4;

/// Le nombre de lignes montrées par bloc.
const LIGNES_MONTRÉES: usize = 4;

/// Au-delà de ce nombre de cases, la comparaison ligne à ligne coûterait
/// trop cher : le milieu du texte est résumé.
const LIMITE_CELLULES: usize = 1_000_000;

/// Compare deux textes, ligne à ligne, du point de vue de la restauration :
/// les lignes du texte actuel absentes de la copie sont « retirées », celles
/// de la copie absentes du texte actuel sont « ajoutées ».
pub fn comparer(actuel: &str, version: &str) -> Comparaison {
    let anciennes: Vec<&str> = actuel.lines().collect();
    let nouvelles: Vec<&str> = version.lines().collect();

    // La tête et la queue communes ne coûtent rien : un paragraphe modifié
    // au milieu d'un document n'oblige pas à comparer tout le document.
    let mut debut = 0;
    while debut < anciennes.len() && debut < nouvelles.len() && anciennes[debut] == nouvelles[debut]
    {
        debut += 1;
    }

    let mut fin_anciennes = anciennes.len();
    let mut fin_nouvelles = nouvelles.len();
    while fin_anciennes > debut
        && fin_nouvelles > debut
        && anciennes[fin_anciennes - 1] == nouvelles[fin_nouvelles - 1]
    {
        fin_anciennes -= 1;
        fin_nouvelles -= 1;
    }

    let milieu_ancien = &anciennes[debut..fin_anciennes];
    let milieu_nouveau = &nouvelles[debut..fin_nouvelles];

    let mut comparaison = Comparaison::default();

    // Le milieu est vide d'un côté : tout est ajouté, ou tout est retiré.
    if milieu_ancien.is_empty() || milieu_nouveau.is_empty() {
        pousser(
            &mut comparaison,
            Genre::Retire,
            milieu_ancien.iter().map(|ligne| ligne.to_string()),
        );
        pousser(
            &mut comparaison,
            Genre::Ajoute,
            milieu_nouveau.iter().map(|ligne| ligne.to_string()),
        );
        return comparaison;
    }

    // Trop de lignes pour une table de comparaison : le milieu est résumé.
    if milieu_ancien.len().saturating_mul(milieu_nouveau.len()) > LIMITE_CELLULES {
        comparaison.partielle = true;
        pousser(
            &mut comparaison,
            Genre::Retire,
            milieu_ancien.iter().map(|ligne| ligne.to_string()),
        );
        pousser(
            &mut comparaison,
            Genre::Ajoute,
            milieu_nouveau.iter().map(|ligne| ligne.to_string()),
        );
        return comparaison;
    }

    // La table des plus longues sous-séquences communes, remplie à l'envers.
    let n = milieu_ancien.len();
    let m = milieu_nouveau.len();
    let largeur = m + 1;
    let mut table = vec![0u32; (n + 1) * largeur];

    for i in (0..n).rev() {
        for j in (0..m).rev() {
            table[i * largeur + j] = if milieu_ancien[i] == milieu_nouveau[j] {
                table[(i + 1) * largeur + j + 1] + 1
            } else {
                table[(i + 1) * largeur + j].max(table[i * largeur + j + 1])
            };
        }
    }

    let mut i = 0;
    let mut j = 0;
    let mut retires = Vec::new();
    let mut ajoutes = Vec::new();

    while i < n || j < m {
        if i < n && j < m && milieu_ancien[i] == milieu_nouveau[j] {
            // Une ligne commune ferme les blocs en cours.
            pousser(&mut comparaison, Genre::Retire, retires.drain(..));
            pousser(&mut comparaison, Genre::Ajoute, ajoutes.drain(..));
            i += 1;
            j += 1;
        } else if j >= m || (i < n && table[(i + 1) * largeur + j] >= table[i * largeur + j + 1]) {
            retires.push(milieu_ancien[i].to_string());
            i += 1;
        } else {
            ajoutes.push(milieu_nouveau[j].to_string());
            j += 1;
        }
    }
    pousser(&mut comparaison, Genre::Retire, retires.into_iter());
    pousser(&mut comparaison, Genre::Ajoute, ajoutes.into_iter());

    comparaison
}

/// Ajoute un bloc de différence, s'il n'est pas vide.
///
/// Les lignes sont comptées en entier ; seules les premières sont gardées
/// pour l'affichage, et le reste est dit par un « … ».
fn pousser(comparaison: &mut Comparaison, genre: Genre, lignes: impl Iterator<Item = String>) {
    let lignes: Vec<String> = lignes.collect();
    if lignes.is_empty() {
        return;
    }

    match genre {
        Genre::Retire => comparaison.supprimees += lignes.len(),
        Genre::Ajoute => comparaison.ajoutees += lignes.len(),
    }

    if comparaison.changements.len() >= CHANGEMENTS_MONTRES {
        comparaison.autres += 1;
        return;
    }

    comparaison.changements.push(Changement {
        genre,
        tronque: lignes.len() > LIGNES_MONTRÉES,
        lignes: lignes.into_iter().take(LIGNES_MONTRÉES).collect(),
    });
}

/// Lit les sauvegardes du document `cible`, et compare la plus récente au
/// texte `actuel` — celui qui serait remplacé.
pub fn ouvrir(projet: &Path, cible: &Path, actuel: &str) -> Result<Restauration, String> {
    let dossier = crate::project::sauvegardes_dir(projet);
    let nom = cible
        .file_name()
        .ok_or_else(|| "Le document n'a pas de nom de fichier.".to_string())?
        .to_string_lossy()
        .to_string();
    let prefixe = format!("{nom}.");

    let mut versions = Vec::new();
    let mut illisibles = 0;
    match std::fs::read_dir(&dossier) {
        Ok(entrees) => {
            for entree in entrees.flatten() {
                let chemin = entree.path();
                let Some(nom_copie) = chemin.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                if !nom_copie.starts_with(&prefixe) {
                    continue;
                }
                let nom_copie = nom_copie.to_string();
                let horodatage = nom_copie
                    .strip_prefix(&prefixe)
                    .and_then(|reste| reste.split('-').next())
                    .and_then(|secondes| secondes.parse::<u64>().ok());
                let Ok(metadata) = chemin.metadata() else {
                    illisibles += 1;
                    continue;
                };
                let Ok(octets) = std::fs::read(&chemin) else {
                    illisibles += 1;
                    continue;
                };
                let date = horodatage
                    .map(date_lisible)
                    .or_else(|| {
                        metadata
                            .modified()
                            .ok()
                            .and_then(|date| date.duration_since(std::time::UNIX_EPOCH).ok())
                            .map(|duree| date_lisible(duree.as_secs()))
                    })
                    .unwrap_or_else(|| "date inconnue".to_string());
                let texte = String::from_utf8_lossy(&octets[..octets.len().min(4096)]);
                let mut apercu = texte.split_whitespace().collect::<Vec<_>>().join(" ");
                if apercu.chars().count() > 220 {
                    apercu = format!("{}…", apercu.chars().take(220).collect::<String>());
                }
                versions.push(VersionSauvee {
                    chemin,
                    nom: nom_copie,
                    date,
                    taille: metadata.len(),
                    empreinte: format!("{:016x}", crate::project::empreinte_contenu(&octets)),
                    apercu,
                });
            }
        }
        Err(erreur) if erreur.kind() == std::io::ErrorKind::NotFound => {}
        Err(erreur) => {
            return Err(format!(
                "Le dossier des sauvegardes est illisible : {erreur}"
            ));
        }
    }
    versions.sort_by(|a, b| b.nom.cmp(&a.nom));

    let mut restauration = Restauration {
        cible: cible.to_path_buf(),
        actuel: actuel.to_string(),
        choisie: None,
        comparaison: None,
        versions,
        illisibles,
    };

    if !restauration.versions.is_empty() {
        restauration.choisir(0);
    }

    Ok(restauration)
}

/// Une date lisible : `JJ/MM/AAAA HH:MM`, dans le fuseau local.
///
/// Le nom de la copie porte l'heure en secondes ; la date affichée doit être
/// celle que l'auteur a vécue, pas celle de Greenwich.
pub(crate) fn date_lisible(secondes: u64) -> String {
    let offset = time::UtcOffset::current_local_offset().unwrap_or(time::UtcOffset::UTC);
    date_lisible_avec(secondes, offset)
}

/// La même date, avec un fuseau explicite — pour les épreuves.
fn date_lisible_avec(secondes: u64, offset: time::UtcOffset) -> String {
    let Ok(date) = time::OffsetDateTime::from_unix_timestamp(secondes as i64) else {
        return "date inconnue".to_string();
    };
    let date = date.to_offset(offset);
    format!(
        "{:02}/{:02}/{:04} {:02}:{:02}",
        date.day(),
        u8::from(date.month()),
        date.year(),
        date.hour(),
        date.minute()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_date_du_premier_jour_se_lit() {
        let utc = time::UtcOffset::UTC;
        assert_eq!(date_lisible_avec(0, utc), "01/01/1970 00:00");
        assert_eq!(
            date_lisible_avec(86_400 + 3_600 + 60, utc),
            "02/01/1970 01:01"
        );
        let plus_une_heure = time::UtcOffset::from_hms(1, 0, 0).unwrap();
        assert_eq!(
            date_lisible_avec(0, plus_une_heure),
            "01/01/1970 01:00",
            "la date suit le fuseau local"
        );
    }

    #[test]
    fn les_copies_du_document_se_lisent_avec_leur_premier_texte() {
        let projet =
            std::env::temp_dir().join(format!("typst-writer-restauration-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&projet);
        let sauvegardes = crate::project::sauvegardes_dir(&projet);
        std::fs::create_dir_all(&sauvegardes).unwrap();
        std::fs::write(sauvegardes.join("document.tw.100"), "version ancienne\n").unwrap();
        std::fs::write(sauvegardes.join("document.tw.200"), "version récente\n").unwrap();

        let mut restauration =
            ouvrir(&projet, &projet.join("document.tw"), "version récente\n").unwrap();
        assert_eq!(restauration.versions.len(), 2);
        assert_eq!(restauration.versions[0].nom, "document.tw.200");
        assert!(restauration.versions[0].apercu.contains("récente"));
        assert_eq!(
            restauration.versions[0].taille,
            std::fs::metadata(sauvegardes.join("document.tw.200"))
                .unwrap()
                .len()
        );
        assert_eq!(restauration.versions[0].empreinte.len(), 16);
        assert_eq!(restauration.choisie, Some(0));
        assert_eq!(restauration.illisibles, 0);
        assert!(
            restauration
                .comparaison
                .as_ref()
                .is_some_and(|comparaison| comparaison.identique()),
            "la copie choisie est comparée au texte actuel"
        );

        // Choisir une autre copie refait la comparaison.
        restauration.choisir(1);
        let comparaison = restauration.comparaison.as_ref().expect("comparaison");
        assert_eq!(comparaison.supprimees, 1);
        assert_eq!(comparaison.ajoutees, 1);
        assert!(!comparaison.identique());

        let _ = std::fs::remove_dir_all(&projet);
    }

    /// Une copie identique ne propose aucune différence.
    #[test]
    fn une_version_identique_ne_change_rien() {
        let comparaison = comparer("a\nb\nc\n", "a\nb\nc\n");

        assert!(comparaison.identique());
        assert!(comparaison.changements.is_empty());
    }

    /// Une ligne ajoutée, une ligne retirée : le texte les dit.
    #[test]
    fn une_ligne_ajoutee_ou_retiree_se_lit() {
        let ajout = comparer("a\nb\nc\n", "a\nX\nb\nc\n");
        assert_eq!(ajout.ajoutees, 1);
        assert_eq!(ajout.supprimees, 0);
        assert_eq!(ajout.changements[0].genre, Genre::Ajoute);
        assert_eq!(ajout.changements[0].lignes, ["X"]);

        let retrait = comparer("a\nb\nc\n", "a\nc\n");
        assert_eq!(retrait.supprimees, 1);
        assert_eq!(retrait.changements[0].genre, Genre::Retire);
        assert_eq!(retrait.changements[0].lignes, ["b"]);
    }

    /// Un paragraphe modifié au milieu d'un long texte ne coûte que lui.
    #[test]
    fn un_paragraphe_modifie_au_milieu_ne_compare_que_lui() {
        let mut actuel = String::new();
        let mut version = String::new();

        for rang in 0..200 {
            let ligne = format!("ligne {rang}");
            actuel.push_str(&ligne);
            actuel.push('\n');

            if rang == 100 {
                version.push_str("ligne remplacée\n");
            } else {
                version.push_str(&ligne);
                version.push('\n');
            }
        }

        let comparaison = comparer(&actuel, &version);

        assert_eq!(comparaison.supprimees, 1);
        assert_eq!(comparaison.ajoutees, 1);
        assert!(!comparaison.partielle);
        assert!(
            comparaison.changements.iter().any(|changement| changement
                .lignes
                .iter()
                .any(|ligne| ligne == "ligne remplacée")),
            "la ligne nouvelle est montrée"
        );
    }

    /// Un document trop gros pour la table de comparaison est résumé, sans
    /// mentir sur les comptes.
    #[test]
    fn un_document_trop_gros_est_resume() {
        let actuel: String = (0..1500).map(|rang| format!("a{rang}\n")).collect();
        let version: String = (0..1500).map(|rang| format!("b{rang}\n")).collect();

        let comparaison = comparer(&actuel, &version);

        assert!(comparaison.partielle);
        assert_eq!(comparaison.supprimees, 1500);
        assert_eq!(comparaison.ajoutees, 1500);
        assert!(
            comparaison.changements.len() <= 4,
            "l'affichage reste borné"
        );
    }
}
