//! Où chercher les personnes : le document ouvert, la liste de l'application,
//! ou les registres de tous les projets.
//!
//! Trois portées, du plus proche au plus large. Le document d'abord : les
//! personnes qu'il cite déjà, pour ne pas les réécrire. L'application ensuite :
//! le catalogue livré et les fiches ajoutées hors projet. Les projets enfin :
//! tout ce que l'auteur a déjà nommé ailleurs.

use std::collections::HashSet;

use crate::project::personnes::{EntreePersonne, Personnes};

/// L'étendue d'une recherche de personnes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Portee {
    /// Les personnes citées par le document ouvert.
    Fichier,
    /// La liste de l'application : le catalogue livré, puis ses ajouts.
    #[default]
    Application,
    /// Les registres de tous les projets de l'application.
    Projets,
}

impl Portee {
    /// Les trois portées, dans l'ordre du sélecteur.
    pub const TOUTES: [Portee; 3] = [Portee::Fichier, Portee::Application, Portee::Projets];

    /// Le libellé du sélecteur.
    pub fn libelle(self) -> &'static str {
        match self {
            Portee::Fichier => "Ce document",
            Portee::Application => "Application",
            Portee::Projets => "Tous les projets",
        }
    }
}

impl std::fmt::Display for Portee {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.libelle())
    }
}

/// Les clés citées par un texte, dans l'ordre d'apparition et sans doublon.
///
/// La forme lue est celle de la balise : `{{p clé}}` ou `{{p clé|expression}}`.
pub fn cites(texte: &str) -> Vec<String> {
    let mut cles: Vec<String> = Vec::new();
    let mut reste = texte;

    while let Some(position) = reste.find("{{p ") {
        let apres = &reste[position + 4..];
        let fin = apres.find(['}', '|', ' ']).unwrap_or(apres.len());
        let cle = apres[..fin].trim();

        if !cle.is_empty() && !cles.iter().any(|connue| connue == cle) {
            cles.push(cle.to_string());
        }

        // Toujours avancer : une clé vide ne doit pas boucler.
        reste = &apres[fin.max(1)..];
    }

    cles
}

/// Le registre de l'application : `personnes.toml` à la racine des données.
pub fn registre_application() -> Vec<EntreePersonne> {
    let chemin =
        crate::services::stockage::dossier_donnees().join(crate::project::personnes::FICHIER);
    Personnes::lire(&chemin).entrees
}

/// Les registres de tous les projets de l'application, fusionnés par clé.
pub fn registres_des_projets() -> Vec<EntreePersonne> {
    let racine = crate::services::stockage::dossier_donnees().join("projets");
    let Ok(lectures) = std::fs::read_dir(&racine) else {
        return Vec::new();
    };

    let mut toutes = Vec::new();
    let mut vues = HashSet::new();

    for lecture in lectures.flatten() {
        let chemin = lecture.path().join(crate::project::personnes::FICHIER);
        if !chemin.is_file() {
            continue;
        }

        for entree in Personnes::lire(&chemin).entrees {
            if vues.insert(entree.cle.clone()) {
                toutes.push(entree);
            }
        }
    }

    trier(&mut toutes);
    toutes
}

/// La liste de l'application : le catalogue livré, puis ses ajouts propres.
pub fn entrees_application() -> Vec<EntreePersonne> {
    let mut toutes: Vec<EntreePersonne> = crate::plugins::personnes::catalogue::toutes().to_vec();
    let mut vues: HashSet<String> = toutes.iter().map(|entree| entree.cle.clone()).collect();

    for entree in registre_application() {
        if vues.insert(entree.cle.clone()) {
            toutes.push(entree);
        }
    }

    trier(&mut toutes);
    toutes
}

/// Les entrées visibles pour une portée.
///
/// Une personne citée par le document mais absente de tous les registres garde
/// sa clé comme nom : elle reste insérable et modifiable, sans être inventée.
pub fn entrees_pour(
    portee: Portee,
    texte: &str,
    registre_du_projet: &[EntreePersonne],
    projets: &[EntreePersonne],
) -> Vec<EntreePersonne> {
    match portee {
        Portee::Application => entrees_application(),
        Portee::Projets => projets.to_vec(),
        Portee::Fichier => cites(texte)
            .into_iter()
            .map(|cle| {
                registre_du_projet
                    .iter()
                    .chain(projets.iter())
                    .chain(crate::plugins::personnes::catalogue::toutes().iter())
                    .find(|entree| entree.cle == cle)
                    .cloned()
                    .unwrap_or_else(|| EntreePersonne {
                        cle: cle.clone(),
                        nom: cle,
                        ..Default::default()
                    })
            })
            .collect(),
    }
}

/// L'ordre d'une liste : le nom de classement, puis le nom affiché.
fn trier(entrees: &mut [EntreePersonne]) {
    entrees.sort_by(|gauche, droite| {
        let cle = |entree: &EntreePersonne| {
            entree
                .tri
                .clone()
                .unwrap_or_else(|| entree.nom.clone())
                .to_lowercase()
        };
        cle(gauche).cmp(&cle(droite))
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entree(cle: &str, nom: &str) -> EntreePersonne {
        EntreePersonne {
            cle: cle.to_string(),
            nom: nom.to_string(),
            ..Default::default()
        }
    }

    #[test]
    fn les_citations_se_lisent_dans_l_ordre_sans_doublon() {
        let texte = "Un {{p augustin}} puis {{p thomas-aquin|nom}} et de nouveau \
                     {{p augustin}}, enfin {{p calvin}}.";

        assert_eq!(cites(texte), vec!["augustin", "thomas-aquin", "calvin"]);
    }

    #[test]
    fn une_citation_mal_formee_ne_boucle_pas() {
        assert_eq!(cites("{{p }} et {{p}} et {{p x}}"), vec!["x"]);
    }

    #[test]
    fn la_portee_du_fichier_resout_les_noms_par_le_projet() {
        let projet = vec![entree("augustin", "Augustin d'Hippone")];
        let entrees = entrees_pour(
            Portee::Fichier,
            "{{p augustin}} {{p inconnu}}",
            &projet,
            &[],
        );

        assert_eq!(entrees.len(), 2);
        assert_eq!(entrees[0].nom, "Augustin d'Hippone");
        assert_eq!(entrees[1].cle, "inconnu");
        assert_eq!(entrees[1].nom, "inconnu", "le nom n'est pas inventé");
    }

    #[test]
    fn la_portee_des_projets_ne_garde_que_les_registres_des_projets() {
        let projets = vec![entree("calvin", "Jean Calvin")];
        let entrees = entrees_pour(Portee::Projets, "", &[], &projets);

        assert_eq!(entrees.len(), 1);
        assert_eq!(entrees[0].cle, "calvin");
    }

    #[test]
    fn la_liste_de_l_application_porte_le_catalogue() {
        let entrees = entrees_application();

        assert!(
            entrees.iter().any(|entree| entree.cle == "augustin"),
            "le catalogue livré comprend Augustin"
        );
    }
}
