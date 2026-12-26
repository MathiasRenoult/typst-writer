//! Le rendu : la compilation, l'export PDF, la rasterisation,
//! la surface de prévisualisation (zoom, séparateur, fenêtre).
//!
//! Ses bras vivaient dans le conducteur (feuille de route, phase 1,
//! cartographie, geste 3) ; ils sont réunis par famille.

use super::Message;
use super::State;
use crate::app::state::PreviewPosition;
use crate::app::state::Splitter;
use iced::Task;

use iced::widget::image::Handle;

pub(super) fn update(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::RenduInitialiser => super::assurer_rendu_a_jour(state, false),
        Message::RenderTick => {
            // Le survol d'une référence devient une bulle après un court
            // repos, uniquement tant que Ctrl est maintenu.
            if !state.controle_tenu {
                state.plugins.bible.survol = None;
                state.plugins.bible.survol_candidat = None;
            } else if let Some((point, reference, depuis)) =
                state.plugins.bible.survol_candidat.as_ref()
                && depuis.elapsed() >= std::time::Duration::from_millis(450)
            {
                state.plugins.bible.survol = Some((*point, reference.clone()));
                state.plugins.bible.survol_candidat = None;
            }

            // Le geste de zoom est fini : le rendu net part, une seule
            // fois, et non un rendu par cran de molette.
            if state
                .render
                .zoom_depuis
                .is_some_and(|depuis| depuis.elapsed() >= super::DUREE_GESTE_ZOOM)
            {
                state.render.zoom_depuis = None;
                return super::rasterisation::visible(state);
            }

            if let Some(tache) = crate::app::epreuves::driver_zoom(state) {
                return tache;
            }

            // Les épreuves peuvent piloter l'éditeur elles-mêmes : un pas par
            // tic, et elles rendent la main aussitôt.
            if let Some(tache) = crate::app::epreuves::driver(state) {
                return tache;
            }

            if let Some(tache) = crate::app::epreuves::driver_renommage(state) {
                return tache;
            }

            if let Some(tache) = crate::app::epreuves::driver_reglages(state) {
                return tache;
            }

            // Chaque fenêtre de rendu visible montre son document — sans jamais
            // bloquer `compile_due` si un autre panneau lance une tâche.
            let mut taches_tick = Vec::new();
            if let Some(tache) = super::rendre_les_fenetres_de_rendu(state) {
                taches_tick.push(tache);
            }

            // Le compte de mots est une donnée de la vue, et la vue n'a pas le
            // droit de modifier l'état : il se calcule donc ici, au rythme des
            // tics, et seulement quand le texte a changé. Le calculer chez elle,
            // c'était cloner le document entier à chaque image — deux fois,
            // puisque la barre d'état et le panneau le demandent chacun.
            if state.render.words_pending
                && state.render.words_depuis.is_none_or(|depuis| {
                    depuis.elapsed()
                        >= std::time::Duration::from_millis(crate::app::state::IDLE_DELAY_MS)
                })
            {
                let content = state.editor.content();

                state.actualiser_le_volume(&content);
                state.render.words_pending = false;
                state.render.words_depuis = None;
            }

            super::rafraichir_orthographe(state);

            let sync = if state.plugins.personnes.images_a_verifier {
                super::routeur::personnes::synchroniser_images_appelees(state)
            } else {
                Task::none()
            };
            taches_tick.push(sync);

            // Sans vue de rendu, il n'y a rien à rasteriser. La compilation
            // d'un gros document ne doit pas être le prix caché de l'écriture :
            // elle reprend quand l'aperçu est demandé — sauf pour le sommaire,
            // dont les titres se lisent dans le texte mais dont les **pages**
            // ne viennent que d'une composition. Panneau ouvert et déplié, il
            // la demande ; `compile_due` la ramène au repos.
            if !super::a_une_vue_de_rendu(state) && !super::le_sommaire_demande_les_pages(state) {
                return Task::batch(taches_tick);
            }

            if state.render.pending
                || (state.mode == crate::app::state::ModeVue::Rendu
                    && state.render.document.is_none()
                    && !state.render.done)
            {
                // Une seule compilation à la fois ; l'initialisation en cours
                // lance elle-même la première compilation sans doublon.
                return Task::batch(taches_tick);
            }

            // L'empreinte couvre l'assemblage et le fichier ouvert : comparer le
            // seul chapitre rendrait l'aperçu sourd à toute frappe, puisque
            // l'assemblage ne change pas quand on écrit dans un chapitre.
            let fingerprint = state.compilation_fingerprint();
            let newlines = state.editor.content().matches('\n').count();

            if state
                .render
                .compile_due(&fingerprint, newlines, std::time::Instant::now())
            {
                state.render.pending = true;
                state.render.compilation_immediate = false;
                taches_tick.push(super::compile_task(state));
            }

            Task::batch(taches_tick)
        }
        Message::RenderDone(outcome) => {
            state.render.pending = false;
            // Une compilation a eu lieu, même si son résultat est refusé
            // ci-dessous : le tic suivant ne doit pas croire qu'aucune
            // compilation n'a jamais été tentée et relancer la boucle à
            // 100 ms. Le texte courant sera recompilé par `compile_due` au
            // repos, sans transformer un document volumineux en bourrage CPU.
            state.render.done = true;
            let relancer = std::mem::take(&mut state.render.compilation_immediate);
            let courante = state.compilation_fingerprint();

            // Un retour périmé (frappe intervenue entre-temps, projet
            // remplacé ou invalidation externe pendant la tâche) ne se fait
            // pas passer pour l'état courant.
            if relancer || outcome.content != courante {
                state.render.source_modifiee = true;
                state.render.derniere_demande = None;
                if relancer {
                    return super::lancer_compilation(state, courante);
                }
                return Task::none();
            }
            state.render.export_tente = false;
            state.render.source_modifiee = false;
            state.render.recompiler = false;
            state.render.derniere_demande = None;
            state.render.seen.clear();
            state.render.changed_at = None;

            state.render.content = outcome.content;
            // Les erreurs du fichier généré parlent du document source :
            // le générateur garde les numéros de ligne (feuille de route,
            // phase 2, point 2.5).
            let source = state.editor.path.clone().unwrap_or_default();
            state.render.errors = outcome
                .errors
                .into_iter()
                .map(|d| d.vers_la_source(&source))
                .collect();
            state.render.warnings = outcome
                .warnings
                .into_iter()
                .map(|d| d.vers_la_source(&source))
                .collect();
            state
                .editor
                .set_diagnostics(&state.render.errors, state.resolved.palette.danger);

            // Un échec ne vide pas l'aperçu : la dernière image bonne
            // reste affichée sous les erreurs, et ses textures gardent
            // leur place jusqu'à ce qu'une nouvelle compilation les
            // remplace. C'était la promesse du double tampon, tenue.
            // Le document compilé rejoint le partage : toute fenêtre qui
            // montre ce texte le montre lui, jamais une copie (bug-report-10).
            state
                .rendus_partages
                .entry(state.render.content.clone())
                .or_default()
                .completant(&crate::app::state::RenduPartage {
                    document: outcome.document.clone(),
                    lecteur: None,
                });

            // Le PDF exporté est la source de l'image ; la couche texte, elle,
            // vient du document compilé. On garde le document cloné pour
            // l'extraire hors du fil d'affichage.
            let document_pour_texte = outcome.document.clone();

            if outcome.document.is_some() {
                state.render.document = outcome.document;
            }

            // Nouveau document : toute image en cache est dorénavant suspecte.
            // On ne les supprime pas pour autant — elles restent affichées
            // (double tampon) — mais elles sont marquées périmées, et seules
            // les pages visibles seront rasterisées à nouveau.
            state.render.revision += 1;
            state
                .render
                .generation
                .store(state.render.revision, std::sync::atomic::Ordering::Relaxed);

            // Les tâches de l'ancienne révision peuvent encore finir, mais
            // chacune porte sa propre clé et ne réserve plus de place pour la
            // nouvelle. Le cache et les pages périmées, eux, sont bornés au
            // nombre de pages actuel.
            state.render.rendering.clear();

            if let Some(document) = state.render.document.as_deref() {
                let total = crate::typst::render::page_count(document);

                state.render.page_cache.retain(|index, _| *index < total);
                state.render.stale.retain(|index| *index < total);
            }

            state.render.outline = super::source_outline(state, outcome.outline);

            // Toutes les pages sont périmées, et pas seulement les visibles :
            // l'image d'une page hors écran appartient elle aussi à la
            // révision précédente, et se retrouverait affichée telle quelle en
            // y revenant. Le coût reste borné, `rasterize_visible` ne rendant
            // que les pages visibles.
            let total = state
                .render
                .document
                .as_deref()
                .map_or(0, crate::typst::render::page_count);

            for index in 0..total {
                state.render.stale.insert(index);
            }
            state.render.qualite_rapide.clear();

            // Rendre les pages visibles, et amener l'aperçu sur le chapitre
            // qu'on écrit s'il vient de changer. Quand un PDF neuf est en
            // préparation, rasteriser l'ancien serait du travail perdu : on
            // attend son arrivée, qui relancera la rasterisation.
            //
            // Hors de la vue de rendu, rien de tout cela n'est visible : ni
            // extraction de texte, ni rasterisation, ni défilement d'aperçu.
            // Une compilation de projet peut ainsi rester une compilation,
            // même si le document compilé fait des centaines de pages.
            let rendu_actif = state.mode == crate::app::state::ModeVue::Rendu;
            let reprise = if rendu_actif {
                let page = state.render.reprise_page.take().or_else(|| {
                    if state.render.reprise_apres_compilation {
                        super::page_de_lecture(state)
                    } else {
                        None
                    }
                });
                state.render.reprise_apres_compilation = false;
                page
            } else {
                None
            };
            if rendu_actif
                && let Some(lecteur_partage) = state
                    .rendus_partages
                    .get(&state.render.content)
                    .and_then(|partage| partage.lecteur.clone())
                && state.render.lecteur_empreinte.as_deref() != Some(state.render.content.as_str())
            {
                state.render.lecteur = Some(lecteur_partage);
                state.render.lecteur_empreinte = Some(state.render.content.clone());
                state.render.accorder_texte_au_pdf();
            }

            let pdf_a_jour = state.render.lecteur.is_some()
                && state.render.lecteur_empreinte.as_deref() == Some(state.render.content.as_str());
            let pdf_a_generer = rendu_actif
                && !state.render.export_en_cours
                && !pdf_a_jour
                && document_pour_texte.is_some();
            let mut taches = Vec::new();

            if rendu_actif {
                super::synchroniser_plage_visible(state);
                if let Some(page) = reprise {
                    taches.push(super::scroll_preview_to_page(state, page));
                }
                if pdf_a_jour {
                    taches.push(super::rasterisation::visible(state));
                }
            }

            if rendu_actif && let Some(document) = document_pour_texte.clone() {
                let empreinte = state.render.content.clone();
                if !state.render.texte_est_pret(&empreinte) {
                    state.render.texte_en_cours = Some(empreinte.clone());
                    taches.push(Task::perform(
                        async move { crate::typst::texte::extraire(&document) },
                        move |texte| Message::TexteApercuPret(empreinte.clone(), texte),
                    ));
                }
            }

            // La vue de rendu montre le PDF du texte compilé, pas celui de la
            // compilation précédente. On l'exporte ici depuis le document
            // déjà compilé — sans relancer Typst — et on ne le remplace
            // qu'avec un PDF qui porte la même empreinte. En cas d'échec de
            // compilation, aucun document neuf n'existe : l'ancien PDF reste,
            // marqué périmé par les diagnostics.
            if pdf_a_generer && let Some(document) = document_pour_texte {
                let empreinte = state.render.content.clone();
                state.render.export_en_cours = true;

                taches.push(Task::perform(
                    async move { crate::typst::render::pdf_du_document(&document) },
                    move |octets| {
                        Message::PdfDocumentPret(
                            empreinte.clone(),
                            octets.ok_or_else(|| {
                                "Le PDF du document n'a pas pu être généré.".to_string()
                            }),
                        )
                    },
                ));
            }

            Task::batch(taches)
        }
        Message::PdfApercu(resultat) => {
            state.render.export_en_cours = false;
            let empreinte = state.render.export_empreinte.take();

            // Le PDF exporté peut arriver après une frappe : il ne doit pas
            // remplacer l'aperçu d'un texte qui n'est plus à l'écran, mais doit
            // aussitôt lancer l'export du document plus récent déjà compilé.
            let attendue = state.compilation_fingerprint();
            if empreinte.as_deref() != Some(attendue.as_str()) {
                return super::regenerer_pdf_si_necessaire(state);
            }

            installer_pdf(state, empreinte, resultat)
        }
        Message::PdfDocumentPret(empreinte, resultat) => {
            state.render.export_en_cours = false;

            // Une compilation plus récente a pris la main : ce PDF décrit un
            // document qui n'est plus celui à afficher ; on lance l'export du
            // document courant s'il est prêt.
            if empreinte != state.render.content {
                return super::regenerer_pdf_si_necessaire(state);
            }

            installer_pdf(state, Some(empreinte), resultat)
        }
        Message::PageRendered(revision, index, image, boite, rapide) => {
            state.render.finish_page_render(revision, index);

            // Une compilation est arrivée pendant le rendu : cette image
            // appartient à un document dépassé, on la jette plutôt que de
            // faire régresser l'affichage.
            if state.render.image_perimee(revision, index) {
                return super::rasterisation::visible(state);
            }

            // Une tâche annulée (vue changée) ou une page qui n'a pas pu
            // être rendue ne doit pas retirer la page de la file : la
            // nouvelle vue la reprendra au prochain passage.
            let Some(image) = image else {
                state.render.stale.insert(index);
                return super::rasterisation::visible(state);
            };

            state.render.stale.remove(&index);

            // Une bande de préchargement peut arriver après que la page est
            // entrée dans la fenêtre : elle ne couvre alors pas la région
            // visible courante. La page reste périmée, au lieu de faire
            // croire que son rendu est complet.
            if !couvre_la_fenetre(state, index, boite) {
                state.render.stale.insert(index);
                state.render.qualite_rapide.insert(index);
                return super::rasterisation::visible(state);
            }

            // Le papier se lit sur le premier pixel de la première page
            // rendue : c'est le coin supérieur gauche, donc le fond du
            // document. Une seule fois — il ne change pas d'une page à
            // l'autre — et il sert ensuite à remplir les cadres de page
            // avant que leur texture n'existe.
            // Le papier se lit sur le coin supérieur gauche de la page.
            // Une bande de préchargement prise en bas de page n'en est
            // pas un : la prendre pour le fond teindrait tous les cadres
            // avec la couleur d'un paragraphe.
            if state.render.paper.is_none() && boite.0 == 0.0 && boite.1 == 0.0 {
                state.render.paper = super::paper_colour(&image);
            }

            // Pixels identiques à ceux déjà en place : la page n'a pas
            // changé. On garde le **même** `Handle`, donc la même texture,
            // et le compositeur n'a rien à refaire. Remplacer l'image
            // faisait naître une texture par compilation et par page ; à
            // plusieurs compilations par seconde, c'est ce qui se voyait
            // comme un clignotement.
            if state.render.image_hashes.get(&index) == Some(&image.hash) {
                if let Some(tranche) = state.render.page_cache.get_mut(&index) {
                    tranche
                        .empreinte
                        .clone_from(&state.render.lecteur_empreinte);
                }
                if rapide {
                    state.render.qualite_rapide.remove(&index);
                }
                return super::rasterisation::visible(state);
            }

            state.render.image_hashes.insert(index, image.hash);

            // Un seul `Handle` par page, créé ici et réutilisé tel quel
            // par `view()` : le backend retrouve sa texture et ne le
            // retéléverse pas. L'ancienne image reste **sous** la nouvelle
            // jusqu'à ce que celle-ci soit dessinée : une page ne passe
            // jamais par un blanc pendant le téléversement.
            let ancienne = state.render.page_cache.remove(&index);
            state.render.page_cache.insert(
                index,
                crate::app::state::Tranche {
                    gauche: boite.0,
                    haut: boite.1,
                    largeur: boite.2,
                    hauteur: boite.3,
                    image: Handle::from_rgba(image.width, image.height, image.pixels),
                    empreinte: state.render.lecteur_empreinte.clone(),
                    precedente: ancienne.map(|mut tranche| {
                        // Une seule image de secours : sinon la chaîne
                        // grandirait à chaque rendu.
                        tranche.precedente = None;
                        Box::new(tranche)
                    }),
                },
            );

            // Une seule passe : la page rapide est la page finale. Le
            // second rendu « fin » a été supprimé — il doublait le coût
            // de chaque page pour une différence sous-perceptuelle.
            if rapide {
                state.render.qualite_rapide.remove(&index);
            }

            // Une image peut arriver après qu'on a défilé ailleurs :
            // la refuser tout de suite, plutôt que de la garder pour rien.
            state.render.bound_page_cache();

            // Une place s'est libérée : ce qui attendait part.
            super::rasterisation::visible(state)
        }
        Message::ApercuGlisse => {
            let Some(glisse) = state.render.glisse else {
                return Task::none();
            };

            let maintenant = std::time::Instant::now();
            let dt = maintenant
                .saturating_duration_since(glisse.instant)
                .as_secs_f32()
                .clamp(0.004, 0.05);
            let maximal = crate::ui::preview::defilement_maximal(&state.render);

            match crate::app::glisse::pas(glisse.vitesse, glisse.attendu, dt, maximal) {
                crate::app::glisse::Pas::Eteint => {
                    state.render.glisse = None;
                    state.render.dernier_defilement = None;
                    Task::none()
                }
                crate::app::glisse::Pas::Continue { y, vitesse } => {
                    state.render.glisse = Some(crate::app::glisse::Glisse {
                        vitesse,
                        instant: maintenant,
                        attendu: y,
                    });

                    suivre(state, y)
                }
                crate::app::glisse::Pas::Bord(y) => {
                    state.render.glisse = None;
                    state.render.dernier_defilement = None;

                    suivre(state, y)
                }
            }
        }
        Message::ViewportChanged(first, last, vue, scroll) => {
            let bounds = vue.size();
            if bounds.width < 1.0 || bounds.height < 1.0 {
                return Task::none();
            }

            // Le rectangle de fenêtre ne vient que d'un vrai défilement :
            // les sondes de taille du panneau le rapportent à l'origine,
            // et une ancre de zoom sur cette origine serait fausse.
            let restaurer_l_ancre = scroll.is_none() && state.render.reprise_apercu;
            if scroll.is_some() {
                state.render.fenetre = Some(vue);
                // L'utilisateur a repris la main : la consigne de reprise
                // venue d'un changement de mode ne doit pas le rattraper plus
                // tard.
                state.render.reprise_page = None;
                state.render.reprise_apres_compilation = false;
                state.render.reprise_apercu = false;
            }
            if restaurer_l_ancre {
                state.render.reprise_apercu = false;
            }

            let avant_visible = state.render.visible;
            let avant_visible_exact = state.render.visible_exact;
            let avant_viewport = state.render.viewport;
            let avant_scroll = state.render.scroll;

            let viewport_changee = avant_viewport != Some(bounds);
            if viewport_changee {
                state.render.viewport = Some(bounds);
                let total = state
                    .render
                    .document
                    .as_deref()
                    .map_or(0, crate::typst::render::page_count);
                // Une rasterisation lancée à l'ancienne taille ne satisfait
                // pas le nouveau viewport, même si elle porte sur la même page.
                state.render.invalidate_rasterization(total);
            }

            if let Some(scroll) = scroll {
                let total = state
                    .render
                    .document
                    .as_deref()
                    .map_or(0, crate::typst::render::page_count);
                let pages = crate::ui::preview::pages_de_la_vue(&state.render);
                let (first, last) = if (first, last) == (0, 0) && total > 1 {
                    (
                        pages.first().copied().unwrap_or(0),
                        pages
                            .get(2)
                            .copied()
                            .unwrap_or_else(|| pages.first().copied().unwrap_or(0)),
                    )
                } else {
                    (first, last)
                };
                let visible_exact = if state.render.document.is_some() {
                    let sizes = crate::ui::preview::sizes_de_la_vue(&state.render);
                    let (debut, fin) = crate::ui::preview::visible_pages_exact(
                        &sizes,
                        scroll.1,
                        scroll.1 + bounds.height,
                    );
                    Some((
                        pages.get(debut).copied().unwrap_or(0),
                        pages.get(fin).copied().unwrap_or(0),
                    ))
                } else {
                    None
                };
                state.render.visible = if state.render.document.is_some() {
                    Some((first, last))
                } else {
                    None
                };
                state.render.visible_exact = visible_exact;
                let direction = if scroll.1 > avant_scroll.1 + 0.5 {
                    1
                } else if scroll.1 + 0.5 < avant_scroll.1 {
                    -1
                } else {
                    0
                };
                if direction != 0 {
                    state.render.scroll_direction = direction;
                }
                amorcer_l_elan(state, scroll.1, std::time::Instant::now());
                state.render.scroll = scroll;
            } else {
                // Mesure initiale ou redimensionnement : calculer la plage
                // réelle depuis le document et le défilement, sans jamais figer
                // un `(0, 0)` émis avant la compilation.
                super::synchroniser_plage_visible(state);
            }

            let unchanged = avant_visible == state.render.visible
                && avant_visible_exact == state.render.visible_exact
                && !viewport_changee
                && avant_scroll == state.render.scroll;

            let vue_changee = avant_visible != state.render.visible
                || avant_visible_exact != state.render.visible_exact;

            let pages_manquantes =
                state.render.rendering.is_empty() && state.render.a_des_pages_visibles_en_attente();

            if unchanged && !restaurer_l_ancre && !pages_manquantes {
                return Task::none();
            }

            // Nouvelle vue : les tâches encore en attente pour l'ancienne
            // fenêtre doivent s'arrêter avant de lire une page inutile. Un
            // simple déplacement dans la même page ne change pas la vue.
            if vue_changee {
                state
                    .render
                    .vue_generation
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }

            // Le cache d'images est borné aux pages visibles et à leur
            // voisinage : c'est ici, où l'on sait ce qu'on voit, qu'on retire
            // le reste. Les `Handle` relâchés libèrent leurs textures.
            state.render.bound_page_cache();

            // Une page qui entre dans le viewport sans image valide (ou portant
            // l'image d'une compilation antérieure) doit être rasterisée.
            if let Some(document) = state.render.document.clone()
                && let Some((first, last)) = state.render.visible
            {
                let pages = crate::ui::preview::pages_de_la_vue(&state.render);
                let sizes =
                    crate::ui::preview::sizes_of_with_zoom(&document, bounds, state.render.zoom);
                let sizes_vue = crate::ui::preview::sizes_de_la_vue(&state.render);
                let scroll = state.render.scroll;
                let (debut_exact, fin_exact) = state.render.visible_exact.unwrap_or((first, last));
                let empreinte = state.render.content.as_str();

                for index in first..=last {
                    let Some(taille) = sizes.get(index).copied() else {
                        continue;
                    };
                    let exact = index >= debut_exact && index <= fin_exact;
                    let cache = state
                        .render
                        .page_cache
                        .get(&index)
                        .filter(|tranche| tranche.empreinte.as_deref() == Some(empreinte));
                    let couverte = if exact {
                        let position = pages.iter().position(|page| *page == index).unwrap_or(0);
                        let haut = crate::ui::preview::scroll_offset_for_page(&sizes_vue, position);
                        let region = crate::ui::preview::region_pour_page(
                            taille,
                            haut,
                            scroll,
                            (bounds.width, bounds.height),
                            0.0,
                        );
                        cache.is_some_and(|tranche| {
                            crate::ui::preview::tranche_couvre(tranche, region)
                        })
                    } else {
                        cache.is_some()
                    };

                    if !couverte {
                        state.render.stale.insert(index);
                        state.render.qualite_rapide.insert(index);
                    }
                }
            }

            let tache = super::rasterisation::visible(state);
            if restaurer_l_ancre {
                Task::batch([tache, super::restaurer_l_apercu(state)])
            } else {
                tache
            }
        }
        Message::PreviewZoom(zoom) => super::set_preview_zoom(state, zoom),

        Message::PreviewZoomStep(step) => {
            let box_size = state
                .render
                .viewport
                .unwrap_or_else(crate::ui::preview::default_viewport);
            let page = state
                .render
                .document
                .as_deref()
                .and_then(|document| {
                    let index = state.render.visible.map_or(0, |(first, _)| first);
                    crate::typst::render::page_size(document, index)
                })
                .unwrap_or((595.3, 841.9));
            let zoom = crate::ui::preview::stepped_zoom(state.render.zoom, step, box_size, page);

            super::set_preview_zoom(state, zoom)
        }
        Message::TogglePreview => {
            if state.mode == crate::app::state::ModeVue::Rendu {
                state.mode = crate::app::state::ModeVue::Edition;
                state.layout.preview_visible = false;
                state.editor.editor.request_focus();
                Task::none()
            } else {
                state.mode = crate::app::state::ModeVue::Rendu;
                state.layout.preview_visible = true;
                super::assurer_rendu_a_jour(state, true)
            }
        }
        Message::TogglePreviewSync => {
            state.layout.follow_preview = !state.layout.follow_preview;

            if crate::app::epreuves::actif("lsp") {
                println!(
                    "[vue] suivi de l'aperçu : {}",
                    if state.layout.follow_preview {
                        "actif"
                    } else {
                        "coupé"
                    }
                );
            }

            Task::none()
        }
        Message::SetPreviewPosition(position) => {
            state.layout.preview_position = position;

            Task::none()
        }
        Message::SplitterPressed(which) => {
            // L'origine est la dernière position connue du curseur : elle est
            // tenue à jour à chaque mouvement de souris, y compris hors
            // glissement. Le premier mouvement pendant le glissement sert donc
            // à déplacer, pas à repérer l'origine — un glissement court ne
            // reste plus sans effet.
            let vertical = state.layout.preview_position == PreviewPosition::Bottom
                && which == Splitter::Preview;

            let origin = if vertical {
                state.layout.cursor.y
            } else {
                state.layout.cursor.x
            };

            // L'étendue de départ est mémorisée ici, une fois pour toutes : les
            // mouvements suivants sont des deltas depuis cette origine, et les
            // ajouter à la valeur courante les cumulerait.
            let extent = if vertical {
                state.layout.preview_height
            } else {
                match which {
                    Splitter::Sidebar => state.layout.sidebar_width,
                    Splitter::Preview => state.layout.preview_width,
                }
            };

            state.layout.dragging = Some(crate::app::state::Drag {
                which,
                origin,
                extent,
            });

            Task::none()
        }
        Message::SplitterReleased => {
            state.layout.dragging = None;

            // **Le relâchement va aussi à l'éditeur.** Si le bouton a été
            // relâché ailleurs que sur lui — sur une ligne de la liste de
            // complétion, par exemple —, il ne le voit jamais, et reste en
            // glissement : ensuite, chaque mouvement de souris déplace le caret
            // et la vue se met à le suivre. Le message est sans effet s'il n'y
            // avait rien à relâcher.
            Task::done(Message::Editor(iced_code_editor::Message::MouseRelease))
        }
        Message::MouseMoved(at) => {
            if state.drag_projet.is_some()
                && !state.drag_projet_actif
                && at.distance(state.drag_projet_origine) >= 6.0
            {
                state.drag_projet_actif = true;
            }

            let Some(drag) = state.layout.dragging else {
                // Aucun séparateur tenu : on retient seulement la position du
                // curseur, pour que la prochaine saisie parte du bon endroit.
                state.layout.cursor = at;

                return Task::none();
            };

            // L'axe dépend de la disposition : en colonnes, l'aperçu se règle
            // en hauteur.
            let vertical = state.layout.preview_position == PreviewPosition::Bottom
                && drag.which == Splitter::Preview;

            let delta = if vertical {
                at.y - drag.origin
            } else {
                at.x - drag.origin
            };

            state.layout.cursor = at;

            // Tout part de l'étendue de départ, jamais de la valeur courante :
            // le delta est mesuré depuis l'origine.
            let dragged = crate::app::state::LayoutState::dragged_extent(
                drag.which,
                vertical,
                drag.extent,
                delta,
            );

            if vertical {
                state.layout.preview_height = dragged;
            } else {
                match drag.which {
                    Splitter::Sidebar => state.layout.sidebar_width = dragged,
                    Splitter::Preview => state.layout.preview_width = dragged,
                }
            }

            Task::none()
        }
        Message::ScaleFactor(scale_factor) => {
            // La densité du rendu en découle, et elle décide de la mémoire d'une
            // page : une A4 pèse 8 Mo de pixels à 2 px/pt, dont le backend fait
            // une texture d'environ 14 Mio.
            if (scale_factor - state.scale_factor).abs() < 0.001 {
                return Task::none();
            }

            state.scale_factor = scale_factor;

            // Les images en cache appartiennent à l'ancienne densité : leur
            // empreinte ne veut plus rien dire, et toutes les pages sont à
            // refaire. Elles ne sont pas jetées pour autant — une image à
            // l'ancienne densité reste juste à l'écran, simplement remise à
            // l'échelle, jusqu'à l'arrivée de la nouvelle. Changer d'écran ne
            // doit pas faire disparaître le document.
            let total = state
                .render
                .document
                .as_deref()
                .map_or(0, crate::typst::render::page_count);

            state.render.invalidate_rasterization(total);

            super::rasterisation::visible(state)
        }
        _ => Task::none(),
    }
}

/// La tranche qui vient d'arriver couvre-t-elle la fenêtre courante ?
///
/// Une page de marge n'est préchargée que par une bande : si elle entre dans
/// la fenêtre avant la fin de son rendu, cette bande ne suffit pas. Le
/// contrôle se fait avec la même géométrie que `ViewportChanged`.
fn couvre_la_fenetre(state: &State, index: usize, boite: (f32, f32, f32, f32)) -> bool {
    let Some((debut, fin)) = state.render.visible_exact else {
        return true;
    };
    if index < debut || index > fin {
        return true;
    }

    let Some(document) = state.render.document.as_deref() else {
        return true;
    };
    let viewport = state
        .render
        .viewport
        .unwrap_or_else(crate::ui::preview::default_viewport);
    let sizes = crate::ui::preview::sizes_of_with_zoom(document, viewport, state.render.zoom);
    let sizes_vue = crate::ui::preview::sizes_de_la_vue(&state.render);
    let Some(taille) = sizes.get(index).copied() else {
        return true;
    };
    let Some(position) = crate::ui::preview::position_dans_la_vue(&state.render, index) else {
        return true;
    };
    let haut = crate::ui::preview::scroll_offset_for_page(&sizes_vue, position);
    let region = crate::ui::preview::region_pour_page(
        taille,
        haut,
        state.render.scroll,
        (viewport.width, viewport.height),
        0.0,
    );

    crate::ui::preview::rectangle_couvre(boite, region)
}

/// Installe un PDF reçu et relance la rasterisation.
///
/// `empreinte` est celle du document que le PDF décrit ; sans elle, le PDF
/// n'est pas rattaché au partage et la couche texte ne peut pas s'installer.
fn installer_pdf(
    state: &mut State,
    empreinte: Option<String>,
    resultat: Result<Vec<u8>, String>,
) -> Task<Message> {
    let octets = match resultat {
        Ok(octets) => octets,
        Err(probleme) => {
            state.render.export_tente = true;
            state.render.errors.push(crate::typst::render::Diagnostic {
                origine: crate::typst::render::Origine::ExportPdf,
                message: probleme.clone(),
                line: None,
                column: None,
                file: None,
            });
            state.note = Some(crate::app::state::Note::erreur(probleme));
            return Task::none();
        }
    };

    match crate::typst::render::ouvrir_pdf(octets) {
        Some(pdf) => {
            state.render.export_tente = false;
            let partage = std::sync::Arc::new(pdf);

            if let Some(empreinte) = &empreinte {
                state
                    .rendus_partages
                    .entry(empreinte.clone())
                    .or_default()
                    .completant(&crate::app::state::RenduPartage {
                        document: None,
                        lecteur: Some(partage.clone()),
                    });
            }

            state.render.lecteur = Some(partage);
            state.render.lecteur_empreinte = empreinte;
            state.render.accorder_texte_au_pdf();
            super::synchroniser_plage_visible(state);
            let total = state
                .render
                .document
                .as_deref()
                .map_or(0, crate::typst::render::page_count);
            state.render.invalidate_rasterization(total);
            super::rasterisation::visible(state)
        }
        None => {
            state.render.errors.push(crate::typst::render::Diagnostic {
                origine: crate::typst::render::Origine::RenduPdf,
                message: "Le PDF généré n'est pas lisible : le rendu reste en attente.".to_string(),
                line: None,
                column: None,
                file: None,
            });
            state.note = Some(crate::app::state::Note::erreur(
                "Le PDF généré n'est pas lisible : le rendu reste en attente.".to_string(),
            ));
            Task::none()
        }
    }
}

/// Prépare l'extraction de la couche texte hors du fil d'affichage.
pub(super) fn extraire_texte(
    document: std::sync::Arc<typst_layout::PagedDocument>,
    empreinte: String,
) -> Task<Message> {
    Task::perform(
        async move { crate::typst::texte::extraire(&document) },
        move |texte| Message::TexteApercuPret(empreinte.clone(), texte),
    )
}

/// Déplace l'aperçu et refait savoir à l'application ce qu'il montre.
///
/// Le scrollable ne signale ses déplacements que venus du geste ; un
/// `scroll_to` déplace la vue sans publier son `on_scroll`. Sans le message
/// de suivi, les pages ne seraient pas rasterisées pendant l'élan et
/// l'indicateur de page resterait figé.
fn suivre(state: &State, y: f32) -> Task<Message> {
    let defiler =
        crate::app::scroll_preview_to_position(state, crate::ui::preview::offset_absolu(y));
    let suivi = Task::done(crate::app::apercu_defile(state, y));

    Task::batch([defiler, suivi])
}

/// Amorce l'élan du défilement à partir d'un défilement observé.
///
/// Seul un déplacement **du geste** donne une vitesse. Un déplacement que
/// l'application a demandé — glisse en cours, reprise après basculement, saut
/// de page, ancre du zoom — n'en donne aucune : sinon la vue se relancerait
/// toute seule après avoir été replacée.
pub(crate) fn amorcer_l_elan(state: &mut State, y: f32, maintenant: std::time::Instant) {
    // Notre propre glisse : le décalage est celui qu'on vient de demander.
    if state
        .render
        .glisse
        .is_some_and(|glisse| (y - glisse.attendu).abs() <= 1.5)
    {
        if let Some(glisse) = state.render.glisse.as_mut() {
            glisse.attendu = y;
        }

        return;
    }

    // Le geste de zoom déplace la vue sans défilement de l'utilisateur.
    if state.render.zoom_depuis.is_some() {
        state.render.glisse = None;
        state.render.dernier_defilement = Some((y, maintenant));

        return;
    }

    let vitesse = state
        .render
        .dernier_defilement
        .and_then(|(avant, instant)| {
            let ecart = maintenant.saturating_duration_since(instant).as_secs_f32();

            super::glisse::vitesse_du_geste(y - avant, ecart)
        });

    state.render.glisse = vitesse.map(|vitesse| super::glisse::Glisse {
        vitesse,
        instant: maintenant,
        attendu: y,
    });
    state.render.dernier_defilement = Some((y, maintenant));
}
