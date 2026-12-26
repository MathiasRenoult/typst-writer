//! La page des paramètres propres à l'application.
//!
//! Elle ne touche jamais aux normes du document : celles-ci vivent dans
//! `mise_en_page` et se règlent depuis la fenêtre des normes.

use crate::app::message::{OptionComptage, PrereglageComptage};
use crate::app::state::State;
use crate::app::{Message, themes};
use crate::langage::volume::OptionsComptage;
use iced::Task;

/// Traite les messages de la page Paramètres et du compteur de mots.
pub fn traiter(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::ParametresOuvrir => {
            crate::app::fermer_ecrans_principaux(state);
            state.parametres_vue = true;
            state.editor.editor.lose_focus();
            Task::none()
        }

        Message::ParametresFermer => {
            state.parametres_vue = false;
            state.editor.editor.request_focus();
            Task::none()
        }

        Message::ParametresPanneau(panneau) => {
            state.parametres_panneau = panneau;
            Task::none()
        }

        Message::ParametresBasculeOutilsMiseEnPage => {
            state.outils_mise_en_page = !state.outils_mise_en_page;
            state.save_session();
            Task::none()
        }

        Message::ParametresBasculeOutilsInsertion => {
            state.outils_insertion = !state.outils_insertion;
            state.save_session();
            Task::none()
        }

        Message::ParametresModeTheme(mode) => {
            state.theme = mode;
            themes::retheme(state);
            state.save_session();
            Task::none()
        }

        Message::CompteurBasculer => {
            state.compteur_ouvert = !state.compteur_ouvert;
            if state.compteur_ouvert && state.render.volume.is_none() {
                let contenu = state.editor.content();
                state.actualiser_le_volume(&contenu);
            }
            Task::none()
        }

        Message::CompteurFermer => {
            state.compteur_ouvert = false;
            Task::none()
        }

        Message::CompteurMode(mode) => {
            if state.comptage.mode != mode {
                state.comptage.mode = mode;
                let contenu = state.editor.content();
                state.actualiser_le_volume(&contenu);
                state.save_session();
            }
            Task::none()
        }

        Message::CompteurOption(option) => {
            match option {
                OptionComptage::CitationsBloc => {
                    state.comptage.inclure_citations_bloc = !state.comptage.inclure_citations_bloc;
                }
                OptionComptage::CitationsGuillemets => {
                    state.comptage.inclure_citations_guillemets =
                        !state.comptage.inclure_citations_guillemets;
                }
                OptionComptage::Notes => {
                    state.comptage.inclure_notes = !state.comptage.inclure_notes;
                }
                OptionComptage::Titres => {
                    state.comptage.inclure_titres = !state.comptage.inclure_titres;
                }
                OptionComptage::TableauxLegendes => {
                    state.comptage.inclure_tableaux_legendes =
                        !state.comptage.inclure_tableaux_legendes;
                }
            }
            if state.render.volume.is_none() {
                let contenu = state.editor.content();
                state.actualiser_le_volume(&contenu);
            } else {
                state.synchroniser_total_compteur();
            }
            state.save_session();
            Task::none()
        }

        Message::CompteurPrereglage(prereglage) => {
            let mode = state.comptage.mode;
            state.comptage = match prereglage {
                PrereglageComptage::Defaut => OptionsComptage {
                    mode,
                    ..OptionsComptage::default()
                },
                PrereglageComptage::ProseAuteur => OptionsComptage::prose_auteur(mode),
                PrereglageComptage::Tout => OptionsComptage::tout(mode),
            };
            if state.render.volume.is_none() {
                let contenu = state.editor.content();
                state.actualiser_le_volume(&contenu);
            } else {
                state.synchroniser_total_compteur();
            }
            state.save_session();
            Task::none()
        }

        Message::OrthographeBasculer => {
            state.orthographe.actif = !state.orthographe.actif;
            state.correcteur.invalider();
            crate::app::rafraichir_orthographe(state);
            state.save_session();
            Task::none()
        }

        Message::OrthographeLangue(langue) => {
            if state.orthographe.langue != langue {
                state.orthographe.langue = langue;
                state.correcteur.invalider();
                crate::app::rafraichir_orthographe(state);
                state.save_session();
            }
            Task::none()
        }

        Message::OrthographeBasculeRepetitions => {
            state.orthographe.verifier_repetitions = !state.orthographe.verifier_repetitions;
            state.correcteur.invalider();
            crate::app::rafraichir_orthographe(state);
            state.save_session();
            Task::none()
        }

        Message::OrthographeBasculeMajuscules => {
            state.orthographe.verifier_majuscules = !state.orthographe.verifier_majuscules;
            state.correcteur.invalider();
            crate::app::rafraichir_orthographe(state);
            state.save_session();
            Task::none()
        }

        Message::OrthographeBasculeTypographie => {
            state.orthographe.verifier_typographie = !state.orthographe.verifier_typographie;
            state.correcteur.invalider();
            crate::app::rafraichir_orthographe(state);
            state.save_session();
            Task::none()
        }

        Message::OrthographeSaisieDictionnaire(texte) => {
            state.correcteur.saisie_dictionnaire = texte;
            Task::none()
        }

        Message::OrthographeAjouterDictionnaire(mot) => {
            let mot_cible = mot.trim().to_string();
            if mot_cible.is_empty() {
                return Task::none();
            }
            match state.correcteur.ajouter_mot(&mot_cible) {
                Ok(true) => {
                    state.correcteur.saisie_dictionnaire.clear();
                    crate::app::rafraichir_orthographe(state);
                    state.note = Some(crate::app::state::Note::info(format!(
                        "« {mot_cible} » ajouté au dictionnaire."
                    )));
                }
                Ok(false) => {
                    state.note = Some(crate::app::state::Note::info(format!(
                        "« {mot_cible} » est déjà dans le dictionnaire."
                    )));
                }
                Err(erreur) => {
                    state.note = Some(crate::app::state::Note::erreur(format!(
                        "Impossible d'enregistrer le dictionnaire : {erreur}"
                    )));
                }
            }
            Task::none()
        }

        Message::OrthographeRetirerDictionnaire(mot) => {
            match state.correcteur.retirer_mot(&mot) {
                Ok(true) => {
                    crate::app::rafraichir_orthographe(state);
                }
                Ok(false) => {}
                Err(erreur) => {
                    state.note = Some(crate::app::state::Note::erreur(format!(
                        "Impossible de mettre à jour le dictionnaire : {erreur}"
                    )));
                }
            }
            Task::none()
        }

        Message::OrthographeWiktionnaire(mot) => {
            let url = crate::editor::orthographe::url_wiktionnaire(&mot, state.orthographe.langue);
            if let Err(erreur) = crate::app::routeur::apercu::ouvrir_url(&url) {
                state.note = Some(crate::app::state::Note::erreur(erreur));
            }
            Task::none()
        }

        Message::WiktionnaireApercu { mot, position } => {
            state.menu_contextuel = None;
            state.wiktionnaire_requete = state.wiktionnaire_requete.wrapping_add(1);
            let requete_id = state.wiktionnaire_requete;
            let langue = state.orthographe.langue;
            state.wiktionnaire_infobulle = Some(
                crate::editor::wiktionnaire::InfobulleWiktionnaire::nouvelle(
                    mot.clone(),
                    langue,
                    position,
                    requete_id,
                ),
            );
            Task::perform(
                async move {
                    let mot_req = mot.clone();
                    std::thread::spawn(move || {
                        crate::editor::wiktionnaire::chercher(&mot_req, langue)
                    })
                    .join()
                    .unwrap_or_else(|_| Err("Erreur interne lors de la requête.".to_string()))
                },
                move |resultat| Message::WiktionnaireCharge {
                    requete_id,
                    resultat,
                },
            )
        }

        Message::WiktionnaireCharge {
            requete_id,
            resultat,
        } => {
            if let Some(bulle) = state.wiktionnaire_infobulle.as_mut()
                && bulle.requete_id == requete_id
            {
                bulle.etat = match resultat {
                    Ok(Some(def)) => {
                        bulle.url = def.url.clone();
                        crate::editor::wiktionnaire::EtatWiktionnaire::Trouve(def)
                    }
                    Ok(None) => crate::editor::wiktionnaire::EtatWiktionnaire::Introuvable,
                    Err(err) => crate::editor::wiktionnaire::EtatWiktionnaire::Erreur(err),
                };
            }
            Task::none()
        }

        Message::WiktionnaireFermer => {
            state.wiktionnaire_infobulle = None;
            Task::none()
        }

        _ => Task::none(),
    }
}
