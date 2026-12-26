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
                        crate::app::marquer_source_projet_modifiee(state);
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
            let ins = state.editor.insert_at_cursor(&texte).map(Message::Editor);
            let sync = synchroniser_images_appelees(state);
            Task::batch([ins, sync])
        }
        Message::PersonnesIndexInserer => {
            state.editor.insert_at_cursor("{{ip}}").map(Message::Editor)
        }
        Message::EditionPersonneChamp(champ, valeur) => {
            if let Some(edition) = state.plugins.personnes.edition.as_mut() {
                if champ == "image" {
                    state
                        .plugins
                        .personnes
                        .telechargements_echec
                        .remove(&(state.project.dir.clone(), edition.cle.clone()));
                }
                modifier_edition(edition, &champ, valeur);
            }
            Task::none()
        }
        Message::EditionPersonneChoisirImage => Task::perform(
            choisir_fichier_image(),
            Message::EditionPersonneImageChoisie,
        ),
        Message::EditionPersonneImageChoisie(chemin) => {
            let Some(chemin) = chemin else {
                return Task::none();
            };
            match crate::app::fichiers::importer_image_dans_projet(
                &state.project.dir,
                Some("personnes"),
                &chemin,
            ) {
                Ok(relatif) => {
                    if let Some(edition) = state.plugins.personnes.edition.as_mut() {
                        edition.image = relatif.clone();
                        state
                            .plugins
                            .personnes
                            .telechargements_echec
                            .remove(&(state.project.dir.clone(), edition.cle.clone()));
                    }
                    state.note = Some(crate::app::state::Note::info(format!(
                        "Image ajoutée au projet : {relatif}"
                    )));
                }
                Err(erreur) => {
                    state.note = Some(crate::app::state::Note::erreur(format!(
                        "L'image n'a pas pu entrer dans le projet : {erreur}"
                    )));
                }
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
            let cle_sauvee = entree.cle.clone();

            let mut personnes = Personnes {
                entrees: state.plugins.personnes.entrees.clone(),
            };
            personnes.definir(entree);

            match personnes.sauver(&state.project.dir) {
                Ok(()) => {
                    state.plugins.personnes.entrees = personnes.entrees;
                    state.plugins.personnes.edition = None;
                    state
                        .plugins
                        .personnes
                        .telechargements_echec
                        .remove(&(state.project.dir.clone(), cle_sauvee));
                    state.plugins.personnes.invalider_les_sources();
                    crate::app::marquer_source_projet_modifiee(state);
                    rafraichir(state);
                    state.note = Some(crate::app::state::Note::info("Personne enregistrée."));
                    let sync = synchroniser_images_appelees(state);
                    let clavier = crate::app::palette::redonner_le_clavier(state);
                    return Task::batch([sync, clavier]);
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
                if champ == "image" {
                    state
                        .plugins
                        .personnes
                        .telechargements_echec
                        .remove(&(state.project.dir.clone(), panneau.edition.cle.clone()));
                }
                modifier_edition(&mut panneau.edition, &champ, valeur);
            }
            Task::none()
        }
        Message::PersonnePanneauChoisirImage => Task::perform(
            choisir_fichier_image(),
            Message::PersonnePanneauImageChoisie,
        ),
        Message::PersonnePanneauImageChoisie(chemin) => {
            let Some(chemin) = chemin else {
                return Task::none();
            };
            match crate::app::fichiers::importer_image_dans_projet(
                &state.project.dir,
                Some("personnes"),
                &chemin,
            ) {
                Ok(relatif) => {
                    if let Some(panneau) = state.plugins.personnes.panneau.as_mut() {
                        panneau.edition.image = relatif.clone();
                        state
                            .plugins
                            .personnes
                            .telechargements_echec
                            .remove(&(state.project.dir.clone(), panneau.edition.cle.clone()));
                    }
                    state.note = Some(crate::app::state::Note::info(format!(
                        "Image ajoutée au projet : {relatif}"
                    )));
                }
                Err(erreur) => {
                    state.note = Some(crate::app::state::Note::erreur(format!(
                        "L'image n'a pas pu entrer dans le projet : {erreur}"
                    )));
                }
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
            let cle_sauvee = entree.cle.clone();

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
                    state
                        .plugins
                        .personnes
                        .telechargements_echec
                        .remove(&(state.project.dir.clone(), cle_sauvee));
                    state.plugins.personnes.invalider_les_sources();
                    crate::app::marquer_source_projet_modifiee(state);
                    rafraichir(state);
                    state.note = Some(crate::app::state::Note::info("Personne enregistrée."));
                    return synchroniser_images_appelees(state);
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

            // Si la fiche vient du catalogue ou vient d'être enrichie, elle
            // entre ou se met à jour dans le registre du projet si l'entrée
            // n'était pas encore présente (ou si une image locale vient d'y
            // être associée).
            let existante = state
                .plugins
                .personnes
                .entrees
                .iter()
                .find(|connue| connue.cle == entree.cle);
            if existante.is_none_or(|e| e.image != entree.image) {
                let mut personnes = Personnes {
                    entrees: state.plugins.personnes.entrees.clone(),
                };
                personnes.definir(entree);

                match personnes.sauver(&state.project.dir) {
                    Ok(()) => {
                        state.plugins.personnes.entrees = personnes.entrees;
                        state.plugins.personnes.invalider_les_sources();
                        crate::app::marquer_source_projet_modifiee(state);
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

            let sync = synchroniser_images_appelees(state);
            Task::batch([
                insertion,
                sync,
                crate::app::palette::redonner_le_clavier(state),
            ])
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
        Message::PersonneImageTelechargee {
            projet,
            cle,
            url,
            resultat,
        } => terminer_telechargement_image(state, projet, cle, url, resultat),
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
    let sync = synchroniser_images_appelees(state);

    Task::batch([
        insertion,
        sync,
        crate::app::palette::redonner_le_clavier(state),
    ])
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
        "image" => edition.image = valeur,
        _ => {}
    }
}

async fn choisir_fichier_image() -> Option<std::path::PathBuf> {
    rfd::AsyncFileDialog::new()
        .add_filter("Images", &["png", "jpg", "jpeg", "gif", "svg", "webp"])
        .pick_file()
        .await
        .map(|fichier| fichier.path().to_path_buf())
}

/// Inspecte le document ouvert et lance, sans bloquer l'interface, le
/// téléchargement des images distantes explicitement appelées par `{{p …|image}}`.
pub(crate) fn synchroniser_images_appelees(state: &mut State) -> Task<Message> {
    state.plugins.personnes.images_a_verifier = false;
    if !state
        .reglages
        .fonctionnalites
        .actif(crate::base::valeurs::CLE_PERSONNES)
        || !state.projet_verrouille(&state.project.dir)
    {
        return Task::none();
    }

    let document = if state.editor.is_intermediate() {
        let texte = state.editor.content();
        if !texte.contains("{{p ") || !texte.to_ascii_lowercase().contains("image") {
            return Task::none();
        }
        state
            .editor
            .document_pour_lecture()
            .unwrap_or_else(|| crate::langage::parse(&texte))
    } else if state.editor.path.as_deref() == Some(state.project.main.as_path())
        && let Some(doc_path) = state.project.document.as_deref()
        && let Ok(texte) = std::fs::read_to_string(doc_path)
    {
        if !texte.contains("{{p ") || !texte.to_ascii_lowercase().contains("image") {
            return Task::none();
        }
        crate::langage::parse(&texte)
    } else {
        return Task::none();
    };

    let cles = crate::langage::index_personnes::appels_images_personnes(&document);
    if cles.is_empty() {
        return Task::none();
    }

    let mut taches = Vec::new();
    for cle in cles {
        let entree = state
            .plugins
            .personnes
            .entrees
            .iter()
            .find(|e| e.cle == cle)
            .or_else(|| {
                crate::plugins::personnes::catalogue::toutes()
                    .iter()
                    .find(|e| e.cle == cle)
            });

        let Some(cible) = entree.and_then(EntreePersonne::image_affichee) else {
            continue;
        };
        if !EntreePersonne::image_est_url(cible) {
            continue;
        }

        let clef_suivi = (state.project.dir.clone(), cle.clone());
        if state
            .plugins
            .personnes
            .telechargements_en_cours
            .contains(&clef_suivi)
            || state
                .plugins
                .personnes
                .telechargements_echec
                .get(&clef_suivi)
                .is_some_and(|precedente| precedente == cible)
        {
            continue;
        }

        state
            .plugins
            .personnes
            .telechargements_en_cours
            .insert(clef_suivi);
        let projet = state.project.dir.clone();
        let url = cible.to_string();
        let cle_retour = cle.clone();
        let url_retour = url.clone();
        let projet_retour = projet.clone();

        taches.push(Task::perform(
            async move { telecharger_image_personne(&projet, &cle, &url) },
            move |resultat| Message::PersonneImageTelechargee {
                projet: projet_retour,
                cle: cle_retour,
                url: url_retour,
                resultat,
            },
        ));
    }

    Task::batch(taches)
}

fn terminer_telechargement_image(
    state: &mut State,
    projet: std::path::PathBuf,
    cle: String,
    url: String,
    resultat: Result<String, String>,
) -> Task<Message> {
    state
        .plugins
        .personnes
        .telechargements_en_cours
        .remove(&(projet.clone(), cle.clone()));

    match resultat {
        Ok(relatif) => {
            state
                .plugins
                .personnes
                .telechargements_echec
                .remove(&(projet.clone(), cle.clone()));
            if !state
                .reglages
                .fonctionnalites
                .actif(crate::base::valeurs::CLE_PERSONNES)
                || !state.projet_verrouille(&projet)
            {
                return Task::none();
            }

            let mut personnes = if projet == state.project.dir {
                Personnes {
                    entrees: state.plugins.personnes.entrees.clone(),
                }
            } else {
                Personnes::charger(&projet)
            };

            let mut entree = personnes
                .entree(&cle)
                .cloned()
                .or_else(|| {
                    crate::plugins::personnes::catalogue::toutes()
                        .iter()
                        .find(|e| e.cle == cle)
                        .cloned()
                })
                .unwrap_or_else(|| EntreePersonne::nouvelle(&cle));

            if entree
                .image_affichee()
                .is_some_and(|actuelle| !EntreePersonne::image_est_url(actuelle) || actuelle != url)
            {
                return Task::none();
            }

            let nom = entree.nom_affiche().to_string();
            entree.image = Some(relatif.clone());
            personnes.definir(entree);

            if let Err(erreur) = personnes.sauver(&projet) {
                state.note = Some(crate::app::state::Note::erreur(format!(
                    "Image téléchargée, mais registre non sauvé : {erreur}"
                )));
                return Task::none();
            }

            if projet == state.project.dir {
                state.plugins.personnes.entrees = personnes.entrees;
                if let Some(edition) = state.plugins.personnes.edition.as_mut()
                    && edition.cle == cle
                    && edition.image.trim() == url
                {
                    edition.image = relatif.clone();
                }
                if let Some(panneau) = state.plugins.personnes.panneau.as_mut()
                    && panneau.edition.cle == cle
                    && panneau.edition.image.trim() == url
                {
                    panneau.edition.image = relatif.clone();
                }
                state.plugins.personnes.invalider_les_sources();
                rafraichir(state);
                state.note = Some(crate::app::state::Note::info(format!(
                    "Image de {nom} téléchargée : {relatif}"
                )));
                if !state.render.pending
                    && (crate::app::a_une_vue_de_rendu(state)
                        || crate::app::le_sommaire_demande_les_pages(state))
                {
                    return crate::app::relancer_compilation(state);
                }
            }
            Task::none()
        }
        Err(erreur) => {
            state
                .plugins
                .personnes
                .telechargements_echec
                .insert((projet, cle.clone()), url);
            state.note = Some(crate::app::state::Note::erreur(format!(
                "Image de « {cle} » non téléchargée : {erreur}"
            )));
            Task::none()
        }
    }
}

/// Taille maximale acceptée lors du téléchargement d'une image de personne (15 Mo).
const MAX_IMAGE_OCTETS: usize = 15 * 1024 * 1024;

/// Télécharge l'image distante d'une personne dans `<projet>/images/personnes/`
/// et retourne son chemin relatif normalisé (`/`).
pub(crate) fn telecharger_image_personne(
    projet: &std::path::Path,
    cle: &str,
    url: &str,
) -> Result<String, String> {
    use std::io::{Read, Write};

    if !EntreePersonne::cle_valide(cle) {
        return Err("Clé de personne invalide.".to_string());
    }
    if !EntreePersonne::image_est_url(url) {
        return Err("Seuls les liens http:// et https:// peuvent être téléchargés.".to_string());
    }

    let reponse = ureq::get(url)
        .set(
            "User-Agent",
            "TypstWriter/0.7 (https://github.com/MathiasRenoult/typst-writer)",
        )
        .timeout(std::time::Duration::from_secs(20))
        .call()
        .map_err(|erreur| format!("Téléchargement impossible : {erreur}"))?;

    let content_type = reponse.header("Content-Type").map(str::to_string);
    let mut octets = Vec::new();
    reponse
        .into_reader()
        .take((MAX_IMAGE_OCTETS + 1) as u64)
        .read_to_end(&mut octets)
        .map_err(|erreur| format!("Lecture de l'image impossible : {erreur}"))?;

    if octets.len() > MAX_IMAGE_OCTETS {
        return Err("L'image dépasse 15 Mo.".to_string());
    }

    let ext = detecter_extension_image(&octets, content_type.as_deref()).ok_or_else(|| {
        "Le lien ne renvoie pas une image prise en charge (PNG, JPEG, GIF, WebP ou SVG)."
            .to_string()
    })?;

    let base_images = projet.join("images");
    let dossier = base_images.join("personnes");
    std::fs::create_dir_all(&dossier)
        .map_err(|erreur| format!("Création du dossier images/personnes impossible : {erreur}"))?;
    let racine_canon = projet
        .canonicalize()
        .map_err(|erreur| format!("Dossier du projet inaccessible : {erreur}"))?;
    let images_canon = base_images
        .canonicalize()
        .map_err(|erreur| format!("Dossier images inaccessible : {erreur}"))?;
    let dossier_canon = dossier
        .canonicalize()
        .map_err(|erreur| format!("Dossier images/personnes inaccessible : {erreur}"))?;
    if images_canon.parent() != Some(racine_canon.as_path())
        || dossier_canon.parent() != Some(images_canon.as_path())
    {
        return Err("Le dossier images/personnes pointe hors du projet.".to_string());
    }

    for indice in 1u64.. {
        let nom = if indice == 1 {
            format!("{cle}.{ext}")
        } else {
            format!("{cle}-{indice}.{ext}")
        };
        let destination = dossier.join(&nom);
        if destination.is_file() {
            if std::fs::read(&destination).is_ok_and(|existant| existant == octets) {
                return Ok(format!("images/personnes/{nom}"));
            }
            continue;
        }
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&destination)
        {
            Ok(mut fichier) => {
                fichier
                    .write_all(&octets)
                    .and_then(|_| fichier.sync_all())
                    .map_err(|erreur| format!("Écriture de l'image impossible : {erreur}"))?;
                return Ok(format!("images/personnes/{nom}"));
            }
            Err(erreur) if erreur.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(erreur) => return Err(format!("Création du fichier impossible : {erreur}")),
        }
    }

    Err("Aucun nom disponible pour l'image téléchargée.".to_string())
}

fn detecter_extension_image(octets: &[u8], content_type: Option<&str>) -> Option<&'static str> {
    if octets.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Some("png");
    }
    if octets.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("jpg");
    }
    if octets.starts_with(b"GIF87a") || octets.starts_with(b"GIF89a") {
        return Some("gif");
    }
    if octets.len() >= 12 && &octets[..4] == b"RIFF" && &octets[8..12] == b"WEBP" {
        return Some("webp");
    }
    let debut = String::from_utf8_lossy(&octets[..octets.len().min(512)])
        .trim_start_matches('\u{feff}')
        .trim_start()
        .to_ascii_lowercase();
    let est_svg = content_type.is_some_and(|ct| ct.to_ascii_lowercase().contains("image/svg+xml"))
        || debut.starts_with("<svg")
        || (debut.starts_with("<?xml") && debut.contains("<svg"));
    if est_svg && !debut.contains("<html") {
        return Some("svg");
    }
    None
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    fn serveur_image_unique(content_type: &'static str, corps: Vec<u8>) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        std::thread::spawn(move || {
            for _ in 0..3 {
                if let Ok((mut stream, _)) = listener.accept() {
                    let mut buf = [0u8; 1024];
                    let _ = stream.read(&mut buf);
                    let entete = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        corps.len()
                    );
                    let _ = stream.write_all(entete.as_bytes());
                    let _ = stream.write_all(&corps);
                }
            }
        });
        format!("http://{addr}/portrait")
    }

    #[test]
    fn telecharger_image_personne_sauvegarde_deduplique_et_valide() {
        let projet =
            std::env::temp_dir().join(format!("tw-dl-personne-img-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&projet);
        std::fs::create_dir_all(&projet).unwrap();

        let png = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR".to_vec();
        let url_png = serveur_image_unique("image/png", png.clone());

        let rel1 =
            telecharger_image_personne(&projet, "augustin", &url_png).expect("téléchargement");
        assert_eq!(rel1, "images/personnes/augustin.png");
        assert_eq!(std::fs::read(projet.join(&rel1)).unwrap(), png);

        // Réappel identique : réutilise le fichier sans doubler.
        let rel2 =
            telecharger_image_personne(&projet, "augustin", &url_png).expect("déduplication");
        assert_eq!(rel2, "images/personnes/augustin.png");

        // Contenu différent : conserve l'existant et suffixe `-2`.
        let mut png2 = png;
        png2.extend_from_slice(b"DIFF");
        let url_png2 = serveur_image_unique("image/png", png2.clone());
        let rel3 = telecharger_image_personne(&projet, "augustin", &url_png2).expect("version 2");
        assert_eq!(rel3, "images/personnes/augustin-2.png");
        assert_eq!(std::fs::read(projet.join(&rel3)).unwrap(), png2);

        // Une page HTML n'est jamais enregistrée comme image.
        let url_html =
            serveur_image_unique("text/html", b"<!DOCTYPE html><html>oops</html>".to_vec());
        let err = telecharger_image_personne(&projet, "aquin", &url_html).expect_err("rejet HTML");
        assert!(err.contains("PNG"), "{err}");
        assert!(!projet.join("images/personnes/aquin.html").exists());

        let _ = std::fs::remove_dir_all(&projet);
    }
}
