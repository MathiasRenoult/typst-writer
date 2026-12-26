//! Les messages du plugin biblique.
//!
//! Le panneau de construction, les statistiques et la consultation vivent
//! ici : le routeur central n'a plus à connaître leurs détails.

use crate::app::{Message, State};
use crate::plugins::bible::{
    BiblePanneau, EditionEntree, ElementCitation, FormeLivre, Reference, ReferenceCliquee,
    Traduction, afficher_groupe, afficher_groupe_forme, depuis_texte, extrait, filtrer_livres,
    livres, position_reference, references_depuis_texte,
};
use iced::Task;

pub fn tache_defiler_vers_verset(state: &State, verset: u32) -> Task<Message> {
    let Some(nav) = state.plugins.bible.navigateur.as_ref() else {
        return Task::none();
    };
    let (trad_eff, _) = crate::plugins::bible::navigateur::traduction_effective(
        &nav.livre_osis,
        state.plugins.bible.traduction,
    );
    let ref_ch =
        crate::plugins::bible::Reference::chapitres(&nav.livre_osis, nav.chapitre, nav.chapitre);
    let liste = crate::plugins::bible::versets(&ref_ch, trad_eff);
    let total = liste.len();
    if total <= 1 {
        return iced::widget::operation::snap_to(
            crate::ui::bible_navigateur::id_liste_versets(),
            iced::widget::scrollable::RelativeOffset::START,
        );
    }
    let idx = liste.iter().position(|(n, _)| *n == verset).unwrap_or(0);
    let ratio = if idx == 0 {
        0.0
    } else {
        ((idx as f32) / ((total - 1) as f32)).clamp(0.0, 1.0)
    };
    iced::widget::operation::snap_to(
        crate::ui::bible_navigateur::id_liste_versets(),
        iced::widget::scrollable::RelativeOffset { x: 0.0, y: ratio },
    )
}

/// Recalcule les statistiques du verset sélectionné dans le navigateur biblique.
fn recalculer_stats_navigateur(state: &mut State) {
    let Some(reference) = state
        .plugins
        .bible
        .navigateur
        .as_ref()
        .map(crate::plugins::bible::NavigateurBiblique::reference_selection)
    else {
        return;
    };
    let Some(portee) = state
        .plugins
        .bible
        .navigateur
        .as_ref()
        .map(|n| n.portee_stats.clone())
    else {
        return;
    };
    let etageres = crate::project::etageres();
    let dossiers: Vec<std::path::PathBuf> = state.projects.iter().map(|p| p.dir.clone()).collect();
    let stats = crate::plugins::bible::navigateur::calculer_stats_verset(
        &reference,
        &portee,
        &state.project.dir,
        &dossiers,
        &etageres,
    );
    let citations = crate::plugins::bible::navigateur::citations_du_projet(&state.project.dir);
    let citations_portee = crate::plugins::bible::navigateur::citations_dans_portee(
        &portee,
        &state.project.dir,
        &dossiers,
        &etageres,
    );
    if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
        nav.stats = stats;
        nav.citations_projet = citations;
        nav.citations_portee = citations_portee;
    }
}

/// Ouvre le navigateur biblique directement positionné sur `reference`.
pub fn ouvrir_navigateur_sur(state: &mut State, reference: &Reference) {
    let mut nav = state.plugins.bible.navigateur.take().unwrap_or_default();
    if crate::langage::references::est_hors_canon(&reference.livre) {
        nav.inclure_deuterocanoniques = true;
    }
    nav.livre_osis = reference.livre.clone();
    nav.chapitre = reference.chapitre;
    if reference.verset_fin == u32::MAX {
        nav.selection_debut = None;
        nav.selection_fin = None;
    } else {
        nav.selection_debut = Some(reference.verset_debut.max(1));
        nav.selection_fin = Some(reference.verset_fin.max(reference.verset_debut.max(1)));
    }
    nav.portee_recherche = crate::plugins::bible::navigateur::PorteeRechercheBiblique::Chapitre;
    nav.resultats_recherche.clear();
    let r = nav.reference_selection();
    nav.enregistrer_recent(r);
    state.plugins.bible.navigateur = Some(nav);
    state.plugins.bible.panneau = None;
    state.plugins.bible.survol = None;
    state.plugins.bible.survol_candidat = None;
    recalculer_stats_navigateur(state);
}

/// Traite les messages de ce domaine. La porte d'activation et la garde
/// du verrou sont appliquées par `update_interne` avant l'appel.
pub fn traiter(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::ReferenceBibliqueInserer => ouvrir_le_panneau(state),
        Message::BiblePassage(texte)
            if crate::app::palette::extrait_inserable(state) && !texte.is_empty() =>
        {
            crate::app::update(
                state,
                Message::Editor(iced_code_editor::Message::Paste(texte)),
            )
        }

        Message::BiblePanneauDirect(saisie) => {
            if let Some(panneau) = state.plugins.bible.panneau.as_mut()
                && panneau.accepte_directe()
            {
                // Le texte libre et les variantes locales relèvent du formulaire.
                // Ne jamais écarter silencieusement une partie de la saisie.
                let texte = saisie.trim();
                panneau.apercu_direct = if texte.len() > 512
                    || texte.contains(['"', '|'])
                    || texte.ends_with([';', ','])
                {
                    None
                } else {
                    crate::langage::references::lire_groupe(texte).map(|(references, _)| {
                        let groupe = afficher_groupe(&references, &state.reglages.references);
                        format!("{{{{{groupe}}}}}")
                    })
                };
                panneau.directe = saisie;
            }
            Task::none()
        }
        Message::BiblePanneauRecherche(recherche) => {
            let tous = livres(state.plugins.bible.traduction);
            let filtres = filtrer_livres(&tous, &recherche);
            if let Some(panneau) = state.plugins.bible.panneau.as_mut() {
                panneau.recherche = recherche;
                panneau.saisie_modifiee = true;
                let choix_valide = panneau
                    .livre
                    .and_then(|index| tous.get(index))
                    .is_some_and(|livre| filtres.iter().any(|filtre| filtre.osis == livre.osis));
                if !choix_valide {
                    panneau.livre = None;
                }
            }
            Task::none()
        }
        Message::BiblePanneauLivre(index) => {
            let tous = livres(state.plugins.bible.traduction);
            if let Some(panneau) = state.plugins.bible.panneau.as_mut()
                && index < tous.len()
            {
                panneau.livre = Some(index);
                panneau.recherche.clear();
                panneau.saisie_modifiee = true;
            }
            Task::none()
        }
        Message::BiblePanneauChapitre(chapitre) => {
            if let Some(panneau) = state.plugins.bible.panneau.as_mut() {
                panneau.chapitre = chapitre;
                panneau.saisie_modifiee = true;
            }
            Task::none()
        }
        Message::BiblePanneauVersets(versets) => {
            if let Some(panneau) = state.plugins.bible.panneau.as_mut() {
                panneau.versets = versets;
                panneau.saisie_modifiee = true;
            }
            Task::none()
        }
        Message::BiblePanneauTexte(texte) => {
            if let Some(panneau) = state.plugins.bible.panneau.as_mut() {
                panneau.texte_libre = texte;
            }
            Task::none()
        }
        Message::BiblePanneauAjouter => ajouter_au_panneau(state),
        Message::BiblePanneauRetirer(index) => {
            if let Some(panneau) = state.plugins.bible.panneau.as_mut()
                && index < panneau.references.len()
            {
                panneau.references.remove(index);
            }
            Task::none()
        }
        Message::BiblePanneauForme(forme) => {
            let tous = livres(state.plugins.bible.traduction);
            if let Some(panneau) = state.plugins.bible.panneau.as_mut() {
                panneau.forme = forme;
                panneau.renouveler_choix(&tous, forme);
            }
            Task::none()
        }
        Message::BiblePanneauInserer => inserer_la_citation(state),
        Message::BiblePanneauFermer => {
            state.plugins.bible.panneau = None;
            crate::app::palette::redonner_le_clavier(state)
        }

        Message::BibleRechercheBascule => {
            let etat = &mut state.plugins.bible;
            etat.recherche_active = !etat.recherche_active;
            if !etat.recherche_active {
                etat.recherche.clear();
                state.editor.editor.request_focus();
                Task::none()
            } else {
                state.editor.editor.lose_focus();
                iced::widget::operation::focus(crate::ui::sidebar::id_recherche_biblique())
            }
        }
        Message::BibleFiltrer(recherche) => {
            state.plugins.bible.recherche = recherche;
            Task::none()
        }
        Message::BibleTri(tri) => {
            state.plugins.bible.tri = tri;
            Task::none()
        }
        Message::BibleAllerReference(reference) => aller_a_la_reference(state, &reference),
        Message::BibleTraduction(traduction) => {
            let ancien_osis = state.plugins.bible.panneau.as_ref().and_then(|panneau| {
                let anciens = livres(state.plugins.bible.traduction);
                panneau
                    .livre
                    .and_then(|i| anciens.get(i))
                    .map(|l| l.osis.clone())
            });
            appliquer_traduction(state, traduction);
            if let Some(panneau) = state.plugins.bible.panneau.as_mut() {
                let nouveaux = livres(traduction);
                panneau.livre =
                    ancien_osis.and_then(|osis| nouveaux.iter().position(|l| l.osis == osis));
                panneau.renouveler_choix(&nouveaux, panneau.forme);
            }
            if let Some(nav) = state.plugins.bible.navigateur.as_ref() {
                let (trad_eff, _) = crate::plugins::bible::navigateur::traduction_effective(
                    &nav.livre_osis,
                    traduction,
                );
                let chapitres =
                    crate::plugins::bible::chapitres_du_livre(&nav.livre_osis, trad_eff);
                if let Some(premier) = chapitres.first().copied()
                    && !chapitres.contains(&nav.chapitre)
                    && let Some(nav) = state.plugins.bible.navigateur.as_mut()
                {
                    nav.chapitre = premier;
                    nav.selection_debut = Some(1);
                    nav.selection_fin = Some(1);
                }
            }
            recalculer_stats_navigateur(state);
            Task::none()
        }
        Message::BibleNavigateurOuvrir => {
            let mut nav = state.plugins.bible.navigateur.take().unwrap_or_default();
            let (trad_eff, _) = crate::plugins::bible::navigateur::traduction_effective(
                &nav.livre_osis,
                state.plugins.bible.traduction,
            );
            let chapitres = crate::plugins::bible::chapitres_du_livre(&nav.livre_osis, trad_eff);
            if !chapitres.contains(&nav.chapitre)
                && let Some(premier) = chapitres.first().copied()
            {
                nav.chapitre = premier;
            }
            state.plugins.bible.navigateur = Some(nav);
            state.plugins.bible.panneau = None;
            recalculer_stats_navigateur(state);
            Task::none()
        }
        Message::BibleNavigateurFermer => {
            state.plugins.bible.navigateur = None;
            crate::app::palette::redonner_le_clavier(state)
        }
        Message::BibleNavigateurFiltreLivre(texte) => {
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.filtre_livre = texte;
            }
            Task::none()
        }
        Message::BibleNavigateurFiltreVerset(texte) => {
            let traduction = state.plugins.bible.traduction;
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.filtre_verset = texte;
                nav.resultats_recherche = if nav.portee_recherche
                    == crate::plugins::bible::navigateur::PorteeRechercheBiblique::Chapitre
                {
                    Vec::new()
                } else {
                    crate::plugins::bible::navigateur::rechercher_dans_bible(
                        &nav.filtre_verset,
                        traduction,
                        nav.portee_recherche,
                        &nav.livre_osis,
                        nav.inclure_deuterocanoniques,
                        80,
                    )
                };
            }
            Task::none()
        }
        Message::BibleNavigateurPorteeRecherche(portee) => {
            let traduction = state.plugins.bible.traduction;
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.portee_recherche = portee;
                nav.resultats_recherche = if portee
                    == crate::plugins::bible::navigateur::PorteeRechercheBiblique::Chapitre
                {
                    Vec::new()
                } else {
                    crate::plugins::bible::navigateur::rechercher_dans_bible(
                        &nav.filtre_verset,
                        traduction,
                        portee,
                        &nav.livre_osis,
                        nav.inclure_deuterocanoniques,
                        80,
                    )
                };
            }
            Task::none()
        }
        Message::BibleNavigateurAjouterPanier => {
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                let r = nav.reference_selection();
                let ajoute = nav.ajouter_au_panier(r.clone());
                let libelle = crate::plugins::bible::afficher(&r, &state.reglages.references);
                state.note = Some(crate::app::state::Note::info(if ajoute {
                    format!("« {libelle} » ajouté à la citation.")
                } else {
                    format!("« {libelle} » est déjà dans la citation.")
                }));
            }
            Task::none()
        }
        Message::BibleNavigateurRetirerPanier(index) => {
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.retirer_du_panier(index);
            }
            Task::none()
        }
        Message::BibleNavigateurVersPanneau => {
            let refs = state
                .plugins
                .bible
                .navigateur
                .as_ref()
                .map(crate::plugins::bible::NavigateurBiblique::references_pour_panneau)
                .unwrap_or_default();
            state.plugins.bible.navigateur = None;
            let liste = livres(state.plugins.bible.traduction);
            let mut panneau = BiblePanneau::avec_livres(&liste);
            panneau.references = refs;
            state.plugins.bible.panneau = Some(panneau);
            Task::none()
        }
        Message::BibleNavigateurDeuteroBascule => {
            let traduction = state.plugins.bible.traduction;
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.inclure_deuterocanoniques = !nav.inclure_deuterocanoniques;
                if nav.portee_recherche
                    != crate::plugins::bible::navigateur::PorteeRechercheBiblique::Chapitre
                {
                    nav.resultats_recherche =
                        crate::plugins::bible::navigateur::rechercher_dans_bible(
                            &nav.filtre_verset,
                            traduction,
                            nav.portee_recherche,
                            &nav.livre_osis,
                            nav.inclure_deuterocanoniques,
                            80,
                        );
                }
            }
            Task::none()
        }
        Message::BibleNavigateurOngletDroit(onglet) => {
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.onglet_droit = onglet;
            }
            Task::none()
        }
        Message::BibleNavigateurSautSaisie(texte) => {
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.saut_rapide = texte;
            }
            Task::none()
        }
        Message::BibleNavigateurSautValider => {
            let traduction = state.plugins.bible.traduction;
            let cible = state.plugins.bible.navigateur.as_ref().and_then(|nav| {
                crate::plugins::bible::navigateur::parser_saut_rapide(
                    &nav.saut_rapide,
                    &nav.livre_osis,
                    traduction,
                )
            });
            let Some((osis, ch, v)) = cible else {
                return Task::none();
            };
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.livre_osis = osis;
                nav.chapitre = ch;
                let verset = v.unwrap_or(1);
                nav.selection_debut = Some(verset);
                nav.selection_fin = Some(verset);
                nav.saut_rapide.clear();
                nav.portee_recherche =
                    crate::plugins::bible::navigateur::PorteeRechercheBiblique::Chapitre;
                nav.resultats_recherche.clear();
                let r = nav.reference_selection();
                nav.enregistrer_recent(r);
            }
            recalculer_stats_navigateur(state);
            tache_defiler_vers_verset(state, v.unwrap_or(1))
        }
        Message::BibleNavigateurChapitreDelta(delta) => {
            let traduction = state.plugins.bible.traduction;
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                let (trad_eff, _) = crate::plugins::bible::navigateur::traduction_effective(
                    &nav.livre_osis,
                    traduction,
                );
                let chapitres =
                    crate::plugins::bible::chapitres_du_livre(&nav.livre_osis, trad_eff);
                if let Some(idx) = chapitres.iter().position(|c| *c == nav.chapitre) {
                    let cible_idx =
                        (idx as i32 + delta).clamp(0, chapitres.len() as i32 - 1) as usize;
                    nav.chapitre = chapitres[cible_idx];
                    nav.selection_debut = Some(1);
                    nav.selection_fin = Some(1);
                    let r = nav.reference_selection();
                    nav.enregistrer_recent(r);
                }
            }
            recalculer_stats_navigateur(state);
            Task::none()
        }
        Message::BibleNavigateurVoirStatsVerset(verset) => {
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.choisir_verset(verset, false);
                nav.onglet_droit =
                    crate::plugins::bible::navigateur::OngletDroitNavigateur::Statistiques;
            }
            recalculer_stats_navigateur(state);
            Task::none()
        }
        Message::BibleNavigateurFormat(format) => {
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.format_citation = format;
            }
            Task::none()
        }
        Message::BibleNavigateurFavoriBascule => {
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                let r = nav.reference_selection();
                nav.basculer_favori(r);
            }
            Task::none()
        }
        Message::BibleNavigateurAller {
            livre_osis,
            chapitre,
            verset,
        } => {
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.livre_osis = livre_osis;
                nav.chapitre = chapitre;
                let v = verset.unwrap_or(1);
                nav.selection_debut = Some(v);
                nav.selection_fin = Some(v);
                nav.portee_recherche =
                    crate::plugins::bible::navigateur::PorteeRechercheBiblique::Chapitre;
                nav.resultats_recherche.clear();
                let r = nav.reference_selection();
                nav.enregistrer_recent(r);
            }
            recalculer_stats_navigateur(state);
            tache_defiler_vers_verset(state, verset.unwrap_or(1))
        }
        Message::BibleNavigateurOuvrirDocument {
            projet_dir,
            chemin_fichier,
        } => {
            state.plugins.bible.navigateur = None;
            if projet_dir == state.project.dir {
                return crate::app::update(state, Message::OpenChapter(chemin_fichier));
            }
            let _ = crate::app::update(state, Message::OpenProject(projet_dir));
            crate::app::update(state, Message::OpenChapter(chemin_fichier))
        }
        Message::BibleNavigateurLivre(osis) => {
            let chapitres =
                crate::plugins::bible::chapitres_du_livre(&osis, state.plugins.bible.traduction);
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.livre_osis = osis;
                nav.chapitre = chapitres.first().copied().unwrap_or(1);
                nav.selection_debut = Some(1);
                nav.selection_fin = Some(1);
                nav.portee_recherche =
                    crate::plugins::bible::navigateur::PorteeRechercheBiblique::Chapitre;
                nav.resultats_recherche.clear();
                let r = nav.reference_selection();
                nav.enregistrer_recent(r);
            }
            recalculer_stats_navigateur(state);
            Task::none()
        }
        Message::BibleNavigateurChapitre(chapitre) => {
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.chapitre = chapitre;
                nav.selection_debut = Some(1);
                nav.selection_fin = Some(1);
                let r = nav.reference_selection();
                nav.enregistrer_recent(r);
            }
            recalculer_stats_navigateur(state);
            Task::none()
        }
        Message::BibleNavigateurVerset(verset, etendre) => {
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                let etendre = etendre || state.maj_tenu;
                nav.choisir_verset(verset, etendre);
                let r = nav.reference_selection();
                nav.enregistrer_recent(r);
            }
            recalculer_stats_navigateur(state);
            Task::none()
        }
        Message::BibleNavigateurTriProjet(tri) => {
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.tri_citations_projet = tri;
            }
            Task::none()
        }
        Message::BibleNavigateurStrongsBascule => {
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.afficher_strongs = !nav.afficher_strongs;
                if nav.afficher_strongs {
                    nav.onglet_droit =
                        crate::plugins::bible::navigateur::OngletDroitNavigateur::Strongs;
                }
            }
            Task::none()
        }
        Message::BibleNavigateurGlosesBascule => {
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.afficher_gloses_strongs = !nav.afficher_gloses_strongs;
            }
            Task::none()
        }
        Message::BibleNavigateurStrongFiltrerLivre(livre) => {
            let code = state
                .plugins
                .bible
                .navigateur
                .as_ref()
                .and_then(|n| n.strong_selection.clone());
            if let Some(code) = code {
                let (total, occ, dist) = crate::plugins::bible::strongs::analyser_occurrences(
                    &code,
                    livre.as_deref(),
                    120,
                );
                if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                    nav.strong_filtre_livre = livre;
                    nav.strong_total_occurrences = total;
                    nav.strong_occurrences = occ;
                    nav.strong_distribution = dist;
                }
            }
            Task::none()
        }
        Message::BibleNavigateurStrongInserer => {
            let texte = state.plugins.bible.navigateur.as_ref().and_then(|n| {
                n.strong_entree.as_ref().map(|e| {
                    crate::plugins::bible::strongs::formater_insertion_strong(
                        e,
                        n.strong_morph.as_deref(),
                    )
                })
            });
            if let Some(texte) = texte {
                state.plugins.bible.navigateur = None;
                return crate::app::update(
                    state,
                    Message::Editor(iced_code_editor::Message::Paste(texte)),
                );
            }
            Task::none()
        }
        Message::BibleNavigateurChoisirStrong { code, morphologie } => {
            if let Some(norm) = crate::plugins::bible::strongs::normaliser_code(&code) {
                let entree = crate::plugins::bible::strongs::entree_dictionnaire(&norm);
                let codes_lies = entree
                    .as_ref()
                    .map(crate::plugins::bible::strongs::extraire_codes_lies)
                    .unwrap_or_default();
                let (total, occ, dist) =
                    crate::plugins::bible::strongs::analyser_occurrences(&norm, None, 120);
                if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                    nav.onglet_droit =
                        crate::plugins::bible::navigateur::OngletDroitNavigateur::Strongs;
                    nav.strong_selection = Some(norm);
                    nav.strong_morph = morphologie;
                    nav.strong_entree = entree;
                    nav.strong_codes_lies = codes_lies;
                    nav.strong_filtre_livre = None;
                    nav.strong_distribution = dist;
                    nav.strong_total_occurrences = total;
                    nav.strong_occurrences = occ;
                }
            }
            Task::none()
        }
        Message::BibleNavigateurRechercheStrong(requete) => {
            let resultats = if requete.trim().chars().count() >= 2 {
                crate::plugins::bible::strongs::rechercher_dictionnaire(&requete, 40)
            } else {
                Vec::new()
            };
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.onglet_droit =
                    crate::plugins::bible::navigateur::OngletDroitNavigateur::Strongs;
                nav.strong_recherche = requete;
                nav.strong_resultats_dict = resultats;
                if nav.strong_resultats_dict.len() == 1 {
                    let unique = nav.strong_resultats_dict[0].clone();
                    let codes_lies = crate::plugins::bible::strongs::extraire_codes_lies(&unique);
                    let (total, occ, dist) = crate::plugins::bible::strongs::analyser_occurrences(
                        &unique.code,
                        None,
                        120,
                    );
                    nav.strong_selection = Some(unique.code.clone());
                    nav.strong_morph = None;
                    nav.strong_entree = Some(unique);
                    nav.strong_codes_lies = codes_lies;
                    nav.strong_filtre_livre = None;
                    nav.strong_distribution = dist;
                    nav.strong_total_occurrences = total;
                    nav.strong_occurrences = occ;
                } else if !nav.strong_recherche.trim().is_empty() {
                    nav.strong_selection = None;
                    nav.strong_entree = None;
                    nav.strong_codes_lies.clear();
                    nav.strong_distribution.clear();
                    nav.strong_filtre_livre = None;
                    nav.strong_occurrences.clear();
                    nav.strong_total_occurrences = 0;
                }
            }
            Task::none()
        }
        Message::BibleNavigateurComparerBascule => {
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.comparer = !nav.comparer;
            }
            Task::none()
        }
        Message::BibleNavigateurPorteeStats(portee) => {
            if let Some(nav) = state.plugins.bible.navigateur.as_mut() {
                nav.portee_stats = portee;
            }
            recalculer_stats_navigateur(state);
            Task::none()
        }
        Message::BibleNavigateurInserer => {
            let Some(nav) = state.plugins.bible.navigateur.as_ref() else {
                return Task::none();
            };
            let reference = nav.reference_selection();
            let format = nav.format_citation;
            let texte = crate::plugins::bible::navigateur::citation_formatee(
                &reference,
                state.plugins.bible.traduction,
                &state.reglages.references,
                format,
            );
            state.plugins.bible.navigateur = None;
            if !state.projet_verrouille(&state.project.dir) {
                state.note = Some(crate::app::state::Note::erreur(
                    "Ce projet est ouvert en lecture seule.".to_string(),
                ));
                return Task::none();
            }
            let insertion = state.editor.insert_at_cursor(&texte).map(Message::Editor);
            state.mots_a_recalculer();
            state.rafraichir_statistiques_bibliques();
            Task::batch([insertion, crate::app::palette::redonner_le_clavier(state)])
        }
        Message::BibleVersionImporter => Task::perform(
            async {
                let reponse = rfd::AsyncMessageDialog::new()
                    .set_title("Ajouter une version biblique")
                    .set_level(rfd::MessageLevel::Warning)
                    .set_description(
                        "N'installez qu'une version dont vous détenez les droits. \
                         L'application ne fournit ni ne télécharge aucun texte biblique.",
                    )
                    .set_buttons(rfd::MessageButtons::OkCancel)
                    .show()
                    .await;
                if reponse != rfd::MessageDialogResult::Ok {
                    return None;
                }
                rfd::AsyncFileDialog::new()
                    .add_filter("Version biblique (JSON)", &["json"])
                    .pick_file()
                    .await
                    .map(|fichier| fichier.path().to_path_buf())
            },
            Message::BibleVersionImported,
        ),
        Message::BibleVersionImported(Some(chemin)) => Task::perform(
            async move { crate::langage::versions::installer(&chemin) },
            Message::BibleVersionInstallee,
        ),
        Message::BibleVersionInstallee(resultat) => {
            match resultat {
                Ok(version) => {
                    let traduction = Traduction::depuis_code(&version.id).unwrap_or_default();
                    appliquer_traduction(state, traduction);
                    state.note = Some(crate::app::state::Note::info(format!(
                        "Version « {} » installée : {} livre(s), {} chapitre(s).",
                        version.nom,
                        version.livres.len(),
                        version
                            .livres
                            .iter()
                            .map(|livre| livre.chapitres.len())
                            .sum::<usize>()
                    )));
                }
                Err(erreur) => {
                    state.note = Some(crate::app::state::Note::erreur(format!(
                        "Version biblique non installée : {erreur} Corrigez le fichier JSON ou \
                         choisissez-en un autre ; le dossier des versions s'ouvre par « Dossier »."
                    )));
                }
            }
            Task::none()
        }
        Message::BibleVersionImported(None) => Task::none(),
        Message::BibleVersionDossier => {
            let dossier = crate::langage::versions::VersionBiblique::dossier();
            let _ = std::fs::create_dir_all(&dossier);
            crate::project::ouvrir_chemin(&dossier);
            Task::none()
        }
        Message::BibleVersionSupprimer(code) => {
            if !state.geste_confirme {
                state.confirmation = Some(crate::app::state::Confirmation {
                    question: format!(
                        "Supprimer la version biblique « {code} » ? Son fichier part à la corbeille."
                    ),
                    action: Message::BibleVersionSupprimer(code),
                });
                return Task::none();
            }
            state.geste_confirme = false;
            supprimer_la_version(state, &code)
        }
        Message::BibleVersionExporter(code) => Task::perform(
            async move {
                let Some(fichier) = rfd::AsyncFileDialog::new()
                    .add_filter("Version biblique (JSON)", &["json"])
                    .set_file_name(format!("{code}.json"))
                    .save_file()
                    .await
                else {
                    return Ok(None);
                };
                crate::langage::versions::exporter(&code, fichier.path()).map(|()| {
                    Some(format!(
                        "Version exportée vers {}. Joignez ce fichier à votre archive si vous \
                         voulez transporter les textes : l'archive seule ne les contient pas.",
                        fichier.path().display()
                    ))
                })
            },
            Message::BibleVersionExportee,
        ),
        Message::BibleVersionExportee(resultat) => {
            state.note = Some(match resultat {
                Ok(Some(message)) => crate::app::state::Note::info(message),
                Ok(None) => return Task::none(),
                Err(erreur) => crate::app::state::Note::erreur(format!(
                    "Version biblique non exportée : {erreur}"
                )),
            });
            Task::none()
        }
        Message::BibleVersionModele => Task::perform(
            async {
                let Some(fichier) = rfd::AsyncFileDialog::new()
                    .add_filter("Version biblique (JSON)", &["json"])
                    .set_file_name("modele-version-biblique.json")
                    .save_file()
                    .await
                else {
                    return Ok(None);
                };
                crate::services::stockage::ecrire_atomique(
                    fichier.path(),
                    &crate::langage::versions::modele(),
                )
                .map_err(|erreur| format!("Modèle non écrit : {erreur}"))?;
                Ok(Some(format!(
                    "Modèle écrit vers {}. Remplissez-le, puis installez-le avec « + ».",
                    fichier.path().display()
                )))
            },
            Message::BibleVersionModeleEcrit,
        ),
        Message::BibleVersionModeleEcrit(resultat) => {
            state.note = Some(match resultat {
                Ok(Some(message)) => crate::app::state::Note::info(message),
                Ok(None) => return Task::none(),
                Err(erreur) => crate::app::state::Note::erreur(erreur),
            });
            Task::none()
        }
        Message::BibleReferenceModifier(index) => preparer_edition(state, index),

        // L'index et le repli sont des gestes de la même famille ; ils
        // restent dans `fichiers`, qui connaît déjà le dialecte du tampon.
        Message::BibleIndexInserer | Message::StatsReplier => {
            crate::app::fichiers::update(state, message)
        }

        _ => Task::none(),
    }
}

/// Supprime une version et remet la consultation sur la traduction par défaut
/// si c'était elle qu'on lisait.
fn supprimer_la_version(state: &mut State, code: &str) -> Task<Message> {
    // L'identité d'une version supprimée disparaît du registre : son indice
    // ne rend plus son code. La comparaison doit donc être faite avant le
    // retrait, pour remettre la consultation sur Louis Segond si c'était
    // elle qu'on lisait.
    let etait_lue = state
        .plugins
        .bible
        .traduction
        .code()
        .eq_ignore_ascii_case(code);
    match crate::langage::versions::supprimer(code) {
        Ok(nombre) => {
            if etait_lue {
                appliquer_traduction(state, Traduction::default());
            }
            state.note = Some(crate::app::state::Note::info(format!(
                "Version biblique supprimée ({nombre} fichier(s) à la corbeille)."
            )));
        }
        Err(erreur) => {
            state.note = Some(crate::app::state::Note::erreur(format!(
                "Version biblique non supprimée : {erreur}"
            )));
        }
    }
    Task::none()
}

/// Applique une nouvelle traduction à toute la consultation : le panneau
/// garde sa forme et son brouillon, la référence cliquée se relit.
fn appliquer_traduction(state: &mut State, traduction: Traduction) {
    let tous = livres(traduction);
    state.plugins.bible.traduction = traduction;
    if let Some(panneau) = state.plugins.bible.panneau.as_mut() {
        let forme = panneau.forme;
        panneau.renouveler_choix(&tous, forme);
        panneau.livre = None;
        panneau.saisie_modifiee = true;
    }
    if let Some(cliquee) = state.plugins.bible.reference_cliquee.as_mut() {
        cliquee.extrait = extrait(&cliquee.references, traduction);
    }
}

/// Ouvre le panneau d'insertion et prend le clavier.
fn ouvrir_le_panneau(state: &mut State) -> Task<Message> {
    state.plugins.bible.panneau = Some(BiblePanneau::avec_livres(&livres(
        state.plugins.bible.traduction,
    )));
    state.editor.editor.lose_focus();
    iced::widget::operation::focus(crate::ui::bible::id_directe())
}

/// Ouvre le panneau sur une balise déjà écrite : ses références sont reprises
/// et l'insertion remplace la plage au lieu d'ajouter une seconde balise.
pub(crate) fn ouvrir_le_panneau_sur(
    state: &mut State,
    plage: std::ops::Range<usize>,
    references: Vec<Reference>,
) {
    let mut panneau = BiblePanneau::avec_livres(&livres(state.plugins.bible.traduction));
    panneau.references = references;
    panneau.remplacement = Some(plage);
    state.plugins.bible.panneau = Some(panneau);
    state.editor.editor.lose_focus();
}

/// Prépare l'édition d'une référence de la consultation : le livre, le
/// chapitre et les versets sont repris de la référence cliquée.
fn preparer_edition(state: &mut State, index: usize) -> Task<Message> {
    let Some(cliquee) = state.plugins.bible.reference_cliquee.as_ref() else {
        return Task::none();
    };
    let Some(ElementCitation::Reference(reference)) = cliquee.elements.get(index) else {
        return Task::none();
    };
    let tous = livres(state.plugins.bible.traduction);
    let livre = tous.iter().position(|livre| livre.osis == reference.livre);
    let chapitre = if reference.chapitre_fin > reference.chapitre {
        format!("{}-{}", reference.chapitre, reference.chapitre_fin)
    } else {
        reference.chapitre.to_string()
    };
    let versets = if reference.verset_fin == u32::MAX {
        String::new()
    } else if reference.verset_fin > reference.verset_debut {
        format!("{}-{}", reference.verset_debut, reference.verset_fin)
    } else {
        reference.verset_debut.to_string()
    };

    let mut panneau = BiblePanneau::avec_livres(&tous);
    panneau.livre = livre;
    panneau.chapitre = chapitre;
    panneau.versets = versets;
    panneau.saisie_modifiee = true;
    panneau.renouveler_choix(&tous, cliquee.forme);
    panneau.edition_entree = Some(EditionEntree {
        intervalle: cliquee.intervalle,
        index,
        elements: cliquee.elements.clone(),
        forme: cliquee.forme,
        traduction: reference.traduction,
    });
    state.plugins.bible.panneau = Some(panneau);
    state.editor.editor.lose_focus();
    iced::widget::operation::focus(crate::ui::bible::id_directe())
}

/// Applique l'édition d'une entrée unique à la balise cliquée, puis laisse
/// la consultation à jour.
fn enregistrer_edition_entree(state: &mut State, panneau: BiblePanneau) -> Task<Message> {
    let Some(edition) = panneau.edition_entree.clone() else {
        return Task::none();
    };
    let tous = livres(state.plugins.bible.traduction);
    let Some(index_livre) = livre_du_panneau(&panneau, &tous) else {
        state.plugins.bible.panneau = Some(panneau);
        state.note = Some(crate::app::state::Note::info(
            "Choisissez le livre de la référence.",
        ));
        return Task::none();
    };
    let Some(livre) = tous.get(index_livre).cloned() else {
        state.plugins.bible.panneau = Some(panneau);
        return Task::none();
    };
    let nouvelles = references_depuis_texte(&livre.osis, &panneau.chapitre, &panneau.versets);
    if nouvelles.is_empty() {
        state.plugins.bible.panneau = Some(panneau);
        state.note = Some(crate::app::state::Note::info(
            "Indiquez un chapitre et des versets valides.",
        ));
        return Task::none();
    }
    let nouvelles: Vec<_> = nouvelles
        .into_iter()
        .map(|mut reference| {
            reference.traduction = edition.traduction;
            reference
        })
        .collect();
    if edition.index >= edition.elements.len() {
        return Task::none();
    }

    let (debut, fin) = edition.intervalle;
    let contenu = state.editor.content();
    if debut > fin
        || fin > contenu.len()
        || !contenu.is_char_boundary(debut)
        || !contenu.is_char_boundary(fin)
        || !contenu[debut..fin].starts_with("{{")
        || !contenu[debut..fin].ends_with("}}")
    {
        state.note = Some(crate::app::state::Note::erreur(
            "La référence a changé dans le document : rouvrez-la avant de modifier.",
        ));
        return crate::app::palette::redonner_le_clavier(state);
    }

    let mut elements = edition.elements;
    elements.splice(
        edition.index..edition.index + 1,
        nouvelles.iter().cloned().map(ElementCitation::Reference),
    );
    let mut corps =
        crate::langage::references::ecrire_elements(&elements, &state.reglages.references);
    if let Some(forme) = edition.forme {
        corps.push_str(match forme {
            FormeLivre::FrancaiseLongue => "|long",
            FormeLivre::FrancaiseCourte => "|court",
            FormeLivre::Osis => "|osis",
            FormeLivre::SansPoint => "|sanspoint",
            FormeLivre::Tob => "|tob",
        });
    }
    let texte = format!("{{{{{corps}}}}}");
    let tache = state.editor.replace_span(debut, fin, &texte);

    let references: Vec<Reference> = elements
        .iter()
        .filter_map(|element| element.reference().cloned())
        .collect();
    let extrait = extrait(&references, state.plugins.bible.traduction);
    state.plugins.bible.reference_cliquee = Some(ReferenceCliquee {
        intervalle: (debut, debut + texte.len()),
        elements,
        references,
        forme: edition.forme,
        extrait,
    });
    Task::batch([
        tache.map(Message::Editor),
        crate::app::palette::redonner_le_clavier(state),
    ])
}

/// Ajoute au panneau la référence décrite par le livre, le chapitre et les
/// versets. Le livre et le chapitre restent en place : on en ajoute une
/// autre du même chapitre d'un geste.
fn ajouter_au_panneau(state: &mut State) -> Task<Message> {
    let tous = livres(state.plugins.bible.traduction);
    let Some(panneau) = state.plugins.bible.panneau.as_mut() else {
        return Task::none();
    };
    let Some(_) = livre_du_panneau(panneau, &tous) else {
        state.note = Some(crate::app::state::Note::info(
            "Choisissez d'abord un livre biblique.",
        ));
        return Task::none();
    };
    let nouvelles = references_du_panneau(panneau, &tous);
    if nouvelles.is_empty() {
        state.note = Some(crate::app::state::Note::info(
            "Indiquez un chapitre et des versets valides.",
        ));
        return Task::none();
    }

    for reference in nouvelles {
        if !panneau.references.contains(&reference) {
            panneau.references.push(reference);
        }
    }
    panneau.versets.clear();
    panneau.saisie_modifiee = false;
    Task::none()
}

/// Le livre désigné par la liste, ou par le texte encore dans le champ.
///
/// Le widget ne rend un livre que lorsqu'on choisit une option ; si l'auteur
/// a tapé un nom exact puis a inséré sans cliquer, on le résout ici. Un texte
/// ambigu ne désigne aucun livre : il ne faut pas prendre le premier venu.
fn livre_du_panneau(
    panneau: &BiblePanneau,
    tous: &[crate::plugins::bible::LivreConnu],
) -> Option<usize> {
    if let Some(index) = panneau.livre
        && index < tous.len()
    {
        return Some(index);
    }

    let recherche = panneau.recherche.trim();
    if recherche.is_empty() {
        return None;
    }

    let code = crate::langage::references::code_du_livre(recherche)
        .or_else(|| depuis_texte(recherche).map(|reference| reference.livre));
    if let Some(code) = code {
        return tous.iter().position(|livre| livre.osis == code);
    }

    let filtres = filtrer_livres(tous, recherche);
    if filtres.len() == 1 {
        tous.iter().position(|livre| livre.osis == filtres[0].osis)
    } else {
        None
    }
}

/// Les références décrites par les champs courants du panneau.
fn references_du_panneau(
    panneau: &BiblePanneau,
    tous: &[crate::plugins::bible::LivreConnu],
) -> Vec<Reference> {
    let Some(index) = livre_du_panneau(panneau, tous) else {
        return Vec::new();
    };
    let Some(livre) = tous.get(index) else {
        return Vec::new();
    };
    references_depuis_texte(&livre.osis, &panneau.chapitre, &panneau.versets)
}

/// Pose la citation construite au curseur et referme le panneau.
fn inserer_la_citation(state: &mut State) -> Task<Message> {
    if state
        .plugins
        .bible
        .panneau
        .as_ref()
        .is_some_and(|panneau| panneau.edition_entree.is_some())
        && let Some(panneau) = state.plugins.bible.panneau.take()
    {
        return enregistrer_edition_entree(state, panneau);
    }
    if let Some(panneau) = state.plugins.bible.panneau.as_ref()
        && !panneau.directe.is_empty()
        && panneau.accepte_directe()
    {
        let Some(texte) = panneau.apercu_direct.clone() else {
            return Task::none();
        };
        state.plugins.bible.panneau = None;
        let insertion = state
            .editor
            .insert_avec_curseur(&texte, 0)
            .map(Message::Editor);
        state.rafraichir_statistiques_bibliques();
        state.mots_a_recalculer();
        return Task::batch([insertion, crate::app::palette::redonner_le_clavier(state)]);
    }
    let tous = livres(state.plugins.bible.traduction);
    let vide = {
        let Some(panneau) = state.plugins.bible.panneau.as_mut() else {
            return Task::none();
        };
        let nouvelles = if panneau.saisie_modifiee {
            references_du_panneau(panneau, &tous)
        } else {
            Vec::new()
        };
        for reference in nouvelles {
            if !panneau.references.contains(&reference) {
                panneau.references.push(reference);
            }
        }
        panneau.references.is_empty()
    };
    if vide {
        state.note = Some(crate::app::state::Note::info(
            "Ajoutez au moins une référence avant d'insérer.",
        ));
        return Task::none();
    }

    let Some(panneau) = state.plugins.bible.panneau.take() else {
        return Task::none();
    };

    let normes = &state.reglages.references;
    let mut corps = match panneau.forme {
        Some(forme) => afficher_groupe_forme(&panneau.references, normes, Some(forme)),
        None => afficher_groupe(&panneau.references, normes),
    };
    if !panneau.texte_libre.trim().is_empty() {
        if !corps.is_empty() {
            corps.push_str(normes.separateur_livre.as_str());
        }
        corps.push_str(&crate::langage::references::texte_libre_source(
            &panneau.texte_libre,
        ));
    }
    if let Some(forme) = panneau.forme {
        corps.push_str(match forme {
            FormeLivre::FrancaiseLongue => "|long",
            FormeLivre::FrancaiseCourte => "|court",
            FormeLivre::Osis => "|osis",
            FormeLivre::SansPoint => "|sanspoint",
            FormeLivre::Tob => "|tob",
        });
    }

    let texte = format!("{{{{{corps}}}}}");
    let tache = if let Some(remplacement) = panneau.remplacement.clone() {
        state
            .editor
            .replace_span(remplacement.start, remplacement.end, &texte)
            .map(Message::Editor)
    } else {
        state
            .editor
            .insert_avec_curseur(&texte, 2)
            .map(Message::Editor)
    };
    Task::batch([tache, crate::app::palette::redonner_le_clavier(state)])
}

/// Va à la première balise qui porte la référence cliquée.
fn aller_a_la_reference(state: &mut State, reference: &str) -> Task<Message> {
    let contenu = state.editor.content();
    let Some((debut, fin)) = position_reference(&contenu, reference, &state.reglages.references)
    else {
        state.note = Some(crate::app::state::Note::info(
            "Cette référence n'est plus dans le document.",
        ));
        return Task::none();
    };
    state.editor.editor.request_focus();
    state
        .editor
        .selectionner_plage(debut, fin)
        .map(Message::Editor)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn genese(tous: &[crate::plugins::bible::LivreConnu]) -> usize {
        tous.iter()
            .position(|livre| livre.osis == "Gen")
            .expect("la Genèse")
    }

    #[test]
    fn les_champs_forment_une_reference_sans_cliquer_ajouter() {
        let tous = livres(Traduction::Lsg);
        let mut panneau = BiblePanneau::avec_livres(&tous);
        assert_eq!(
            panneau.choix.options().len(),
            tous.len(),
            "la liste cherchable porte tous les livres"
        );
        panneau.livre = Some(genese(&tous));
        panneau.chapitre = "3".to_string();
        panneau.versets = "16".to_string();

        let references = references_du_panneau(&panneau, &tous);
        assert_eq!(references.len(), 1);
        assert_eq!(references[0].livre, "Gen");
        assert_eq!(references[0].chapitre, 3);
        assert_eq!(references[0].verset_debut, 16);
    }

    #[test]
    fn un_nom_tape_resout_le_livre_meme_sans_selection() {
        let tous = livres(Traduction::Lsg);
        let mut panneau = BiblePanneau::avec_livres(&tous);
        panneau.recherche = "Genèse".to_string();
        panneau.chapitre = "1".to_string();

        let references = references_du_panneau(&panneau, &tous);
        assert_eq!(references.len(), 1);
        assert_eq!(references[0].livre, "Gen");
        assert_eq!(references[0].chapitre, 1);
    }

    #[test]
    fn un_texte_ambigu_ne_designe_aucun_livre() {
        let tous = livres(Traduction::Lsg);
        let mut panneau = BiblePanneau::avec_livres(&tous);
        panneau.recherche = "a".to_string();
        panneau.chapitre = "1".to_string();

        assert!(
            references_du_panneau(&panneau, &tous).is_empty(),
            "un filtre qui laisse plusieurs livres ne doit pas en choisir un"
        );
    }
}
