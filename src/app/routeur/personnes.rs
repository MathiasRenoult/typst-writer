//! Les messages du registre des personnes citées.

use crate::app::{Message, State, champ_renseigne};
use crate::project::personnes::{EntreePersonne, Personnes};
use iced::Task;

/// Traite un message des personnes. La porte d'activation est déjà passée.
/// Ouvre le panneau sur une balise existante : la clé et l'expression sont
/// reprises, et la validation remplacera la balise au lieu d'en ajouter une.
pub(crate) fn ouvrir_panneau_sur(
    state: &mut State,
    plage: std::ops::Range<usize>,
    cle: &str,
    expression: &str,
) -> Task<Message> {
    // Cette porte est directe — un clic dans le texte, pas un message — et
    // elle doit respecter l'activation comme les autres : un panneau ouvert
    // sous un add-on éteint ne recevrait plus aucun de ses gestes.
    if !state
        .reglages
        .fonctionnalites
        .actif(crate::base::valeurs::CLE_PERSONNES)
    {
        state.note = Some(crate::app::state::Note::erreur(
            "L'add-on « Personnes citées » est désactivé dans les normes de ce \
             document : activez-le dans les normes pour éditer la balise."
                .to_string(),
        ));
        return Task::none();
    }
    let mut panneau =
        crate::plugins::personnes::PersonnePanneau::nouveau(&state.plugins.personnes.entrees);
    if let Some(entree) = state
        .plugins
        .personnes
        .entrees
        .iter()
        .find(|entree| entree.cle == cle)
        .cloned()
    {
        panneau.choisir(&entree);
    } else {
        panneau.edition.cle = cle.to_string();
    }
    panneau.expression = expression.to_string();
    panneau.remplacement = Some(plage);
    state.plugins.personnes.fenetre = false;
    state.plugins.personnes.edition = None;
    state.plugins.personnes.panneau = Some(panneau);
    state.balise_dialogue = None;
    state.editor.editor.lose_focus();
    let texte = state.editor.content();
    state.plugins.personnes.rafraichir_les_entrees(&texte);
    iced::widget::operation::focus(crate::ui::personne_panneau::id_recherche())
}

/// Recalcule la liste de la portée courante à partir du texte ouvert.
fn rafraichir(state: &mut State) {
    let texte = state.editor.content();
    state.plugins.personnes.rafraichir_les_entrees(&texte);
}

pub fn traiter(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::PersonnesFenetreOuvrir => {
            // Une seule surface à la fois : le panneau du composeur, s'il
            // était resté ouvert, siégerait **au-dessus** du registre et
            // avalerait tous ses gestes (saisie, fermeture, insertion).
            state.plugins.personnes.fenetre = true;
            state.plugins.personnes.edition = None;
            state.plugins.personnes.panneau = None;
            state.balise_dialogue = None;
            state.editor.editor.lose_focus();
            iced::widget::operation::focus(crate::ui::personnes_fenetre::id_filtre())
        }
        Message::PersonnesFenetreFermer => {
            state.plugins.personnes.fenetre = false;
            state.plugins.personnes.filtre.clear();
            crate::app::palette::redonner_le_clavier(state)
        }
        Message::PersonnesCreer => {
            state.plugins.personnes.fenetre = false;
            state.plugins.personnes.panneau = None;
            state.balise_dialogue = None;
            state.plugins.personnes.edition =
                Some(crate::plugins::personnes::EditionPersonne::nouvelle());
            state.editor.editor.lose_focus();
            iced::widget::operation::focus(crate::ui::personnes::id_premier_champ())
        }
        Message::PersonnesModifier(cle) => {
            let entree = state
                .plugins
                .personnes
                .entrees
                .iter()
                .find(|entree| entree.cle == cle)
                .cloned();

            let Some(entree) = entree else {
                return Task::none();
            };

            state.plugins.personnes.fenetre = false;
            state.plugins.personnes.panneau = None;
            state.balise_dialogue = None;
            state.plugins.personnes.edition = Some(
                crate::plugins::personnes::EditionPersonne::depuis_entree(&entree),
            );
            state.editor.editor.lose_focus();

            iced::widget::operation::focus(crate::ui::personnes::id_premier_champ())
        }
        Message::PersonnesSupprimer(cle) => {
            if !state.geste_confirme {
                state.confirmation = Some(crate::app::state::Confirmation {
                    question: format!(
                        "Supprimer la personne « {cle} » ? Les balises qui la citent resteront, mais l'index sera réécrit sans elle."
                    ),
                    action: Message::PersonnesSupprimer(cle),
                });
                return Task::none();
            }

            state.geste_confirme = false;
            let mut personnes = Personnes {
                entrees: state.plugins.personnes.entrees.clone(),
            };

            if personnes.supprimer(&cle) {
                match personnes.sauver(&state.project.dir) {
                    Ok(()) => {
                        state.plugins.personnes.entrees = personnes.entrees;
                        state.plugins.personnes.edition = None;
                        state.plugins.personnes.invalider_les_sources();
                        rafraichir(state);
                        state.note = Some(crate::app::state::Note::info("Personne supprimée."));
                    }
                    Err(erreur) => {
                        state.note = Some(crate::app::state::Note::erreur(format!(
                            "Suppression impossible : {erreur}"
                        )));
                    }
                }
            }

            Task::none()
        }
        Message::PersonnesFiltrer(filtre) => {
            state.plugins.personnes.filtre = filtre;
            Task::none()
        }
        Message::PersonnesInserer(cle) => {
            let texte = format!("{{{{p {cle}}}}}");
            state.editor.insert_at_cursor(&texte).map(Message::Editor)
        }
        Message::PersonnesIndexInserer => {
            state.editor.insert_at_cursor("{{ip}}").map(Message::Editor)
        }
        Message::EditionPersonneChamp(champ, valeur) => {
            if let Some(edition) = state.plugins.personnes.edition.as_mut() {
                modifier_edition(edition, &champ, valeur);
            }
            Task::none()
        }
        Message::EditionPersonneFermer => {
            state.plugins.personnes.edition = None;
            crate::app::palette::redonner_le_clavier(state)
        }
        Message::EditionPersonneEnregistrer => {
            let Some(edition) = state.plugins.personnes.edition.clone() else {
                return Task::none();
            };

            let entree = match valider_edition(state, &edition, edition.creation) {
                Ok(entree) => entree,
                Err(erreur) => {
                    state.note = Some(crate::app::state::Note::erreur(erreur));
                    return Task::none();
                }
            };

            let mut personnes = Personnes {
                entrees: state.plugins.personnes.entrees.clone(),
            };
            personnes.definir(entree);

            match personnes.sauver(&state.project.dir) {
                Ok(()) => {
                    state.plugins.personnes.entrees = personnes.entrees;
                    state.plugins.personnes.edition = None;
                    state.note = Some(crate::app::state::Note::info("Personne enregistrée."));
                    return crate::app::palette::redonner_le_clavier(state);
                }
                Err(erreur) => {
                    state.note = Some(crate::app::state::Note::erreur(format!(
                        "Enregistrement impossible : {erreur}"
                    )));
                }
            }

            Task::none()
        }
        Message::PersonnePanneauOuvrir => {
            let panneau = crate::plugins::personnes::PersonnePanneau::nouveau(
                &state.plugins.personnes.entrees,
            );
            state.plugins.personnes.fenetre = false;
            state.plugins.personnes.edition = None;
            state.plugins.personnes.panneau = Some(panneau);
            state.balise_dialogue = None;
            state.editor.editor.lose_focus();
            rafraichir(state);
            iced::widget::operation::focus(crate::ui::personne_panneau::id_recherche())
        }
        Message::PersonnePanneauPortee(portee) => {
            let texte = state.editor.content();
            state.plugins.personnes.choisir_la_portee(portee, &texte);
            Task::none()
        }
        Message::PersonnePanneauFermer => {
            state.plugins.personnes.panneau = None;
            crate::app::palette::redonner_le_clavier(state)
        }
        Message::PersonnePanneauRecherche(texte) => {
            if let Some(panneau) = state.plugins.personnes.panneau.as_mut() {
                panneau.recherche = texte;
            }
            Task::none()
        }
        Message::PersonnePanneauValiderRecherche => {
            let cle = state
                .plugins
                .personnes
                .panneau
                .as_ref()
                .and_then(|panneau| {
                    panneau
                        .options(&state.plugins.personnes.portee_entrees)
                        .choix
                        .first()
                        .map(|choix| choix.cle.clone())
                });
            if let Some(cle) = cle {
                return traiter(state, Message::PersonnePanneauChoisir(cle));
            }
            Task::none()
        }
        Message::PersonnePanneauChoisir(cle) => {
            // La fiche choisie peut venir du catalogue ou d'un autre projet :
            // le registre du projet n'est pas la seule source du panneau.
            let entree = state.plugins.personnes.trouver(&cle).cloned();

            if let (Some(panneau), Some(entree)) =
                (state.plugins.personnes.panneau.as_mut(), entree)
            {
                panneau.choisir(&entree);
            }

            Task::none()
        }
        Message::PersonnePanneauNouvelle => {
            if let Some(panneau) = state.plugins.personnes.panneau.as_mut() {
                panneau.nouvelle(&state.plugins.personnes.entrees);
            }
            Task::none()
        }
        Message::PersonnePanneauChamp(champ, valeur) => {
            if let Some(panneau) = state.plugins.personnes.panneau.as_mut() {
                modifier_edition(&mut panneau.edition, &champ, valeur);
            }
            Task::none()
        }
        Message::PersonnePanneauExpression(expression) => {
            if let Some(panneau) = state.plugins.personnes.panneau.as_mut() {
                panneau.expression = expression;
            }
            Task::none()
        }
        Message::PersonnePanneauEnregistrer => {
            let Some(panneau) = state.plugins.personnes.panneau.as_ref() else {
                return Task::none();
            };
            let edition = panneau.edition.clone();
            let creation = edition.creation;

            let entree = match valider_edition(state, &edition, creation) {
                Ok(entree) => entree,
                Err(erreur) => {
                    state.note = Some(crate::app::state::Note::erreur(erreur));
                    return Task::none();
                }
            };

            let mut personnes = Personnes {
                entrees: state.plugins.personnes.entrees.clone(),
            };
            personnes.definir(entree);

            match personnes.sauver(&state.project.dir) {
                Ok(()) => {
                    state.plugins.personnes.entrees = personnes.entrees;
                    if let Some(panneau) = state.plugins.personnes.panneau.as_mut() {
                        panneau.selection = Some(panneau.edition.cle.trim().to_string());
                        panneau.edition.creation = false;
                    }
                    state.plugins.personnes.invalider_les_sources();
                    rafraichir(state);
                    state.note = Some(crate::app::state::Note::info("Personne enregistrée."));
                }
                Err(erreur) => {
                    state.note = Some(crate::app::state::Note::erreur(format!(
                        "Enregistrement impossible : {erreur}"
                    )));
                }
            }

            Task::none()
        }
        Message::PersonnePanneauInserer => {
            // Tout ce que le panneau donne est copié avant de toucher au
            // registre : la fiche ne doit pas rester empruntée pendant qu'on
            // écrit dans l'état.
            let Some(panneau) = state.plugins.personnes.panneau.as_ref() else {
                return Task::none();
            };
            let texte = match panneau.texte() {
                Ok(texte) => texte,
                Err(erreur) => {
                    state.note = Some(crate::app::state::Note::erreur(erreur));
                    return Task::none();
                }
            };
            let entree = panneau.edition.entree();
            let remplacement = panneau.remplacement.clone();

            // La personne choisie peut venir du catalogue ou d'un autre
            // projet : l'insérer l'écrit d'abord dans le registre de celui-ci,
            // sans quoi la balise posée ne se résoudrait nulle part.
            if !state
                .plugins
                .personnes
                .entrees
                .iter()
                .any(|connue| connue.cle == entree.cle)
            {
                let mut personnes = Personnes {
                    entrees: state.plugins.personnes.entrees.clone(),
                };
                personnes.definir(entree);

                match personnes.sauver(&state.project.dir) {
                    Ok(()) => {
                        state.plugins.personnes.entrees = personnes.entrees;
                        state.plugins.personnes.invalider_les_sources();
                    }
                    Err(erreur) => {
                        state.note = Some(crate::app::state::Note::erreur(format!(
                            "Insertion impossible : {erreur}"
                        )));
                        return Task::none();
                    }
                }
            }

            state.plugins.personnes.panneau = None;

            let insertion = if let Some(plage) = remplacement {
                state
                    .editor
                    .replace_span(plage.start, plage.end, &texte)
                    .map(Message::Editor)
            } else {
                state.editor.insert_at_cursor(&texte).map(Message::Editor)
            };

            Task::batch([insertion, crate::app::palette::redonner_le_clavier(state)])
        }
        Message::PersonneCompletionDeplacer(delta) => {
            if let Some(completion) = state.plugins.personnes.completion.as_mut() {
                completion.deplacer(delta);
            }
            Task::none()
        }
        Message::PersonneCompletionAccepter(index) => accepter_completion(state, index),
        Message::PersonneCompletionFermer => {
            if let Some(completion) = state.plugins.personnes.completion.take() {
                state.plugins.personnes.completion_ignoree =
                    Some((completion.contexte.debut, completion.contexte.requete));
            }
            Task::none()
        }
        _ => Task::none(),
    }
}

/// Met à jour (ou ferme) la bulle d'autocomplétion `{{p …` à partir de la
/// position courante du curseur dans l'éditeur.
pub(crate) fn rafraichir_completion(state: &mut State) {
    if !state.editor.is_intermediate()
        || !state
            .reglages
            .fonctionnalites
            .actif(crate::base::valeurs::CLE_PERSONNES)
        || state.composeur.is_some()
        || crate::app::pointeur_bloque(state)
        || state
            .editor
            .editor
            .selected_text()
            .is_some_and(|texte| !texte.is_empty())
    {
        state.plugins.personnes.completion = None;
        return;
    }

    let contenu = state.editor.content();
    let offset = state.editor.cursor_offset();
    let Some(contexte) =
        crate::plugins::personnes::completion::contexte_balise_personne(&contenu, offset)
    else {
        state.plugins.personnes.completion = None;
        state.plugins.personnes.completion_ignoree = None;
        return;
    };

    if state
        .plugins
        .personnes
        .completion_ignoree
        .as_ref()
        .is_some_and(|(debut, requete)| *debut == contexte.debut && *requete == contexte.requete)
    {
        state.plugins.personnes.completion = None;
        return;
    }

    state.plugins.personnes.completion_ignoree = None;
    let precedente = state
        .plugins
        .personnes
        .completion
        .as_ref()
        .filter(|c| c.contexte.requete == contexte.requete)
        .and_then(|c| c.choisie())
        .map(|s| s.entree.cle.clone());

    let completion = crate::plugins::personnes::completion::construire(
        contexte,
        &state.plugins.personnes.entrees,
        precedente.as_deref(),
    );
    state.plugins.personnes.completion = Some(completion);
}

/// Insère la personne choisie dans l'éditeur, l'ajoute à `personnes.toml` si
/// elle vient du catalogue et rend immédiatement la main au clavier.
pub(crate) fn accepter_completion(state: &mut State, index: usize) -> Task<Message> {
    let Some(completion) = state.plugins.personnes.completion.take() else {
        return Task::none();
    };
    let Some(suggestion) = completion.suggestions.get(index) else {
        return Task::none();
    };

    let entree = suggestion.entree.clone();
    let (debut, fin, texte) = completion.contexte.remplacement_pour(&entree.cle);

    if !state
        .plugins
        .personnes
        .entrees
        .iter()
        .any(|connue| connue.cle == entree.cle)
    {
        let mut personnes = Personnes {
            entrees: state.plugins.personnes.entrees.clone(),
        };
        personnes.definir(entree);

        match personnes.sauver(&state.project.dir) {
            Ok(()) => {
                state.plugins.personnes.entrees = personnes.entrees;
                state.plugins.personnes.invalider_les_sources();
            }
            Err(erreur) => {
                state.note = Some(crate::app::state::Note::erreur(format!(
                    "Enregistrement de la personne impossible : {erreur}"
                )));
                return Task::none();
            }
        }
    }

    state.plugins.personnes.completion_ignoree = None;
    state.mots_a_recalculer();
    let insertion = state
        .editor
        .replace_span(debut, fin, &texte)
        .map(Message::Editor);
    rafraichir(state);

    Task::batch([insertion, crate::app::palette::redonner_le_clavier(state)])
}

/// Applique un champ de la fiche au formulaire du panneau.
fn modifier_edition(
    edition: &mut crate::plugins::personnes::EditionPersonne,
    champ: &str,
    valeur: String,
) {
    match champ {
        "cle" => edition.cle = valeur,
        "nom" => edition.nom = valeur,
        "nom_simple" => edition.nom_simple = valeur,
        "alias" => edition.alias = valeur,
        "tri" => edition.tri = valeur,
        "dates" => edition.dates = valeur,
        "naissance" => edition.naissance = valeur,
        "mort" => edition.mort = valeur,
        "qualite" => edition.qualite = valeur,
        "variantes" => edition.variantes = valeur,
        _ => {}
    }
}

/// Valide et prépare une entrée, sans écrire le fichier.
fn valider_edition(
    state: &State,
    edition: &crate::plugins::personnes::EditionPersonne,
    creation: bool,
) -> Result<EntreePersonne, String> {
    let cle = edition.cle.trim();
    if !EntreePersonne::cle_valide(cle) {
        return Err(
            "La clé d'une personne est un identifiant : lettres, chiffres, - _ . — sans espace ni deux-points."
                .to_string(),
        );
    }
    if creation
        && state
            .plugins
            .personnes
            .entrees
            .iter()
            .any(|entree| entree.cle == cle)
    {
        return Err(format!(
            "La personne « {cle} » existe déjà — choisissez une autre clé."
        ));
    }
    if champ_renseigne(&edition.nom).is_none() {
        return Err("Le nom complet d'une personne ne peut pas être vide.".to_string());
    }

    Ok(edition.entree())
}
