//! L'accueil de première ouverture : dire ce qu'est Typst Writer, comment
//! le document se compose, et proposer les deux métadonnées qui servent
//! tout de suite — le titre et l'auteur.
//!
//! Le projet existe déjà : l'accueil ne crée rien, il habille le premier
//! projet et laisse l'auteur entrer sans formulaire obligatoire.

use super::{Message, State, relancer_compilation};
use crate::app::state::{Accueil, Note};
use crate::project::metadonnees::Metadonnees;
use iced::Task;
use std::path::Path;

pub(super) fn update(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::AccueilTitre(titre) => {
            if let Some(accueil) = state.accueil.as_mut() {
                accueil.titre = titre;
                accueil.erreur = None;
            }

            Task::none()
        }
        Message::AccueilAuteur(auteur) => {
            if let Some(accueil) = state.accueil.as_mut() {
                accueil.auteur = auteur;
                accueil.erreur = None;
            }

            Task::none()
        }
        Message::AccueilCommencer => {
            let Some(accueil) = state.accueil.clone() else {
                return Task::none();
            };

            if !state.projet_verrouille(&state.project.dir) {
                let message =
                    "Le projet est en lecture seule : les métadonnées ne peuvent pas être écrites."
                        .to_string();
                if let Some(ouvert) = state.accueil.as_mut() {
                    ouvert.erreur = Some(message.clone());
                }
                state.note = Some(Note::erreur(message));
                return Task::none();
            }

            if let Err(erreur) = enregistrer_les_metadonnees(&state.project.dir, &accueil) {
                let message = format!("Métadonnées non enregistrées : {erreur}");
                if let Some(ouvert) = state.accueil.as_mut() {
                    ouvert.erreur = Some(message.clone());
                }
                state.note = Some(Note::erreur(message));
                return Task::none();
            }

            // Si le document est vierge et que l'utilisateur a renseigné un titre
            // ou un nom, activer la page de titre et amorcer le document pour que
            // l'aperçu montre immédiatement le résultat au lieu d'une page blanche.
            let a_identite = !accueil.titre.trim().is_empty() || !accueil.auteur.trim().is_empty();
            let mut taches = Vec::new();
            if a_identite {
                if !state.reglages.page_de_titre {
                    state.reglages.page_de_titre = true;
                    let accrocher = crate::mise_en_page::accroche_manquante(&state.project.dir);
                    let _ = crate::mise_en_page::appliquer(
                        &state.project.dir,
                        &state.reglages,
                        accrocher,
                    );
                }
                if state.editor.content().trim().is_empty() {
                    let amorce = "# Introduction\n\n";
                    taches.push(state.editor.replace_span(0, 0, amorce).map(Message::Editor));
                }
            }

            state.accueil = None;
            state.save_session();
            taches.push(super::palette::redonner_le_clavier(state));
            taches.push(relancer_compilation(state));
            Task::batch(taches)
        }
        Message::AccueilPasser => {
            state.accueil = None;
            state.save_session();
            super::palette::redonner_le_clavier(state)
        }
        _ => Task::none(),
    }
}

/// Écrit le titre et l'auteur dans `metadonnees.toml`, sans jamais créer de
/// paire vide. Les valeurs déjà présentes sous ces clés sont remplacées.
fn enregistrer_les_metadonnees(projet: &Path, accueil: &Accueil) -> Result<(), String> {
    let mut metadonnees = Metadonnees::charger(projet);

    let titre = accueil.titre.trim();
    if !titre.is_empty() {
        metadonnees.definir("titre", "titre".to_string(), titre.to_string());
    }

    let auteur = accueil.auteur.trim();
    if !auteur.is_empty() {
        metadonnees.definir("auteur", "auteur".to_string(), auteur.to_string());
    }

    if titre.is_empty() && auteur.is_empty() {
        return Ok(());
    }

    metadonnees.sauver(projet)
}

#[cfg(test)]
mod tests {
    use super::enregistrer_les_metadonnees;
    use crate::app::state::Accueil;
    use crate::project::metadonnees::Metadonnees;

    fn dossier_de_travail(nom: &str) -> std::path::PathBuf {
        let dossier = std::env::temp_dir().join(format!("tw-accueil-{nom}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dossier);
        std::fs::create_dir_all(&dossier).unwrap();
        dossier
    }

    #[test]
    fn l_accueil_ecrit_les_metadonnees_du_projet() {
        let projet = dossier_de_travail("metadonnees");
        let accueil = Accueil {
            titre: "  Une étude  ".to_string(),
            auteur: "Augustin".to_string(),
            ..Accueil::default()
        };

        enregistrer_les_metadonnees(&projet, &accueil).unwrap();

        let relu = Metadonnees::charger(&projet);
        assert_eq!(relu.valeur("titre"), Some("Une étude"));
        assert_eq!(relu.valeur("auteur"), Some("Augustin"));

        let _ = std::fs::remove_dir_all(projet);
    }

    #[test]
    fn l_accueil_ne_cree_pas_de_metadonnee_vide() {
        let projet = dossier_de_travail("vide");
        let accueil = Accueil::default();

        enregistrer_les_metadonnees(&projet, &accueil).unwrap();

        let relu = Metadonnees::charger(&projet);
        assert!(relu.paires.is_empty(), "aucune paire vide");
        assert!(!projet.join("metadonnees.toml").exists());

        let _ = std::fs::remove_dir_all(projet);
    }

    #[test]
    fn l_accueil_remplace_les_valeurs_deja_presentes() {
        let projet = dossier_de_travail("remplacement");
        let mut avant = Metadonnees::base();
        avant.definir("titre", "titre".to_string(), "Ancien titre".to_string());
        avant.definir("auteur", "auteur".to_string(), "Ancien auteur".to_string());
        avant.sauver(&projet).unwrap();

        let accueil = Accueil {
            titre: "Nouveau titre".to_string(),
            auteur: "Nouvel auteur".to_string(),
            ..Accueil::default()
        };
        enregistrer_les_metadonnees(&projet, &accueil).unwrap();

        let relu = Metadonnees::charger(&projet);
        assert_eq!(relu.valeur("titre"), Some("Nouveau titre"));
        assert_eq!(relu.valeur("auteur"), Some("Nouvel auteur"));

        let _ = std::fs::remove_dir_all(projet);
    }
}
