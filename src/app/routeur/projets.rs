//! La liste des projets : vignettes, étagères, glisser-déposer, suppression.

use crate::app::message::FormatExport;
use crate::app::{Message, State};
use iced::Task;
use std::path::{Path, PathBuf};

/// Les projets dans l'ordre où la bibliothèque les montre : étagères dans
/// leur ordre, puis les projets sans étagère. Les sélections par Maj+clic
/// suivent cet ordre, jamais l'ordre alphabétique des dossiers.
fn ordre_librairie(state: &State) -> Vec<PathBuf> {
    let mut ordre = Vec::new();
    let mut vus = std::collections::HashSet::new();

    for etagere in &state.etageres_ordre {
        for projet in &state.projects {
            if state.etageres.get(&projet.name) == Some(etagere) && vus.insert(projet.dir.clone()) {
                ordre.push(projet.dir.clone());
            }
        }
    }
    for projet in &state.projects {
        if vus.insert(projet.dir.clone()) {
            ordre.push(projet.dir.clone());
        }
    }

    ordre
}

/// Les dossiers sélectionnés, dans l'ordre de la bibliothèque.
fn selection_dossiers(state: &State) -> Vec<PathBuf> {
    ordre_librairie(state)
        .into_iter()
        .filter(|dir| state.selection_projets.contains(dir))
        .collect()
}

/// La plage entre deux documents, dans l'ordre de la bibliothèque — le
/// geste de Maj+clic. Si l'un des deux manque, la cible est seule.
fn plage_selection(ordre: &[PathBuf], ancre: &Path, cible: &Path) -> Vec<PathBuf> {
    let Some(debut) = ordre.iter().position(|chemin| chemin == ancre) else {
        return vec![cible.to_path_buf()];
    };
    let Some(fin) = ordre.iter().position(|chemin| chemin == cible) else {
        return vec![cible.to_path_buf()];
    };
    let (debut, fin) = (debut.min(fin), debut.max(fin));
    ordre[debut..=fin].to_vec()
}

/// Une destination qui n'écrase jamais un fichier existant.
fn chemin_libre(dossier: &Path, nom: &str, extension: &str) -> PathBuf {
    let mut numero = 1;
    loop {
        let fichier = if numero == 1 {
            format!("{nom}.{extension}")
        } else {
            format!("{nom}-{numero}.{extension}")
        };
        let chemin = dossier.join(fichier);
        if !chemin.exists() {
            return chemin;
        }
        numero += 1;
    }
}

fn source_du_projet(dir: &Path) -> Result<String, String> {
    if let Ok(source) = std::fs::read_to_string(dir.join("document.tw")) {
        return Ok(source);
    }
    std::fs::read_to_string(dir.join("main.typ"))
        .map_err(|erreur| format!("La source du projet ne se lit pas : {erreur}"))
}

/// Exporte un projet en PDF en passant par le pipeline complet et les métadonnées.
fn exporter_pdf_projet(dir: &Path) -> Result<Vec<u8>, String> {
    let entrees = crate::project::metadonnees::Metadonnees::charger(dir).entrees();
    let principal = std::fs::read_to_string(dir.join("main.typ")).unwrap_or_default();
    let document_tw = dir.join("document.tw");

    let octets = if document_tw.is_file() {
        let source = std::fs::read_to_string(&document_tw)
            .map_err(|erreur| format!("La source du projet ne se lit pas : {erreur}"))?;
        let projet = crate::project::load(dir);
        let assemblage = crate::project::assembly_without_chapters(&projet, &principal);
        let (entree, overrides, _) =
            crate::langage::pipeline::compilation_unit_avec_diagnostics_explicite(
                dir,
                &assemblage,
                &source,
            );
        crate::typst::render::render_pdf_avec_entrees(dir, &entree, &overrides, &entrees).or_else(
            || {
                let genere = crate::langage::generer::generer(&crate::langage::parse(&source));
                crate::typst::render::render_pdf_avec_entrees(dir, &genere, &[], &entrees)
            },
        )
    } else {
        crate::typst::render::render_pdf_avec_entrees(dir, &principal, &[], &entrees)
    };

    octets.ok_or_else(|| "la compilation a échoué".to_string())
}

/// Exporte les projets sélectionnés dans un dossier, un fichier par projet.
/// Un échec n'arrête pas les autres : le compte rendu nomme les deux.
fn exporter_selection(
    dossiers: &[PathBuf],
    destination: &Path,
    format: FormatExport,
) -> Result<String, String> {
    let mut ecrits = 0;
    let mut erreurs = Vec::new();

    for dir in dossiers {
        let nom = dir
            .file_name()
            .map(|nom| nom.to_string_lossy().to_string())
            .unwrap_or_else(|| "projet".to_string());

        let resultat = match format {
            FormatExport::Pdf => exporter_pdf_projet(dir).and_then(|bytes| {
                let chemin = chemin_libre(destination, &nom, "pdf");
                crate::services::stockage::ecrire_atomique_octets(&chemin, &bytes)
                    .map(|_| ())
                    .map_err(|erreur| format!("écriture du PDF : {erreur}"))
            }),
            FormatExport::Tw => crate::project::portable::exporter_tw(dir).and_then(|texte| {
                let chemin = chemin_libre(destination, &nom, "tw");
                crate::services::stockage::ecrire_atomique(&chemin, &texte)
                    .map(|_| ())
                    .map_err(|erreur| format!("écriture du .tw : {erreur}"))
            }),
            FormatExport::Markdown => source_du_projet(dir).and_then(|source| {
                let chemin = chemin_libre(destination, &nom, "md");
                let texte = crate::langage::export::vers_markdown(&source);
                crate::services::stockage::ecrire_atomique(&chemin, &texte)
                    .map(|_| ())
                    .map_err(|erreur| format!("écriture du Markdown : {erreur}"))
            }),
            FormatExport::MarkdownStandard => source_du_projet(dir).and_then(|source| {
                // Un nom distinct de celui du Markdown canonique : les deux
                // peuvent sortir du même projet sans se confondre.
                let chemin = chemin_libre(destination, &format!("{nom}-standard"), "md");
                let texte = crate::langage::export::vers_markdown_standard(&source);
                crate::services::stockage::ecrire_atomique(&chemin, &texte)
                    .map(|_| ())
                    .map_err(|erreur| format!("écriture du Markdown standard : {erreur}"))
            }),
            FormatExport::Docx => source_du_projet(dir).and_then(|source| {
                let chemin = chemin_libre(destination, &nom, "docx");
                crate::langage::export::vers_docx_projet(&source, Some(dir), &chemin)
            }),
        };

        match resultat {
            Ok(()) => ecrits += 1,
            Err(erreur) => erreurs.push(format!("{nom} : {erreur}")),
        }
    }

    if erreurs.is_empty() {
        Ok(format!(
            "{ecrits} document(s) exporté(s) dans {}.",
            destination.display()
        ))
    } else {
        Err(format!(
            "{ecrits} document(s) exporté(s) ; échec(s) : {}.",
            erreurs.join(" ; ")
        ))
    }
}

/// Fusionne des couvertures arrivées dans `state.vignettes`, sans jeter
/// celles d'un projet qui n'a pas encore de cache : la bibliothèque garde
/// l'ancienne image jusqu'à la nouvelle, jamais un cadre vide entre les deux.
fn fusionner_vignettes(state: &mut State, vignettes: Vec<(String, Vec<u8>, u32, u32)>) {
    state
        .vignettes
        .retain(|(nom, ..)| state.projects.iter().any(|projet| projet.name == *nom));

    for (nom, pixels, largeur, hauteur) in vignettes {
        // L'empreinte se calcule ici, une fois, sur le tampon neuf. La vue la
        // lit ensuite : hacher ces pixels à chaque message coûtait des
        // centaines de kilooctets par image et faisait ramer le panneau.
        let empreinte = empreinte_de_couverture(&pixels, largeur, hauteur);

        if let Some(entree) = state.vignettes.iter_mut().find(|(cle, ..)| *cle == nom) {
            *entree = (nom.clone(), pixels, largeur, hauteur);
        } else {
            state
                .vignettes
                .push((nom.clone(), pixels, largeur, hauteur));
        }

        state.vignettes_empreintes.insert(nom, empreinte);
    }

    state
        .vignettes_empreintes
        .retain(|nom, _| state.vignettes.iter().any(|(cle, ..)| cle == nom));
}

/// L'empreinte d'une couverture : le tampon, ses dimensions, une fois.
fn empreinte_de_couverture(pixels: &[u8], largeur: u32, hauteur: u32) -> u64 {
    use std::hash::{Hash, Hasher};

    let mut empreinte = std::collections::hash_map::DefaultHasher::new();
    pixels.hash(&mut empreinte);
    largeur.hash(&mut empreinte);
    hauteur.hash(&mut empreinte);
    empreinte.finish()
}

/// Traite les messages de ce domaine. La porte d'activation et la garde
/// du verrou sont appliquées par `update_interne` avant l'appel.
pub fn traiter(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::ProjetsVue => {
            // La bibliothèque et les paramètres sont deux pages de même
            // rang : ouvrir l'une referme l'autre.
            if state.parametres_vue {
                state.parametres_vue = false;
            }
            state.projets_vue = !state.projets_vue;

            if state.projets_vue {
                state.projects = crate::project::list_projects();
                state.etageres = crate::project::etageres();
                state.etageres_ordre = crate::project::etageres_ordonnees();
                let dirs: Vec<std::path::PathBuf> = state
                    .projects
                    .iter()
                    .map(|projet| projet.dir.clone())
                    .collect();

                // **Tout de suite** : la couverture choisie ou la
                // première page déjà rendue. Aucune compilation ne retarde
                // l'ouverture de la bibliothèque.
                let mut immediates = crate::project::vignettes_immediates(&dirs);
                // Si le projet ouvert a déjà un PDF compilé en mémoire, on
                // met sa miniature à jour directement sans le recompiler.
                if let Some(pdf) = state.render.lecteur.as_deref()
                    && let Some(vignette) =
                        crate::project::vignette_depuis_pdf(&state.project.dir, pdf)
                {
                    immediates.retain(|(nom, ..)| nom != &vignette.0);
                    immediates.push(vignette);
                }
                fusionner_vignettes(state, immediates);

                // Le projet qu'on est en train d'écrire n'est pas recompilé
                // si sa couverture est déjà disponible ; s'il n'en a aucune
                // (ni personnalisée, ni en cache, ni depuis le lecteur actif),
                // on l'inclut tout de même dans le rafraîchissement.
                let projet_ouvert_a_vignette = state
                    .vignettes
                    .iter()
                    .any(|(nom, ..)| nom == &state.project.name);
                let a_rafraichir: Vec<std::path::PathBuf> = dirs
                    .into_iter()
                    .filter(|dir| dir != &state.project.dir || !projet_ouvert_a_vignette)
                    .collect();
                let generation = state.vignettes_generation.clone();
                let depart = generation
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                    .wrapping_add(1);

                // Ensuite seulement, les premières pages changées se
                // rendent en arrière-plan, et la boucle s'arrête si la
                // bibliothèque est quittée.
                return Task::perform(
                    async move {
                        crate::project::vignettes_a_rafraichir_avec_annulation(
                            &a_rafraichir,
                            Some((generation.as_ref(), depart)),
                        )
                    },
                    Message::VignettesRafraichies,
                );
            }

            // Quitter la bibliothèque efface la sélection : elle ne
            // survivra pas à un geste d'écriture.
            state
                .vignettes_generation
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            state.selection_projets.clear();
            state.dernier_projet_selectionne = None;
            state.annuler_drag_projet();
            state.bibliotheque_renommage_etagere = None;
            state.bibliotheque_survol_carte = None;

            Task::none()
        }

        Message::VignettesRafraichies(vignettes) => {
            if state.projets_vue {
                fusionner_vignettes(state, vignettes);
            }
            Task::none()
        }

        Message::ProjetCliquer(dir) => {
            if state.controle_tenu {
                if !state.selection_projets.remove(&dir) {
                    state.selection_projets.insert(dir.clone());
                }
                state.dernier_projet_selectionne = Some(dir);
                return Task::none();
            }

            if state.maj_tenu {
                let ordre = ordre_librairie(state);
                let ancre = state.dernier_projet_selectionne.clone();
                state.selection_projets.clear();
                if let Some(ancre) = ancre {
                    state
                        .selection_projets
                        .extend(plage_selection(&ordre, &ancre, &dir));
                } else {
                    state.selection_projets.insert(dir.clone());
                }
                state.dernier_projet_selectionne = Some(dir);
                return Task::none();
            }

            state.selection_projets.clear();
            state.dernier_projet_selectionne = None;
            state.annuler_drag_projet();
            crate::app::update(state, Message::OpenProject(dir))
        }

        Message::SelectionVider => {
            state.selection_projets.clear();
            state.dernier_projet_selectionne = None;
            Task::none()
        }

        Message::BibliothequeSelectionBasculer(dir) => {
            if !state.selection_projets.remove(&dir) {
                state.selection_projets.insert(dir.clone());
            }
            state.dernier_projet_selectionne = Some(dir);
            Task::none()
        }

        Message::BibliothequeToutSelectionner => {
            let filtre = state.bibliotheque_filtre.as_deref();
            let recherche = state.bibliotheque_recherche.trim().to_lowercase();
            let visibles: Vec<PathBuf> = ordre_librairie(state)
                .into_iter()
                .filter(|dir| {
                    let Some(projet) = state.projects.iter().find(|p| p.dir == *dir) else {
                        return false;
                    };
                    let etagere = state
                        .etageres
                        .get(&projet.name)
                        .map(|s| s.trim())
                        .unwrap_or("");
                    if let Some(cible) = filtre
                        && etagere != cible
                    {
                        return false;
                    }
                    if !recherche.is_empty() {
                        let nom_ok = projet.name.to_lowercase().contains(&recherche);
                        let etagere_ok = etagere.to_lowercase().contains(&recherche);
                        if !nom_ok && !etagere_ok {
                            return false;
                        }
                    }
                    true
                })
                .collect();
            state.selection_projets.extend(visibles);
            Task::none()
        }

        Message::SelectionEtagere(etagere) => {
            let dossiers = selection_dossiers(state);
            if dossiers.is_empty() {
                return Task::none();
            }
            let cible = if etagere == "Sans étagère" {
                ""
            } else {
                etagere.trim()
            };
            let mut deplaces = 0usize;
            let mut erreurs = Vec::new();
            for dir in &dossiers {
                let Some(projet) = state.projects.iter().find(|p| p.dir == *dir) else {
                    continue;
                };
                match crate::project::definir_etagere(&projet.name, cible) {
                    Ok(()) => deplaces += 1,
                    Err(err) => erreurs.push(err),
                }
            }
            state.etageres = crate::project::etageres();
            state.etageres_ordre = crate::project::etageres_ordonnees();
            if erreurs.is_empty() {
                let dest = if cible.is_empty() {
                    "Sans étagère"
                } else {
                    cible
                };
                state.note = Some(crate::app::state::Note::info(format!(
                    "{deplaces} document(s) rangé(s) dans « {dest} »."
                )));
            } else {
                state.note = Some(crate::app::state::Note::erreur(erreurs.join(" ; ")));
            }
            Task::none()
        }

        Message::BibliothequeFiltre(filtre) => {
            state.bibliotheque_filtre = filtre;
            state.bibliotheque_renommage_etagere = None;
            Task::none()
        }

        Message::BibliothequeRecherche(valeur) => {
            state.bibliotheque_recherche = valeur;
            Task::none()
        }

        Message::BibliothequeTri(tri) => {
            state.bibliotheque_tri = tri;
            Task::none()
        }

        Message::BibliothequeAffichage(affichage) => {
            state.bibliotheque_affichage = affichage;
            Task::none()
        }

        Message::BibliothequeDragAnnuler => {
            state.annuler_drag_projet();
            Task::none()
        }

        Message::BibliothequeEtagereCreationOuvrir(ouvert) => {
            state.bibliotheque_creation_etagere = ouvert;
            if !ouvert {
                state.etagere_brouillon.clear();
            }
            Task::none()
        }

        Message::SurvolCarteBibliotheque(dir) => {
            state.bibliotheque_survol_carte = dir;
            Task::none()
        }

        Message::EtagereCreer => {
            let nom = state.etagere_brouillon.trim().to_string();
            match crate::project::creer_etagere(&nom) {
                Ok(()) => {
                    state.etageres_ordre = crate::project::etageres_ordonnees();
                    state.etagere_brouillon.clear();
                    state.bibliotheque_creation_etagere = false;
                    state.note = Some(crate::app::state::Note::info(format!(
                        "L'étagère « {nom} » est créée."
                    )));
                }
                Err(probleme) => {
                    state.note = Some(crate::app::state::Note::erreur(probleme));
                }
            }
            Task::none()
        }

        Message::EtagereMonter(nom) => {
            match crate::project::deplacer_etagere(&nom, true) {
                Ok(()) => state.etageres_ordre = crate::project::etageres_ordonnees(),
                Err(probleme) => {
                    state.note = Some(crate::app::state::Note::erreur(probleme));
                }
            }
            Task::none()
        }

        Message::EtagereDescendre(nom) => {
            match crate::project::deplacer_etagere(&nom, false) {
                Ok(()) => state.etageres_ordre = crate::project::etageres_ordonnees(),
                Err(probleme) => {
                    state.note = Some(crate::app::state::Note::erreur(probleme));
                }
            }
            Task::none()
        }

        Message::EtagereSupprimer(nom) => {
            if !state.geste_confirme {
                state.confirmation = Some(crate::app::state::Confirmation {
                    question: format!(
                        "Supprimer l'étagère « {nom} » ? Ses projets seront conservés dans « Sans étagère »."
                    ),
                    action: Message::EtagereSupprimer(nom),
                });
                return Task::none();
            }
            state.geste_confirme = false;
            match crate::project::supprimer_etagere(&nom) {
                Ok(()) => {
                    state.etageres = crate::project::etageres();
                    state.etageres_ordre = crate::project::etageres_ordonnees();
                    if state.bibliotheque_filtre.as_deref() == Some(nom.as_str()) {
                        state.bibliotheque_filtre = None;
                    }
                    state.note = Some(crate::app::state::Note::info(format!(
                        "L'étagère « {nom} » a été retirée."
                    )));
                }
                Err(probleme) => {
                    state.note = Some(crate::app::state::Note::erreur(probleme));
                }
            }
            Task::none()
        }

        Message::EtagereRenommerDebut(nom) => {
            state.bibliotheque_renommage_etagere = Some((nom.clone(), nom));
            Task::none()
        }

        Message::EtagereRenommerChamp(valeur) => {
            if let Some((_, brouillon)) = state.bibliotheque_renommage_etagere.as_mut() {
                *brouillon = valeur;
            }
            Task::none()
        }

        Message::EtagereRenommerValider => {
            let Some((ancien, brouillon)) = state.bibliotheque_renommage_etagere.take() else {
                return Task::none();
            };
            let nouveau = brouillon.trim().to_string();
            if nouveau.is_empty() || nouveau == ancien {
                return Task::none();
            }
            match crate::project::renommer_etagere(&ancien, &nouveau) {
                Ok(()) => {
                    state.etageres = crate::project::etageres();
                    state.etageres_ordre = crate::project::etageres_ordonnees();
                    if state.bibliotheque_filtre.as_deref() == Some(ancien.as_str()) {
                        state.bibliotheque_filtre = Some(nouveau.clone());
                    }
                    state.note = Some(crate::app::state::Note::info(format!(
                        "L'étagère « {ancien} » s'appelle désormais « {nouveau} »."
                    )));
                }
                Err(probleme) => {
                    state.bibliotheque_renommage_etagere = Some((ancien, brouillon));
                    state.note = Some(crate::app::state::Note::erreur(probleme));
                }
            }
            Task::none()
        }

        Message::EtagereRenommerAnnuler => {
            state.bibliotheque_renommage_etagere = None;
            Task::none()
        }

        Message::SelectionNormes => {
            let cibles = selection_dossiers(state);
            if cibles.is_empty() {
                state.note = Some(crate::app::state::Note::info(
                    "Sélectionnez au moins un document.".to_string(),
                ));
                return Task::none();
            }
            let norme = crate::project::norme_du_document_ou_correspondante(
                &cibles[0],
                &crate::mise_en_page::charger(&cibles[0]),
            );
            let norme = if norme.is_empty() {
                crate::project::noms_de_normes()
                    .into_iter()
                    .next()
                    .unwrap_or_default()
            } else {
                norme
            };
            state.normes_lot = Some(crate::app::state::NormesLot {
                cibles,
                norme,
                accrocher: true,
            });
            Task::none()
        }

        Message::NormesLotChoisir(norme) => {
            if let Some(lot) = state.normes_lot.as_mut() {
                lot.norme = norme;
            }
            Task::none()
        }

        Message::NormesLotAccrocher(accrocher) => {
            if let Some(lot) = state.normes_lot.as_mut() {
                lot.accrocher = accrocher;
            }
            Task::none()
        }

        Message::NormesLotFermer => {
            state.normes_lot = None;
            state.editor.editor.request_focus();
            Task::none()
        }

        Message::NormesLotAppliquer => {
            let Some(lot) = state.normes_lot.take() else {
                return Task::none();
            };
            let Some(reglages) = crate::project::norme(&lot.norme) else {
                state.note = Some(crate::app::state::Note::erreur(
                    "Choisissez une norme avant d'appliquer.".to_string(),
                ));
                state.normes_lot = Some(lot);
                return Task::none();
            };

            let mut appliquees = 0;
            let mut erreurs = Vec::new();
            let mut relancer_le_rendu = false;
            for dir in &lot.cibles {
                let temporaire = if state.projet_verrouille(dir) {
                    None
                } else {
                    match crate::project::Verrou::prendre(dir) {
                        Ok(verrou) => Some(verrou),
                        Err(probleme) => {
                            erreurs.push(format!(
                                "{} : {probleme}",
                                dir.file_name().unwrap_or_default().to_string_lossy()
                            ));
                            continue;
                        }
                    }
                };

                match crate::mise_en_page::appliquer(dir, &reglages, lot.accrocher) {
                    Ok(_) => {
                        if let Err(probleme) =
                            crate::project::associer_norme_au_document(dir, &lot.norme)
                        {
                            erreurs.push(format!(
                                "{} : {probleme}",
                                dir.file_name().unwrap_or_default().to_string_lossy()
                            ));
                        }
                        appliquees += 1;
                        if *dir == state.project.dir {
                            state.reglages = reglages.clone();
                            state.norme_document = lot.norme.clone();
                            relancer_le_rendu = true;
                        }
                    }
                    Err(probleme) => erreurs.push(format!(
                        "{} : {probleme}",
                        dir.file_name().unwrap_or_default().to_string_lossy()
                    )),
                }
                drop(temporaire);
            }

            if erreurs.is_empty() {
                state.note = Some(crate::app::state::Note::info(format!(
                    "Normes « {} » appliquées à {appliquees} document(s).",
                    lot.norme
                )));
            } else {
                state.note = Some(crate::app::state::Note::erreur(format!(
                    "{appliquees} document(s) mis à jour ; échec(s) : {}.",
                    erreurs.join(" ; ")
                )));
            }

            if relancer_le_rendu {
                crate::app::relancer_compilation(state)
            } else {
                Task::none()
            }
        }

        Message::SelectionExporter(format) => {
            let dossiers = selection_dossiers(state);
            if dossiers.is_empty() {
                state.note = Some(crate::app::state::Note::info(
                    "Sélectionnez au moins un document.".to_string(),
                ));
                return Task::none();
            }

            Task::future(async move {
                let Some(destination) = rfd::AsyncFileDialog::new()
                    .set_title("Choisir le dossier d'export")
                    .pick_folder()
                    .await
                else {
                    return Message::SelectionExportee(Ok("Export annulé".to_string()));
                };
                let dossier_dest = destination.path().to_path_buf();
                let resultat =
                    smol::unblock(move || exporter_selection(&dossiers, &dossier_dest, format))
                        .await;
                Message::SelectionExportee(resultat)
            })
        }

        Message::SelectionExportee(resultat) => {
            state.note = Some(match resultat {
                Ok(message) => crate::app::state::Note::info(message),
                Err(probleme) => crate::app::state::Note::erreur(probleme),
            });
            Task::none()
        }

        // La miniature d'un projet : le sélecteur natif lit le JPG ou le
        // PNG, le recadre au format A4 et le pose dans le projet.
        Message::MiniatureChoisir(dir) => Task::future(async move {
            let Some(fichier) = rfd::AsyncFileDialog::new()
                .set_title("Choisir une miniature")
                .add_filter("Images", &["png", "jpg", "jpeg"])
                .pick_file()
                .await
            else {
                return Message::MiniaturePrete(dir, Ok(None));
            };

            let chemin = fichier.path().to_path_buf();
            let resultat = smol::unblock(move || {
                std::fs::read(&chemin)
                    .map_err(|erreur| format!("Cette image ne peut pas être lue : {erreur}."))
                    .and_then(|octets| crate::project::preparer_couverture(&octets))
                    .map(Some)
            })
            .await;

            Message::MiniaturePrete(dir, resultat)
        }),

        Message::MiniaturePrete(dir, resultat) => {
            let couverture = match resultat {
                Ok(Some(couverture)) => couverture,
                Ok(None) => return Task::none(),
                Err(probleme) => {
                    state.note = Some(crate::app::state::Note::erreur(probleme));
                    return Task::none();
                }
            };

            if !state.projects.iter().any(|projet| projet.dir == dir) {
                state.note = Some(crate::app::state::Note::erreur(
                    "Ce projet n'est plus dans la bibliothèque.".to_string(),
                ));
                return Task::none();
            }

            // L'écriture d'une couverture appartient au projet : si une
            // autre instance le tient, on ne l'écrase pas. Quand ce n'est
            // pas le projet courant, un verrou court suffit.
            let temporaire = if state.projet_verrouille(&dir) {
                None
            } else {
                match crate::project::Verrou::prendre(&dir) {
                    Ok(verrou) => Some(verrou),
                    Err(probleme) => {
                        state.note = Some(crate::app::state::Note::erreur(probleme));
                        return Task::none();
                    }
                }
            };

            let ecriture = crate::project::ecrire_couverture(&dir, &couverture.png);
            drop(temporaire);

            match ecriture {
                Ok(()) => {
                    let nom = state
                        .projects
                        .iter()
                        .find(|projet| projet.dir == dir)
                        .map(|projet| projet.name.clone())
                        .unwrap_or_else(|| {
                            dir.file_name()
                                .map(|nom| nom.to_string_lossy().to_string())
                                .unwrap_or_default()
                        });
                    fusionner_vignettes(
                        state,
                        vec![(
                            nom,
                            couverture.pixels,
                            couverture.largeur,
                            couverture.hauteur,
                        )],
                    );
                    state.note = Some(crate::app::state::Note::info(
                        "La miniature du projet est mise à jour.".to_string(),
                    ));
                }
                Err(probleme) => {
                    state.note = Some(crate::app::state::Note::erreur(probleme));
                }
            }

            Task::none()
        }

        // Le glisser-déposer : prendre un projet, survoler une étagère,
        // poser. Un clic court (< 6 px) ouvre le projet ou étend la sélection.
        Message::DragCommencer(nom) => {
            let dir = state
                .projects
                .iter()
                .find(|projet| projet.name == nom)
                .map(|projet| projet.dir.clone());
            // Ctrl/Maj appartiennent à la sélection, pas au déplacement :
            // un clic de sélection agit tout de suite sans armer de glissement.
            if state.controle_tenu || state.maj_tenu {
                return match dir {
                    Some(dir) => traiter(state, Message::ProjetCliquer(dir)),
                    None => Task::none(),
                };
            }
            state.drag_projet = Some(nom);
            state.drag_projet_dir = dir;
            state.drag_projet_origine = state.layout.cursor;
            state.drag_projet_actif = false;
            state.drag_etagere = None;
            Task::none()
        }

        // Les deux recherches ne se montrent que sur leur icône, et
        // l'étagère se choisit au menu (bug-report 2026-11-03).
        Message::ProjetsRechercheBascule => {
            state.projets_recherche_visible = !state.projets_recherche_visible;
            Task::none()
        }

        Message::ProjetsEtageChoisie(choix) => {
            state.projets_etage = choix;
            Task::none()
        }

        // La liste des projets : étagère courante par défaut, tous sur
        // demande — et la recherche filtre par nom (bug-report-7, 18).
        Message::ProjetsFiltreBascule => {
            state.projets_tous = !state.projets_tous;
            Task::none()
        }

        Message::ProjetsRecherche(valeur) => {
            state.projets_recherche = valeur;
            Task::none()
        }

        Message::DragSurvol(etagere) => {
            if state.drag_projet.is_some() {
                state.drag_etagere = Some(etagere);
            }
            Task::none()
        }

        Message::DragSortir(etagere) => {
            if state.drag_etagere.as_deref() == Some(etagere.as_str()) {
                state.drag_etagere = None;
            }
            Task::none()
        }

        Message::DragPoser(etagere) => {
            // Un clic simple (< 6 px de déplacement) ne doit jamais déclencher
            // un rangement d'étagère à la place de l'ouverture du projet.
            let etait_glisse = state.drag_projet_actif;
            if let Some(projet) = state.drag_projet.take() {
                state.annuler_drag_projet();
                if !etait_glisse {
                    return Task::none();
                }

                match crate::project::definir_etagere(&projet, &etagere) {
                    Ok(()) => {
                        state.etageres = crate::project::etageres();
                        state.etageres_ordre = crate::project::etageres_ordonnees();
                        let destination = if etagere.trim().is_empty() {
                            "Sans étagère"
                        } else {
                            etagere.as_str()
                        };
                        state.note = Some(crate::app::state::Note::info(format!(
                            "« {projet} » rejoint « {destination} »."
                        )));
                    }
                    Err(message) => {
                        state.note = Some(crate::app::state::Note::erreur(message));
                    }
                }
            }

            Task::none()
        }

        Message::EtagereBrouillon(valeur) => {
            state.etagere_brouillon = valeur;
            Task::none()
        }

        Message::EtagereDefinir(projet, etagere) => {
            match crate::project::definir_etagere(&projet, &etagere) {
                Ok(()) => {
                    state.etageres = crate::project::etageres();
                    state.etageres_ordre = crate::project::etageres_ordonnees();
                    state.note = Some(crate::app::state::Note::info(format!(
                        "« {projet} » rejoint « {etagere} »."
                    )));
                }
                Err(message) => {
                    state.note = Some(crate::app::state::Note::erreur(message));
                }
            }

            Task::none()
        }

        Message::ProjetDupliquer(dir) => {
            if state.project.dir == dir && state.verrou.is_some() && state.editor.is_modified() {
                let _ = state.sauvegarder_avant_deplacer(&dir);
            }
            match crate::project::dupliquer_projet(&dir) {
                Ok(copie) => {
                    state.projects = crate::project::list_projects();
                    let nom = copie
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "copie".to_string());
                    state.note = Some(crate::app::state::Note::info(format!(
                        "Projet dupliqué sous « {nom} »."
                    )));
                }
                Err(probleme) => {
                    state.note = Some(crate::app::state::Note::erreur(probleme));
                }
            }
            Task::none()
        }

        // La suppression d'un projet, et la bascule vers un autre.
        Message::ProjetSupprimer(dir) => {
            if !state.geste_confirme {
                state.confirmation = Some(crate::app::state::Confirmation {
                    question: "Supprimer ce projet ? Il part à la corbeille.".to_string(),
                    action: Message::ProjetSupprimer(dir),
                });

                return Task::none();
            }

            state.geste_confirme = false;

            // La carte peut viser un projet autre que la vue courante. Un
            // verrou propre à cette cible reste tenu jusqu'au déplacement.
            let deja_verrouille = state.espace.verrous.contains_key(&dir)
                || (state.project.dir == dir && state.verrou.is_some());
            let mut temporaire = if deja_verrouille {
                None
            } else {
                match crate::project::Verrou::prendre(&dir) {
                    Ok(verrou) => Some(verrou),
                    Err(probleme) => {
                        state.note = Some(crate::app::state::Note::erreur(format!(
                            "Suppression refusée : {probleme}"
                        )));
                        return Task::none();
                    }
                }
            };

            if let Err(probleme) = state.sauvegarder_avant_deplacer(&dir) {
                state.note = Some(crate::app::state::Note::erreur(format!(
                    "Suppression annulée : {probleme}. Corrigez la sauvegarde et réessayez."
                )));
                return Task::none();
            }

            if let Err(probleme) = state.preparer_suppression_projet(&dir) {
                state.note = Some(crate::app::state::Note::erreur(format!(
                    "Suppression annulée : {probleme}. Le projet reste en place."
                )));
                return Task::none();
            }

            match crate::project::supprimer(&dir) {
                Ok(corbeille) => {
                    if let Some(mut verrou) = temporaire.take() {
                        verrou.suivre_deplacement(&corbeille);
                    }
                    if let Some(mut verrou) = state.espace.verrous.remove(&dir) {
                        verrou.suivre_deplacement(&corbeille);
                    }
                    if state.project.dir == dir
                        && let Some(mut verrou) = state.verrou.take()
                    {
                        verrou.suivre_deplacement(&corbeille);
                    }
                    state.note = Some(crate::app::state::Note::info(format!(
                        "Le projet part à la corbeille : {}",
                        corbeille.display()
                    )));

                    state.projects.retain(|projet| projet.dir != dir);
                    state.selection_projets.remove(&dir);
                    if state.dernier_projet_selectionne.as_ref() == Some(&dir) {
                        state.dernier_projet_selectionne = None;
                    }
                    state.retirer_projet_supprime(&dir);
                    Task::none()
                }
                Err(probleme) => {
                    state.note = Some(crate::app::state::Note::erreur(probleme));
                    Task::none()
                }
            }
        }

        _ => Task::none(),
    }
}

#[cfg(test)]
mod tests {
    use super::{chemin_libre, exporter_selection, plage_selection};
    use crate::app::message::FormatExport;
    use std::path::PathBuf;

    fn chemin(nom: &str) -> PathBuf {
        PathBuf::from(format!("/bibliotheque/{nom}"))
    }

    /// L'export en série du Markdown standard traduit les notes, et son nom
    /// ne se confond pas avec celui du Markdown canonique.
    #[test]
    fn l_export_en_serie_markdown_standard_traduit_les_notes() {
        let racine = std::env::temp_dir().join(format!("tw-serie-md-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&racine);

        let projet = racine.join("these");
        std::fs::create_dir_all(&projet).expect("projet");
        std::fs::write(projet.join("document.tw"), "Un texte^[la note].\n").expect("source");

        let destination = racine.join("sortie");
        std::fs::create_dir_all(&destination).expect("destination");

        let compte = exporter_selection(
            std::slice::from_ref(&projet),
            &destination,
            FormatExport::MarkdownStandard,
        )
        .expect("export");
        assert!(compte.contains("1 document"), "{compte}");

        let standard = std::fs::read_to_string(destination.join("these-standard.md"))
            .expect("markdown standard");
        assert!(standard.contains("Un texte[^1]."), "{standard}");
        assert!(standard.contains("[^1]: la note"), "{standard}");

        // Le canonique et le standard cohabitent : deux noms distincts.
        exporter_selection(
            std::slice::from_ref(&projet),
            &destination,
            FormatExport::Markdown,
        )
        .expect("markdown canonique");
        assert!(destination.join("these.md").exists());
        assert!(destination.join("these-standard.md").exists());

        // Un second export standard ne remplace pas le premier.
        exporter_selection(
            std::slice::from_ref(&projet),
            &destination,
            FormatExport::MarkdownStandard,
        )
        .expect("second export");
        assert!(
            destination.join("these-standard-2.md").exists(),
            "un fichier existant n'est jamais écrasé"
        );

        let _ = std::fs::remove_dir_all(&racine);
    }

    /// Maj+clic prend la plage dans l'ordre de la bibliothèque, pas dans
    /// l'ordre des dossiers ni dans celui de la sélection.
    #[test]
    fn maj_clic_prend_la_plage_dans_l_ordre_affiche() {
        let ordre = vec![
            chemin("un"),
            chemin("deux"),
            chemin("trois"),
            chemin("quatre"),
        ];

        let plage = plage_selection(&ordre, &chemin("deux"), &chemin("quatre"));
        assert_eq!(
            plage,
            vec![chemin("deux"), chemin("trois"), chemin("quatre")]
        );

        let retour = plage_selection(&ordre, &chemin("quatre"), &chemin("deux"));
        assert_eq!(retour, plage, "la plage se lit dans les deux sens");
    }

    #[test]
    fn une_ancre_disparue_ne_selectionne_que_la_cible() {
        let ordre = vec![chemin("un"), chemin("deux")];
        assert_eq!(
            plage_selection(&ordre, &chemin("absent"), &chemin("deux")),
            vec![chemin("deux")]
        );
    }

    #[test]
    fn un_export_necrase_jamais_un_fichier_existant() {
        let dossier =
            std::env::temp_dir().join(format!("tw-export-selection-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dossier);
        std::fs::create_dir_all(&dossier).expect("dossier");

        std::fs::write(dossier.join("projet.pdf"), b"deja la").expect("fichier");
        assert_eq!(
            chemin_libre(&dossier, "projet", "pdf"),
            dossier.join("projet-2.pdf")
        );

        let _ = std::fs::remove_dir_all(&dossier);
    }

    /// Chaque projet sélectionné produit son fichier, et deux projets ne se
    /// marchent pas dessus : le nom du dossier les distingue.
    #[test]
    fn une_selection_exporte_un_fichier_par_document() {
        let racine = std::env::temp_dir().join(format!("tw-export-lot-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&racine);
        let premier = racine.join("premier");
        let second = racine.join("second");
        let destination = racine.join("sortie");
        for dir in [&premier, &second] {
            std::fs::create_dir_all(dir).expect("projet");
            std::fs::write(dir.join("main.typ"), "= Un titre\n\nDu texte.\n").expect("main");
            std::fs::write(dir.join("document.tw"), "# Un titre\n\nDu texte.\n").expect("document");
        }
        std::fs::create_dir_all(&destination).expect("sortie");

        let compte = super::exporter_selection(
            &[premier.clone(), second.clone()],
            &destination,
            super::FormatExport::Markdown,
        )
        .expect("export");
        assert!(compte.contains("2 document"), "compte rendu : {compte}");
        assert!(destination.join("premier.md").is_file());
        assert!(destination.join("second.md").is_file());

        let _ = std::fs::remove_dir_all(&racine);
    }

    /// L'empreinte d'une couverture dépend de son contenu, jamais de
    /// l'allocation : deux tampons identiques se reconnaissent, un tampon
    /// retouché se distingue.
    #[test]
    fn l_empreinte_d_une_couverture_suit_son_contenu() {
        let premier = vec![0u8; 400];
        let jumeau = premier.clone();
        let mut retouche = premier.clone();
        retouche[200] = 255;

        assert_eq!(
            super::empreinte_de_couverture(&premier, 10, 10),
            super::empreinte_de_couverture(&jumeau, 10, 10),
            "le même contenu donne la même empreinte"
        );
        assert_ne!(
            super::empreinte_de_couverture(&premier, 10, 10),
            super::empreinte_de_couverture(&retouche, 10, 10),
            "un pixel changé change l'empreinte"
        );
    }
}
