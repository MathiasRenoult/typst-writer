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
            state.parametres_vue = true;
            // Les deux pages occupent la même place : l'une chasse l'autre.
            state.projets_vue = false;
            state.compteur_ouvert = false;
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

        _ => Task::none(),
    }
}
