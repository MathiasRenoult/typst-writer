//! Les modes de la fenêtre : édition, rendu, Typst.

use crate::app::{Message, State, assurer_rendu_a_jour};
use iced::Task;

/// Traite les messages de ce domaine. La porte d'activation et la garde
/// du verrou sont appliquées par `update_interne` avant l'appel.
pub fn traiter(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::ModeBasculer => {
            let ancien = state.mode;
            quitter_la_vue(state, ancien);
            state.mode = match state.mode {
                crate::app::state::ModeVue::Edition => crate::app::state::ModeVue::Rendu,
                crate::app::state::ModeVue::Rendu => crate::app::state::ModeVue::Edition,
                crate::app::state::ModeVue::Typst => crate::app::state::ModeVue::Edition,
            };
            fermer_la_recherche_de_l_autre_mode(state);

            // La bascule vers la vue rendu garantit que la toute dernière version
            // du document est compilée, exportée et rendue (sans jamais
            // conserver un PDF ou une compilation antérieure). On installe
            // d'abord l'état rendu disponible avant de reprendre la position.
            if state.mode == crate::app::state::ModeVue::Rendu
                && ancien != crate::app::state::ModeVue::Rendu
            {
                let rendu = assurer_rendu_a_jour(state, true);
                let reprise = entrer_dans_la_vue(state);
                return Task::batch([rendu, reprise]);
            }

            entrer_dans_la_vue(state)
        }

        Message::ModeTypst => {
            let ancien = state.mode;
            quitter_la_vue(state, ancien);
            state.mode = if state.mode == crate::app::state::ModeVue::Typst {
                crate::app::state::ModeVue::Edition
            } else {
                crate::app::state::ModeVue::Typst
            };
            fermer_la_recherche_de_l_autre_mode(state);
            let reprise = entrer_dans_la_vue(state);

            // Le source Typst n'est généré qu'au moment où on le regarde.
            if state.mode == crate::app::state::ModeVue::Typst {
                state.actualiser_typst();
            }

            reprise
        }

        Message::NumerosDeLigneBascule => {
            state.basculer_les_numeros_de_ligne();
            Task::none()
        }

        _ => Task::none(),
    }
}

/// Retient l'ancre de la vue qu'on quitte.
///
/// Le widget de défilement est détruit avec la vue ; son décalage doit donc
/// être recopié dans l'état qui, lui, survit au changement de mode.
fn quitter_la_vue(state: &mut State, mode: crate::app::state::ModeVue) {
    if mode == crate::app::state::ModeVue::Edition {
        state.editor.memoriser_defilement();
    }

    // L'élan d'une vue qu'on quitte n'a plus où s'appliquer : le garder
    // ferait glisser l'aperçu à sa réouverture.
    if mode == crate::app::state::ModeVue::Rendu {
        state.render.glisse = None;
        state.render.dernier_defilement = None;
    }
}

/// Ramène la vue qui s'ouvre à l'endroit qu'elle occupait.
///
/// L'édition revient à son défilement exact ; au retour du rendu, elle se
/// place d'abord sur le titre qui couvre la page lue. Le rendu garde sa
/// position exacte. Une première ouverture du rendu part de la page du
/// sommaire qui couvre le haut de l'édition — c'est la seule correspondance
/// que Typst donne entre une ligne et une page.
fn entrer_dans_la_vue(state: &mut State) -> Task<Message> {
    match state.mode {
        crate::app::state::ModeVue::Edition => {
            // On revient **exactement** là où le défilement était : la
            // position retenue en quittant l'édition est reprise telle
            // quelle, au pixel près. La page du rendu ne la remplace pas —
            // une page ne désigne qu'un titre, et un titre qu'une ligne :
            // c'est une approximation, pas l'endroit qu'on avait sous les
            // yeux. La reprise est appliquée au premier affichage de
            // l'éditeur, quand son scrollable reconstruit existe enfin.
            state.editor.demander_la_reprise();
            crate::app::palette::redonner_le_clavier(state)
        }
        crate::app::state::ModeVue::Rendu => {
            if state.render.fenetre.is_some() {
                state.render.reprise_apercu = true;
                crate::app::restaurer_l_apercu(state)
            } else if let Some(page) = crate::app::page_de_lecture(state) {
                // Si le document est déjà en mémoire, le défilement s'applique
                // tout de suite ; sinon il reste en attente pour `RenderDone`.
                state.render.reprise_page = if state.render.document.is_some() {
                    None
                } else {
                    Some(page)
                };
                state.render.reprise_apres_compilation = false;
                crate::app::scroll_preview_to_page(state, page)
            } else {
                // Aucun sommaire encore : si une compilation est encore attendue,
                // la correspondance sera calculée dès son retour. Si le document
                // déjà prêt ne contient tout simplement aucun titre, ne pas
                // laisser l'indicateur bloqué sur une reprise qui n'arrivera plus.
                state.render.reprise_apres_compilation =
                    state.render.document.is_none() || state.render.pending;
                Task::none()
            }
        }
        crate::app::state::ModeVue::Typst => Task::none(),
    }
}

/// Une seule recherche à la fois : celle du mode actif.
///
/// Le panneau de recherche du document et la barre de recherche du PDF sont
/// deux outils distincts ; les laisser ouverts ensemble donnait deux barres
/// concurrentes.
fn fermer_la_recherche_de_l_autre_mode(state: &mut State) {
    if state.mode == crate::app::state::ModeVue::Rendu {
        if let Some(etat) = state.recherche.as_mut() {
            etat.jeton
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }
        state.recherche = None;
        state.editor.editor.effacer_recherche_silencieuse();
    } else if state.render.recherche_apercu.visible {
        state.render.recherche_apercu.fermer();
    }
}
