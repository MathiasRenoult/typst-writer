//! Le catalogue des personnes livré avec l'application.
//!
//! Il donne des noms, leurs dates et leur qualité, pour que l'auteur n'ait pas
//! à ressaisir les mêmes fiches d'un projet à l'autre. Le fichier vit avec le
//! code (`catalogue.tsv`) : il part avec le binaire, sans réseau ni dossier de
//! données.
//!
//! Le catalogue **ne cite personne** : une entrée n'entre dans un document que
//! si l'auteur la choisit, et elle est alors écrite dans le registre du projet.

use std::sync::OnceLock;

use crate::project::personnes::EntreePersonne;

/// Les données, embarquées dans le binaire.
const DONNEES: &str = include_str!("catalogue.tsv");

/// Le catalogue, lu une seule fois.
static CATALOGUE: OnceLock<Vec<EntreePersonne>> = OnceLock::new();

/// Toutes les entrées du catalogue, dans l'ordre du fichier.
pub fn toutes() -> &'static [EntreePersonne] {
    CATALOGUE.get_or_init(|| lire(DONNEES))
}

/// La lecture du fichier : une ligne par personne.
///
/// Format complet à onze colonnes séparées par des tabulations :
/// `cle`, `nom`, `nom_simple`, `alias`, `tri`, `naissance`, `mort`,
/// `dates`, `qualite`, `variantes` (séparées par `;`), `image` (URL Wikipédia
/// ou chemin relatif).
///
/// L'ancien format à quatre colonnes (`cle`, `nom`, `dates`, `qualite`) reste
/// accepté en compatibilité et découpe automatiquement les bornes `naissance`
/// et `mort` quand elles sont reconnues.
fn lire(texte: &str) -> Vec<EntreePersonne> {
    let mut entrees = Vec::new();
    let mut vues = std::collections::HashSet::new();

    let champ = |valeur: &str| {
        let valeur = valeur.trim();
        (!valeur.is_empty() && valeur != "—").then(|| valeur.to_string())
    };

    for ligne in texte.lines() {
        let ligne = ligne.trim_end_matches('\r');
        if ligne.trim().is_empty() || ligne.starts_with('#') {
            continue;
        }

        let champs: Vec<&str> = ligne.split('\t').collect();
        if champs.len() < 2 {
            continue;
        }

        let cle = champs[0].trim();
        let nom = champs[1].trim();
        if cle.is_empty() || nom.is_empty() || !EntreePersonne::cle_valide(cle) {
            continue;
        }

        // Deux lignes qui donnent la même clé : la première gagne, le fichier
        // reste la seule autorité.
        if !vues.insert(cle.to_string()) {
            continue;
        }

        let entree = if champs.len() >= 10 {
            let variantes = champs[9]
                .split(';')
                .map(str::trim)
                .filter(|v| !v.is_empty() && *v != "—")
                .map(str::to_string)
                .collect();

            EntreePersonne {
                cle: cle.to_string(),
                nom: nom.to_string(),
                nom_simple: champ(champs[2]),
                alias: champ(champs[3]),
                tri: champ(champs[4]),
                naissance: champ(champs[5]),
                mort: champ(champs[6]),
                dates: champ(champs[7]),
                qualite: champ(champs[8]),
                variantes,
                image: champs.get(10).copied().and_then(champ),
            }
        } else {
            let dates_brutes = champs.get(2).copied().unwrap_or("").trim();
            let qualite = champs.get(3).copied().unwrap_or("");
            let (naissance, mort, dates) = decouper_dates(dates_brutes);

            EntreePersonne {
                cle: cle.to_string(),
                nom: nom.to_string(),
                naissance,
                mort,
                dates,
                qualite: champ(qualite),
                ..Default::default()
            }
        };

        entrees.push(entree);
    }

    entrees
}

/// Sépare une chaîne historique de dates (« 354-430 », « v. 490-435 av. J.-C. »,
/// « 1955- », « † 64 ») en `(naissance, mort, dates_libres)`.
fn decouper_dates(brut: &str) -> (Option<String>, Option<String>, Option<String>) {
    let brut = brut.trim();
    if brut.is_empty() || brut == "—" {
        return (None, None, None);
    }

    if let Some(mort) = brut.strip_prefix('†') {
        let mort = mort.trim();
        return (None, (!mort.is_empty()).then(|| mort.to_string()), None);
    }

    if brut.contains("s.") {
        return (None, None, Some(brut.to_string()));
    }

    if let Some(reste) = brut.strip_suffix(" av. J.-C.")
        && let Some((debut, fin)) = reste.split_once('-')
    {
        let debut = debut.trim();
        let fin = fin.trim();
        let naissance = (!debut.is_empty() && debut != "?").then(|| format!("{debut} av. J.-C."));
        let mort = (!fin.is_empty() && fin != "?").then(|| format!("{fin} av. J.-C."));
        return (naissance, mort, None);
    }

    if let Some(pos) = brut.find("av. J.-C.-") {
        let fin_bce = pos + "av. J.-C.".len();
        let debut = brut[..fin_bce].trim();
        let fin = brut[fin_bce + 1..].trim();
        return (
            (!debut.is_empty()).then(|| debut.to_string()),
            (!fin.is_empty() && fin != "?").then(|| fin.to_string()),
            None,
        );
    }

    if let Some((debut, fin)) = brut.split_once('-') {
        let debut = debut.trim();
        let fin = fin.trim();
        let naissance = (!debut.is_empty() && debut != "?").then(|| debut.to_string());
        let mort = (!fin.is_empty() && fin != "?").then(|| fin.to_string());
        return (naissance, mort, None);
    }

    (None, None, Some(brut.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_catalogue_se_lit_et_ne_double_pas_les_cles() {
        let texte = "\
augustin\tAugustin d'Hippone\tAugustin\tSaint Augustin\tAugustin d'Hippone\t354\t430\t\tévêque d'Hippone\tSaint Augustin;Aurelius Augustinus
augustin\tDoublon\t\t
# commentaire
ligne incomplète
thomas-aquin\tThomas d'Aquin\t1225-1274\tthéologien dominicain
";
        let entrees = lire(texte);

        assert_eq!(entrees.len(), 2);
        assert_eq!(entrees[0].cle, "augustin");
        assert_eq!(entrees[0].nom, "Augustin d'Hippone");
        assert_eq!(entrees[0].nom_simple.as_deref(), Some("Augustin"));
        assert_eq!(entrees[0].alias.as_deref(), Some("Saint Augustin"));
        assert_eq!(entrees[0].tri.as_deref(), Some("Augustin d'Hippone"));
        assert_eq!(entrees[0].naissance.as_deref(), Some("354"));
        assert_eq!(entrees[0].mort.as_deref(), Some("430"));
        assert_eq!(entrees[0].dates, None);
        assert_eq!(entrees[0].qualite.as_deref(), Some("évêque d'Hippone"));
        assert_eq!(
            entrees[0].variantes,
            vec!["Saint Augustin", "Aurelius Augustinus"]
        );
        assert_eq!(entrees[1].cle, "thomas-aquin");
        assert_eq!(entrees[1].naissance.as_deref(), Some("1225"));
        assert_eq!(entrees[1].mort.as_deref(), Some("1274"));
        assert_eq!(entrees[1].dates, None);
    }

    #[test]
    fn un_tiret_vaut_absence_de_dates() {
        let entrees = lire("abraham\tAbraham\t—\tpatriarche biblique\n");

        assert_eq!(entrees.len(), 1);
        assert_eq!(entrees[0].naissance, None);
        assert_eq!(entrees[0].mort, None);
        assert_eq!(entrees[0].dates, None);
        assert_eq!(entrees[0].qualite.as_deref(), Some("patriarche biblique"));
    }

    #[test]
    fn le_catalogue_livre_est_coherent() {
        let toutes = toutes();

        assert!(
            toutes.len() >= 2000,
            "le catalogue livré : {}",
            toutes.len()
        );

        let mut cles: Vec<&str> = toutes.iter().map(|entree| entree.cle.as_str()).collect();
        let total = cles.len();
        cles.sort_unstable();
        cles.dedup();
        assert_eq!(cles.len(), total, "aucune clé en double");

        let mut avec_naissance_ou_mort = 0usize;
        let mut avec_nom_simple = 0usize;
        let mut avec_tri = 0usize;
        let mut avec_alias = 0usize;
        let mut avec_variantes = 0usize;
        let mut avec_image = 0usize;

        for entree in toutes {
            assert!(EntreePersonne::cle_valide(&entree.cle), "{}", entree.cle);
            assert!(!entree.nom.trim().is_empty(), "{}", entree.cle);

            if entree.naissance.is_some() || entree.mort.is_some() {
                avec_naissance_ou_mort += 1;
                assert!(
                    entree.dates.is_none(),
                    "dates libres redondantes avec naissance/mort pour {}",
                    entree.cle
                );
            }
            if entree.nom_simple.is_some() {
                avec_nom_simple += 1;
            }
            if entree.tri.is_some() {
                avec_tri += 1;
            }
            if entree.alias.is_some() {
                avec_alias += 1;
            }
            if !entree.variantes.is_empty() {
                avec_variantes += 1;
            }
            if let Some(url) = entree.image.as_deref() {
                assert!(
                    url.starts_with("https://"),
                    "URL image attendue en https:// pour {} : {url}",
                    entree.cle
                );
                avec_image += 1;
            }
        }

        assert!(
            avec_naissance_ou_mort >= 1800,
            "dates séparées : {avec_naissance_ou_mort}"
        );
        assert!(avec_nom_simple >= 1400, "noms simples : {avec_nom_simple}");
        assert!(avec_tri >= 1200, "clés de tri : {avec_tri}");
        assert!(avec_alias >= 250, "alias : {avec_alias}");
        assert!(avec_variantes >= 300, "variantes : {avec_variantes}");
        assert!(avec_image >= 1800, "images Wikipédia : {avec_image}");

        let augustin = toutes
            .iter()
            .find(|e| e.cle == "augustin")
            .expect("augustin");
        assert_eq!(augustin.nom_simple.as_deref(), Some("Augustin"));
        assert_eq!(augustin.alias.as_deref(), Some("Saint Augustin"));
        assert_eq!(augustin.naissance.as_deref(), Some("354"));
        assert_eq!(augustin.mort.as_deref(), Some("430"));
        assert_eq!(augustin.dates, None);
        assert!(augustin.image.is_some(), "image attendue pour augustin");

        let barth = toutes
            .iter()
            .find(|e| e.cle == "karl-barth")
            .expect("karl-barth");
        assert_eq!(barth.nom_simple.as_deref(), Some("Barth"));
        assert_eq!(barth.tri.as_deref(), Some("Barth, Karl"));
        assert_eq!(barth.naissance.as_deref(), Some("1886"));
        assert_eq!(barth.mort.as_deref(), Some("1968"));

        let romer = toutes
            .iter()
            .find(|e| e.cle == "thomas-romer")
            .expect("thomas-romer");
        assert_eq!(romer.nom_simple.as_deref(), Some("Römer"));
        assert_eq!(romer.tri.as_deref(), Some("Römer, Thomas"));
        assert_eq!(romer.naissance.as_deref(), Some("1955"));
        assert_eq!(romer.mort, None);

        for cle in [
            "jean-cassien",
            "hildegarde-bingen",
            "charles-quint",
            "hannah-arendt",
            "robert-schuman",
        ] {
            assert!(
                toutes.iter().any(|e| e.cle == cle),
                "entrée attendue absente : {cle}"
            );
        }
    }
}
