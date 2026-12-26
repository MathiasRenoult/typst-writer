mod accueil;
pub mod atelier;
pub mod composeur;
pub mod corbeille;
pub mod epreuves;
pub mod espace;
mod espace_runtime;
mod fichiers;
mod glisse;
mod journal;
pub mod message;
pub mod palette;
mod projet_dialogue;
mod rasterisation;
pub mod recherche;
pub mod recherche_apercu;
mod reglages;
mod rendu;
pub mod restauration;
pub mod routeur;
mod saisie;
pub mod state;
mod themes;

// Le parent garde la vue d'ensemble : les fonctions de ces deux modules sont
// appelées ici sans prefixe, comme si elles y etaient nees.
use journal::*;

pub use message::Message;
pub use state::ChapterRename;
pub use state::State;

use iced::event::{Event, Status};
use iced::keyboard;
use iced::{Subscription, Task, time};

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// Intervalle de recompilation automatique après la dernière frappe.
const RENDER_INTERVAL_MS: u64 = 100;

/// Intervalle du tic **au repos**.
///
/// Le tic de rendu existe pour deux choses : décider qu'une compilation est
/// due après une frappe, et faire avancer un travail en cours. Quand il n'y
/// a ni frappe, ni compilation, ni geste de zoom, ni survol en attente, le
/// réveiller dix fois par seconde ne fait que reconstruire la vue — et un
/// document immobile consommait alors plusieurs pour cent d'un cœur. Une
/// seconde suffit à découvrir un changement venu d'ailleurs, sans peser sur
/// le repos.
const RENDER_INTERVAL_IDLE_MS: u64 = 1_000;

/// Combien de temps le geste de zoom attend avant le rendu net : la
/// molette dix fois ne relance pas dix rendus, mais un seul (bug-report-9).
/// Cent millisecondes suffisent à distinguer une rafale d'un geste fini, et
/// laissent le rendu sous le budget de 200 ms demandé pour un zoom.
const DUREE_GESTE_ZOOM: std::time::Duration = std::time::Duration::from_millis(100);

/// La marge de rendu autour de la fenêtre visible, en fraction de fenêtre :
/// défiler dans la marge ne coûte aucun rendu.
const MARGE_RENDU: f32 = 0.5;

/// L'identifiant du scrollable de l'aperçu : il porte le nom de la vue
/// qui le montre, et l'identifiant nu en mode focus (bug-report-9 :
/// cibler l'identifiant nu en vue normale ne trouvait personne — le
/// zoom s'ancre en haut à gauche, le défilement horizontal ne suit pas).
pub(crate) fn id_du_scrollable(state: &State) -> iced::widget::Id {
    if state.layout.focus_mode {
        crate::ui::preview::SCROLL_ID.into()
    } else {
        format!("{}-{}", crate::ui::preview::SCROLL_ID, state.espace.active).into()
    }
}

/// Intervalle de sauvegarde automatique différée.
const SAVE_INTERVAL_MS: u64 = 1000;

/// Période du relevé de mémoire, en secondes.
const MEMORY_INTERVAL_S: u64 = 5;

impl State {
    /// État initial : le projet de la session est rouvert, ou le plus récent,
    /// ou un premier projet est créé — puis le chapitre à reprendre est ouvert.
    pub fn new() -> Self {
        // Reprise des documents des versions précédentes, qui vivaient à plat
        // dans le dossier de travail. Sans effet si un projet existe déjà.
        crate::project::migrate_flat_documents();

        // Une création interrompue laisse un temporaire caché : son auteur
        // n'existe plus, il part à la corbeille plutôt que d'encombrer.
        crate::project::nettoyer_temporaires_de_creation(&crate::project::projects_dir());

        let mut projects = crate::project::list_projects();

        // Aucun projet : c'est le premier démarrage, on en crée un.
        if projects.is_empty() {
            match crate::project::create(FIRST_PROJECT) {
                Ok(dir) => projects = vec![crate::project::load(&dir)],
                Err(error) => {
                    eprintln!("Création du premier projet : {error}");
                    // Une autre instance a pu créer le projet entre les deux
                    // lectures : ne pas ouvrir le dossier racine à sa place.
                    projects = crate::project::list_projects();
                }
            }
        }

        let mut note_au_demarrage: Option<crate::app::state::Note> = None;
        let session = crate::project::load_session();

        // Le projet de la session s'il existe toujours, sinon le plus récent.
        let project = session
            .project
            .as_ref()
            .filter(|dir| dir.is_dir())
            .map(|dir| crate::project::load(dir))
            .or_else(|| projects.first().cloned())
            .unwrap_or_else(|| crate::project::load(&crate::project::projects_dir()));

        // Le verrou doit être acquis avant toute migration : une seconde
        // instance n'a pas le droit de modifier le projet qu'elle consulte.
        let verrou = match crate::project::Verrou::prendre(&project.dir) {
            Ok(verrou) => Some(verrou),
            Err(probleme) => {
                note_au_demarrage = Some(crate::app::state::Note::erreur(format!(
                    "{probleme} Ce projet est ouvert en lecture seule."
                )));
                None
            }
        };

        // La migration ne se fait pas en silence : ce qu'elle n'a pas
        // traduit se dit, à l'écran, dès le démarrage. Elle ne touche jamais
        // un projet dont le verrou n'a pas été obtenu.
        let note_de_migration = if verrou.is_some() {
            match crate::project::migrate_to_document_avec_rapport(&project) {
                Ok((_, rapport)) => {
                    if rapport.avertissements.is_empty() {
                        None
                    } else {
                        Some(crate::app::state::Note::info(format!(
                            "Migration : {} bloc(s) laissé(s) en Typst brut — {}",
                            rapport.blocs_bruts,
                            rapport.avertissements.join(" ; ")
                        )))
                    }
                }
                Err(error) => Some(crate::app::state::Note::erreur(format!(
                    "Migration vers document.tw : {error}"
                ))),
            }
        } else {
            None
        };

        let project = crate::project::load(&project.dir);

        // Le premier accueil propose les métadonnées déjà présentes : une
        // session perdue ne doit pas faire oublier le titre et l'auteur.
        let accueil = (!session.accueil_vu).then(|| {
            let metadonnees = crate::project::metadonnees::Metadonnees::charger(&project.dir);
            crate::app::state::Accueil {
                titre: metadonnees.valeur("titre").unwrap_or_default().to_string(),
                auteur: metadonnees.valeur("auteur").unwrap_or_default().to_string(),
                erreur: None,
            }
        });

        // Un projet déjà lié se retrouve : sa bibliothèque est celle de
        // Zotero, lue — et les notices ne s'y écrivent pas.
        let zotero = crate::zotero::Etat {
            source: if project.zotero.is_some() {
                crate::zotero::Source::Zotero
            } else {
                crate::zotero::Source::Locale
            },
        };

        let mut state = Self {
            espace: Default::default(),
            police_combo: iced::widget::combo_box::State::new(Vec::new()),
            typst_genere: String::new(),
            projet_dialogue: None,
            accueil,
            controle_tenu: false,
            maj_tenu: false,
            tableau: None,
            projets_vue: false,
            bibliotheque_filtre: None,
            bibliotheque_recherche: String::new(),
            bibliotheque_tri: crate::app::state::TriBibliotheque::default(),
            bibliotheque_affichage: crate::app::state::AffichageBibliotheque::default(),
            bibliotheque_creation_etagere: false,
            bibliotheque_renommage_etagere: None,
            bibliotheque_survol_carte: None,
            parametres_vue: false,
            parametres_panneau: crate::app::state::ParametresPanneau::default(),
            outils_mise_en_page: session.outils_mise_en_page,
            outils_insertion: session.outils_insertion,
            comptage: session.comptage,
            compteur_ouvert: false,
            orthographe: session.orthographe.clone(),
            correcteur: crate::editor::orthographe::CorrecteurOrthographe::default(),
            mode: crate::app::state::ModeVue::default(),
            vignettes: Vec::new(),
            vignettes_empreintes: std::collections::HashMap::new(),
            vignettes_generation: Arc::new(AtomicU64::new(0)),
            drag_projet: None,
            drag_projet_dir: None,
            drag_projet_origine: iced::Point::ORIGIN,
            drag_projet_actif: false,
            drag_etagere: None,
            editeur_theme: None,
            editeur_theme_textes: std::collections::HashMap::new(),
            survol_onglet: None,
            survol_projet: None,
            zotero_recherche: String::new(),
            onglets: Vec::new(),
            etagere_brouillon: String::new(),
            projets_tous: false,
            projets_recherche: String::new(),
            projets_recherche_visible: false,
            sommaire_replie: false,
            sommaire_replies: std::collections::HashSet::new(),
            projets_section_replie: false,
            personnes_section_replie: false,
            projets_etage: "Mon étagère".to_string(),
            note_dialogue: None,
            chart: None,
            callout: None,
            geste_confirme: false,
            conflit_refuse: None,
            dernier_instantane: None,
            instantane_refuse: None,
            importation: None,
            derniere_notice_supprimee: None,
            style_dependant_en_attente: None,
            confirmation: None,
            verrou,
            aide: false,
            editor: crate::editor::EditorState::default(),
            numeros_de_ligne: session.line_numbers,
            panneau_ordre: session.panneau_ordre.clone(),
            panneau_glisse: None,
            panneau_survol: None,
            export_status: None,
            bibliography: Vec::new(),
            project,
            projects,
            etageres: crate::project::etageres(),
            etageres_ordre: crate::project::etageres_ordonnees(),
            selection_projets: Default::default(),
            dernier_projet_selectionne: None,
            normes_lot: None,
            plugins: crate::plugins::Plugins::default(),
            plugins_pour: None,
            window_size: iced::Size::new(1180.0, 780.0),
            window: None,
            // L'écran se déclare dans les millisecondes qui suivent ; d'ici là,
            // un pixel par point, la densité la plus économique.
            scale_factor: 1.0,
            mise_en_page: None,
            composeur: None,
            zotero,
            renaming: None,
            jump: None,
            completion: None,
            palette: None,
            balise_dialogue: None,
            menu_contextuel: None,
            wiktionnaire_infobulle: None,
            wiktionnaire_requete: 0,
            rendus_partages: Default::default(),
            reglages: Default::default(),
            norme_document: String::new(),
            render: Default::default(),
            atelier: session.atelier,
            raccourcis: session.raccourcis,
            layout: state::LayoutState {
                sidebar_visible: session.atelier != atelier::Atelier::Redaction,
                ..Default::default()
            },
            system_theme: None,
            themes: Vec::new(),
            derniere_couleur: None,
            picker_couleur: None,
            theme_problems: Vec::new(),
            // Le thème retenu est restauré **avant** la première lecture du
            // dossier : `refresh_themes` applique le thème, il doit donc savoir
            // lequel.
            chosen: session.themes.clone(),
            theme: session.theme_mode,
            resolved: crate::design::theme::Resolved::of(&crate::theming::natives()[0]),
            liaison: None,
            recherche: None,
            restauration: None,
            corbeille: None,
            note: note_de_migration,
        };

        // Ce qui n'a pas pu se lire au chargement se dit — jamais avale.
        // Un fichier corrompu n'est pas « pas de liaison », et l'utilisateur
        // doit le savoir avant de croire que tout va bien.
        let problemes: Vec<String> = state
            .projects
            .iter()
            .flat_map(|projet| projet.problemes.iter().cloned())
            .collect();

        if let Some(premier) = problemes.into_iter().next() {
            state.note = Some(crate::app::state::Note::erreur(premier));
        }

        if state.note.is_none() {
            state.note = note_au_demarrage;
        }

        // Le document unique, et lui seul : la session peut désigner un
        // ancien fichier, mais le projet n'a qu'une source d'écriture.
        let wanted = session.last_document.filter(|path| {
            path.is_file() && state.project.document.as_deref() == Some(path.as_path())
        });
        let document = wanted.or_else(|| state.project.document.clone());

        if let Some(path) = document
            && let Ok(content) = std::fs::read_to_string(&path)
        {
            state.editor = crate::editor::EditorState::new_file(path, content);
        }
        state.appliquer_les_numeros_de_ligne();

        state.charger_les_donnees_du_projet();
        // Les thèmes sont lus après le contexte : c'est le premier endroit où
        // l'état est complet, et la fenêtre doit s'ouvrir avec le thème retenu.
        crate::app::themes::refresh_themes(&mut state);

        state.initialiser_espace(session.espace);
        // Le premier canevas créé n'est pas celui de la session restaurée.
        // Rendre les deux focus (éditeur actif et canevas) à la vue finale.
        if state.accueil.is_none() && state.mode == state::ModeVue::Edition {
            let _ = palette::redonner_le_clavier(&mut state);
        }
        if state.verrou.is_some() {
            let doc_principal = state.project.dir.join("document.tw");
            if doc_principal.exists() {
                crate::project::recuperer_temporaires_perdus(&state.project.dir, &doc_principal);
            }
        }
        state.save_session();

        state
    }

    /// Rescanne le projet et recharge sa bibliographie.
    ///
    /// C'est ce qui met à jour le panneau de travail : les comptes de mots, les
    /// chapitres ajoutés ou retirés, les entrées de bibliographie.
    /// Le thème actuellement appliqué.
    ///
    /// Recalculé à la demande plutôt que retenu : la liste des thèmes change
    /// quand on en charge ou en supprime un, et une référence gardée désignerait
    /// alors un thème qui n'existe plus.
    pub fn current_theme(&self) -> Option<&crate::theming::Theme> {
        let appearance = self.theme.appearance(self.system_theme);

        let index = crate::theming::select(&self.themes, appearance, &self.chosen);

        self.themes.get(index)
    }

    fn refresh_context(&mut self) {
        self.projects = crate::project::list_projects();
        self.etageres = crate::project::etageres();
        self.etageres_ordre = crate::project::etageres_ordonnees();
        self.selection_projets
            .retain(|dir| self.projects.iter().any(|projet| projet.dir == *dir));

        // Le projet est relu depuis le disque : ses chapitres ont pu être
        // renommés, ajoutés ou supprimés depuis le dernier scan.
        self.project = crate::project::load(&self.project.dir);
        self.charger_les_donnees_du_projet();
    }

    // Au lancement, la bibliothèque et le projet viennent déjà d'être lus.
    fn charger_les_donnees_du_projet(&mut self) {
        // Les normes appartiennent au projet affiché : activer un add-on se
        // règle dans les siennes, et le panneau latéral les lit.
        self.reglages = crate::mise_en_page::charger(&self.project.dir);
        self.norme_document =
            crate::project::norme_du_document_ou_correspondante(&self.project.dir, &self.reglages);

        self.bibliography = self
            .project
            .bibliography
            .as_ref()
            .map(|bib| crate::project::parse_bibliography(bib))
            .unwrap_or_default();

        self.plugins.glossaire.entrees =
            crate::plugins::glossaire::Glossaire::charger(&self.project.dir).entrees;
        self.plugins.personnes.entrees =
            crate::project::personnes::Personnes::charger(&self.project.dir).entrees;
        self.plugins.personnes.images_a_verifier = true;

        // Le fichier de normes porte aussi le paramétrage des plugins :
        // l'interface, l'éditeur et les plugins suivent le document ouvert.
        self.configurer_les_plugins_selon_les_normes();
        self.rafraichir_statistiques_bibliques();
    }

    /// Configure les plugins de la vue active d'après les normes du projet.
    ///
    /// Un changement de projet réinitialise les états transitoires (référence
    /// cliquée, survol) ; un changement de norme remet les choix par défaut du
    /// fichier. Un simple enregistrement ne défait pas le choix de vue de
    /// l'auteur : `plugins_pour` retient ce qui a déjà été appliqué.
    fn configurer_les_plugins_selon_les_normes(&mut self) {
        let projet = self.project.dir.clone();
        let parametres = self.reglages.parametres_plugins.clone();
        let fonctionnalites = self.reglages.fonctionnalites.clone();
        let deja = self.plugins_pour.as_ref().is_some_and(|appliquee| {
            appliquee.projet == projet
                && appliquee.parametres == parametres
                && appliquee.fonctionnalites == fonctionnalites
        });
        if deja {
            return;
        }

        let changement_de_projet = self
            .plugins_pour
            .as_ref()
            .is_none_or(|appliquee| appliquee.projet != projet);

        self.plugins.bible.traduction =
            crate::plugins::bible::Traduction::depuis_code(&parametres.biblique.traduction)
                .unwrap_or_default();
        self.plugins.bible.tri = if parametres.biblique.tri == "canonique" {
            crate::plugins::bible::TriReferences::Canonique
        } else {
            crate::plugins::bible::TriReferences::Apparition
        };

        if changement_de_projet {
            self.plugins.bible.reference_cliquee = None;
            self.plugins.bible.survol = None;
            self.plugins.bible.survol_candidat = None;
            self.plugins.bibliographie.edition = None;
            self.plugins.bibliographie.survol = None;
            self.plugins.glossaire.edition = None;
            self.plugins.glossaire.survol = None;
            self.plugins.personnes.fenetre = false;
            self.plugins.personnes.edition = None;
            self.plugins.personnes.panneau = None;
            self.plugins.personnes.filtre.clear();
        }

        let activation = &self.reglages.fonctionnalites;
        if !activation.actif(crate::base::valeurs::CLE_REFERENCES_BIBLIQUES) {
            self.plugins.bible.panneau = None;
            self.plugins.bible.navigateur = None;
            self.plugins.bible.reference_cliquee = None;
            self.plugins.bible.survol = None;
            self.plugins.bible.survol_candidat = None;
        }
        if !activation.actif(crate::base::valeurs::CLE_BIBLIOGRAPHIE) {
            self.plugins.bibliographie.edition = None;
            self.composeur = None;
            self.liaison = None;
        }
        if !activation.actif(crate::base::valeurs::CLE_GLOSSAIRE) {
            self.plugins.glossaire.fenetre = false;
            self.plugins.glossaire.edition = None;
        }
        if !activation.actif(crate::base::valeurs::CLE_PERSONNES) {
            self.plugins.personnes.fenetre = false;
            self.plugins.personnes.edition = None;
            self.plugins.personnes.panneau = None;
            self.plugins.personnes.completion = None;
        }
        if !activation.actif(crate::base::valeurs::CLE_GRAPHIQUES) {
            self.chart = None;
        }
        if !activation.actif(crate::base::valeurs::CLE_CALLOUTS) {
            self.callout = None;
        }

        self.plugins_pour = Some(crate::app::state::ConfigurationAppliquee {
            projet,
            parametres,
            fonctionnalites,
        });
    }

    /// Recalcule les statistiques bibliques du document ouvert.
    ///
    /// Les statistiques ne concernent que le document courant : le panneau
    /// ne propose plus d'échelle « tous les projets ».
    fn rafraichir_statistiques_bibliques(&mut self) {
        if !self
            .reglages
            .fonctionnalites
            .actif(crate::base::valeurs::CLE_REFERENCES_BIBLIQUES)
        {
            return;
        }

        let mut stats = crate::plugins::bible::Statistiques::default();
        stats.ajouter(&self.editor.content());
        self.plugins.bible.analyse = crate::plugins::bible::Analyse::depuis_releve(
            &crate::plugins::bible::releve(&self.editor.content()),
        );
        self.plugins.bible.stats = stats;
    }

    /// Remplace le texte du document actif par une version relue, sans
    /// rouvrir l'onglet : le tampon, l'historique de la source partagée, le
    /// rendu et l'empreinte disque repartent de cette copie.
    ///
    /// `open_document` ne suffit pas ici : lorsqu'on restaure le document
    /// déjà ouvert, `ouvrir_vue` retourne sans toucher au tampon. Le disque
    /// serait restauré, mais l'écran continuerait de montrer l'ancien texte.
    pub(crate) fn recharger_document(&mut self, path: PathBuf, content: String) -> Task<Message> {
        if self.editor.path.as_ref() != Some(&path) {
            self.open_document(path, content, false);
            return Task::none();
        }

        let tache = self.editor.remplacer_contenu(&content);
        if let Some(cle) = self.cle_document() {
            self.espace.documents.insert(
                cle.clone(),
                crate::app::espace::Document {
                    source: iced_code_editor::SourcePartagee::nouvelle(&self.editor.editor),
                },
            );
            self.espace
                .disques
                .insert(cle, crate::project::empreinte_contenu(content.as_bytes()));
        }
        self.render.reset();
        self.actualiser_le_volume(&self.editor.content());
        self.editor
            .set_diagnostics(&[], self.resolved.palette.danger);
        self.refresh_context();
        self.actualiser_typst();
        self.save_session();
        self.editor.editor.request_focus();
        tache.map(Message::Editor)
    }

    /// Charge un chapitre dans l'éditeur, rendu vierge.
    ///
    /// Les images du chapitre précédent ne doivent pas survivre au changement :
    /// les `Handle` sont relâchés pour que le backend libère les textures.
    fn open_document(&mut self, path: PathBuf, content: String, nouvel_onglet: bool) {
        // Une écriture interrompue a pu laisser un temporaire qui porte la
        // dernière version du document : il devient récupérable, à condition
        // de détenir le verrou — un projet en lecture seule ne s'écrit pas.
        if self.projet_verrouille(&self.project.dir) {
            crate::project::recuperer_temporaires_perdus(&self.project.dir, &path);
        }
        if self.espace.initialise {
            let ouverture = if nouvel_onglet {
                crate::app::espace::Ouverture::Nouvel
            } else {
                crate::app::espace::Ouverture::Remplacer
            };
            self.ouvrir_vue(self.project.clone(), path, content, ouverture);
            return;
        }
        self.editor = crate::editor::EditorState::new_file(path.clone(), content.clone());
        self.editor
            .afficher_les_numeros_de_ligne(self.numeros_de_ligne);
        // Ce que le tampon vient de recevoir est ce que le disque contenait :
        // c'est la référence dont tout changement extérieur s'écartera.
        self.espace
            .disques
            .entry((self.project.dir.clone(), path))
            .or_insert(crate::project::empreinte_contenu(content.as_bytes()));
        // Le chapitre neuf reçoit le thème courant : sans cela il garderait
        // celui du widget de la bibliothèque jusqu'au prochain changement.
        self.editor.retheme(&self.resolved);
        self.export_status = None;
        self.render.reset();
        // Le compte de mots du document qu'on ouvre, tout de suite : la barre
        // d'état et le panneau le lisent, et attendre le prochain tic
        // afficherait un zéro entre-temps.
        self.actualiser_le_volume(&self.editor.content());
        self.refresh_context();
        self.save_session();
    }

    /// Applique le réglage des numéros de ligne à l'éditeur actif et à tous
    /// les onglets — la préférence est globale, pas propre à une vue.
    pub(crate) fn appliquer_les_numeros_de_ligne(&mut self) {
        let actifs = self.numeros_de_ligne;
        self.editor.afficher_les_numeros_de_ligne(actifs);
        for vue in self.espace.vues.values_mut() {
            vue.editor.afficher_les_numeros_de_ligne(actifs);
        }
    }

    /// Bascule le réglage, l'applique et le retient dans la session.
    pub(crate) fn basculer_les_numeros_de_ligne(&mut self) {
        self.numeros_de_ligne = !self.numeros_de_ligne;
        self.appliquer_les_numeros_de_ligne();
        self.save_session();
    }

    /// Retient le projet et le chapitre ouverts pour le prochain démarrage.
    fn save_session(&self) {
        crate::project::save_session(&crate::project::Session {
            espace: self.disposition_complete(),
            project: Some(self.project.dir.clone()),
            last_document: self.editor.path.clone(),
            theme_mode: self.theme,
            themes: self.chosen.clone(),
            atelier: self.atelier,
            raccourcis: self.raccourcis.clone(),
            panneau_ordre: self.panneau_ordre.clone(),
            line_numbers: self.numeros_de_ligne,
            outils_mise_en_page: self.outils_mise_en_page,
            outils_insertion: self.outils_insertion,
            accueil_vu: self.accueil.is_none(),
            comptage: self.comptage,
            orthographe: self.orthographe.clone(),
        });
    }

    /// Ce qu'il faut compiler pour refléter l'état réel du document.
    ///
    /// L'entrée est l'**assemblage** du projet, et non le chapitre ouvert : c'est
    /// la seule façon que l'en-tête Typst (`#set`, `#show`, réglages de page)
    /// soit toujours appliqué, avec la pagination et les compteurs qui en
    /// découlent.
    ///
    /// Le fichier ouvert est fourni en mémoire, car l'assemblage l'`#include`
    /// depuis le disque : sans cet apport, l'aperçu aurait jusqu'à une seconde
    /// de retard sur la frappe, le temps de la sauvegarde différée.
    fn compilation_unit(&self) -> (String, Vec<(PathBuf, String)>) {
        let (entree, substitutions, _) = self.compilation_unit_avec_diagnostics();
        (entree, substitutions)
    }

    /// Comme [`State::compilation_unit`], mais dit les citations neutralisées
    /// pendant la préparation : elles deviennent des avertissements, au même
    /// titre que ceux du compilateur.
    fn compilation_unit_avec_diagnostics(
        &self,
    ) -> (
        String,
        Vec<(PathBuf, String)>,
        Vec<crate::typst::render::Diagnostic>,
    ) {
        let open = self.editor.path.clone();
        let buffer = self.editor.content();

        let assembly_is_open = open.as_deref() == Some(self.project.main.as_path());

        let entry = if assembly_is_open {
            buffer.clone()
        } else {
            self.espace
                .documents
                .get(&(self.project.dir.clone(), self.project.main.clone()))
                .map(|d| d.source.contenu())
                .unwrap_or_else(|| std::fs::read_to_string(&self.project.main).unwrap_or_default())
        };

        // `document.tw` est la source d'écriture unique même quand l'utilisateur
        // édite `main.typ` : les anciens includes de chapitres sont écartés et le
        // corps structuré est réinjecté en mémoire avant la bibliographie.
        let is_intermediate = open
            .as_deref()
            .and_then(|path| path.extension())
            .is_some_and(|extension| extension == "tw");
        let writing_document = if is_intermediate {
            self.editor.document_pour_lecture()
        } else if assembly_is_open {
            self.project
                .document
                .as_deref()
                .and_then(|path| {
                    self.espace
                        .documents
                        .get(&(self.project.dir.clone(), path.to_path_buf()))
                        .map(|d| d.source.contenu())
                        .or_else(|| std::fs::read_to_string(path).ok())
                })
                .map(|source| crate::langage::parse(&source))
        } else {
            None
        };

        if let Some(document) = writing_document {
            let entry = crate::project::assembly_without_chapters(&self.project, &entry);

            return crate::langage::pipeline::compilation_unit_document_avec_diagnostics_explicite(
                &self.project.dir,
                &entry,
                &document,
            );
        }

        if is_intermediate {
            let entry = crate::project::assembly_without_chapters(&self.project, &entry);

            return crate::langage::pipeline::compilation_unit_avec_diagnostics_explicite(
                &self.project.dir,
                &entry,
                &buffer,
            );
        }

        let overrides = match open {
            // L'assemblage est l'entrée : il n'a pas à figurer aussi en mémoire.
            Some(_) if assembly_is_open => Vec::new(),
            Some(path) => vec![(path, buffer)],
            None => Vec::new(),
        };

        (entry, overrides, Vec::new())
    }

    /// Empreinte de ce qui serait compilé : sert à ne relancer que si quelque
    /// chose a changé.
    pub fn compilation_fingerprint(&mut self) -> String {
        // Le document a pu différer son AST pendant la frappe : le rendre
        // cohérent ici, une fois, évite de le reparser à chaque tick.
        self.editor.actualiser_document();
        let (entry, overrides) = self.compilation_unit();

        // La **même** fonction que celle dont `compile` tire l'empreinte qu'il
        // rapporte, et c'est obligatoire.
        //
        // NE JAMAIS recalculer cette empreinte ici, par exemple avec
        // `render::fingerprint(&entry, &overrides)`. L'entrée compilée porte un
        // repère devant le chapitre en cours, et l'entrée brute non : les deux
        // calculs ne se rencontrent alors jamais. L'aperçu croyait avoir affaire
        // à un texte nouveau à chaque tick — plus de trois fois par seconde —
        // et recompilait sans fin, même sans la moindre frappe. Aucun délai de
        // repos ne peut corriger cela : le texte semblait toujours modifié.
        crate::typst::render::compilation_fingerprint(&self.document_dir(), &entry, &overrides)
    }

    /// Dossier résolu pour les imports et la bibliographie.
    ///
    /// C'est la racine du projet, et non le dossier du chapitre : un chapitre
    /// écrit `#include` ou `#bibliography("references.bib")` par rapport à
    /// l'assemblage, pas par rapport à lui-même.
    fn document_dir(&self) -> PathBuf {
        self.project.dir.clone()
    }

    /// Un projet n'est écrit que par l'instance qui en tient le verrou.
    ///
    /// Avant l'initialisation de l'espace, le verrou courant est celui du
    /// projet ouvert ; ensuite, chaque projet possède le sien.
    fn projet_verrouille(&self, dir: &std::path::Path) -> bool {
        (self.verrou.is_some() && dir == self.project.dir) || self.espace.verrous.contains_key(dir)
    }

    /// Écrit le contenu courant et enregistre la session.
    fn persist(&mut self) -> bool {
        self.persist_interne(true)
    }

    /// Comme [`persist`], mais déclenche l'instantané `.tw` (60 s) hors du fil d'UI.
    fn persist_async_instantane(&mut self) -> bool {
        self.persist_interne(false)
    }

    fn persist_interne(&mut self, instantane_synchrone: bool) -> bool {
        // Sans verrou, rien ne s'écrit : deux instances ne se dévorent
        // jamais leur texte. La raison a été dite au démarrage.
        if self.verrou.is_none() && !self.espace.verrous.contains_key(&self.project.dir) {
            return false;
        }

        let Some(chemin) = self.editor.path.clone() else {
            return false;
        };

        match self.sauvegarder_document(&chemin, false) {
            Ok(()) => {
                self.save_session();
                if instantane_synchrone {
                    self.ecrire_l_instantane();
                } else {
                    self.planifier_instantane_async();
                }
                true
            }
            Err(SauvegardeRefusee::Conflit(empreinte)) => {
                self.poser_la_question_du_conflit(empreinte);
                false
            }
            Err(SauvegardeRefusee::Echec(probleme)) => {
                self.note = Some(crate::app::state::Note::erreur(format!(
                    "Sauvegarde impossible : {probleme}"
                )));
                false
            }
        }
    }

    /// Planifie l'instantané `.tw` (au plus une fois par minute) en arrière-plan.
    fn planifier_instantane_async(&mut self) {
        #[cfg(test)]
        {
            self.ecrire_l_instantane();
        }
        #[cfg(not(test))]
        {
            const INTERVALLE: std::time::Duration = std::time::Duration::from_secs(60);
            if let Some(dernier) = self.dernier_instantane
                && dernier.elapsed() < INTERVALLE
            {
                return;
            }
            self.dernier_instantane = Some(std::time::Instant::now());
            let dir = self.project.dir.clone();
            std::thread::spawn(move || {
                let _ = crate::project::portable::instantane(&dir);
            });
        }
    }

    /// Écrit l'instantané du projet — le projet entier dans un seul `.tw`,
    /// à la racine du dossier, au plus une fois par minute.
    ///
    /// C'est le fichier qui fait le projet, comme un document Word : le
    /// dossier reste la zone de travail, mais ce fichier en est l'équivalent
    /// complet. Un refus (un fichier étranger porte déjà son nom) se dit une
    /// fois, pas à chaque sauvegarde.
    fn ecrire_l_instantane(&mut self) {
        const INTERVALLE: std::time::Duration = std::time::Duration::from_secs(60);

        if let Some(dernier) = self.dernier_instantane
            && dernier.elapsed() < INTERVALLE
        {
            return;
        }

        match crate::project::portable::instantane(&self.project.dir) {
            Ok(_) => {
                self.dernier_instantane = Some(std::time::Instant::now());
                self.instantane_refuse = None;
            }
            Err(probleme) => {
                if self.instantane_refuse.as_deref() != Some(probleme.as_str()) {
                    self.note = Some(crate::app::state::Note::erreur(probleme.clone()));
                    self.instantane_refuse = Some(probleme);
                }
            }
        }
    }

    /// Écrit le document courant, en conservant d'abord la version qui va
    /// l'être remplacée.
    ///
    /// Un changement extérieur n'est jamais écrasé en silence : sans `force`,
    /// la sauvegarde est refusée et dit son remède. La copie de la version
    /// précédente précède toute écriture — si elle ne peut être conservée,
    /// rien ne se remplace.
    fn sauvegarder_document(
        &mut self,
        chemin: &std::path::Path,
        force: bool,
    ) -> Result<(), SauvegardeRefusee> {
        let contenu = self.editor.content();
        let cle = (self.project.dir.clone(), chemin.to_path_buf());
        let sur_disque = match std::fs::read(chemin) {
            Ok(octets) => Some(octets),
            Err(erreur) if erreur.kind() == std::io::ErrorKind::NotFound => None,
            Err(erreur) => {
                return Err(SauvegardeRefusee::Echec(format!(
                    "Lire la version du disque : {erreur}"
                )));
            }
        };

        let mut changement_externe = false;
        if let Some(octets) = &sur_disque {
            let empreinte = crate::project::empreinte_contenu(octets);
            if self
                .espace
                .disques
                .get(&cle)
                .is_some_and(|attendue| *attendue != empreinte)
            {
                if !force {
                    return Err(SauvegardeRefusee::Conflit(empreinte));
                }
                changement_externe = true;
            }
        }

        if let Some(ancien) = sur_disque.as_deref() {
            crate::project::sauvegarder_version(
                &self.project.dir,
                chemin,
                &String::from_utf8_lossy(ancien),
                changement_externe,
            )
            .map_err(|erreur| {
                SauvegardeRefusee::Echec(format!("Conserver la version précédente : {erreur}"))
            })?;
        }

        self.editor
            .save()
            .map_err(|erreur| SauvegardeRefusee::Echec(erreur.to_string()))?;
        self.espace
            .disques
            .insert(cle, crate::project::empreinte_contenu(contenu.as_bytes()));

        // La trace des références suit le document réellement écrit : la
        // calculer avant la sauvegarde la ferait mentir en cas de conflit.
        if self
            .reglages
            .fonctionnalites
            .actif(crate::base::valeurs::CLE_REFERENCES_BIBLIQUES)
            && let Err(erreur) = crate::project::ecrire_releve_references(
                &self.project.dir,
                &crate::plugins::bible::releve(&contenu),
            )
        {
            self.note = Some(crate::app::state::Note::erreur(format!(
                "Trace des références non écrite : {erreur}"
            )));
        }

        self.conflit_refuse = None;
        Ok(())
    }

    /// Un fichier a changé hors de l'application : le dire, et demander une
    /// fois — jamais à chaque sauvegarde, jamais deux fois pour le même
    /// changement refusé.
    fn poser_la_question_du_conflit(&mut self, empreinte: u64) {
        let nom = self
            .editor
            .path
            .as_ref()
            .and_then(|chemin| chemin.file_name())
            .map(|nom| nom.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Le document".to_string());
        self.note = Some(crate::app::state::Note::erreur(format!(
            "Sauvegarde en attente : {nom} a été modifié hors de l'application. Vos frappes restent en mémoire."
        )));
        if self.conflit_refuse == Some(empreinte) || self.confirmation.is_some() {
            return;
        }
        self.confirmation = Some(crate::app::state::Confirmation {
            question: format!(
                "{nom} a été modifié hors de l'application. Remplacer sa version par votre texte ? Elle restera dans « sauvegardes/ »."
            ),
            action: Message::SauvegardeForcee(empreinte),
        });
    }
}

/// Ce qui empêche une sauvegarde d'aboutir.
enum SauvegardeRefusee {
    /// Le fichier a changé hors de l'application, avec l'empreinte de ce
    /// changement : elle distingue les conflits entre eux.
    Conflit(u64),

    /// Une erreur d'entrée-sortie, à dire telle quelle.
    Echec(String),
}

/// Nom du projet créé au premier démarrage.
const FIRST_PROJECT: &str = "mon-travail";

/// Un champ de fiche rempli devient une valeur ; le vide devient l'absence.
pub(crate) fn champ_renseigne(valeur: &str) -> Option<String> {
    let valeur = valeur.trim();
    if valeur.is_empty() {
        None
    } else {
        Some(valeur.to_string())
    }
}

pub fn update(state: &mut State, message: Message) -> Task<Message> {
    espace_runtime::update(state, message)
}

/// Le dispatch interne, après la transaction de l'espace.
///
/// Trois étages, dans cet ordre :
/// 1. la porte d'activation — un message dont [`Message::plugin`] nomme un
///    add-on désactivé est ignoré sans note ;
/// 2. la garde d'écriture — un message classé « modifie le projet » est
///    refusé tant qu'aucun verrou n'est tenu ;
/// 3. les routeurs de domaine, puis le match central.
///
/// Les routeurs passent donc après les deux gardes : un message de plugin
/// qui écrit ne contourne jamais la lecture seule.
fn update_interne(state: &mut State, message: Message) -> Task<Message> {
    if (state.menu_contextuel.is_some() || state.wiktionnaire_infobulle.is_some())
        && matches!(
            &message,
            Message::ProjetsVue
                | Message::SaveFile
                | Message::ExportPdf
                | Message::ExportDocx
                | Message::NewFile
                | Message::VueChoisir(_)
                | Message::VueFermer(_)
                | Message::ToggleSidebar
                | Message::ToggleFocusMode
                | Message::ParametresOuvrir
                | Message::MiseEnPageOuvrir
                | Message::PluginsOuvrir
                | Message::AtelierChoisir(_)
                | Message::PaletteOuvrir(_)
                | Message::RechercheOuvrir
                | Message::RechercheApercuOuvrir
                | Message::ModeBasculer
                | Message::ModeTypst
                | Message::SommaireAller { .. }
                | Message::SommaireReplier
                | Message::SommairePlier(_)
                | Message::CompteurBasculer
        )
    {
        state.menu_contextuel = None;
        state.wiktionnaire_infobulle = None;
    }

    // La palette est un petit domaine autonome : elle reçoit ses messages
    // avant les gardes de plugin, puisqu'elle ne touche à aucun plugin.
    if let Some(tache) = crate::app::palette::traiter(state, &message) {
        return tache;
    }

    // Un add-on désactivé ne reçoit plus ses messages : la vue disparaît,
    // et ce qui resterait branché se tait.
    if matches!(message, Message::PersonneImageTelechargee { .. }) {
        return routeur::personnes::traiter(state, message);
    }

    // Un add-on désactivé ne reçoit plus ses messages d'action : la vue
    // disparaît, et ce qui resterait branché se tait. En revanche, fermer ou
    // annuler une modale déjà ouverte reste toujours permis (jamais piégé).
    let est_fermeture_modale = matches!(
        message,
        Message::BiblePanneauFermer
            | Message::BibleNavigateurFermer
            | Message::GlossaireFenetreFermer
            | Message::EditionGlossaireFermer
            | Message::PersonnesFenetreFermer
            | Message::PersonnePanneauFermer
            | Message::PersonneCompletionFermer
            | Message::EditionPersonneFermer
            | Message::EditionReferenceFermer
            | Message::ZoteroLiaisonFermer
            | Message::CalloutFermer
            | Message::ChartFermer
    );
    if let Some(cle) = message.plugin()
        && !state.reglages.fonctionnalites.actif(cle)
        && !est_fermeture_modale
    {
        return Task::none();
    }

    // Toutes les actions qui écrivent dans le projet doivent passer par le
    // même contrôle, y compris les messages issus d'une confirmation.
    let modifie_le_projet = match &message {
        Message::ReferenceSupprimer(_)
        | Message::ReferencesSupprimerTout
        | Message::ReferenceRestaurer(_)
        | Message::BibliographieCreer
        | Message::EditionReferenceEnregistrer
        | Message::GlossaireSupprimer(_)
        | Message::EditionGlossaireEnregistrer
        | Message::PersonnesSupprimer(_)
        | Message::PersonnesInserer(_)
        | Message::PersonnesIndexInserer
        | Message::PersonnePanneauEnregistrer
        | Message::PersonnePanneauInserer
        | Message::PersonneCompletionAccepter(_)
        | Message::EditionPersonneImageChoisie(Some(_))
        | Message::PersonnePanneauImageChoisie(Some(_))
        | Message::EditionPersonneEnregistrer
        | Message::ImageChoisie(Some(_))
        | Message::StyleCslChoisi(_)
        | Message::StyleZoteroChoisi(_)
        | Message::StyleParentTelecharger
        | Message::StyleParentTelecharge(..)
        | Message::BibImporte(Some(_))
        | Message::MiseEnPageAppliquer
        | Message::NormesAppliquerAuDocument(_)
        | Message::NewFile
        | Message::NewChapter
        | Message::DeleteChapter(_)
        | Message::RenameCommit
        | Message::ZoteroDelier
        | Message::ZoteroChoisir(_, _)
        | Message::ZoteroExport(_, _, _, Ok(_))
        | Message::Format(_)
        | Message::FormatDerniereCouleur
        | Message::EspaceInsecable
        | Message::NoteInserer
        | Message::NoteValider
        | Message::FigureInserer
        | Message::EtiquetteInserer
        | Message::RenvoiInserer
        | Message::TitreInserer(_)
        | Message::InsertCitation(_)
        | Message::SommaireInserer
        | Message::BibleIndexInserer
        | Message::BiblePanneauInserer
        | Message::BiblePassage(_)
        | Message::BibliographieSectionInserer
        | Message::GlossaireSectionInserer
        | Message::GlossaireInserer(_)
        | Message::TableauInserer
        | Message::TableauAction { .. }
        | Message::TableauNaviguer(_)
        | Message::TableauInsererColonne
        | Message::TableauInsererLigne
        | Message::TableauSupprimerLigne
        | Message::TableauSupprimerColonne
        | Message::TableauDeplacer(_)
        | Message::TableauAlignerEntete
        | Message::BeautifierTableaux
        | Message::ChartInserer
        | Message::CalloutInserer
        | Message::BlocMonter
        | Message::BlocDescendre
        | Message::RechercheRemplacer
        | Message::RechercheRemplacerTout
        | Message::RechercheRemplacerToutConfirme
        | Message::RestaurationRestaurer
        | Message::CompletionAccept
        | Message::ComposeurTerminer
        | Message::SauvegardeForcee(_)
        | Message::ImportAppliquer => true,
        Message::MenuContextuelExecuter(action) => !matches!(
            action,
            crate::app::message::MenuContextuelAction::Copier
                | crate::app::message::MenuContextuelAction::ToutSelectionner
                | crate::app::message::MenuContextuelAction::Rechercher
                | crate::app::message::MenuContextuelAction::OrthographeAjouterDictionnaire(_)
                | crate::app::message::MenuContextuelAction::OrthographeIgnorerSession(_)
                | crate::app::message::MenuContextuelAction::OrthographeWiktionnaire(_)
                | crate::app::message::MenuContextuelAction::WiktionnaireApercu(_)
        ),
        Message::Editor(iced_code_editor::Message::Tab | iced_code_editor::Message::Enter) => true,
        Message::Editor(message) => crate::editor::EditorState::message_may_change_content(message),
        Message::FileOpened(Some((chemin, _))) => {
            !crate::project::same_file(chemin, &state.project.main)
                && !state
                    .project
                    .document
                    .as_ref()
                    .is_some_and(|document| crate::project::same_file(chemin, document))
        }
        _ => false,
    };
    if modifie_le_projet
        && state.verrou.is_none()
        && !state.espace.verrous.contains_key(&state.project.dir)
    {
        state.geste_confirme = false;
        state.note = Some(crate::app::state::Note::erreur(
            "Projet en lecture seule : fermez l'autre instance avant de modifier ses fichiers.",
        ));
        return Task::none();
    }

    if matches!(message, Message::EspaceInsecable) {
        if state.mode != state::ModeVue::Edition {
            return Task::none();
        }
        return update(
            state,
            Message::Editor(iced_code_editor::Message::Paste("\u{a0}".into())),
        );
    }

    if matches!(message, Message::BibleSurvolQuitter) {
        state.plugins.bible.survol = None;
        state.plugins.bible.survol_candidat = None;
        return Task::none();
    }

    // Le diagnostic des liens cassés ne se contente pas d'un compte : un clic
    // sélectionne le lien fautif dans la source, prêt à être corrigé.
    if let Message::LienInterneAller(reference) = &message {
        return aller_au_lien_interne(state, reference);
    }

    // Les routeurs de domaine passent après la garde : un message de plugin
    // qui écrit dans le projet ne contourne jamais la lecture seule.
    if !matches!(
        message,
        Message::PersonnesSectionReplier
            | Message::ZoteroLierOuvrir
            | Message::ZoteroCollections(_)
            | Message::ZoteroChoisir(_, _)
            | Message::ZoteroExport(_, _, _, _)
            | Message::ZoteroActiverApi
            | Message::ZoteroSynchroniser
            | Message::ZoteroDelier
            | Message::ZoteroLiaisonFermer
            | Message::ZoteroRecherche(_)
    ) {
        match message.plugin() {
            Some(crate::base::valeurs::CLE_GLOSSAIRE) => {
                return routeur::glossaire::traiter(state, message);
            }
            Some(crate::base::valeurs::CLE_PERSONNES) => {
                return routeur::personnes::traiter(state, message);
            }
            Some(crate::base::valeurs::CLE_REFERENCES_BIBLIQUES) => {
                return routeur::bible::traiter(state, message);
            }
            Some(crate::base::valeurs::CLE_BIBLIOGRAPHIE) => {
                return routeur::bibliographie::traiter(state, message);
            }
            _ => {}
        }
    }

    if matches!(
        message,
        Message::AideBasculer
            | Message::OuvrirDossierDonnees
            | Message::OuvrirSauvegardes
            | Message::RestaurationOuvrir
            | Message::RestaurationFermer
            | Message::RestaurationChoisir(_)
            | Message::RestaurationRestaurer
            | Message::CorbeilleOuvrir
            | Message::CorbeilleFermer
            | Message::CorbeilleChoisir(_)
            | Message::CorbeilleRestaurer
            | Message::CorbeilleDossier
            | Message::CorbeilleVider
    ) {
        return routeur::aide::traiter(state, message);
    }

    if matches!(
        message,
        Message::OngletChoisir(_) | Message::OngletFermer(_)
    ) {
        return routeur::onglets::traiter(state, message);
    }

    if matches!(
        message,
        Message::TableauOuvrir
            | Message::TableauTitre(_)
            | Message::TableauRangs(_)
            | Message::TableauColonnes(_)
            | Message::TableauTailleRapide(_, _)
            | Message::TableauAnnuler
            | Message::TableauInserer
            | Message::TableauAction { .. }
            | Message::TableauNaviguer(_)
            | Message::TableauInsererColonne
            | Message::TableauInsererLigne
            | Message::TableauSupprimerLigne
            | Message::TableauSupprimerColonne
            | Message::TableauDeplacer(_)
            | Message::TableauAlignerEntete
            | Message::BeautifierTableaux
    ) {
        return routeur::tableaux::traiter(state, message);
    }

    if matches!(
        message,
        Message::ProjetsVue
            | Message::ProjetCliquer(_)
            | Message::BibliothequeSelectionBasculer(_)
            | Message::BibliothequeToutSelectionner
            | Message::SelectionEtagere(_)
            | Message::BibliothequeFiltre(_)
            | Message::BibliothequeRecherche(_)
            | Message::BibliothequeTri(_)
            | Message::BibliothequeAffichage(_)
            | Message::BibliothequeDragAnnuler
            | Message::BibliothequeEtagereCreationOuvrir(_)
            | Message::SurvolCarteBibliotheque(_)
            | Message::SelectionVider
            | Message::EtagereCreer
            | Message::EtagereMonter(_)
            | Message::EtagereDescendre(_)
            | Message::EtagereSupprimer(_)
            | Message::EtagereRenommerDebut(_)
            | Message::EtagereRenommerChamp(_)
            | Message::EtagereRenommerValider
            | Message::EtagereRenommerAnnuler
            | Message::SelectionNormes
            | Message::NormesLotChoisir(_)
            | Message::NormesLotAccrocher(_)
            | Message::NormesLotAppliquer
            | Message::NormesLotFermer
            | Message::SelectionExporter(_)
            | Message::SelectionExportee(_)
            | Message::VignettesRafraichies(_)
            | Message::MiniatureChoisir(_)
            | Message::MiniaturePrete(_, _)
            | Message::DragCommencer(_)
            | Message::ProjetsRechercheBascule
            | Message::ProjetsEtageChoisie(_)
            | Message::ProjetsFiltreBascule
            | Message::ProjetsRecherche(_)
            | Message::DragSurvol(_)
            | Message::DragSortir(_)
            | Message::DragPoser(_)
            | Message::EtagereBrouillon(_)
            | Message::EtagereDefinir(_, _)
            | Message::ProjetSupprimer(_)
            | Message::ProjetDupliquer(_)
    ) {
        return routeur::projets::traiter(state, message);
    }

    if matches!(
        message,
        Message::PickerCouleurOuvrir
            | Message::PickerCouleurFermer
            | Message::PickerCouleurTeinte(_)
            | Message::PickerCouleurSatVal(_, _)
            | Message::PickerCouleurPourReglage(_)
            | Message::PickerCouleurPourBalise
            | Message::PickerCouleurPourCallout(_)
            | Message::PickerCouleurEnregistrer
            | Message::PickerCouleurAppliquer
            | Message::PickerCouleurHex(_)
            | Message::PickerCouleurRapide(_)
    ) {
        return routeur::couleurs::traiter(state, message);
    }

    if matches!(
        message,
        Message::ThemeEditeurOuvrir
            | Message::ThemeEditeurChoisir(_)
            | Message::ThemeEditeurColorPicker(_)
            | Message::ThemeEditeurChamp(_, _)
            | Message::ThemeEditeurReset
            | Message::ThemeEditeurFermer
            | Message::ThemeEditeurEnregistrer
    ) {
        return routeur::themes_editeur::traiter(state, message);
    }

    if matches!(
        message,
        Message::NormesNom(_)
            | Message::NormesAppliquer(_)
            | Message::NormesEcraser
            | Message::NormesEnregistrer(_)
            | Message::NormesSupprimer(_)
            | Message::NormesSupprimerDemande(_)
            | Message::NormesAppliquerAuDocument(_)
            | Message::NormesExporter(_)
            | Message::NormesFichierImporter
            | Message::NormesFichierImporte(_)
    ) {
        return routeur::normes::traiter(state, message);
    }

    if matches!(
        message,
        Message::ChartOuvrir
            | Message::ChartFermer
            | Message::ChartType(_)
            | Message::ChartTitre(_)
            | Message::ChartSousTitre(_)
            | Message::ChartXLabel(_)
            | Message::ChartYLabel(_)
            | Message::ChartCsv(_)
            | Message::ChartImporter
            | Message::ChartImporte(_)
            | Message::ChartLargeur(_)
            | Message::ChartHauteur(_)
            | Message::ChartPlacement(_)
            | Message::ChartLegende(_)
            | Message::ChartValeurs(_)
            | Message::ChartGrille(_)
            | Message::ChartGraduations(_)
            | Message::ChartPoints(_)
            | Message::ChartAire(_)
            | Message::ChartCourbe(_)
            | Message::ChartDonut(_)
            | Message::ChartAnneau(_)
            | Message::ChartHorizontal(_)
            | Message::ChartInserer
    ) {
        return routeur::chart::traiter(state, message);
    }

    if matches!(
        message,
        Message::CalloutOuvrir
            | Message::CalloutFermer
            | Message::CalloutType(_)
            | Message::CalloutTitre(_)
            | Message::CalloutChamp(_, _)
            | Message::CalloutBascule(_, _)
            | Message::CalloutReinitialiser
            | Message::CalloutInserer
    ) {
        return routeur::callout::traiter(state, message);
    }

    if matches!(
        message,
        Message::ModeBasculer | Message::ModeTypst | Message::NumerosDeLigneBascule
    ) {
        return routeur::modes::traiter(state, message);
    }

    if matches!(message, Message::DeleteChapter(_) | Message::DeleteTheme(_)) {
        return routeur::suppressions::traiter(state, message);
    }

    if matches!(
        message,
        Message::ToggleSidebar
            | Message::FamillesDisponibles(_)
            | Message::AtelierChoisir(_)
            | Message::RaccourciAffecter(..)
            | Message::RaccourcisRetablir
            | Message::WindowResized(_)
            | Message::EditeurViewport(_)
            | Message::WindowOpened(_)
            | Message::ToggleFocusMode
    ) {
        return routeur::fenetre::traiter(state, message);
    }

    if matches!(
        message,
        Message::ListeEnchainer
            | Message::TitreSuivant
            | Message::TitrePrecedent
            | Message::GotoHeading(_)
            | Message::GotoError(_, _)
    ) {
        return routeur::edition::traiter(state, message);
    }

    if matches!(message, Message::MemoryTick | Message::SaveTick) {
        return routeur::ticks::traiter(state, message);
    }

    if matches!(
        message,
        Message::ConfirmationConfirmer | Message::ConfirmationAnnuler
    ) {
        return routeur::confirmation::traiter(state, message);
    }

    if matches!(
        message,
        Message::ModificateursTenus { .. } | Message::Molette(_)
    ) {
        return routeur::entrees::traiter(state, message);
    }

    if matches!(
        message,
        Message::ReglagesFonctionnalite(_, _) | Message::BasculerFonctionnalite(_)
    ) {
        return routeur::addons::traiter(state, message);
    }

    if matches!(
        message,
        Message::TexteApercuPret(..)
            | Message::SelectionApercuAppuyer { .. }
            | Message::SelectionApercuGlisser { .. }
            | Message::SelectionApercuGlisserDepuis { .. }
            | Message::SelectionApercuClic
            | Message::SelectionApercuRelacher
            | Message::SelectionApercuCopier
            | Message::LienApercuActiver(..)
            | Message::RechercheApercuOuvrir
            | Message::RechercheApercuFermer
            | Message::RechercheApercuMotif(..)
            | Message::RechercheApercuSuivant
            | Message::RechercheApercuPrecedent
    ) {
        return routeur::apercu::traiter(state, message);
    }

    match message {
        Message::FermetureDemandee => unreachable!("fermeture traitée par l’espace"),
        Message::RetourDocument(..)
        | Message::VersVue(..)
        | Message::RetourVue(..)
        | Message::VueChoisir(..)
        | Message::VueFermer(..)
        | Message::VueDupliquer
        | Message::Scinder(..)
        | Message::OngletSuivant
        | Message::PanneauSuivant
        | Message::PanneauChoisir(..)
        | Message::PanneauRedimensionner(..)
        | Message::OngletPrendre(..)
        | Message::OngletCible(..)
        | Message::OngletPoser => unreachable!("messages traités par l’espace"),
        // Les projets : le nom en frappe, puis les trois gestes.
        Message::ProjetNom(..)
        | Message::ProjetMeta(..)
        | Message::ProjetDepuisEtagere(..)
        | Message::ProjetNorme(..)
        | Message::ProjetCreer
        | Message::ProjetRenommer(..)
        | Message::ProjetValider
        | Message::ProjetAnnuler
        | Message::ProjetBase(..)
        | Message::ProjetFonctionnalite(..) => crate::app::projet_dialogue::update(state, message),

        // L'accueil de première ouverture.
        Message::AccueilTitre(..)
        | Message::AccueilAuteur(..)
        | Message::AccueilCommencer
        | Message::AccueilPasser => crate::app::accueil::update(state, message),

        // La recherche dans les collections Zotero.
        Message::ZoteroRecherche(filtre) => {
            state.zotero_recherche = filtre;
            Task::none()
        }

        // Le survol d'un onglet ou d'un projet retient la cible.
        Message::SurvolOnglet(id) => {
            state.survol_onglet = id;
            Task::none()
        }

        Message::NoteFermer => {
            state.note = None;
            Task::none()
        }

        Message::ReessayerVerrou => {
            if state.verrou.is_some() {
                state.note = Some(crate::app::state::Note::info(
                    "Ce document est déjà ouvert en écriture.".to_string(),
                ));
                return Task::none();
            }
            match crate::project::Verrou::prendre(&state.project.dir) {
                Ok(verrou) => {
                    state.verrou = Some(verrou);
                    state.note = Some(crate::app::state::Note::info(
                        "Verrou repris : le document est modifiable.".to_string(),
                    ));
                }
                Err(probleme) => {
                    state.note = Some(crate::app::state::Note::erreur(format!(
                        "Impossible de reprendre le verrou : {probleme}"
                    )));
                }
            }
            Task::none()
        }

        Message::SurvolProjet(dir) => {
            state.survol_projet = dir;
            Task::none()
        }

        Message::SommaireReplier => {
            state.sommaire_replie = !state.sommaire_replie;
            Task::none()
        }

        // Aller au titre choisi : le curseur à sa ligne, l'aperçu à sa page
        // quand la composition la connaît. Le panneau liste les titres écrits
        // même sans composition — le clic doit donc marcher sans page.
        Message::SommaireAller { ligne, page } => {
            let Some(path) = state.editor.path.clone() else {
                return Task::none();
            };

            if let Some(page) = page {
                state.render.followed_page = Some(page);
            }

            let aller = crate::app::composeur::jump_to(state, &path, ligne.saturating_sub(1), 0);
            let apercu = match page {
                Some(page) => scroll_preview_to_page(state, page),
                None => Task::none(),
            };

            // Le sommaire est polymorphe : en écriture il mène le curseur à sa
            // ligne, en rendu il amène l'aperçu à sa page. Il ne change jamais
            // de mode tout seul — c'est le lecteur qui décide où il lit.
            Task::batch([aller, apercu])
        }

        // Replier une branche du sommaire, ou la rouvrir.
        Message::SommairePlier(cle) => {
            if !state.sommaire_replies.remove(&cle) {
                state.sommaire_replies.insert(cle);
            }

            Task::none()
        }

        Message::ProjetsSectionReplier => {
            state.projets_section_replie = !state.projets_section_replie;
            Task::none()
        }

        Message::PersonnesSectionReplier => {
            state.personnes_section_replie = !state.personnes_section_replie;
            Task::none()
        }

        Message::PanneauSaisir(module) => {
            state.panneau_glisse = Some(module);
            state.panneau_survol = None;
            Task::none()
        }

        Message::PanneauSurvol(module) => {
            // Le survol ne dit quelque chose que pendant un déplacement.
            if state.panneau_glisse.is_some() {
                state.panneau_survol = Some(module);
            }

            Task::none()
        }

        Message::PanneauPoser => {
            let source = state.panneau_glisse.take();
            let cible = state.panneau_survol.take();
            state.panneau_survol = None;

            if let (Some(source), Some(module)) = (source, cible)
                && source != module
            {
                let mut ordre: Vec<String> =
                    crate::app::state::ordre_du_panneau(&state.panneau_ordre)
                        .into_iter()
                        .map(str::to_string)
                        .collect();

                if let (Some(de), Some(vers)) = (
                    ordre.iter().position(|autre| autre == source),
                    ordre.iter().position(|autre| autre == module),
                ) {
                    let deplace = ordre.remove(de);
                    ordre.insert(vers, deplace);

                    state.panneau_ordre = ordre;
                    // L'ordre appartient à la session, pas au projet : il
                    // survit au redémarrage sans entrer dans le document.
                    state.save_session();

                    state.note = Some(crate::app::state::Note::info(format!(
                        "« {} » prend la place de « {} ».",
                        crate::app::state::libelle_du_module(source),
                        crate::app::state::libelle_du_module(module)
                    )));
                }
            }

            Task::none()
        }

        Message::ZoteroDelier => {
            if state.geste_confirme {
                state.geste_confirme = false;
                return liaison_zotero(state, Message::ZoteroDelier);
            }

            state.confirmation = Some(crate::app::state::Confirmation {
                question: "Délier ce projet de Zotero ? Il retrouvera sa bibliothèque locale."
                    .to_string(),
                action: Message::ZoteroDelier,
            });

            Task::none()
        }

        // Un clic avalé par un voile de fenêtre.
        Message::Rien => Task::none(),

        // La page des paramètres de l'application a son module : elle ne
        // partage rien avec les normes du document.
        Message::ParametresOuvrir
        | Message::ParametresFermer
        | Message::ParametresPanneau(_)
        | Message::ParametresBasculeOutilsMiseEnPage
        | Message::ParametresBasculeOutilsInsertion
        | Message::ParametresModeTheme(_)
        | Message::CompteurBasculer
        | Message::CompteurFermer
        | Message::CompteurMode(_)
        | Message::CompteurOption(_)
        | Message::CompteurPrereglage(_)
        | Message::OrthographeBasculer
        | Message::OrthographeLangue(_)
        | Message::OrthographeBasculeRepetitions
        | Message::OrthographeBasculeMajuscules
        | Message::OrthographeBasculeTypographie
        | Message::OrthographeSaisieDictionnaire(_)
        | Message::OrthographeAjouterDictionnaire(_)
        | Message::OrthographeRetirerDictionnaire(_)
        | Message::OrthographeWiktionnaire(_)
        | Message::WiktionnaireApercu { .. }
        | Message::WiktionnaireCharge { .. }
        | Message::WiktionnaireFermer => crate::app::routeur::parametres::traiter(state, message),
        Message::OrthographeCorriger { .. }
        | Message::OrthographeRemplacerTout { .. }
        | Message::OrthographeIgnorerSession(_)
        | Message::OrthographeSuivante
        | Message::OrthographePrecedente
        | Message::OrthographeCorrigerPremiere
        | Message::OrthographeAjouterPremiere
        | Message::OrthographePasserPremiere
        | Message::WiktionnaireMotCurseur
        | Message::WiktionnaireOuvrirCurseur => crate::app::saisie::update(state, message),

        // Les réglages de la mise en page et les métadonnées ont leur module.
        Message::MiseEnPageOuvrir
        | Message::PluginsOuvrir
        | Message::ReglagesBasculerPlugins(_)
        | Message::MiseEnPageFermer
        | Message::MetaChamp(_, _, _)
        | Message::MetaAjouter
        | Message::MetaProfilNom(_)
        | Message::MetaProfilActiver(_)
        | Message::MetaProfilEnregistrer(_)
        | Message::MetaProfilSupprimer(_)
        | Message::MetaRemplacer
        | Message::MetaSupprimer(_)
        | Message::MiseEnPageChamp(_, _)
        | Message::MiseEnPageMolette(_, _)
        | Message::MiseEnPageBascule(_)
        | Message::MiseEnPagePanneau(_)
        | Message::MiseEnPagePanneauPlugins(_)
        | Message::MiseEnPageRecherche(_)
        | Message::MiseEnPageAller { .. }
        | Message::MiseEnPageTypographieDefaut(_)
        | Message::MiseEnPageAccrocher(_)
        | Message::MiseEnPageAppliquer
        | Message::MiseEnPageImporter
        | Message::MiseEnPageImportee(_)
        | Message::MiseEnPageExporter
        | Message::MiseEnPageDestination(_, _)
        | Message::MiseEnPageNote(_)
        | Message::EntetePiedImage(_)
        | Message::EntetePiedImageChoisie(_, _)
        | Message::CalloutPresetChoisir(_)
        | Message::CalloutPresetChamp(_, _, _)
        | Message::CalloutPresetBascule(_, _, _)
        | Message::CalloutPresetAjouter
        | Message::CalloutPresetSupprimer(_) => {
            crate::app::reglages::update(state, message).unwrap_or_else(Task::none)
        }

        // Le domaine des fichiers et du projet a son module.
        Message::FigureInserer
        | Message::EtiquetteInserer
        | Message::RenvoiInserer
        | Message::SaveFile
        | Message::SauvegardeForcee(_)
        | Message::ImportAppliquer
        | Message::SaveAs
        | Message::FileSaved(_)
        | Message::ExportPdf
        | Message::PdfDestination(_)
        | Message::PdfExported(_)
        | Message::ProjetExportTw
        | Message::ProjetTwExporte(_)
        | Message::ProjetImportTw
        | Message::ProjetTwImporte(_)
        | Message::ProjetExportPortable
        | Message::ProjetPortableExporte(_)
        | Message::ProjetImportSauvegarde
        | Message::ProjetImportChoisi(_)
        | Message::ProjetImportConfirmer(_, _)
        | Message::ProjetImporte(..)
        | Message::ExportMarkdown
        | Message::ExportMarkdownChoisi(_)
        | Message::ExportMarkdownStandard
        | Message::ExportMarkdownStandardChoisi(_)
        | Message::ExportDocx
        | Message::ChapterOpened(..)
        | Message::CalloutFermer
        | Message::CalloutInserer
        | Message::CalloutOuvrir
        | Message::CalloutTitre(_)
        | Message::CalloutType(_)
        | Message::ImageInserer
        | Message::NewProject
        | Message::OpenChapter(..)
        | Message::OpenFile
        | Message::RefreshProject
        | Message::RenameCancel
        | Message::RenameChanged(..)
        | Message::StartRename(..)
        | Message::StyleCslImporter
        | Message::FileOpened(..)
        | Message::OuvrirLeFichier(..)
        | Message::ImageChoisie(..)
        | Message::InsertCitation(..)
        | Message::NewChapter
        | Message::NewFile
        | Message::RenameCommit
        | Message::SommaireInserer
        | Message::StyleCslChoisi(..)
        | Message::StyleParentTelecharger
        | Message::StyleParentTelecharge(..)
        | Message::StyleZoteroChoisi(..)
        | Message::OpenProject(..)
        | Message::NoteInserer
        | Message::NoteTexte(..)
        | Message::NoteValider
        | Message::NoteAnnuler
        | Message::ExportDocxChoisi(_)
        | Message::ExportDocxTermine(_, _) => crate::app::fichiers::update(state, message),

        Message::ZoteroLierOuvrir
        | Message::ZoteroCollections(_)
        | Message::ZoteroChoisir(_, _)
        | Message::ZoteroExport(_, _, _, _)
        | Message::ZoteroActiverApi
        | Message::ZoteroSynchroniser
        | Message::ZoteroLiaisonFermer => liaison_zotero(state, message),

        Message::SystemTheme(_)
        | Message::CycleTheme
        | Message::RefreshThemes
        | Message::OpenThemesFolder
        | Message::SelectTheme(_)
        | Message::LoadTheme
        | Message::ThemeLoaded(_)
        | Message::ThemesLivresRestaurer
        | Message::ThemesLivresEcrire => crate::app::themes::update(state, message),

        // Le rendu : compilation, aperçu, zoom et défilement de la vue.
        Message::RenduInitialiser
        | Message::RenderTick
        | Message::RenderDone(..)
        | Message::PdfApercu(..)
        | Message::PdfDocumentPret(..)
        | Message::PageRendered(..)
        | Message::ViewportChanged(..)
        | Message::ApercuGlisse
        | Message::PreviewZoom(..)
        | Message::PreviewZoomStep(..)
        | Message::TogglePreview
        | Message::TogglePreviewSync
        | Message::SetPreviewPosition(..)
        | Message::SplitterPressed(..)
        | Message::SplitterReleased
        | Message::MouseMoved(..)
        | Message::ScaleFactor(..) => crate::app::rendu::update(state, message),

        Message::GoToDefinition => {
            // Le saut venait du serveur, qui part (feuille de route).
            Task::none()
        }

        Message::ShowHover => {
            // Le survol venait du serveur, qui part (feuille de route).
            Task::none()
        }

        Message::RechercheOuvrir
        | Message::RechercheOuvrirRemplacer
        | Message::RechercheFermer
        | Message::RechercheMotif(_)
        | Message::RechercheBasculerMode
        | Message::RechercheBasculerCasse
        | Message::RechercheBasculerMotEntier
        | Message::RechercheBasculerRemplacer
        | Message::RechercheBasculerListe
        | Message::RechercheBasculerPortee
        | Message::RechercheProjetOuvrir(..)
        | Message::RechercheProjetResultats(..)
        | Message::RechercheRemplacement(_)
        | Message::RechercheSuivant
        | Message::RecherchePrecedent
        | Message::RechercheRemplacer
        | Message::RechercheRemplacerTout
        | Message::RechercheRemplacerToutConfirme
        | Message::RechercheAller(_) => recherche(state, message),

        // Émis par l'espace, traité dans la vue active.
        Message::ProjetModeleBascule => unreachable!("message traité par l’espace"),

        Message::Editor(..)
        | Message::TitreInserer(..)
        | Message::Format(..)
        | Message::FormatDerniereCouleur
        | Message::ListeIndenter
        | Message::ListeDesindenter
        | Message::ListeMonter
        | Message::ListeDescendre
        | Message::ComposeurSaisie(..)
        | Message::ComposeurAvancer
        | Message::ComposeurRevenir
        | Message::ComposeurTerminer
        | Message::ComposeurFermer
        | Message::ComposeurDeplacer(..)
        | Message::ComposeurPrendre(..)
        | Message::ComposeurChoisir(..)
        | Message::CompletionMove(..)
        | Message::CompletionAccept
        | Message::CompletionChercher(..)
        | Message::CompletionPick(..)
        | Message::CompletionDismiss
        | Message::BlocMonter
        | Message::BlocDescendre
        | Message::MenuContextuelExecuter(_)
        | Message::MenuContextuelFermer => crate::app::saisie::update(state, message),

        Message::RawKey(key, modifiers) => handle_shortcut(state, key, modifiers),

        _ => Task::none(),
    }
}

/// Titre par défaut d'un nouveau chapitre.
///
/// « Chapitre N » avec N après le dernier numéro utilisé : le titre est une
/// amorce à réécrire, pas une décision à prendre avant d'écrire.
fn default_chapter_title(project: &crate::project::Project) -> String {
    // Le numéro vient du disque, comme celui du nom de fichier : sans cela, le
    // titre proposé et le nom réel pourraient annoncer deux numéros différents.
    format!("Chapitre {}", crate::project::next_chapter_order(project))
}

/// Nom libre pour un nouveau projet.
///
/// « projet », puis « projet-2 », etc. : un nom doit exister avant d'être
/// choisi, sinon créer un projet écraserait le précédent.
fn next_project_name(projects: &[crate::project::Project]) -> String {
    for n in 1..=1000 {
        let name = if n == 1 {
            "projet".to_string()
        } else {
            format!("projet-{n}")
        };

        if !projects.iter().any(|project| project.name == name) {
            return name;
        }
    }

    "projet-final".to_string()
}

/// Raccourcis globaux : Ctrl+S/N/O/E.
///
/// Ils n'agissent que sur des événements qu'aucun widget n'a consommés, donc
/// jamais en conflit avec les raccourcis propres de l'éditeur.
/// Le panneau de liaison à Zotero : ouvrir, lire, choisir, et ce qui cloche.
/// La recherche : chercher, naviguer, remplacer.
///
/// Tout le travail est dans [`crate::app::recherche`], qui ne voit ni
/// l'éditeur ni l'écran ; ici ne se font que les gestes.
fn recherche(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::RechercheOuvrir => {
            // La commande a le même sens que `Ctrl+F` : en rendu, elle ouvre
            // la recherche du PDF, pas celle de la source.
            if state.mode == crate::app::state::ModeVue::Rendu {
                if let Some(etat) = state.recherche.as_mut() {
                    etat.jeton
                        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
                state.recherche = None;
                state.editor.editor.effacer_recherche_silencieuse();
                state.render.recherche_apercu.ouvrir();
                return iced::widget::operation::focus(crate::ui::preview::id_recherche_apercu());
            }
            let mut initial = state.recherche.clone().unwrap_or_default();
            if let Some(selection) = state.editor.editor.selected_text() {
                let s = selection.trim();
                if !s.is_empty() && !s.contains('\n') && s.len() <= 120 {
                    initial.motif = s.to_string();
                }
            }
            state.recherche = Some(initial);
            // La boîte de dialogue propre à l'éditeur ne doit pas s'ajouter
            // à la nôtre : on la referme avant d'installer le surlignage.
            let _ = state.editor.editor.close_search_dialog();

            return Task::batch([
                rafraichir_la_recherche(state),
                iced::widget::operation::focus(crate::ui::recherche::id_du_motif()),
            ]);
        }

        Message::RechercheOuvrirRemplacer => {
            if state.mode == crate::app::state::ModeVue::Rendu {
                return crate::app::update(state, Message::RechercheOuvrir);
            }
            if let Some(etat) = state.recherche.as_mut() {
                etat.remplacer_ouvert = true;
            } else {
                let mut initial = crate::app::recherche::Recherche {
                    remplacer_ouvert: true,
                    ..Default::default()
                };
                if let Some(selection) = state.editor.editor.selected_text() {
                    let s = selection.trim();
                    if !s.is_empty() && !s.contains('\n') && s.len() <= 120 {
                        initial.motif = s.to_string();
                    }
                }
                state.recherche = Some(initial);
            }
            let _ = state.editor.editor.close_search_dialog();
            return Task::batch([
                rafraichir_la_recherche(state),
                iced::widget::operation::focus(crate::ui::recherche::id_du_motif()),
            ]);
        }

        Message::RechercheFermer => {
            if let Some(etat) = state.recherche.as_mut() {
                etat.jeton
                    .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            }
            state.recherche = None;
            state.editor.editor.effacer_recherche_silencieuse();
            return crate::app::palette::redonner_le_clavier(state);
        }

        Message::RechercheMotif(motif) => {
            if let Some(etat) = state.recherche.as_mut() {
                etat.motif = motif;
            }

            return rafraichir_la_recherche(state);
        }

        Message::RechercheBasculerMode => {
            if let Some(etat) = state.recherche.as_mut() {
                etat.mode_regex = !etat.mode_regex;
            }

            return rafraichir_la_recherche(state);
        }

        Message::RechercheBasculerCasse => {
            if let Some(etat) = state.recherche.as_mut() {
                etat.respecter_casse = !etat.respecter_casse;
            }

            return rafraichir_la_recherche(state);
        }

        Message::RechercheBasculerMotEntier => {
            if let Some(etat) = state.recherche.as_mut() {
                etat.mot_entier = !etat.mot_entier;
            }

            return rafraichir_la_recherche(state);
        }

        Message::RechercheBasculerRemplacer => {
            if let Some(etat) = state.recherche.as_mut() {
                etat.remplacer_ouvert = !etat.remplacer_ouvert;
            }
            return Task::none();
        }

        Message::RechercheBasculerListe => {
            if let Some(etat) = state.recherche.as_mut() {
                etat.liste_ouverte = !etat.liste_ouverte;
            }
            return Task::none();
        }

        Message::RechercheBasculerPortee => {
            if let Some(etat) = state.recherche.as_mut() {
                etat.portee_projet = !etat.portee_projet;
                etat.resultats_projet.clear();
                etat.occurrences.clear();
                etat.apercu.clear();
                etat.liste_document.clear();
                etat.courante = 0;
            }

            return rafraichir_la_recherche(state);
        }

        Message::RechercheAller(rang) => {
            let Some(etat) = state.recherche.as_mut() else {
                return Task::none();
            };
            let Some((debut, fin)) = etat.occurrences.get(rang).copied() else {
                return Task::none();
            };

            etat.courante = rang;

            return state
                .editor
                .selectionner_plage(debut, fin)
                .map(Message::Editor);
        }

        Message::RechercheProjetOuvrir(chemin, debut, fin) => {
            let chemin = state.project.dir.join(chemin);
            if state
                .editor
                .path
                .as_ref()
                .is_some_and(|p| crate::project::same_file(p, &chemin))
            {
                state.editor.editor.request_focus();
                return state
                    .editor
                    .selectionner_plage(debut, fin)
                    .map(Message::Editor);
            }
            let Ok(contenu) = std::fs::read_to_string(&chemin) else {
                state.note = Some(crate::app::state::Note::erreur(format!(
                    "{} ne se lit pas : le résultat n'est plus là.",
                    chemin.display()
                )));
                return Task::none();
            };
            state.open_document(chemin, contenu, false);
            state.editor.editor.request_focus();
            return state
                .editor
                .selectionner_plage(debut, fin)
                .map(Message::Editor);
        }

        Message::RechercheProjetResultats(projet, generation, resultats) => {
            let projet_actuel = state.project.dir.clone();
            let Some(etat) = state.recherche.as_mut() else {
                return Task::none();
            };
            if etat.generation != generation || !etat.portee_projet || projet != projet_actuel {
                return Task::none();
            }
            etat.occurrences.clear();
            etat.apercu.clear();
            etat.courante = 0;
            match resultats {
                Ok(resultats) => {
                    etat.resultats_projet = resultats;
                    etat.erreur = None;
                }
                Err(erreur) => {
                    etat.resultats_projet = Vec::new();
                    etat.erreur = Some(erreur);
                }
            }
        }

        Message::RechercheRemplacement(remplacement) => {
            if let Some(etat) = state.recherche.as_mut() {
                etat.remplacement = remplacement;
            }
        }

        Message::RechercheSuivant => return sauter_dans_la_recherche(state, 1),
        Message::RecherchePrecedent => return sauter_dans_la_recherche(state, -1),
        Message::RechercheRemplacer => return remplacer_courant(state),
        Message::RechercheRemplacerTout => return demander_le_remplacement_total(state),
        Message::RechercheRemplacerToutConfirme => return remplacer_tout(state),

        _ => {}
    }

    Task::none()
}

/// Recompte les occurrences du motif dans le texte, ou lance la recherche
/// projet hors du fil d'affichage. Seule la réponse de la dernière
/// génération est appliquée.
pub(crate) fn rafraichir_la_recherche(state: &mut State) -> Task<Message> {
    let Some((portee, mode, respecter_casse, mot_entier, motif, remplacement)) =
        state.recherche.as_ref().map(|etat| {
            (
                etat.portee_projet,
                etat.mode_regex,
                etat.respecter_casse,
                etat.mot_entier,
                etat.motif.clone(),
                etat.remplacement.clone(),
            )
        })
    else {
        return Task::none();
    };

    if portee {
        let mut tampons = std::collections::HashMap::new();
        if let Some(ref chemin) = state.editor.path {
            tampons.insert(chemin.clone(), state.editor.content());
        }
        for vue in state.espace.vues.values() {
            if let Some(ref chemin) = vue.editor.path {
                tampons
                    .entry(chemin.clone())
                    .or_insert_with(|| vue.editor.content());
            }
        }
        let (generation, jeton) = {
            let etat = state.recherche.as_mut().expect("recherche ouverte");
            etat.generation = etat.generation.wrapping_add(1);
            let generation = etat.generation;
            etat.jeton.store(generation, Ordering::Relaxed);
            etat.erreur = None;
            (generation, etat.jeton.clone())
        };
        let dossier = state.project.dir.clone();
        let projet = dossier.clone();
        let _ = state.editor.editor.close_search_dialog();
        return Task::perform(
            async move {
                smol::Timer::after(std::time::Duration::from_millis(180)).await;
                if jeton.load(Ordering::Relaxed) != generation {
                    return Ok(Vec::new());
                }
                crate::app::recherche::chercher_dans_projet_annulable_avec_tampons(
                    &dossier,
                    crate::app::recherche::Criteres {
                        mode_regex: mode,
                        respecter_casse,
                        mot_entier,
                    },
                    &motif,
                    &jeton,
                    generation,
                    &tampons,
                )
            },
            move |resultats| {
                Message::RechercheProjetResultats(projet.clone(), generation, resultats)
            },
        );
    }

    let texte = state.editor.content();
    let curseur = state.editor.cursor_offset();
    let trouve = crate::app::recherche::occurrences_options(
        mode,
        respecter_casse,
        mot_entier,
        &motif,
        &texte,
    );
    let apercu = crate::app::recherche::apercu_options(
        mode,
        respecter_casse,
        mot_entier,
        &motif,
        &remplacement,
        &texte,
    );

    let etat = state.recherche.as_mut().expect("recherche ouverte");
    etat.resultats_projet.clear();

    match trouve {
        Ok(occurrences) => {
            etat.courante = occurrences
                .iter()
                .position(|&(debut, _)| debut >= curseur)
                .unwrap_or(0);
            etat.occurrences = occurrences;
            etat.erreur = None;
        }
        Err(erreur) => {
            etat.courante = 0;
            etat.occurrences = Vec::new();
            etat.erreur = Some(erreur);
        }
    }

    etat.apercu = apercu.unwrap_or_default();
    etat.liste_document = crate::app::recherche::liste_document(&texte, &etat.occurrences);

    if etat.motif.is_empty() || etat.occurrences.is_empty() {
        state.editor.editor.effacer_recherche_silencieuse();
    } else {
        let mut debuts_lignes = vec![0usize];
        for (idx, b) in texte.bytes().enumerate() {
            if b == b'\n' {
                debuts_lignes.push(idx + 1);
            }
        }
        let occs_visuelles: Vec<(usize, usize, usize)> = etat
            .occurrences
            .iter()
            .filter_map(|&(debut, fin)| {
                let ligne_1 = debuts_lignes.partition_point(|&d| d <= debut);
                let ligne = ligne_1.checked_sub(1)?;
                let deb_ligne = debuts_lignes[ligne];
                let col = texte[deb_ligne..debut].chars().count();
                let len = texte[debut..fin].chars().count().max(1);
                Some((ligne, col, len))
            })
            .collect();
        state.editor.editor.set_search_occurrences(
            etat.motif.clone(),
            occs_visuelles,
            Some(etat.courante),
        );
    }

    sauter_dans_la_recherche(state, 0)
}

/// Va à l'occurrence voulue, et la montre dans l'éditeur.
fn sauter_dans_la_recherche(state: &mut State, direction: i8) -> Task<Message> {
    let Some(etat) = state.recherche.as_mut() else {
        return Task::none();
    };

    if etat.portee_projet || etat.occurrences.is_empty() {
        return Task::none();
    }

    let total = etat.occurrences.len();
    if direction > 0 {
        etat.courante = (etat.courante + 1) % total;
    } else if direction < 0 {
        etat.courante = (etat.courante + total - 1) % total;
    }

    let (debut, fin) = etat.occurrences[etat.courante];
    let courante = etat.courante;

    state.editor.editor.set_search_current_match(Some(courante));

    state
        .editor
        .selectionner_plage(debut, fin)
        .map(Message::Editor)
}

/// Remplace l'occurrence courante — les groupes du motif y sont rappelés.
fn remplacer_courant(state: &mut State) -> Task<Message> {
    let Some(etat) = state.recherche.as_ref() else {
        return Task::none();
    };

    let Some((debut, fin)) = etat.occurrences.get(etat.courante).copied() else {
        return Task::none();
    };

    let (motif, remplacement) = (etat.motif.clone(), etat.remplacement.clone());
    let texte = state.editor.content();

    let neuf = crate::app::recherche::remplacement_options(
        crate::app::recherche::Criteres {
            mode_regex: etat.mode_regex,
            respecter_casse: etat.respecter_casse,
            mot_entier: etat.mot_entier,
        },
        &motif,
        &remplacement,
        &texte,
        (debut, fin),
    );

    match neuf {
        Ok(neuf) => {
            let tache = state
                .editor
                .replace_span(debut, fin, &neuf)
                .map(Message::Editor);
            Task::batch([tache, rafraichir_la_recherche(state)])
        }
        Err(erreur) => {
            state.note = Some(crate::app::state::Note::erreur(erreur));
            Task::none()
        }
    }
}

/// Demande le remplacement total : la question dit le compte, et le geste
/// n'a lieu qu'après le mot. Une annulation unique remet tout.
fn demander_le_remplacement_total(state: &mut State) -> Task<Message> {
    let Some(etat) = state.recherche.as_ref() else {
        return Task::none();
    };

    // Le compte est recalculé sur le texte d'aujourd'hui : la barre peut
    // dater d'avant une frappe, et la question doit dire le vrai nombre.
    let (mode_regex, respecter_casse, mot_entier, motif) = (
        etat.mode_regex,
        etat.respecter_casse,
        etat.mot_entier,
        etat.motif.clone(),
    );
    let texte = state.editor.content();
    let Ok(occurrences) = crate::app::recherche::occurrences_options(
        mode_regex,
        respecter_casse,
        mot_entier,
        &motif,
        &texte,
    ) else {
        return Task::none();
    };

    let compte = occurrences.len();
    if compte == 0 {
        return Task::none();
    }

    let question = if compte == 1 {
        "Remplacer l'occurrence trouvée ? Une seule annulation remet tout.".to_string()
    } else {
        format!("Remplacer les {compte} occurrences trouvées ? Une seule annulation remet tout.")
    };

    state.confirmation = Some(crate::app::state::Confirmation {
        question,
        action: Message::RechercheRemplacerToutConfirme,
    });

    Task::none()
}

/// Remplace tout, d'un geste, une fois la question répondue.
fn remplacer_tout(state: &mut State) -> Task<Message> {
    // La question est répondue : le panneau se referme, même si le message
    // arrive sans être passé par le bouton du panneau.
    state.confirmation = None;

    let Some(etat) = state.recherche.as_ref() else {
        return Task::none();
    };

    let (motif, remplacement) = (etat.motif.clone(), etat.remplacement.clone());
    let texte = state.editor.content();

    let neuf = crate::app::recherche::remplacer_tout_options(
        etat.mode_regex,
        etat.respecter_casse,
        etat.mot_entier,
        &motif,
        &remplacement,
        &texte,
    );

    match neuf {
        Ok((neuf, compte)) => {
            let occs = crate::app::recherche::occurrences_options(
                etat.mode_regex,
                etat.respecter_casse,
                etat.mot_entier,
                &motif,
                &texte,
            )
            .unwrap_or_default();
            let tache = if let (Some(&(d, _)), Some(&(_, f))) = (occs.first(), occs.last()) {
                let diff = neuf.len() as isize - texte.len() as isize;
                let nouvelle_fin = (f as isize + diff).max(d as isize) as usize;
                state
                    .editor
                    .replace_span(d, f, &neuf[d..nouvelle_fin])
                    .map(Message::Editor)
            } else {
                Task::none()
            };

            // Le compte est celui du remplacement, pas celui de l'aperçu :
            // si le texte a bougé depuis la dernière recherche, la note dit
            // ce qui a vraiment eu lieu.
            let note = if compte == 1 {
                "1 occurrence remplacée.".to_string()
            } else {
                format!("{compte} occurrences remplacées.")
            };
            state.note = Some(crate::app::state::Note::info(note));

            Task::batch([tache, rafraichir_la_recherche(state)])
        }
        Err(erreur) => {
            state.note = Some(crate::app::state::Note::erreur(erreur));
            Task::none()
        }
    }
}

pub(crate) fn liaison_zotero(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::ZoteroLierOuvrir => {
            // Le panneau sert aussi à changer de collection : une collection
            // déjà liée n'est pas un deuxième chef, c'est un lien qu'on
            // remplace. L'écriture n'a lieu qu'après le choix et l'export.
            state.liaison = Some(crate::app::state::LiaisonZotero::Chargement);

            Task::perform(
                async { crate::zotero::client::collections() },
                Message::ZoteroCollections,
            )
        }

        Message::ZoteroCollections(resultat) => match resultat {
            Ok(collections) => {
                state.liaison = Some(crate::app::state::LiaisonZotero::Choix(collections));
                Task::none()
            }
            Err(erreur) => {
                // Le réglage d'API est le seul désordre qu'on puisse
                // réparer soi-même — et le préparer avant même le premier
                // lancement de Zotero est le meilleur accueil : le panneau
                // propose le geste dans les deux cas.
                let reglable = matches!(
                    erreur,
                    crate::zotero::client::Erreur::ApiFermee
                        | crate::zotero::client::Erreur::Injoignable(_)
                );

                state.liaison = Some(crate::app::state::LiaisonZotero::Erreur {
                    motif: erreur.to_string(),
                    reglable,
                });

                Task::none()
            }
        },

        Message::ZoteroActiverApi => {
            match crate::zotero::activer_l_api_locale() {
                Ok(profils) => {
                    state.note = Some(crate::app::state::Note::info(format!(
                        "Réglage posé dans {} profil(s) : redémarrez Zotero — ou cochez la case dans Zotero → Réglages → Avancé — puis « Réessayer ».",
                        profils.len()
                    )));

                    // La piste est tracée : on retente aussitôt, au cas où
                    // la case serait déjà prise.
                    return Task::perform(
                        async { crate::zotero::client::collections() },
                        Message::ZoteroCollections,
                    );
                }
                Err(erreur) => {
                    state.note = Some(crate::app::state::Note::erreur(erreur));
                }
            }

            Task::none()
        }

        Message::ZoteroSynchroniser => {
            // La collection bouge avec Zotero : l'export du projet suit.
            let Some(lien) = state.project.zotero.clone() else {
                return Task::none();
            };

            let (demande, rendu, projet) = (
                lien.cle.clone(),
                (lien.cle, lien.nom),
                state.project.dir.clone(),
            );

            Task::perform(
                async move { crate::zotero::client::bibtex(&demande).map_err(|e| e.to_string()) },
                move |resultat| Message::ZoteroExport(rendu.0, rendu.1, projet.clone(), resultat),
            )
        }

        Message::ZoteroChoisir(cle, nom) => {
            // Changer de collection remplace la bibliographie liée : les
            // citations de l'ancienne collection peuvent ne plus se résoudre.
            // Le choix est donc confirmé quand un lien existe déjà.
            if state.project.zotero.is_some() && !state.geste_confirme {
                state.confirmation = Some(crate::app::state::Confirmation {
                    question: format!(
                        "Remplacer la collection Zotero liée par « {nom} » ? Les citations écrites depuis l'ancienne collection peuvent ne plus se résoudre."
                    ),
                    action: Message::ZoteroChoisir(cle, nom),
                });

                return Task::none();
            }

            state.geste_confirme = false;

            // L'export vient de Zotero : on le demande avant d'écrire quoi
            // que ce soit au projet.
            state.liaison = Some(crate::app::state::LiaisonZotero::Chargement);

            let (demande, rendu, projet) = (cle.clone(), (cle, nom), state.project.dir.clone());

            Task::perform(
                async move { crate::zotero::client::bibtex(&demande).map_err(|e| e.to_string()) },
                move |resultat| Message::ZoteroExport(rendu.0, rendu.1, projet.clone(), resultat),
            )
        }

        Message::ZoteroExport(cle, nom, projet, resultat) => {
            // La requête est rattachée au projet demandeur : si l'on a
            // changé de projet en cours de route, rien ne s'écrit ici —
            // jamais dans un projet qui n'a rien demandé.
            if projet != state.project.dir {
                state.liaison = None;
                state.note = Some(crate::app::state::Note::info(
                    "La synchronisation Zotero visait un autre projet : rien n'a été écrit dans celui-ci.",
                ));

                return Task::none();
            }

            match resultat {
                Ok(bibtex) => {
                    let dir = state.project.dir.clone();

                    // Les clés se stabilisent avant l'écriture : une clé
                    // attribuée ne bouge plus, quoi que la collection devienne.
                    // Les clés de la bibliothèque locale sont prises d'abord —
                    // une notice Zotero ne vient jamais heurter un livre tenu
                    // par l'écrivain lui-même.
                    let mut pris = std::collections::BTreeSet::new();

                    for entree in &state.bibliography {
                        pris.insert(entree.key.clone());
                    }

                    let chemin = dir.join("citations.json");
                    let mut trousseau = crate::zotero::keys::Keyring::load(&chemin);
                    let bibtex = trousseau.stabiliser(&bibtex, &pris);

                    // La transaction : clés, bibliothèque et liaison — les
                    // trois fichiers produits, ensemble ou pas du tout. Jamais
                    // de clés revendiquées sans bibliothèque, ni de liaison
                    // sans clés.
                    let ecrits = {
                        let cles = trousseau.texte();
                        let liaison = crate::zotero::Lien { cle, nom }.texte();

                        match (cles, liaison) {
                            (Ok(cles), Ok(liaison)) => vec![
                                (chemin.clone(), cles),
                                (dir.join("references-zotero.bib"), bibtex),
                                (dir.join("zotero.json"), liaison),
                            ],
                            (Err(erreur), _) | (_, Err(erreur)) => {
                                state.liaison = Some(crate::app::state::LiaisonZotero::Erreur {
                                    motif: format!(
                                        "La bibliothèque n'a pas pu être préparée (rien n'a changé) : {erreur}"
                                    ),
                                    reglable: false,
                                });

                                return Task::none();
                            }
                        }
                    };

                    if let Err(erreur) = crate::project::ecrire_en_transaction(&ecrits) {
                        state.liaison = Some(crate::app::state::LiaisonZotero::Erreur {
                            motif: format!(
                                "La bibliothèque n'a pas pu être écrite (rien n'a changé) : {erreur}"
                            ),
                            reglable: false,
                        });

                        return Task::none();
                    }

                    // Le document cite les bibliothèques du projet : sans
                    // cela, les citations Zotero sont introuvables et un
                    // `references.bib` manquant casse la compilation
                    // (bug-report-9).
                    let main_typ = dir.join("main.typ");

                    if let Ok(contenu) = std::fs::read_to_string(&main_typ)
                        && let Some(branche) =
                            crate::project::model::brancher_les_bibliographies(&dir, &contenu)
                        && let Err(erreur) =
                            crate::services::stockage::ecrire_atomique(&main_typ, &branche)
                    {
                        state.note = Some(crate::app::state::Note::erreur(format!(
                            "La bibliographie n'a pas pu être branchée dans main.typ : {erreur}"
                        )));
                    }

                    // La liaison est faite : le projet la porte, et la
                    // bibliothèque montrée devient celle de Zotero — lue, jamais
                    // écrite.
                    state.project = crate::project::load(&dir);
                    state.bibliography = state
                        .project
                        .bibliography
                        .as_ref()
                        .map(|path| crate::project::parse_bibliography(path))
                        .unwrap_or_default();
                    state.zotero = crate::zotero::Etat {
                        source: crate::zotero::Source::Zotero,
                    };
                    state.liaison = None;

                    Task::none()
                }
                Err(erreur) => {
                    state.liaison = Some(crate::app::state::LiaisonZotero::Erreur {
                        motif: erreur,
                        reglable: false,
                    });
                    Task::none()
                }
            }
        }

        Message::ZoteroDelier => {
            let dir = state.project.dir.clone();
            let destination = crate::zotero::delier(&dir);

            if let Some(destination) = destination {
                state.note = Some(crate::app::state::Note::info(format!(
                    "Liaison déplacée vers la corbeille : {}",
                    destination.display()
                )));
            }

            state.project = crate::project::load(&dir);
            state.bibliography = state
                .project
                .bibliography
                .as_ref()
                .map(|path| crate::project::parse_bibliography(path))
                .unwrap_or_default();
            state.zotero = crate::zotero::Etat::default();
            state.liaison = None;

            Task::none()
        }

        Message::ZoteroLiaisonFermer => {
            state.liaison = None;
            state.editor.editor.request_focus();
            Task::none()
        }

        _ => Task::none(),
    }
}

/// Ce que la table du clavier a besoin de savoir de l'écran.
///
/// Rien de plus : un état complet suppose un projet ouvert, ce que la
/// table n'a pas à savoir — et c'est ce qui la rend vérifiable.
#[derive(Debug, Default, Clone, Copy)]
struct Situation {
    /// L'accueil de première ouverture — `Échap` le passe.
    accueil: bool,
    /// Le sélecteur de couleur flotte au-dessus des dialogues — `Échap` le ferme.
    picker_couleur: bool,
    /// L'outil de tableau est ouvert — `Échap` annule.
    tableau: bool,
    /// La vue des projets est ouverte — `Échap` la ferme.
    projets: bool,
    /// La page des paramètres est ouverte — `Échap` la ferme.
    parametres: bool,
    /// La fenêtre de normes en lot est ouverte — `Échap` la ferme.
    normes_lot: bool,
    /// L'éditeur de thème est ouvert — `Échap` le ferme.
    theme: bool,
    /// Le dialogue de projet est ouvert — `Échap` annule.
    projet: bool,
    /// Une confirmation attend son mot — `Échap` est « Annuler ».
    confirmation: bool,
    /// Le curseur est sur une ligne de liste (bug-report-10, 3.2).
    sur_liste: bool,
    /// Le composeur est ouvert : sa frappe est à lui.
    composeur: bool,
    /// La palette de commandes est ouverte : elle prend les touches de
    /// navigation, la frappe reste à son champ.
    palette: bool,
    /// Le formulaire d'une balise simple est ouvert.
    balise: bool,
    /// Une fenêtre est ouverte — c'est le contrat qui s'applique.
    fenetre: bool,
    /// La fiche de référence : `Entrée` y enregistre.
    fiche: bool,
    /// La fenêtre du glossaire est ouverte — `Échap` la ferme.
    glossaire: bool,
    /// La fiche d'un terme du glossaire est ouverte — `Échap` la ferme.
    glossaire_fiche: bool,
    /// La fenêtre des personnes citées est ouverte.
    personnes: bool,
    /// La fenêtre des normes / plugins est ouverte.
    mise_en_page: bool,
    /// La fiche d'une personne est ouverte.
    personnes_fiche: bool,
    /// Le panneau d'insertion d'une personne est ouvert.
    personne_panneau: bool,
    /// Ce qui est au-dessus de la pile des fenêtres.
    aide: bool,
    recherche: bool,
    /// L'écran de restauration est ouvert.
    restauration: bool,
    /// L'écran de la corbeille est ouvert.
    corbeille: bool,
    /// La vue active est le document rendu.
    apercu: bool,
    /// La recherche du document rendu est ouverte.
    recherche_apercu: bool,
    liaison: bool,
    /// Le panneau de la note de bas de page — `Échap` annule.
    note: bool,
    /// Le panneau d'un graphique — `Échap` le ferme.
    chart: bool,
    /// Le panneau d'un callout — `Échap` le ferme.
    callout: bool,
    /// Le panneau d'insertion biblique — `Échap` le ferme.
    bible_panneau: bool,
    bible_navigateur: bool,
    /// La liste de complétion, le survol — et le mode focus.
    completion: bool,
    survol: bool,
    focus: bool,
    /// Le panneau rapide du compteur de mots est ouvert.
    compteur: bool,
    /// Le menu contextuel du clic droit est ouvert.
    menu_contextuel: bool,
}

impl Situation {
    fn de(state: &State) -> Self {
        Situation {
            accueil: state.accueil.is_some(),
            picker_couleur: state.picker_couleur.is_some(),
            tableau: state.tableau.is_some(),
            projets: state.projets_vue,
            parametres: state.parametres_vue,
            normes_lot: state.normes_lot.is_some(),
            theme: state.editeur_theme.is_some(),
            projet: state.projet_dialogue.is_some(),
            confirmation: state.confirmation.is_some(),
            sur_liste: est_sur_une_liste(&state.editor.content(), state.editor.cursor_offset()),
            composeur: state.composeur.is_some(),
            palette: state.palette.is_some(),
            balise: state.balise_dialogue.is_some(),
            fenetre: fenetre_ouverte(state),
            fiche: state.plugins.bibliographie.edition.is_some(),
            glossaire: state.plugins.glossaire.fenetre,
            glossaire_fiche: state.plugins.glossaire.edition.is_some(),
            personnes: state.plugins.personnes.fenetre,
            mise_en_page: state.mise_en_page.is_some(),
            personnes_fiche: state.plugins.personnes.edition.is_some(),
            personne_panneau: state.plugins.personnes.panneau.is_some(),
            aide: state.aide,
            recherche: state.recherche.is_some(),
            restauration: state.restauration.is_some(),
            corbeille: state.corbeille.is_some(),
            apercu: state.mode == crate::app::state::ModeVue::Rendu,
            recherche_apercu: state.render.recherche_apercu.visible,
            liaison: state.liaison.is_some(),
            note: state.note_dialogue.is_some(),
            chart: state.chart.is_some(),
            callout: state.callout.is_some(),
            bible_panneau: state.plugins.bible.panneau.is_some(),
            bible_navigateur: state.plugins.bible.navigateur.is_some(),
            completion: state.completion.is_some(),
            survol: state.plugins.bible.survol.is_some()
                || state.plugins.bible.reference_cliquee.is_some()
                || state.wiktionnaire_infobulle.is_some(),
            focus: state.layout.focus_mode,
            compteur: state.compteur_ouvert,
            menu_contextuel: state.menu_contextuel.is_some(),
        }
    }
}

/// Ce qu'une touche décide — la table du clavier, sans son exécution.
///
/// Séparer le geste de l'action : c'est ce qui rend la table vérifiable,
/// et c'est ce qui empêche qu'une fenêtre ouverte fasse oublier le reste.
#[derive(Debug)]
enum Action {
    /// Un message à faire passer, ni plus ni moins.
    Message(Message),

    /// Le focus va au champ suivant, ou revient au précédent.
    FocusSuivant,
    FocusPrecedent,

    /// Enregistrer : le seul geste qui n'est pas un message.
    Enregistrer,

    /// La touche ne fait rien : elle était à quelqu'un d'autre.
    Rien,
}

/// La marque de l'élément suivant (bug-report-10, 3.4) : la ligne
/// d'avant porte le marqueur, la suivante reçoit le sien — `- ` reste,
/// `3. ` devient `4. `. Rien quand la ligne d'avant n'est pas une liste.
fn marque_suivante(contenu: &str, offset: usize) -> Option<String> {
    let offset = crate::base::texte::offset_sur_caractere(contenu, offset);
    let debut = contenu[..offset].rfind('\n').map(|i| i + 1).unwrap_or(0);
    if debut == 0 {
        return None;
    }

    // La ligne d’avant : de son début au saut qui la termine — la
    // première du texte commence à zéro.
    let avant = contenu[..debut - 1]
        .rfind(char::from(10))
        .map(|i| i + 1)
        .unwrap_or(0);
    let ligne = &contenu[avant..debut - 1];
    let en_tete = ligne.len() - ligne.trim_start().len();
    let tete = ligne.trim_start();

    let marque = if tete.starts_with("- ") {
        "- ".to_string()
    } else {
        let chiffres = tete.chars().take_while(|c| c.is_ascii_digit()).count();
        if chiffres == 0 || !tete[chiffres..].starts_with(". ") {
            return None;
        }

        let numero: usize = tete[..chiffres].parse().ok()?;
        format!("{}. ", numero + 1)
    };

    Some(format!("{}{}", " ".repeat(en_tete), marque))
}

/// La ligne du curseur : sa plage dans le contenu, et son texte.
fn ligne_du_curseur(contenu: &str, offset: usize) -> (usize, usize, &str) {
    let offset = crate::base::texte::offset_sur_caractere(contenu, offset);
    let debut = contenu[..offset].rfind('\n').map(|i| i + 1).unwrap_or(0);
    let fin = contenu[offset..]
        .find('\n')
        .map(|i| offset + i)
        .unwrap_or(contenu.len());

    (debut, fin, &contenu[debut..fin])
}

/// Le curseur est-il sur une ligne de liste ?
fn est_sur_une_liste(contenu: &str, offset: usize) -> bool {
    let (_, _, ligne) = ligne_du_curseur(contenu, offset);
    let tete = ligne.trim_start();

    if tete.starts_with("- ") {
        return true;
    }

    let chiffres = tete.chars().take_while(|c| c.is_ascii_digit()).count();
    chiffres > 0 && tete[chiffres..].starts_with(". ")
}

/// Indente la ligne du curseur (bug-report-10, 3.2). Utilisé par les tests de
/// la règle ; l'édition réelle ne remplace que le début de la ligne.
#[cfg(test)]
fn indenter_la_ligne(contenu: &str, offset: usize) -> (String, usize) {
    let (debut, _, _) = ligne_du_curseur(contenu, offset);
    let mut neuf = String::with_capacity(contenu.len() + 2);
    neuf.push_str(&contenu[..debut]);
    neuf.push_str("  ");
    neuf.push_str(&contenu[debut..]);

    (neuf, offset + 2)
}

/// Désindente la ligne du curseur (bug-report-10, 3.3) — deux espaces
/// s'il y en a, sinon rien. Utilisé par les tests de la règle.
#[cfg(test)]
fn desindenter_la_ligne(contenu: &str, offset: usize) -> (String, usize) {
    let (debut, _, ligne) = ligne_du_curseur(contenu, offset);
    let en_trop = (ligne.len() - ligne.trim_start().len()).min(2);
    let mut neuf = String::with_capacity(contenu.len());
    neuf.push_str(&contenu[..debut]);
    neuf.push_str(&contenu[debut + en_trop..]);

    (neuf, offset.saturating_sub(en_trop))
}

/// Déplace la ligne du curseur vers le haut ou vers le bas (bug-report-10,
/// 3.6) — le curseur suit sa ligne.
fn deplacer_la_ligne(contenu: &str, offset: usize, haut: bool) -> (String, usize) {
    let (debut, fin, _) = ligne_du_curseur(contenu, offset);
    let dans_la_ligne = offset - debut;

    if haut {
        if debut == 0 {
            return (contenu.to_string(), offset);
        }

        let avant = contenu[..debut - 1].rfind('\n').map(|i| i + 1).unwrap_or(0);
        let mut neuf = String::with_capacity(contenu.len());
        neuf.push_str(&contenu[..avant]);
        neuf.push_str(&contenu[debut..fin]);
        neuf.push('\n');
        neuf.push_str(&contenu[avant..debut - 1]);
        neuf.push_str(&contenu[fin..]);

        (neuf, avant + dans_la_ligne)
    } else {
        if fin >= contenu.len() {
            return (contenu.to_string(), offset);
        }

        let apres = fin + 1;
        let fin_suivante = contenu[apres..]
            .find('\n')
            .map(|i| apres + i)
            .unwrap_or(contenu.len());
        let mut neuf = String::with_capacity(contenu.len());
        neuf.push_str(&contenu[..debut]);
        neuf.push_str(&contenu[apres..fin_suivante]);
        neuf.push('\n');
        neuf.push_str(&contenu[debut..fin]);
        neuf.push_str(&contenu[fin_suivante..]);

        (neuf, debut + (fin_suivante - apres) + 1 + dans_la_ligne)
    }
}

/// La table du clavier, dans l'ordre où les choses la prennent.
fn plan_touche(
    etat: Situation,
    key: &iced::keyboard::Key,
    modifiers: iced::keyboard::Modifiers,
) -> Action {
    use iced::keyboard::{Key, key::Named};

    // L'accueil de première ouverture est un formulaire : `Échap` le passe,
    // les tabulations circulent, et les raccourcis de l'application restent
    // derrière lui.
    if etat.accueil {
        return match key {
            Key::Named(Named::Escape) => Action::Message(Message::AccueilPasser),
            Key::Named(Named::Tab) if modifiers.shift() => Action::FocusPrecedent,
            Key::Named(Named::Tab) => Action::FocusSuivant,
            _ => Action::Rien,
        };
    }

    // Le formulaire d'une balise simple : Échap annule, Entrée insère,
    // Tabulation circule entre les champs. Toutefois, si une couche supérieure
    // (confirmation ou sélecteur de couleur) est ouverte par-dessus la balise,
    // elle reçoit prioritairement les touches.
    if etat.balise && !etat.picker_couleur && !etat.confirmation && !etat.compteur && !etat.palette
    {
        return match key {
            Key::Named(Named::Escape) => Action::Message(Message::BaliseAnnuler),
            Key::Named(Named::Enter) => Action::Message(Message::BaliseInserer),
            Key::Named(Named::Tab) if modifiers.shift() => Action::FocusPrecedent,
            Key::Named(Named::Tab) => Action::FocusSuivant,
            _ => Action::Rien,
        };
    }

    // La palette, quand elle est ouverte, prend les touches qui la
    // conduisent. La frappe reste à son champ de recherche.
    if etat.palette {
        return match key {
            Key::Named(Named::Escape) => Action::Message(Message::PaletteFermer),
            Key::Named(Named::ArrowUp) => Action::Message(Message::PaletteDeplacer(-1)),
            Key::Named(Named::ArrowDown) => Action::Message(Message::PaletteDeplacer(1)),
            Key::Named(Named::Enter) => Action::Message(Message::PaletteExecuter),
            Key::Named(Named::Tab) => Action::Message(Message::PaletteConfigurer),
            _ => Action::Rien,
        };
    }

    // Le composeur, quand il est ouvert, prend ses touches : sa frappe est
    // à lui, et rien ne doit l'entamer.
    if etat.composeur && est_touche_composeur(key) {
        return Action::Rien; // le relais lui donne, ici on ne touche pas.
    }

    // Le navigateur biblique : `Tab` ajoute le passage sélectionné au panier
    // de la citation en cours, `Échap` referme la fenêtre.
    if etat.bible_navigateur {
        return match key {
            Key::Named(Named::Escape) => Action::Message(Message::BibleNavigateurFermer),
            Key::Named(Named::Tab) if !modifiers.shift() => {
                Action::Message(Message::BibleNavigateurAjouterPanier)
            }
            Key::Named(Named::Tab) => Action::FocusPrecedent,
            _ => Action::Rien,
        };
    }

    // **Le contrat des fenêtres.** Toute fenêtre se conduit de même :
    // `Tabulation` circule, `Maj+Tabulation` revient, `Échap` ferme celle
    // du dessus. Un seul contrat pour toutes — c'est ce qui fait qu'on
    // n'a jamais à chercher comment sortir.
    if etat.fenetre {
        let modale_au_dessus_de_aide = etat.projet
            || etat.balise
            || etat.note
            || etat.callout
            || etat.chart
            || etat.tableau
            || etat.theme
            || etat.picker_couleur
            || etat.confirmation
            || etat.compteur
            || etat.accueil;
        return match key {
            Key::Named(Named::Tab) if modifiers.shift() => Action::FocusPrecedent,
            Key::Named(Named::Tab) => Action::FocusSuivant,
            Key::Named(Named::Escape) => Action::Message(fermeture_du_dessus(etat)),
            Key::Named(Named::F1) if !modale_au_dessus_de_aide => {
                Action::Message(Message::AideBasculer)
            }
            Key::Named(Named::Enter) if etat.confirmation => {
                Action::Message(Message::ConfirmationConfirmer)
            }

            // La fiche de référence est un formulaire : `Entrée` y
            // enregistre. Ailleurs, la touche est aux champs, qui ont la
            // leur par `on_submit`.
            Key::Named(Named::Enter) if etat.fiche && !etat.picker_couleur => {
                Action::Message(Message::EditionReferenceEnregistrer)
            }

            // Dans la Bibliothèque, Ctrl+N / Ctrl+O restent accessibles.
            Key::Character(c)
                if etat.projets
                    && !etat.projet
                    && !etat.confirmation
                    && !etat.normes_lot
                    && (modifiers.control() || modifiers.logo())
                    && !modifiers.alt()
                    && matches!(c.to_lowercase().as_str(), "n" | "o") =>
            {
                Action::Message(if c.eq_ignore_ascii_case("n") {
                    Message::ProjetCreer
                } else {
                    Message::OpenFile
                })
            }

            // En recherche, F3 / Ctrl+F / Ctrl+H gardent leur navigation.
            Key::Named(Named::F3) if etat.recherche => Action::Message(if modifiers.shift() {
                Message::RecherchePrecedent
            } else {
                Message::RechercheSuivant
            }),
            Key::Character(c)
                if etat.recherche
                    && (modifiers.control() || modifiers.logo())
                    && !modifiers.alt()
                    && matches!(c.to_lowercase().as_str(), "f" | "h") =>
            {
                Action::Message(if c.eq_ignore_ascii_case("h") {
                    Message::RechercheOuvrirRemplacer
                } else {
                    Message::RechercheOuvrir
                })
            }

            _ => Action::Rien,
        };
    }

    // Les touches nommées, d'une seule main quand elles le peuvent.
    match key {
        Key::Named(Named::F1) => return Action::Message(Message::AideBasculer),
        Key::Named(Named::F3) => {
            let suivant = !modifiers.shift();
            return Action::Message(if etat.apercu {
                if !etat.recherche_apercu {
                    Message::RechercheApercuOuvrir
                } else if suivant {
                    Message::RechercheApercuSuivant
                } else {
                    Message::RechercheApercuPrecedent
                }
            } else if !etat.recherche {
                Message::RechercheOuvrir
            } else if suivant {
                Message::RechercheSuivant
            } else {
                Message::RecherchePrecedent
            });
        }
        Key::Named(Named::F2) if modifiers.control() => {
            return Action::Message(Message::OrthographeBasculer);
        }
        Key::Named(Named::F2) if modifiers.shift() => {
            return Action::Message(Message::OrthographePrecedente);
        }
        Key::Named(Named::F2) => return Action::Message(Message::OrthographeSuivante),
        Key::Named(Named::F10) if modifiers.shift() => {
            return Action::Message(Message::WiktionnaireOuvrirCurseur);
        }
        Key::Named(Named::F10) => return Action::Message(Message::WiktionnaireMotCurseur),
        Key::Character(c) if modifiers.alt() && !modifiers.control() && !modifiers.shift() => {
            match c.to_ascii_lowercase().as_str() {
                "c" => return Action::Message(Message::OrthographeCorrigerPremiere),
                "d" => return Action::Message(Message::OrthographeAjouterPremiere),
                "p" => return Action::Message(Message::OrthographePasserPremiere),
                _ => {}
            }
        }
        Key::Named(Named::F11) => return Action::Message(Message::ToggleFocusMode),
        Key::Named(Named::Escape) => {
            // Ce qui s'est ouvert en dernier se ferme en premier : menu
            // contextuel, puis liste, survol, recherche, mode focus — il y a
            // toujours une sortie.
            if etat.menu_contextuel {
                return Action::Message(Message::MenuContextuelFermer);
            }
            if etat.completion || etat.survol {
                return Action::Message(Message::CompletionDismiss);
            }
            if etat.recherche {
                return Action::Message(Message::RechercheFermer);
            }
            if etat.recherche_apercu {
                return Action::Message(Message::RechercheApercuFermer);
            }
            if etat.focus {
                return Action::Message(Message::ToggleFocusMode);
            }
            return Action::Rien;
        }
        _ => {}
    }

    // Sur une liste, `Tabulation` change de niveau — `Maj` ou `Ctrl`
    // reviennent (bug-report-10, 3.2, 3.3) — et `Ctrl+Maj+Haut/Bas`
    // déplace l'élément, pas le bloc tout entier (3.6).
    if etat.sur_liste {
        match key {
            Key::Named(Named::Tab) if modifiers.shift() || modifiers.control() => {
                return Action::Message(Message::ListeDesindenter);
            }
            Key::Named(Named::Tab) => return Action::Message(Message::ListeIndenter),
            // `Entrée` crée l'élément suivant (bug-report-10, 3.4) : la
            // touche a déjà posé son saut de ligne chez le widget, le
            // geste n'ajoute que la marque suivante.
            Key::Named(Named::Enter) => return Action::Message(Message::ListeEnchainer),
            Key::Named(Named::ArrowUp) if modifiers.control() && modifiers.shift() => {
                return Action::Message(Message::ListeMonter);
            }
            Key::Named(Named::ArrowDown) if modifiers.control() && modifiers.shift() => {
                return Action::Message(Message::ListeDescendre);
            }
            _ => {}
        }
    }

    // Le bloc entier se déplace : `Ctrl+Maj+Haut/Bas`.
    if modifiers.control()
        && modifiers.shift()
        && matches!(key, Key::Named(Named::ArrowUp | Named::ArrowDown))
    {
        return Action::Message(if matches!(key, Key::Named(Named::ArrowUp)) {
            Message::BlocMonter
        } else {
            Message::BlocDescendre
        });
    }

    if !(modifiers.control() || modifiers.logo()) || modifiers.alt() {
        return Action::Rien;
    }

    if matches!(key, Key::Named(Named::Tab)) {
        return if modifiers.shift() {
            Action::Message(Message::PanneauSuivant)
        } else {
            Action::Message(Message::OngletSuivant)
        };
    }

    let Key::Character(character) = key else {
        return Action::Rien;
    };

    match character.to_lowercase().as_str() {
        "k" => Action::Message(Message::PaletteOuvrir(
            crate::app::palette::ModePalette::Systeme,
        )),
        // Les raccourcis d'écriture : la sélection, ou le mot sous le
        // curseur, reçoit la marque correspondante.
        "b" if !modifiers.shift() => {
            Action::Message(Message::Format(crate::app::message::FormatAction::Gras))
        }
        "i" if !modifiers.shift() => {
            Action::Message(Message::Format(crate::app::message::FormatAction::Italique))
        }
        "u" if !modifiers.shift() => {
            Action::Message(Message::Format(crate::app::message::FormatAction::Souligne))
        }
        "," => Action::Message(Message::ParametresOuvrir),
        "s" => Action::Enregistrer,
        "n" if !modifiers.shift() => Action::Message(Message::NewFile),
        "o" => Action::Message(Message::OpenFile),
        "c" if etat.apercu => Action::Message(Message::SelectionApercuCopier),
        "f" => Action::Message(if etat.apercu {
            Message::RechercheApercuOuvrir
        } else {
            Message::RechercheOuvrir
        }),
        "h" if !modifiers.shift() => Action::Message(Message::RechercheOuvrirRemplacer),
        "t" => Action::Message(if modifiers.shift() {
            Message::TitrePrecedent
        } else {
            Message::TitreSuivant
        }),
        // L'aperçu suit — ou ne suit plus — le curseur.
        "l" if modifiers.shift() => Action::Message(Message::TogglePreviewSync),
        // Les normes du document : `Ctrl+P`, la page. Il n'y a pas
        // d'impression ici — l'export a la sienne.
        "p" => Action::Message(Message::MiseEnPageOuvrir),
        // Fermer l'onglet actif : `Ctrl+W`.
        "w" if !modifiers.shift() => Action::Message(Message::VueFermer(0)),
        // Scinder la vue : `Ctrl+Maj+D` (droite) / `Ctrl+Maj+H` (bas),
        // compatibles AZERTY — et alias QWERTY `\` / `Maj+\`.
        "d" if modifiers.shift() => {
            Action::Message(Message::Scinder(iced::widget::pane_grid::Edge::Right))
        }
        "h" if modifiers.shift() => {
            Action::Message(Message::Scinder(iced::widget::pane_grid::Edge::Bottom))
        }
        "\\" if modifiers.shift() => {
            Action::Message(Message::Scinder(iced::widget::pane_grid::Edge::Bottom))
        }
        "\\" => Action::Message(Message::Scinder(iced::widget::pane_grid::Edge::Right)),
        // Titres : Ctrl+1 à Ctrl+6 transforment le bloc en titre de niveau N.
        "1" => Action::Message(Message::Format(crate::app::message::FormatAction::Titre(1))),
        "2" => Action::Message(Message::Format(crate::app::message::FormatAction::Titre(2))),
        "3" => Action::Message(Message::Format(crate::app::message::FormatAction::Titre(3))),
        "4" => Action::Message(Message::Format(crate::app::message::FormatAction::Titre(4))),
        "5" => Action::Message(Message::Format(crate::app::message::FormatAction::Titre(5))),
        "6" => Action::Message(Message::Format(crate::app::message::FormatAction::Titre(6))),
        "+" | "=" => Action::Message(Message::PreviewZoomStep(1)),
        "-" => Action::Message(Message::PreviewZoomStep(-1)),
        "0" => Action::Message(Message::PreviewZoom(
            crate::app::state::PreviewZoomMode::FitWidth,
        )),
        _ => Action::Rien,
    }
}

/// Le message de fermeture de la fenêtre du dessus de la pile — ordre
/// **strictement inverse** de `stack!` dans `src/ui/mod.rs`.
fn fermeture_du_dessus(etat: Situation) -> Message {
    if etat.accueil {
        return Message::AccueilPasser;
    }

    if etat.palette {
        return Message::PaletteFermer;
    }

    if etat.compteur {
        return Message::CompteurFermer;
    }

    if etat.confirmation {
        return Message::ConfirmationAnnuler;
    }

    if etat.picker_couleur {
        return Message::PickerCouleurFermer;
    }

    if etat.theme {
        return Message::ThemeEditeurFermer;
    }

    if etat.tableau {
        return Message::TableauAnnuler;
    }

    if etat.chart {
        return Message::ChartFermer;
    }

    if etat.callout {
        return Message::CalloutFermer;
    }

    if etat.note {
        return Message::NoteAnnuler;
    }

    if etat.balise {
        return Message::BaliseAnnuler;
    }

    if etat.projet {
        return Message::ProjetAnnuler;
    }

    if etat.aide {
        return Message::AideBasculer;
    }

    if etat.personne_panneau {
        return Message::PersonnePanneauFermer;
    }

    if etat.personnes_fiche {
        return Message::EditionPersonneFermer;
    }

    if etat.personnes {
        return Message::PersonnesFenetreFermer;
    }

    if etat.mise_en_page {
        return Message::MiseEnPageFermer;
    }

    if etat.corbeille {
        return Message::CorbeilleFermer;
    }

    if etat.restauration {
        return Message::RestaurationFermer;
    }

    if etat.liaison {
        return Message::ZoteroLiaisonFermer;
    }

    if etat.glossaire_fiche {
        return Message::EditionGlossaireFermer;
    }

    if etat.glossaire {
        return Message::GlossaireFenetreFermer;
    }

    if etat.bible_navigateur {
        return Message::BibleNavigateurFermer;
    }

    if etat.bible_panneau {
        return Message::BiblePanneauFermer;
    }

    if etat.fiche {
        return Message::EditionReferenceFermer;
    }

    if etat.normes_lot {
        return Message::NormesLotFermer;
    }

    if etat.parametres {
        return Message::ParametresFermer;
    }

    if etat.projets {
        return Message::ProjetsVue;
    }

    if etat.completion {
        return Message::CompletionDismiss;
    }

    if etat.recherche {
        return Message::RechercheFermer;
    }

    Message::MiseEnPageFermer
}

/// Referme les grands écrans/modales principaux avant d'en ouvrir un autre
/// (exclusivité mutuelle §1.3).
pub(crate) fn fermer_ecrans_principaux(state: &mut State) {
    state.projets_vue = false;
    state.parametres_vue = false;
    state.mise_en_page = None;
    state.aide = false;
    state.projet_dialogue = None;
    state.corbeille = None;
    state.restauration = None;
    state.compteur_ouvert = false;
}

/// Quelque fenêtre est-elle ouverte ?
pub(crate) fn fenetre_ouverte(state: &State) -> bool {
    state.compteur_ouvert
        || state.accueil.is_some()
        || state.picker_couleur.is_some()
        || state.tableau.is_some()
        || state.note_dialogue.is_some()
        || state.chart.is_some()
        || state.callout.is_some()
        || state.projets_vue
        || state.parametres_vue
        || state.normes_lot.is_some()
        || state.editeur_theme.is_some()
        || state.projet_dialogue.is_some()
        || state.confirmation.is_some()
        || state.aide
        || state.restauration.is_some()
        || state.corbeille.is_some()
        || state.liaison.is_some()
        || state.completion.is_some()
        || state.plugins.bibliographie.edition.is_some()
        || state.plugins.glossaire.fenetre
        || state.plugins.glossaire.edition.is_some()
        || state.plugins.personnes.fenetre
        || state.plugins.personnes.edition.is_some()
        || state.plugins.personnes.panneau.is_some()
        || state.plugins.bible.panneau.is_some()
        || state.plugins.bible.navigateur.is_some()
        || state.mise_en_page.is_some()
}

/// La recherche reste non modale pour permettre de cliquer dans le texte.
pub(crate) fn pointeur_bloque(state: &State) -> bool {
    (fenetre_ouverte(state) && !seule_recherche_ouverte(state)) || state.picker_couleur.is_some()
}

fn seule_recherche_ouverte(state: &State) -> bool {
    state.recherche.is_some()
        && !state.compteur_ouvert
        && state.accueil.is_none()
        && state.picker_couleur.is_none()
        && state.tableau.is_none()
        && state.note_dialogue.is_none()
        && state.chart.is_none()
        && state.callout.is_none()
        && !state.projets_vue
        && !state.parametres_vue
        && state.normes_lot.is_none()
        && state.editeur_theme.is_none()
        && state.projet_dialogue.is_none()
        && state.confirmation.is_none()
        && !state.aide
        && state.restauration.is_none()
        && state.corbeille.is_none()
        && state.liaison.is_none()
        && state.plugins.bibliographie.edition.is_none()
        && !state.plugins.glossaire.fenetre
        && state.plugins.glossaire.edition.is_none()
        && !state.plugins.personnes.fenetre
        && state.plugins.personnes.edition.is_none()
        && state.plugins.personnes.panneau.is_none()
        && state.plugins.bible.panneau.is_none()
        && state.mise_en_page.is_none()
}

/// Les commandes de tableau qui passent par la table générale du clavier.
///
/// `Ctrl+Tab` insère une colonne, et `Ctrl+Maj+flèches` déplace la rangée ou
/// la colonne courante. Le widget laisse ces combinaisons au raccourci
/// global ; hors d'un tableau, elles gardent leur sens habituel.
fn commande_tableau(
    state: &State,
    key: &iced::keyboard::Key,
    modifiers: iced::keyboard::Modifiers,
) -> Option<Message> {
    use crate::langage::tableau::{SensDeplacement, dans_un_tableau};
    use iced::keyboard::{Key, key::Named};

    if !state.editor.is_intermediate()
        || !modifiers.control()
        || fenetre_ouverte(state)
        || state.palette.is_some()
        || state.balise_dialogue.is_some()
        || state.composeur.is_some()
        || state.picker_couleur.is_some()
    {
        return None;
    }

    let contenu = state.editor.content();
    if !dans_un_tableau(&contenu, state.editor.cursor_offset()) {
        return None;
    }

    match key {
        Key::Named(Named::Tab) if !modifiers.shift() => Some(Message::TableauInsererColonne),
        Key::Named(Named::ArrowUp) if modifiers.shift() => {
            Some(Message::TableauDeplacer(SensDeplacement::Haut))
        }
        Key::Named(Named::ArrowDown) if modifiers.shift() => {
            Some(Message::TableauDeplacer(SensDeplacement::Bas))
        }
        Key::Named(Named::ArrowLeft) if modifiers.shift() => {
            Some(Message::TableauDeplacer(SensDeplacement::Gauche))
        }
        Key::Named(Named::ArrowRight) if modifiers.shift() => {
            Some(Message::TableauDeplacer(SensDeplacement::Droite))
        }
        _ => None,
    }
}

fn handle_shortcut(
    state: &mut State,
    key: iced::keyboard::Key,
    modifiers: iced::keyboard::Modifiers,
) -> Task<Message> {
    // Le composeur garde la sienne, relaïée même capturée.
    if let Some(task) = crate::app::composeur::composeur_touche(state, &key, modifiers) {
        return task;
    }

    // Échap ferme la bulle d'autocomplétion `{{p …` sans toucher au texte.
    if state.plugins.personnes.completion.is_some()
        && matches!(
            key,
            iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape)
        )
    {
        return update(state, Message::PersonneCompletionFermer);
    }

    if let Some(message) = atelier::raccourci(state, &key, modifiers) {
        return update(state, message);
    }

    // La liste de complétion prend les siennes, quand elle est ouverte.
    if let Some(task) = completion_shortcut(state, &key, modifiers) {
        return task;
    }

    // Les gestes de tableau que le widget laisse au raccourci global :
    // nouvelle colonne et déplacement d'une rangée ou d'une colonne.
    if let Some(message) = commande_tableau(state, &key, modifiers) {
        return update(state, message);
    }

    match plan_touche(Situation::de(state), &key, modifiers) {
        Action::Enregistrer => update(state, Message::SaveFile),
        Action::Message(message) => update(state, message),
        Action::FocusSuivant => iced::widget::operation::focus_next(),
        Action::FocusPrecedent => iced::widget::operation::focus_previous(),
        Action::Rien => Task::none(),
    }
}

/// Les touches de la liste de complétion, quand elle est ouverte.
///
/// `None` quand la liste est fermée, ou quand la touche ne la concerne pas : la
/// frappe continue alors son chemin, et la liste se filtrera à la réponse du
/// serveur — c'est ce qui permet d'écrire `figure` en voyant la liste se
/// réduire.
fn completion_shortcut(
    state: &mut State,
    key: &iced::keyboard::Key,
    modifiers: iced::keyboard::Modifiers,
) -> Option<Task<Message>> {
    use iced::keyboard::{Key, key::Named};

    // Le composeur de notes, quand il est ouvert, prend ses touches — et la
    // liste de complétion, elle, n'a plus rien à faire.
    if state.composeur.is_some() {
        return crate::app::composeur::composeur_touche(state, key, modifiers);
    }

    state.completion.as_ref()?;

    // Ctrl+Espace accepte : c'est le geste qu'on a dans les doigts quand la
    // liste est ouverte, et il ne sert à rien d'autre ici.
    if modifiers.control() && matches!(key, Key::Character(text) if text.as_str() == " ") {
        return Some(update(state, Message::CompletionAccept));
    }

    match key {
        Key::Named(Named::ArrowUp) => Some(update(state, Message::CompletionMove(-1))),
        Key::Named(Named::ArrowDown) => Some(update(state, Message::CompletionMove(1))),
        Key::Named(Named::Enter) | Key::Named(Named::Tab) => {
            Some(update(state, Message::CompletionAccept))
        }
        Key::Named(Named::Escape) => Some(update(state, Message::CompletionDismiss)),
        _ => None,
    }
}

/// Va au titre suivant ou précédent : le curseur y va, l'aperçu suit —
/// exactement le geste d'un clic au sommaire, sans quitter le clavier.
fn sauter_titre(state: &mut State, direction: i8) -> Task<Message> {
    let Some(path) = state.editor.path.clone() else {
        return Task::none();
    };

    // Les lignes du sommaire sont celles du fichier : la ligne du curseur
    // les rejoint à l'unité près.
    let (ligne, _) = state.editor.editor.cursor_position();
    let ligne = ligne + 1;

    let index = if direction > 0 {
        crate::typst::render::entry_suivant(&state.render.outline, &path, ligne)
    } else {
        crate::typst::render::entry_precedent(&state.render.outline, &path, ligne)
    };

    match index {
        Some(index) => update(state, Message::GotoHeading(index)),
        None => Task::none(),
    }
}

/// Une vue de rendu est-elle réellement visible ?
///
/// C'est la seule condition qui justifie le travail lourd de l'aperçu :
/// compilation Typst, PDF, rasterisation et couche texte. Une vue d'édition
/// seule ne doit pas compiler tout un projet en arrière-plan.
/// Le sommaire demande-t-il une composition pour ses pages ?
///
/// Le panneau ouvert et déplié les montre ; sans aperçu, rien d'autre ne les
/// réclame. Replié, il ne coûte rien — et une écriture sans panneau ne
/// compile pas davantage qu'avant.
pub(crate) fn le_sommaire_demande_les_pages(state: &State) -> bool {
    state.layout.sidebar_visible
        && !state.layout.focus_mode
        && state.atelier.montre("sommaire")
        && !state.sommaire_replie
        && state.editor.is_intermediate()
}

pub(crate) fn a_une_vue_de_rendu(state: &State) -> bool {
    if state.mode == crate::app::state::ModeVue::Rendu {
        return true;
    }

    state.espace.grille.iter().any(|(_, panneau)| {
        panneau
            .onglets
            .get(panneau.actif)
            .and_then(|id| state.espace.vues.get(id))
            .is_some_and(|vue| vue.mode == crate::app::state::ModeVue::Rendu)
    })
}

/// Une vue Typst est-elle réellement visible ?
///
/// Le source Typst généré est une autre matérialisation lourde : inutile de
/// rejouer tout le pipeline à chaque frappe quand personne ne le regarde.
pub(crate) fn a_une_vue_typst(state: &State) -> bool {
    if state.mode == crate::app::state::ModeVue::Typst {
        return true;
    }

    state.espace.grille.iter().any(|(_, panneau)| {
        panneau
            .onglets
            .get(panneau.actif)
            .and_then(|id| state.espace.vues.get(id))
            .is_some_and(|vue| vue.mode == crate::app::state::ModeVue::Typst)
    })
}

/// Lance les rasterisations nécessaires, et rien de plus.
///
/// Une page n'est rasterisée que si elle est visible, marquée périmée, et
/// qu'aucun rendu n'est déjà en cours pour elle. Un document de 5500 mots ne
/// coûte donc qu'une compilation (~15 ms) + 1-2 pages rasterisées (~30 ms
/// chacune) ; un défilement sur des images déjà à jour ne déclenche aucun
/// travail, et un document intact n'est jamais recompilé.
///
/// La bascule vers la vue rendu génère systématiquement le PDF (bug-report-9).
///
/// C'est lui que l'aperçu affiche, et lui que l'export écrit : le montreur
/// ne travaille jamais que sur le fichier livré. La génération est celle de
/// l'export — même appel, mêmes octets.
/// Chaque fenêtre de rendu visible montre son document.
///
/// Au démarrage comme quand un panneau se montre, l'aperçu n'attend
/// personne : la vue reçoit l'ordre de compiler, puis de fabriquer son
/// lecteur. C'était la bascule de mode qui le faisait — et elle n'arrive
/// jamais pour une fenêtre déjà ouverte (bug-report-9).
fn rendre_les_fenetres_de_rendu(state: &mut State) -> Option<Task<Message>> {
    let mut ids: Vec<u64> = state
        .espace
        .grille
        .iter()
        .filter_map(|(_, p)| p.onglets.get(p.actif).copied())
        .collect();
    ids.push(state.espace.active);
    ids.sort_unstable();
    ids.dedup();

    let mut taches = Vec::new();

    for id in ids {
        let active = id == state.espace.active;
        let (mode, compile, pdf, texte, raster) = if active {
            let pdf_manquant = state.render.lecteur.is_none()
                || (!state.render.content.is_empty()
                    && state.render.lecteur_empreinte.as_deref()
                        != Some(state.render.content.as_str()));
            (
                state.mode,
                state.render.document.is_none() && !state.render.done && !state.render.pending,
                state.render.document.is_some()
                    && pdf_manquant
                    && !state.render.source_modifiee
                    && !state.render.recompiler
                    && state.render.errors.is_empty()
                    && !state.render.export_en_cours
                    && !state.render.export_tente,
                state.render.document.is_some()
                    && !state.render.texte_est_pret(state.render.content.as_str()),
                state.render.document.is_some()
                    && !pdf_manquant
                    && !state.render.source_modifiee
                    && !state.render.recompiler
                    && !state.render.pending
                    && !state.render.compilation_immediate
                    && !state.render.export_en_cours
                    && state.render.errors.is_empty()
                    && state.render.rendering.is_empty()
                    && state.render.a_des_pages_visibles_en_attente(),
            )
        } else {
            let Some(vue) = state.espace.vues.get(&id) else {
                continue;
            };
            let pdf_manquant = vue.render.lecteur.is_none()
                || (!vue.render.content.is_empty()
                    && vue.render.lecteur_empreinte.as_deref()
                        != Some(vue.render.content.as_str()));
            (
                vue.mode,
                vue.render.document.is_none() && !vue.render.done && !vue.render.pending,
                vue.render.document.is_some()
                    && pdf_manquant
                    && !vue.render.source_modifiee
                    && !vue.render.recompiler
                    && vue.render.errors.is_empty()
                    && !vue.render.export_en_cours
                    && !vue.render.export_tente,
                vue.render.document.is_some()
                    && !vue.render.texte_est_pret(vue.render.content.as_str()),
                vue.render.document.is_some()
                    && !pdf_manquant
                    && !vue.render.source_modifiee
                    && !vue.render.recompiler
                    && !vue.render.pending
                    && !vue.render.compilation_immediate
                    && !vue.render.export_en_cours
                    && vue.render.errors.is_empty()
                    && vue.render.rendering.is_empty()
                    && vue.render.a_des_pages_visibles_en_attente(),
            )
        };

        if mode != crate::app::state::ModeVue::Rendu || (!compile && !pdf && !texte && !raster) {
            continue;
        }

        taches.push(Task::done(Message::RetourVue(
            id,
            Box::new(Message::RenduInitialiser),
        )));
    }

    (!taches.is_empty()).then(|| Task::batch(taches))
}

fn generer_le_pdf_du_rendu(state: &mut State) -> Task<Message> {
    // Le document compilé est déjà là : l'aperçu n'a aucune raison de faire
    // une seconde compilation Typst pour produire son PDF, à condition qu'il
    // décrive bien la version courante du texte (jamais une version périmée).
    let empreinte = state.compilation_fingerprint();
    let document = state
        .render
        .document
        .as_ref()
        .filter(|_| state.render.content == empreinte && !state.render.recompiler)
        .cloned();

    state.render.export_en_cours = true;
    state.render.export_empreinte = Some(empreinte);

    if let Some(document) = document {
        return Task::perform(
            async move { crate::typst::render::pdf_du_document(&document) },
            |octets| {
                Message::PdfApercu(
                    octets.ok_or_else(|| "Le PDF du document n'a pas pu être généré.".to_string()),
                )
            },
        );
    }

    // Filet de sécurité pour une vue sans document à jour : le chemin complet
    // compile la version courante, exporte et signale ses erreurs.
    let dir = state.document_dir();
    let (entry, overrides) = state.compilation_unit();
    let entrees = crate::project::metadonnees::Metadonnees::charger(&state.project.dir).entrees();
    Task::perform(
        async move { crate::typst::render::render_pdf_avec_entrees(&dir, &entry, &overrides, &entrees) },
        |octets| {
            Message::PdfApercu(octets.ok_or_else(|| {
                "La compilation a échoué : corrigez les erreurs signalées dans le panneau."
                    .to_string()
            }))
        },
    )
}

/// L'aperçu suit la ligne qu'on lit.
///
/// Typst ne relie pas une ligne à une page ; il relie chaque **titre** à la
/// sienne. La ligne du haut de la zone de rédaction désigne donc le titre qui la
/// domine, et c'est sa page qu'on montre : exacte aux titres près, et c'est la
/// seule correspondance que la composition donne.
fn follow_editor_scroll(state: &mut State) -> Task<Message> {
    let Some(page) = page_de_lecture(state) else {
        return Task::none();
    };

    // Déjà là : ne rien faire. Sans cette garde, chaque défilement renverrait la
    // même opération à l'aperçu, soixante fois par seconde.
    if state.render.followed_page == Some(page) {
        return Task::none();
    }

    state.render.followed_page = Some(page);

    if crate::app::epreuves::actif("vue") {
        println!("[vue] suivi : page {}", page + 1);
    }

    // En vue scindée, si une autre vue du même document est ouverte en Rendu,
    // scroller son panneau Aperçu plutôt que celui de l'éditeur actif.
    let cle = (state.project.dir.clone(), state.editor.path.clone());
    let apercu_scinde = if state.mode != crate::app::state::ModeVue::Rendu {
        state
            .espace
            .vues
            .iter()
            .find(|(_, vue)| {
                vue.mode == crate::app::state::ModeVue::Rendu
                    && (vue.project.dir.clone(), vue.editor.path.clone()) == cle
            })
            .map(|(id, _)| *id)
    } else {
        None
    };

    if let Some(id_apercu) = apercu_scinde {
        let sizes = crate::ui::preview::sizes_de_la_vue(&state.render);
        if let Some(position) = crate::ui::preview::position_dans_la_vue(&state.render, page) {
            let offset = crate::ui::preview::scroll_offset_for_page(&sizes, position);
            return iced::advanced::widget::operate(
                iced::advanced::widget::operation::scrollable::scroll_to::<Message>(
                    iced::widget::Id::from(format!("apercu-{id_apercu}")),
                    iced::advanced::widget::operation::scrollable::AbsoluteOffset {
                        x: None,
                        y: Some(offset.max(0.0)),
                    },
                ),
            );
        }
    }

    scroll_preview_to_page(state, page)
}

/// La page du sommaire qui correspond au haut de la vue d'édition.
///
/// Typst ne relie pas une ligne à une page ; il relie chaque **titre** à la
/// sienne. La ligne du haut de la zone de rédaction désigne donc le titre qui
/// la domine, et c'est sa page qu'on montre : exacte aux titres près, et c'est
/// la seule correspondance que la composition donne.
pub(crate) fn page_de_lecture(state: &State) -> Option<usize> {
    let path = state.editor.path.clone()?;
    let hauteur = f64::from(state.editor.editor.line_height()).max(1.0);
    let ligne = (f64::from(state.editor.editor.viewport_scroll()) / hauteur).ceil() as usize + 1;

    let index = crate::typst::render::entry_covering(&state.render.outline, &path, ligne)?;
    Some(state.render.outline[index].page)
}

/// Fait défiler l'aperçu jusqu'à une page et synchronise la plage visible
/// ainsi que la rasterisation sans attendre un `on_scroll` manuel.
pub(crate) fn scroll_preview_to_page(state: &mut State, page: usize) -> Task<Message> {
    if state.render.document.is_none() {
        return Task::none();
    }

    // La vue peut ne montrer qu'un chapitre : une page hors de sa tranche
    // n'a pas de place dans le défilement. On convertit d'abord la page du
    // document en position dans la tranche.
    let Some(position) = crate::ui::preview::position_dans_la_vue(&state.render, page) else {
        return Task::none();
    };

    let sizes = crate::ui::preview::sizes_de_la_vue(&state.render);

    let offset = crate::ui::preview::scroll_offset_for_page(&sizes, position);
    let maximal = crate::ui::preview::defilement_maximal(&state.render);
    state.render.scroll.1 = offset.clamp(0.0, maximal);
    synchroniser_plage_visible(state);

    let defilement = scroll_preview_to_position(state, offset);
    let raster = if state.mode == crate::app::state::ModeVue::Rendu {
        rasterisation::visible(state)
    } else {
        Task::none()
    };
    Task::batch([defilement, raster])
}

/// Fait défiler l'aperçu à un décalage absolu donné.
///
/// C'est l'ancre exacte d'une vue : au retour en mode rendu, le scrollable
/// est reconstruit et repart de zéro ; cette opération le remet là où il
/// était, sans arrondir à une page.
pub(crate) fn scroll_preview_to_position(state: &State, y: f32) -> Task<Message> {
    iced::advanced::widget::operate(iced::advanced::widget::operation::scrollable::scroll_to::<
        Message,
    >(
        id_du_scrollable(state),
        iced::advanced::widget::operation::scrollable::AbsoluteOffset {
            x: None,
            y: Some(y.max(0.0)),
        },
    ))
}

/// Recalcule `visible` et `visible_exact` depuis la géométrie réelle du
/// document, la fenêtre mesurée et le défilement courant.
pub(crate) fn synchroniser_plage_visible(state: &mut State) {
    let Some(document) = state.render.document.as_deref() else {
        state.render.visible = None;
        state.render.visible_exact = None;
        return;
    };
    let total = crate::typst::render::page_count(document);
    if total == 0 {
        state.render.visible = None;
        state.render.visible_exact = None;
        return;
    }
    let maximal = crate::ui::preview::defilement_maximal(&state.render);
    state.render.scroll.1 = state.render.scroll.1.clamp(0.0, maximal);
    let box_size = state
        .render
        .viewport
        .unwrap_or_else(crate::ui::preview::default_viewport);
    let sizes = crate::ui::preview::sizes_de_la_vue(&state.render);
    let pages = crate::ui::preview::pages_de_la_vue(&state.render);
    let (d_exact, f_exact) = crate::ui::preview::visible_pages_exact(
        &sizes,
        state.render.scroll.1,
        state.render.scroll.1 + box_size.height,
    );
    let (d_vis, f_vis) = crate::ui::preview::visible_pages(
        &sizes,
        state.render.scroll.1,
        state.render.scroll.1 + box_size.height,
    );
    state.render.visible_exact = Some((
        pages.get(d_exact).copied().unwrap_or(0),
        pages.get(f_exact).copied().unwrap_or(0),
    ));
    state.render.visible = Some((
        pages.get(d_vis).copied().unwrap_or(0),
        pages.get(f_vis).copied().unwrap_or(0),
    ));
}

/// Le message qu'un défilement **demandé par l'application** produirait.
///
/// Le scrollable ne signale ses déplacements que venus du geste : une
/// opération `scroll_to` déplace la vue sans publier son `on_scroll`. Or
/// l'aperçu doit savoir ce qu'il montre — quelles pages rasteriser, où poser
/// l'indicateur. On refait donc ici le calcul de la vue, avec les mêmes
/// fonctions et la même convention de repère, pour que l'élan du défilement
/// traverse exactement le chemin d'un vrai défilement.
pub(crate) fn apercu_defile(state: &State, y: f32) -> Message {
    let sizes = crate::ui::preview::sizes_de_la_vue(&state.render);
    let pages = crate::ui::preview::pages_de_la_vue(&state.render);
    let fenetre = state.render.fenetre.unwrap_or(iced::Rectangle::new(
        iced::Point::ORIGIN,
        crate::ui::preview::default_viewport(),
    ));
    let (premiere, derniere) = crate::ui::preview::visible_pages(&sizes, y, y + fenetre.height);

    Message::ViewportChanged(
        pages.get(premiere).copied().unwrap_or(0),
        pages.get(derniere).copied().unwrap_or(premiere),
        fenetre,
        Some((state.render.scroll.0, y)),
    )
}

/// Rend la position verticale de l'aperçu, quand il a déjà été déplacé.
pub(crate) fn restaurer_l_apercu(state: &mut State) -> Task<Message> {
    if state.render.document.is_none() || state.render.fenetre.is_none() {
        return Task::none();
    }

    synchroniser_plage_visible(state);
    let defilement = scroll_preview_to_position(
        state,
        crate::ui::preview::offset_absolu(state.render.scroll.1),
    );
    let raster = if state.mode == crate::app::state::ModeVue::Rendu {
        rasterisation::visible(state)
    } else {
        Task::none()
    };
    Task::batch([defilement, raster])
}

/// Applique un mode de zoom et invalide les images rasterisées à l'ancienne
/// échelle, sans élargir le cache au-delà du voisinage visible.
fn set_preview_zoom(state: &mut State, zoom: crate::app::state::PreviewZoomMode) -> Task<Message> {
    let zoom = crate::ui::preview::normalize_zoom(zoom);

    if state.render.zoom == zoom {
        return Task::none();
    }

    // Le zoom replace la vue : l'élan d'un geste précédent n'a plus de sens.
    state.render.glisse = None;
    state.render.dernier_defilement = None;

    let box_size = state
        .render
        .viewport
        .unwrap_or_else(crate::ui::preview::default_viewport);
    let document = state.render.document.clone();

    // L'ancre du zoom : le point sous le curseur — le milieu de la fenêtre
    // quand le curseur n'est pas connu. C'est lui qui ne doit pas bouger
    // (bug-report-9 : « centrée sur l'emplacement du curseur »).
    let fenetre = state
        .render
        .fenetre
        .unwrap_or(iced::Rectangle::new(iced::Point::ORIGIN, box_size));
    let curseur = state.layout.cursor;
    let (cx, cy) = (
        (curseur.x - fenetre.x).clamp(0.0, fenetre.width),
        (curseur.y - fenetre.y).clamp(0.0, fenetre.height),
    );

    // Le rapport ancien → nouveau, lu sur la page qui porte l'ancre.
    // La page appartient à la tranche affichée : en vue de chapitre, les
    // coordonnées de défilement ne commencent pas à la page 0 du document.
    let pages = crate::ui::preview::pages_de_la_vue(&state.render);
    let avant = crate::ui::preview::sizes_de_la_vue(&state.render);
    let apres: Vec<(f32, f32)> = document
        .as_deref()
        .map(|document| {
            let toutes = crate::ui::preview::sizes_of_with_zoom(document, box_size, zoom);
            pages
                .iter()
                .filter_map(|index| toutes.get(*index).copied())
                .collect()
        })
        .unwrap_or_default();

    let facteur = if avant.is_empty() || apres.is_empty() {
        1.0
    } else {
        let y = state.render.scroll.1 + cy;
        let position = (0..avant.len())
            .find(|position| {
                crate::ui::preview::scroll_offset_for_page(&avant, *position) + avant[*position].1
                    > y
            })
            .unwrap_or(0);
        apres[position].1 / avant[position].1.max(1.0)
    };

    state.render.zoom = zoom;
    state.render.scroll_direction = 0;
    state
        .render
        .vue_generation
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let total = state
        .render
        .document
        .as_deref()
        .map_or(0, crate::typst::render::page_count);
    // La fenêtre montre d'autres pages à la nouvelle taille : la visibilité
    // se recalcule, sans attendre un défilement (feuille de route, phase 3).
    if !apres.is_empty() {
        let (debut, fin) =
            crate::ui::preview::pages_visibles(&apres, fenetre.height, state.render.scroll.1);
        state.render.visible = Some((
            pages.get(debut).copied().unwrap_or(0),
            pages.get(fin).copied().unwrap_or(0),
        ));
        // La plage exacte commande les rendus de la fenêtre, la marge ceux
        // du préchargement : les deux suivent le nouveau zoom immédiatement,
        // sans attendre un événement de défilement.
        let (debut, fin) = crate::ui::preview::visible_pages_exact(
            &apres,
            state.render.scroll.1,
            state.render.scroll.1 + fenetre.height,
        );
        state.render.visible_exact = Some((
            pages.get(debut).copied().unwrap_or(0),
            pages.get(fin).copied().unwrap_or(0),
        ));
    }
    state.render.invalidate_rasterization(total);
    state.render.bound_page_cache();

    // Le geste continue : le rendu net part quand il s'arrête — un cran de
    // molette ne vaut pas un rendu (bug-report-9, geste différé).
    state.render.zoom_depuis = Some(std::time::Instant::now());

    // La cible de défilement : l'ancre reste sous le curseur. Elle est
    // **imposée** : c'est aussi ce qui neutralise le défilement que la
    // molette a laissé fuiter pendant ctrl+molette.
    let cible_x = (state.render.scroll.0 + cx) * facteur - cx;
    let cible_y = (state.render.scroll.1 + cy) * facteur - cy;

    let (largeur_contenu, hauteur_contenu) = if apres.is_empty() {
        (0.0, 0.0)
    } else {
        let largeur = crate::ui::preview::largeur_colonne(&apres, fenetre.width);
        let hauteur: f32 = apres.iter().map(|(_, h)| *h).sum();
        (largeur, hauteur)
    };

    let cible_x = cible_x.clamp(0.0, (largeur_contenu - fenetre.width).max(0.0));
    let cible_y = cible_y.clamp(0.0, (hauteur_contenu - fenetre.height).max(0.0));

    iced::advanced::widget::operate(iced::advanced::widget::operation::scrollable::scroll_to::<
        Message,
    >(
        id_du_scrollable(state),
        iced::advanced::widget::operation::scrollable::AbsoluteOffset {
            x: Some(cible_x),
            y: Some(cible_y),
        },
    ))
}

/// Relie les titres composés par Typst aux lignes du `document.tw` canonique.
///
/// L'assemblage peut aussi être ouvert pour régler ses normes : les destinations
/// du sommaire restent alors le document unique, pas les anciens chapitres
/// inclus par l'archive Typst. Les titres bruts sans équivalent dans l'AST sont
/// écartés puisqu'ils n'ont pas de ligne `.tw` à ouvrir.
fn source_outline(
    state: &State,
    outline: Vec<crate::typst::render::OutlineEntry>,
) -> Vec<crate::typst::render::OutlineEntry> {
    if state.editor.is_intermediate() {
        let Some(path) = state.editor.path.clone() else {
            return Vec::new();
        };
        let contenu = state.editor.content();

        // Le rattachement n'a pas besoin de l'AST : il compare le texte composé
        // aux lignes de titre écrites.
        let mappes = map_outline_to_source(path.clone(), &contenu, outline);

        // Une composition muette n'efface pas les titres du document : on
        // liste alors ceux de la source, sans page. Mieux vaut un sommaire
        // sans pagination qu'un sommaire vide.
        return if mappes.is_empty() {
            sommaire_de_la_source(path, &contenu)
        } else {
            mappes
        };
    }

    let assembly_is_open = state
        .editor
        .path
        .as_deref()
        .is_some_and(|path| crate::project::same_file(path, &state.project.main));
    if !assembly_is_open {
        return outline;
    }

    let Some(path) = state.project.document.clone() else {
        return outline;
    };
    let Ok(source) = std::fs::read_to_string(&path) else {
        return outline;
    };
    map_outline_to_source(path, &source, outline)
}

fn map_outline_to_source(
    path: std::path::PathBuf,
    source: &str,
    outline: Vec<crate::typst::render::OutlineEntry>,
) -> Vec<crate::typst::render::OutlineEntry> {
    let source_headings = crate::langage::parse::titres_du_texte(source);

    // Sans titre dans la source, il n'y a rien à rattacher : rendre le
    // sommaire tel quel vaut mieux que le vider.
    if source_headings.is_empty() {
        return outline;
    }

    let mut next_heading = 0;

    // Pré-normalisation pour éviter qu'un titre généré supplémentaire (comme
    // « Table des matières » ou « Bibliographie ») ne vole le prochain titre
    // réel de même niveau par repli et ne saute toute sa sous-arborescence.
    let textes_source: Vec<String> = source_headings
        .iter()
        .map(|h| normalise_espace(&h.text))
        .collect();
    let textes_outline: Vec<(bool, usize, String)> = outline
        .iter()
        .map(|entry| {
            let du_doc = entry.file.as_ref().is_some_and(|fichier| {
                fichier
                    .file_name()
                    .is_some_and(|nom| nom == crate::langage::pipeline::GENERATED_FILE)
            });
            (du_doc, entry.level, normalise_espace(&entry.text))
        })
        .collect();

    outline
        .into_iter()
        .enumerate()
        .filter_map(|(pos, mut entry)| {
            // Un titre venu d'un autre fichier — la page des sources, par
            // exemple — porte déjà sa ligne : on ne le remappe pas.
            if !textes_outline[pos].0 {
                return Some(entry);
            }

            let texte = &textes_outline[pos].2;

            // Le texte d'abord : c'est la correspondance exacte.
            let exact =
                source_headings
                    .iter()
                    .enumerate()
                    .skip(next_heading)
                    .find(|(idx, heading)| {
                        heading.level as usize == entry.level && textes_source[*idx] == *texte
                    });

            // À défaut, le prochain titre de même niveau — **sauf** si ce titre
            // source correspond exactement à une entrée ultérieure du sommaire
            // composé (cas d'un titre généré comme « Table des matières » qui ne
            // doit jamais dévorer les titres réels ni leurs sous-titres).
            let found = exact.or_else(|| {
                let (idx, heading) = source_headings
                    .iter()
                    .enumerate()
                    .skip(next_heading)
                    .find(|(_, heading)| heading.level as usize == entry.level)?;
                let reserve_plus_loin = textes_outline[pos + 1..].iter().any(|(du_doc, lvl, t)| {
                    *du_doc && *lvl == heading.level as usize && *t == textes_source[idx]
                });
                (!reserve_plus_loin).then_some((idx, heading))
            });

            let (index, heading) = found?;
            next_heading = index + 1;
            entry.file = Some(path.clone());
            entry.line = heading.line;
            Some(entry)
        })
        .collect()
}

/// Le sommaire tiré de la source seule, quand la composition n'a rien donné.
///
/// Les pages manquent — la composition seule les connaît — mais les titres
/// sont là, à leur ligne : le panneau garde son rôle de navigation.
/// Le sommaire, lu dans le texte seul.
///
/// Ni la composition ni l'AST ne sont ici nécessaires : quand la composition ne
/// rend rien — compilation en échec, aperçu jamais ouvert — les titres écrits
/// doivent encore se lister. La lecture du texte ne dépend d'aucun état.
fn sommaire_de_la_source(
    path: std::path::PathBuf,
    source: &str,
) -> Vec<crate::typst::render::OutlineEntry> {
    crate::langage::parse::titres_du_texte(source)
        .into_iter()
        .map(|titre| crate::typst::render::OutlineEntry {
            level: titre.level as usize,
            text: titre.text,
            file: Some(path.clone()),
            line: titre.line,
            page: 0,
        })
        .collect()
}

/// Le texte d'un titre, ramené à des espaces simples et apostrophes droites —
/// la comparaison ne doit pas dépendre des espaces insécables ni des
/// apostrophes typographiques que la composition a pu poser.
fn normalise_espace(texte: &str) -> String {
    texte
        .replace(['\u{2019}', '\u{2018}'], "'")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Sélectionne dans la source le lien interne qui ne trouve plus sa cible.
fn aller_au_lien_interne(state: &mut State, reference: &str) -> Task<Message> {
    let aiguille = format!("[[{reference}");
    let contenu = state.editor.content();
    let Some(debut) = contenu.find(&aiguille) else {
        state.note = Some(crate::app::state::Note::info(
            "Ce lien n'est plus dans le document.",
        ));
        return Task::none();
    };
    let fin = contenu[debut..]
        .find("]]")
        .map(|offset| debut + offset + 2)
        .unwrap_or(debut + aiguille.len());
    state.editor.editor.request_focus();
    state
        .editor
        .selectionner_plage(debut, fin)
        .map(Message::Editor)
}

/// Met à jour les soulignements discrets du correcteur orthographique si le
/// tampon ou les réglages ont évolué.
pub(crate) fn rafraichir_orthographe(state: &mut State) {
    let est_tw = state.editor.is_intermediate();
    let revision = state.editor.editor.buffer_revision();
    let contenu = if est_tw && state.orthographe.actif {
        state.editor.content()
    } else {
        String::new()
    };
    if est_tw && state.orthographe.actif {
        let mut contexte = std::collections::HashSet::new();
        for p in &state.plugins.personnes.entrees {
            let champs = [
                Some(p.nom.as_str()),
                p.nom_simple.as_deref(),
                p.alias.as_deref(),
            ]
            .into_iter()
            .flatten()
            .chain(p.variantes.iter().map(String::as_str));
            for champ in champs {
                for mot in champ.split(|c: char| !c.is_alphabetic() && c != '-' && c != '\'') {
                    if mot.chars().count() >= 2 {
                        contexte.insert(mot.to_lowercase());
                    }
                }
            }
        }
        let glossaire = crate::project::glossaire::Glossaire::charger(&state.project.dir);
        for e in glossaire.entrees {
            for champ in [e.short, e.long, e.plural, e.longplural]
                .into_iter()
                .flatten()
            {
                for mot in champ.split(|c: char| !c.is_alphabetic() && c != '-' && c != '\'') {
                    if mot.chars().count() >= 2 {
                        contexte.insert(mot.to_lowercase());
                    }
                }
            }
        }
        state.correcteur.definir_mots_contexte(contexte);
    }
    let change =
        state
            .correcteur
            .analyser_si_besoin(&contenu, revision, est_tw, &state.orthographe);
    if change || state.correcteur.anomalies.is_empty() {
        let soulignements = state.correcteur.soulignements(&state.resolved.palette);
        state.editor.set_soulignements_orthographe(soulignements);
    }
}

/// Signale à toutes les vues du projet courant que ses sources ou fiches ont
/// évolué, pour que les indicateurs « en live » et la bascule le sachent sans
/// attendre le prochain tic.
pub(crate) fn marquer_source_projet_modifiee(state: &mut State) {
    let projet = state.project.dir.clone();
    state.render.source_modifiee = true;
    for vue in state.espace.vues.values_mut() {
        if vue.project.dir == projet {
            vue.render.source_modifiee = true;
        }
    }
}

/// Signale à toutes les vues du projet courant qu'une ressource externe ou un
/// réglage (normes, métadonnées, plugin…) impose de recompiler.
pub(crate) fn invalider_rendu_projet(state: &mut State) {
    let projet = state.project.dir.clone();
    if !state.render.content.is_empty() {
        state.rendus_partages.remove(&state.render.content);
    }
    state.render.marquer_recompilation();
    for vue in state.espace.vues.values_mut() {
        if vue.project.dir == projet {
            if !vue.render.content.is_empty() {
                state.rendus_partages.remove(&vue.render.content);
            }
            vue.render.marquer_recompilation();
        }
    }
}

/// Lance une compilation unique pour l'empreinte donnée si aucune n'est déjà
/// en cours ; si une compilation antérieure tourne encore, demande une reprise
/// immédiate dès son retour.
pub(crate) fn lancer_compilation(state: &mut State, empreinte: String) -> Task<Message> {
    let sync = routeur::personnes::synchroniser_images_appelees(state);
    if state.render.pending {
        if state.render.derniere_demande.as_deref() != Some(empreinte.as_str())
            || state.render.recompiler
        {
            state.render.compilation_immediate = true;
            state.render.source_modifiee = true;
        }
        return sync;
    }
    state.render.pending = true;
    state.render.derniere_demande = Some(empreinte);
    state.render.compilation_immediate = false;
    Task::batch([sync, compile_task(state)])
}

/// Relance l'aperçu après une écriture des normes, métadonnées ou ressources.
///
/// `pending` seul ne suffit pas : le tick le voit levé et s'arrête, sans
/// qu'aucune tâche ne travaille — le document restait « en compilation »
/// jusqu'au redémarrage. On invalide d'abord les caches du projet puis on
/// démarre ou enchaîne une compilation unique.
pub(crate) fn relancer_compilation(state: &mut State) -> Task<Message> {
    invalider_rendu_projet(state);
    let empreinte = state.compilation_fingerprint();
    lancer_compilation(state, empreinte)
}

/// Régénère le PDF de l'aperçu depuis le dernier document compilé lorsque le
/// lecteur affiché n'est plus de la même compilation (par exemple parce qu'un
/// export antérieur a occupé `export_en_cours` pendant la dernière frappe).
pub(crate) fn regenerer_pdf_si_necessaire(state: &mut State) -> Task<Message> {
    if state.mode != crate::app::state::ModeVue::Rendu
        || state.render.export_en_cours
        || state.render.export_tente
        || state.render.source_modifiee
        || state.render.recompiler
        || !state.render.errors.is_empty()
    {
        return Task::none();
    }
    let Some(document) = state.render.document.clone() else {
        return Task::none();
    };
    let empreinte = state.render.content.clone();
    if state.render.lecteur.is_some()
        && state.render.lecteur_empreinte.as_deref() == Some(empreinte.as_str())
    {
        return Task::none();
    }
    if let Some(partage) = state.rendus_partages.get(&empreinte)
        && let Some(lecteur) = &partage.lecteur
    {
        state.render.lecteur = Some(lecteur.clone());
        state.render.lecteur_empreinte = Some(empreinte);
        state.render.accorder_texte_au_pdf();
        let total = crate::typst::render::page_count(&document);
        state.render.invalidate_rasterization(total);
        return rasterisation::visible(state);
    }

    state.render.export_en_cours = true;
    Task::perform(
        async move { crate::typst::render::pdf_du_document(&document) },
        move |octets| {
            Message::PdfDocumentPret(
                empreinte.clone(),
                octets.ok_or_else(|| "Le PDF du document n'a pas pu être généré.".to_string()),
            )
        },
    )
}

/// Garantit qu'une vue de rendu (lors d'un basculement, d'un changement d'onglet,
/// d'une scission ou de son initialisation) compile et affiche toujours la
/// toute dernière version du document.
pub(crate) fn assurer_rendu_a_jour(state: &mut State, depuis_bascule: bool) -> Task<Message> {
    if state.mode != crate::app::state::ModeVue::Rendu {
        return Task::none();
    }
    if depuis_bascule {
        state.render.export_tente = false;
    }

    let empreinte = state.compilation_fingerprint();

    if !state.render.recompiler
        && !state.render.pending
        && let Some(partage) = state.rendus_partages.get(&empreinte).cloned()
        && let Some(doc) = partage.document
    {
        let meme_compilation = state.render.content == empreinte && state.render.document.is_some();
        if !meme_compilation {
            let total = crate::typst::render::page_count(&doc);
            state.render.content = empreinte.clone();
            state.render.done = true;
            state.render.errors.clear();
            state.render.warnings.clear();
            state.render.source_modifiee = false;
            state.render.seen.clear();
            state.render.changed_at = None;
            state.render.derniere_demande = None;
            state.render.document = Some(doc);
            synchroniser_plage_visible(state);
            state.render.rendering.clear();
            state.render.page_cache.retain(|index, _| *index < total);
            state.render.invalidate_rasterization(total);
            if state.render.outline.is_empty() {
                state.render.outline = sommaire_de_la_source(
                    state.editor.path.clone().unwrap_or_default(),
                    &state.editor.content(),
                );
            }
        } else {
            state.render.source_modifiee = false;
            synchroniser_plage_visible(state);
        }
        if let Some(lecteur) = partage.lecteur
            && state.render.lecteur_empreinte.as_deref() != Some(empreinte.as_str())
        {
            state.render.lecteur = Some(lecteur);
            state.render.lecteur_empreinte = Some(empreinte.clone());
            state.render.accorder_texte_au_pdf();
            let total = state
                .render
                .document
                .as_deref()
                .map_or(0, crate::typst::render::page_count);
            synchroniser_plage_visible(state);
            state.render.invalidate_rasterization(total);
        }
    }

    let compile_a_jour = !state.render.recompiler
        && state.render.content == empreinte
        && (state.render.document.is_some()
            || (state.render.done && !state.render.errors.is_empty() && !depuis_bascule));

    let mut taches = Vec::new();

    if !compile_a_jour {
        state.render.source_modifiee = state.render.content != empreinte || state.render.recompiler;
        taches.push(lancer_compilation(state, empreinte));

        // Tant qu'aucun document compilé n'existe encore (`document.is_none()`),
        // la bascule génère le PDF en parallèle sur la version courante. En
        // revanche, si `document` contient une version **antérieure**, on
        // n'exporte jamais ce vieux document : `RenderDone` exportera la
        // nouvelle version dès la fin de sa compilation.
        if depuis_bascule && state.render.document.is_none() && !state.render.export_en_cours {
            taches.push(generer_le_pdf_du_rendu(state));
        }

        return Task::batch(taches);
    }

    state.render.source_modifiee = false;
    state.render.changed_at = None;
    state.render.seen.clear();

    if let Some(document) = state.render.document.clone() {
        if !state.render.texte_est_pret(&empreinte) {
            state.render.texte_en_cours = Some(empreinte.clone());
            taches.push(rendu::extraire_texte(document, empreinte.clone()));
        }

        let pdf_manquant = state.render.lecteur.is_none()
            || state.render.lecteur_empreinte.as_deref() != Some(empreinte.as_str());
        if pdf_manquant && !state.render.export_en_cours && !state.render.export_tente {
            taches.push(if depuis_bascule {
                generer_le_pdf_du_rendu(state)
            } else {
                regenerer_pdf_si_necessaire(state)
            });
        } else if !pdf_manquant {
            taches.push(rasterisation::visible(state));
        }
    }

    Task::batch(taches)
}

/// Lance la compilation du document (moteur Typst en bibliothèque).
fn compile_task(state: &State) -> Task<Message> {
    let cle = (
        state.project.dir.clone(),
        state
            .editor
            .path
            .clone()
            .unwrap_or_else(|| state.project.main.clone()),
    );
    let dir = state.document_dir();
    let (entry, overrides, preparation) = state.compilation_unit_avec_diagnostics();

    // Les métadonnées du projet deviennent les entrées `sys.inputs` : ce
    // sont elles que les quick parts appellent ({titre}, {auteur}… —
    // bug-report-7, point 9). Avant, personne ne les remplissait.
    let entrees = crate::project::metadonnees::Metadonnees::charger(&dir).entrees();

    Task::perform(
        async move {
            let mut resultat =
                crate::typst::render::compile_avec_entrees(&dir, &entry, &overrides, &entrees);
            // Les citations neutralisées pendant la préparation sont des
            // avertissements au même titre que ceux du compilateur — les
            // masquer ici les condamnerait au silence.
            resultat.warnings.splice(0..0, preparation);
            resultat
        },
        move |resultat| Message::RetourDocument(cle, Box::new(Message::RenderDone(resultat))),
    )
}

/// Recompile le document périodiquement : le moteur n'est relancé que si le
/// contenu a changé depuis la dernière compilation (debounce par inactivité).
///
/// Au repos, le tic s'espère : un document immobile n'a aucune raison de
/// réveiller l'interface dix fois par seconde.
fn subscription_timer(state: &State) -> Subscription<Message> {
    let rendu = a_une_vue_de_rendu(state);
    let mots_dus = state.render.words_pending
        && state.render.words_depuis.is_none_or(|depuis| {
            depuis.elapsed() >= std::time::Duration::from_millis(crate::app::state::IDLE_DELAY_MS)
        });
    let rendu_actif_ou_attente = |render: &crate::app::state::RenderState| {
        render.pending
            || render.export_en_cours
            || render.changed_at.is_some()
            || render.source_modifiee
            || render.recompiler
            || render.compilation_immediate
            || !render.done
            || render.lecteur_empreinte.as_deref() != Some(render.content.as_str())
            || (render.document.is_some() && render.lecteur.is_none())
            || render.reprise_apercu
            || render.reprise_apres_compilation
            || render.reprise_page.is_some()
            || render.a_des_pages_visibles_en_attente()
    };
    let rendu_occupe = (state.mode == crate::app::state::ModeVue::Rendu
        && rendu_actif_ou_attente(&state.render))
        || state.espace.grille.iter().any(|(_, panneau)| {
            panneau
                .onglets
                .get(panneau.actif)
                .and_then(|id| state.espace.vues.get(id))
                .is_some_and(|vue| {
                    vue.mode == crate::app::state::ModeVue::Rendu
                        && rendu_actif_ou_attente(&vue.render)
                })
        });
    let attend = state.render.pending
        || mots_dus
        || state.render.zoom_depuis.is_some()
        || rendu_occupe
        || (rendu
            && (state.render.changed_at.is_some()
                || state.render.source_modifiee
                || state.render.recompiler))
        || state.plugins.bible.survol_candidat.is_some();

    let intervalle = if attend {
        RENDER_INTERVAL_MS
    } else {
        RENDER_INTERVAL_IDLE_MS
    };

    time::every(time::milliseconds(intervalle)).map(|_| Message::RenderTick)
}

/// Écrit le document sur le disque à intervalle régulier, et seulement s'il
/// y a quelque chose à écrire.
///
/// Écrire à chaque compilation réussie produisait une écriture disque toutes
/// les 300 ms pendant la frappe ; la sauvegarde est maintenant différée et
/// regroupée.
/// L'élan du défilement de l'aperçu : un tick tant qu'il glisse.
///
/// L'abonnement n'existe que pendant le glissement — pas de réveil toutes les
/// 16 ms pour un aperçu immobile.
fn subscription_glisse(state: &State) -> Subscription<Message> {
    if state.render.glisse.is_none() || !a_une_vue_de_rendu(state) {
        return Subscription::none();
    }

    time::every(time::milliseconds(16)).map(|_| Message::ApercuGlisse)
}

fn subscription_save() -> Subscription<Message> {
    time::every(time::milliseconds(SAVE_INTERVAL_MS)).map(|_| Message::SaveTick)
}

/// Lit le thème du système au démarrage, puis suit ses changements.
///
/// `iced` détecte la préférence de couleur du système (par `mundy` sous
/// Linux) : il suffit de la demander une fois, puis de s'abonner.
fn subscription_system_theme() -> Subscription<Message> {
    iced::system::theme_changes().map(|mode| Message::SystemTheme(Some(mode)))
}

/// Suit le curseur pendant qu'un séparateur est tenu.
///
/// `mouse_area::on_move` ne sert à rien ici : il cesse de émettre dès que le
/// curseur quitte la bande de 6 px, ce qui arrive à chaque glissement un peu
/// vif. Il faut donc écouter la souris au niveau de la fenêtre, et ne rien
/// faire tant qu'aucun séparateur n'est saisi.
fn subscription_drag() -> Subscription<Message> {
    iced::event::listen_with(|event, status, _window| match status {
        // Un glissement de séparateur est une interaction exclusive : on prend
        // les événements même si un widget les a capturés.
        Status::Captured | Status::Ignored => match event {
            Event::Mouse(iced::mouse::Event::CursorMoved { position }) => {
                Some(Message::MouseMoved(position))
            }
            Event::Mouse(iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left)) => {
                Some(Message::SplitterReleased)
            }
            _ => None,
        },
    })
}

/// Écoute des événements clavier au niveau application.
///
/// Les raccourcis globaux (Ctrl+S, Ctrl+N, Ctrl+O, Ctrl+E) n'agissent que
/// lorsque l'événement n'a pas été consommé par un widget — l'éditeur garde
/// donc la priorité sur ses propres raccourcis.
/// Retient l'identifiant de la fenêtre dès son ouverture.
fn subscription_window() -> Subscription<Message> {
    Subscription::batch(vec![
        iced::window::open_events().map(Message::WindowOpened),
        // La taille de la fenêtre : c'est elle qui dit où il y a de la place
        // pour la liste de complétion.
        iced::window::resize_events().map(|(_id, size)| Message::WindowResized(size)),
    ])
}

fn subscription_keys() -> Subscription<Message> {
    iced::event::listen_with(|event, status, _window| message_evenement(event, status))
}

/// Traduction des événements natifs, y compris ceux capturés par le rendu.
fn message_evenement(event: Event, status: Status) -> Option<Message> {
    match event {
        Event::Window(iced::window::Event::CloseRequested) => Some(Message::FermetureDemandee),
        // Ctrl seul est annoncé par ModifiersChanged, indépendamment de
        // toute frappe. Le suivre ici évite aussi d'avaler Ctrl+S, Ctrl+E…
        Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
            Some(Message::ModificateursTenus {
                controle: modifiers.control(),
                maj: modifiers.shift(),
            })
        }
        Event::Window(iced::window::Event::Unfocused) => Some(Message::ModificateursTenus {
            controle: false,
            maj: false,
        }),
        // Un fichier déposé sur la fenêtre s'ouvre comme un fichier venu de
        // l'OS : un `.tw` de projet s'y décompresse.
        Event::Window(iced::window::Event::FileDropped(chemin)) => {
            Some(Message::OuvrirLeFichier(chemin))
        }
        Event::Keyboard(keyboard::Event::KeyPressed {
            key,
            modified_key,
            physical_key,
            modifiers,
            ..
        }) => {
            let mut touche = key;
            if (modifiers.control() || modifiers.logo()) && !modifiers.alt() {
                if let keyboard::Key::Character(ref m) = modified_key
                    && matches!(m.as_str(), "1" | "2" | "3" | "4" | "5" | "6" | "0")
                {
                    touche = keyboard::Key::Character(m.clone());
                } else if matches!(
                    physical_key,
                    keyboard::key::Physical::Code(keyboard::key::Code::Digit6)
                ) {
                    // Sur Linux/Windows AZERTY, la touche physique 6 produit `-`
                    // sans Maj : ne pas la confondre avec le dézoom `Ctrl+-`.
                    touche = keyboard::Key::Character("6".into());
                } else if let keyboard::Key::Character(ref c) = touche {
                    let normalise = match c.as_str() {
                        "&" => Some("1"),
                        "é" => Some("2"),
                        "\"" => Some("3"),
                        "'" => Some("4"),
                        "(" => Some("5"),
                        "§" => Some("6"),
                        "à" => Some("0"),
                        _ => None,
                    };
                    if let Some(d) = normalise {
                        touche = keyboard::Key::Character(d.into());
                    }
                }
            }
            match status {
                Status::Ignored => Some(Message::RawKey(touche, modifiers)),
                // F11 est un raccourci de **fenêtre**, pas de l'éditeur : même
                // quand le canevas le consomme, il doit basculer.
                Status::Captured
                    if matches!(touche, keyboard::Key::Named(keyboard::key::Named::F11)) =>
                {
                    Some(Message::RawKey(touche, modifiers))
                }
                Status::Captured => None,
            }
        }

        Event::Keyboard(keyboard::Event::KeyReleased { modifiers, .. }) if !modifiers.control() => {
            Some(Message::ModificateursTenus {
                controle: false,
                maj: modifiers.shift(),
            })
        }

        // Le pointeur sort de la zone de texte : le survol d'un verset se
        // termine, au lieu de laisser sa bulle collée à l'écran.
        Event::Mouse(iced::mouse::Event::CursorLeft) => Some(Message::BibleSurvolQuitter),

        // La molette tient le zoom — `Ctrl` de la souris, comme dans tout
        // lecteur de document. Le défilement reste au reste.
        Event::Mouse(iced::mouse::Event::WheelScrolled { delta }) => {
            let pas = match delta {
                iced::mouse::ScrollDelta::Lines { y, .. }
                | iced::mouse::ScrollDelta::Pixels { y, .. } => y,
            };

            (pas != 0.0).then_some(Message::Molette(pas))
        }

        _ => None,
    }
}

#[cfg(test)]
mod tests_de_la_molette {
    use super::*;
    use iced::keyboard::Key;

    #[test]
    fn les_raccourcis_ctrl_restent_transmis_et_la_perte_de_focus_relache_ctrl() {
        let frappe = Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Character("s".into()),
            modified_key: Key::Character("s".into()),
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::KeyS),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::CTRL,
            text: None,
            repeat: false,
        });
        assert!(matches!(
            message_evenement(frappe.clone(), Status::Ignored),
            Some(Message::RawKey(_, _))
        ));
        assert!(message_evenement(frappe, Status::Captured).is_none());

        // F11 traverse la capture de l'éditeur : le mode focus s'ouvre aussi
        // depuis l'écriture.
        let f11 = Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(keyboard::key::Named::F11),
            modified_key: Key::Named(keyboard::key::Named::F11),
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::F11),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::default(),
            text: None,
            repeat: false,
        });
        assert!(matches!(
            message_evenement(f11, Status::Captured),
            Some(Message::RawKey(_, _))
        ));

        assert!(matches!(
            message_evenement(
                Event::Window(iced::window::Event::Unfocused),
                Status::Ignored,
            ),
            Some(Message::ModificateursTenus {
                controle: false,
                maj: false
            })
        ));
        assert!(matches!(
            message_evenement(
                Event::Mouse(iced::mouse::Event::CursorLeft),
                Status::Ignored
            ),
            Some(Message::BibleSurvolQuitter)
        ));
    }

    #[test]
    fn ctrl_seul_puis_la_molette_zoome_sans_autre_frappe() {
        let ctrl = message_evenement(
            Event::Keyboard(keyboard::Event::ModifiersChanged(keyboard::Modifiers::CTRL)),
            Status::Captured,
        );
        assert!(
            matches!(
                ctrl,
                Some(Message::ModificateursTenus { controle: true, .. })
            ),
            "Ctrl seul doit armer le zoom, sans attendre une lettre"
        );
        assert!(matches!(message_evenement(
            Event::Mouse(iced::mouse::Event::WheelScrolled {
                delta: iced::mouse::ScrollDelta::Lines { x: 0.0, y: 1.0 },
            }), Status::Captured,
        ), Some(Message::Molette(pas)) if pas == 1.0));
        assert!(matches!(
            message_evenement(
                Event::Keyboard(keyboard::Event::ModifiersChanged(
                    keyboard::Modifiers::default()
                )),
                Status::Captured,
            ),
            Some(Message::ModificateursTenus {
                controle: false,
                ..
            })
        ));
    }
}

/// Les touches du composeur que son champ de saisie capture.
///
/// Le champ prend la frappe entière — c'est sa fonction — mais il attrape
/// aussi Échap, qu'il se contente de défiler du focus. Le composeur, lui,
/// veut cette touche : on relaie les siennes même capturées, et jamais une
/// autre. L'abonnement n'existe que tant que le composeur est ouvert.
fn subscription_composeur(state: &State) -> Subscription<Message> {
    if state.composeur.is_none() {
        return Subscription::none();
    }

    iced::event::listen_with(|event, status, _window| match status {
        Status::Captured => match event {
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if est_touche_composeur(&key) =>
            {
                Some(Message::RawKey(key, modifiers))
            }
            _ => None,
        },
        Status::Ignored => None,
    })
}

/// Les touches qui font avancer le composeur, et que rien d'autre ne garde.
fn est_touche_composeur(key: &iced::keyboard::Key) -> bool {
    use iced::keyboard::{Key, key::Named};

    matches!(
        key,
        Key::Named(Named::Tab | Named::Enter | Named::Escape | Named::ArrowUp | Named::ArrowDown)
    )
}

/// Les champs de saisie capturent Échap. Le relayer pour fermer la fenêtre
/// active au lieu de laisser la frappe bloquée.
fn subscription_echap_dialogue(state: &State) -> Subscription<Message> {
    let dialogue_actif = (fenetre_ouverte(state) || state.projets_vue || state.parametres_vue)
        && state.palette.is_none()
        && state.composeur.is_none()
        && state.balise_dialogue.is_none();
    if !dialogue_actif {
        return Subscription::none();
    }

    iced::event::listen_with(|event, status, _window| match status {
        Status::Captured => match event {
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if matches!(key, keyboard::Key::Named(keyboard::key::Named::Escape)) =>
            {
                Some(Message::RawKey(key, modifiers))
            }
            _ => None,
        },
        Status::Ignored => None,
    })
}

/// Les touches de la palette que son champ de recherche capture.
///
/// Le champ prend la frappe entière — c'est sa fonction — mais les flèches,
/// `Entrée`, `Tab` et `Échap` conduisent la liste. On les relaie même
/// capturées, comme le composeur le fait pour les siennes.
fn subscription_palette(state: &State) -> Subscription<Message> {
    if state.palette.is_none() {
        return Subscription::none();
    }

    iced::event::listen_with(|event, status, _window| match status {
        Status::Captured => match event {
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if est_touche_palette(&key) =>
            {
                Some(Message::RawKey(key, modifiers))
            }
            _ => None,
        },
        Status::Ignored => None,
    })
}

fn est_touche_palette(key: &iced::keyboard::Key) -> bool {
    use iced::keyboard::{Key, key::Named};

    matches!(
        key,
        Key::Named(Named::Tab | Named::Enter | Named::Escape | Named::ArrowUp | Named::ArrowDown)
    )
}

/// Les touches du formulaire de balise que son champ capture.
fn subscription_balise(state: &State) -> Subscription<Message> {
    if state.balise_dialogue.is_none() {
        return Subscription::none();
    }

    iced::event::listen_with(|event, status, _window| match status {
        Status::Captured => match event {
            Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. })
                if matches!(
                    key,
                    keyboard::Key::Named(
                        keyboard::key::Named::Escape
                            | keyboard::key::Named::Enter
                            | keyboard::key::Named::Tab
                    )
                ) =>
            {
                Some(Message::RawKey(key, modifiers))
            }
            _ => None,
        },
        Status::Ignored => None,
    })
}

fn subscription_menu_contextuel(state: &State) -> Subscription<Message> {
    if state.menu_contextuel.is_none() {
        return Subscription::none();
    }

    iced::event::listen_with(|event, status, _window| match status {
        Status::Ignored => match event {
            Event::Mouse(iced::mouse::Event::ButtonPressed(_)) => {
                Some(Message::MenuContextuelFermer)
            }
            _ => None,
        },
        Status::Captured => None,
    })
}

pub fn subscription(state: &State) -> Subscription<Message> {
    Subscription::batch(vec![
        subscription_timer(state),
        subscription_save(),
        subscription_system_theme(),
        subscription_window(),
        subscription_drag(),
        subscription_keys(),
        subscription_menu_contextuel(state),
        subscription_palette(state),
        subscription_echap_dialogue(state),
        subscription_balise(state),
        subscription_composeur(state),
        subscription_memory(),
        subscription_glisse(state),
    ])
}

/// L'écoute du serveur de langage.
///
/// Deux rythmes, parce qu'un seul ne peut pas convenir aux deux moments : quand
/// une réponse est attendue, l'attente doit être courte — une liste de
/// complétion qui arrive un quart de seconde après la frappe est une liste qu'on
/// a déjà cessé d'attendre ; au repos, un réveil fréquent ne ferait que
/// reconstruire la vue vingt fois par seconde pour rien.
///
/// Sans serveur, il n'y a rien à écouter : l'abonnement disparaît, et
/// La couleur du papier, lue sur le coin supérieur gauche d'une page rendue.
///
/// Le fond d'une page est en haut à gauche : c'est la seule couleur qui
/// permette de remplir un cadre de page avant que sa texture n'existe, sans
/// jamais laisser voir le fond de l'application.
fn paper_colour(image: &crate::typst::render::PageImage) -> Option<iced::Color> {
    let pixel = image.pixels.first_chunk::<4>()?;

    Some(iced::Color::from_rgba8(
        pixel[0],
        pixel[1],
        pixel[2],
        f32::from(pixel[3]) / 255.0,
    ))
}

/// Tâche de démarrage : lire le thème du système avant le premier rendu, pour
/// que la fenêtre n'apparaisse pas une frame en sombre avant de passer au
/// clair (ou l'inverse).
pub fn startup(a_ouvrir: Option<std::path::PathBuf>) -> Task<Message> {
    let mut taches = vec![
        // L'inventaire des polices du système ne conditionne pas l'écriture.
        Task::perform(
            smol::unblock(crate::typst::fonts::familles_pour_choisir),
            Message::FamillesDisponibles,
        ),
        iced::system::theme().map(|mode| Message::SystemTheme(Some(mode))),
        // La densité du rendu vient de l'écran : elle doit être connue avant la
        // première rasterisation, sinon la première page se paie à la densité de
        // repli, et il faut la refaire.
        iced::window::latest()
            .and_then(iced::window::scale_factor)
            .map(Message::ScaleFactor),
    ];

    // Un fichier passé au démarrage — double-clic, « Ouvrir avec… » — s'ouvre
    // comme s'il venait d'être choisi.
    if let Some(chemin) = a_ouvrir {
        taches.push(Task::done(Message::OuvrirLeFichier(chemin)));
    }

    Task::batch(taches)
}

#[cfg(test)]
mod tests {
    use super::*;

    // ---- La table du clavier -------------------------------------

    fn touche(c: &str) -> iced::keyboard::Key {
        iced::keyboard::Key::Character(c.into())
    }

    fn nomme(n: iced::keyboard::key::Named) -> iced::keyboard::Key {
        iced::keyboard::Key::Named(n)
    }

    #[test]
    fn z_order_fermeture_du_dessus_respecte_la_pile() {
        use iced::keyboard::{Key, Modifiers, key::Named};

        // `picker_couleur` ouvert au-dessus de `balise` reçoit Échap en premier.
        let etat_balise_picker = Situation {
            balise: true,
            picker_couleur: true,
            fenetre: true,
            ..Default::default()
        };
        assert!(matches!(
            plan_touche(
                etat_balise_picker,
                &Key::Named(Named::Escape),
                Modifiers::empty()
            ),
            Action::Message(Message::PickerCouleurFermer)
        ));

        // `confirmation` au-dessus de `tableau` reçoit Échap et Entrée.
        let etat_confirm_tableau = Situation {
            confirmation: true,
            tableau: true,
            fenetre: true,
            ..Default::default()
        };
        assert!(matches!(
            plan_touche(
                etat_confirm_tableau,
                &Key::Named(Named::Escape),
                Modifiers::empty()
            ),
            Action::Message(Message::ConfirmationAnnuler)
        ));
        assert!(matches!(
            plan_touche(
                etat_confirm_tableau,
                &Key::Named(Named::Enter),
                Modifiers::empty()
            ),
            Action::Message(Message::ConfirmationConfirmer)
        ));

        // `mise_en_page` modale se ferme avant `recherche` non modale.
        let etat_reglages_recherche = Situation {
            mise_en_page: true,
            recherche: true,
            fenetre: true,
            ..Default::default()
        };
        assert!(matches!(
            fermeture_du_dessus(etat_reglages_recherche),
            Message::MiseEnPageFermer
        ));
    }

    /// F1 ouvre la carte des raccourcis — et rien ne l'en empêche.
    #[test]
    fn f1_ouvre_la_carte_partout() {
        let vide = Situation::default();

        assert!(matches!(
            plan_touche(
                vide,
                &nomme(iced::keyboard::key::Named::F1),
                iced::keyboard::Modifiers::empty()
            ),
            Action::Message(Message::AideBasculer)
        ));

        // Même une fenêtre ouverte ne prend pas F1.
        let fenetre = Situation {
            fenetre: true,
            recherche: true,
            ..Situation::default()
        };

        assert!(matches!(
            plan_touche(
                fenetre,
                &nomme(iced::keyboard::key::Named::F1),
                iced::keyboard::Modifiers::empty()
            ),
            Action::Message(Message::AideBasculer)
        ));
    }

    /// `Ctrl+,` ouvre la page des paramètres ; `Échap` la referme quand elle
    /// est la page du dessus.
    #[test]
    fn ctrl_virgule_ouvre_les_parametres_et_echap_les_ferme() {
        assert!(matches!(
            plan_touche(
                Situation::default(),
                &touche(","),
                iced::keyboard::Modifiers::CTRL
            ),
            Action::Message(Message::ParametresOuvrir)
        ));

        let page = Situation {
            fenetre: true,
            parametres: true,
            ..Situation::default()
        };

        assert!(matches!(
            plan_touche(
                page,
                &nomme(iced::keyboard::key::Named::Escape),
                iced::keyboard::Modifiers::empty()
            ),
            Action::Message(Message::ParametresFermer)
        ));
    }

    /// `Échap` ferme la fenêtre du dessus, pas une autre.
    #[test]
    fn echap_ferme_celle_du_dessus() {
        let accueil = Situation {
            accueil: true,
            fenetre: true,
            ..Situation::default()
        };
        assert!(matches!(
            plan_touche(
                accueil,
                &nomme(iced::keyboard::key::Named::Escape),
                iced::keyboard::Modifiers::empty()
            ),
            Action::Message(Message::AccueilPasser)
        ));

        let deux = Situation {
            fenetre: true,
            recherche: true,
            aide: true,
            ..Situation::default()
        };

        // La carte est au-dessus : elle part la première.
        assert!(matches!(
            plan_touche(
                deux,
                &nomme(iced::keyboard::key::Named::Escape),
                iced::keyboard::Modifiers::empty()
            ),
            Action::Message(Message::AideBasculer)
        ));

        let une = Situation {
            fenetre: true,
            recherche: true,
            ..Situation::default()
        };

        assert!(matches!(
            plan_touche(
                une,
                &nomme(iced::keyboard::key::Named::Escape),
                iced::keyboard::Modifiers::empty()
            ),
            Action::Message(Message::RechercheFermer)
        ));

        let edition_biblique = Situation {
            fenetre: true,
            bible_panneau: true,
            ..Situation::default()
        };
        assert!(matches!(
            plan_touche(
                edition_biblique,
                &nomme(iced::keyboard::key::Named::Escape),
                iced::keyboard::Modifiers::empty()
            ),
            Action::Message(Message::BiblePanneauFermer)
        ));
    }

    /// `Tabulation` circule dans les fenêtres — toutes, pas une seule.
    #[test]
    fn tabulation_circule_dans_les_fenetres() {
        let fenetre = Situation {
            fenetre: true,
            ..Situation::default()
        };

        assert!(matches!(
            plan_touche(
                fenetre,
                &nomme(iced::keyboard::key::Named::Tab),
                iced::keyboard::Modifiers::empty()
            ),
            Action::FocusSuivant
        ));
        assert!(matches!(
            plan_touche(
                fenetre,
                &nomme(iced::keyboard::key::Named::Tab),
                iced::keyboard::Modifiers::SHIFT
            ),
            Action::FocusPrecedent
        ));
    }

    /// F3 cherche ; la recherche fermée, il l'ouvre d'abord.
    #[test]
    fn f3_suit_la_recherche() {
        let vide = Situation::default();

        assert!(matches!(
            plan_touche(
                vide,
                &nomme(iced::keyboard::key::Named::F3),
                iced::keyboard::Modifiers::empty()
            ),
            Action::Message(Message::RechercheOuvrir)
        ));

        let ouverte = Situation {
            fenetre: true,
            recherche: true,
            ..Situation::default()
        };

        assert!(matches!(
            plan_touche(
                ouverte,
                &nomme(iced::keyboard::key::Named::F3),
                iced::keyboard::Modifiers::empty()
            ),
            Action::Message(Message::RechercheSuivant)
        ));
        assert!(matches!(
            plan_touche(
                ouverte,
                &nomme(iced::keyboard::key::Named::F3),
                iced::keyboard::Modifiers::SHIFT
            ),
            Action::Message(Message::RecherchePrecedent)
        ));
    }

    /// Le zoom répond aux touches de tout lecteur de document.
    #[test]
    fn le_zoom_suit_les_lecteurs() {
        let vide = Situation::default();
        let ctrl = iced::keyboard::Modifiers::CTRL;

        assert!(matches!(
            plan_touche(vide, &touche("+"), ctrl),
            Action::Message(Message::PreviewZoomStep(1))
        ));
        assert!(matches!(
            plan_touche(vide, &touche("-"), ctrl),
            Action::Message(Message::PreviewZoomStep(-1))
        ));
        assert!(matches!(
            plan_touche(vide, &touche("0"), ctrl),
            Action::Message(Message::PreviewZoom(_))
        ));
    }

    /// Une touche nue n'est jamais un raccourci : taper reste de la frappe.
    #[test]
    fn la_frappe_n_est_jamais_un_raccourci() {
        let vide = Situation::default();

        for c in ["a", "e", "s", "t", "p", "l"] {
            assert!(
                matches!(
                    plan_touche(vide, &touche(c), iced::keyboard::Modifiers::empty()),
                    Action::Rien
                ),
                "{c} sans modificateur ne devrait rien faire"
            );
        }
    }

    /// Le sommaire Typst pointe vers la ligne source `.tw`, pas vers le fichier
    /// généré en mémoire ; les titres sans équivalent source sont écartés.
    /// Le pont réel : le sommaire compilé d'un `.tw` se rattache à ses lignes.
    ///
    /// La chaîne complète — pipeline, composition, introspection, mise en
    /// correspondance — doit rendre les titres ; une sonde synthétique ne
    /// dirait rien du document tel qu'il est composé.
    #[test]
    fn le_sommaire_compose_se_rattache_aux_lignes_du_tw() {
        let root = std::env::temp_dir().join(format!(
            "typst-writer-sommaire-source-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("racine");

        let source = "# Un titre\n\nDu texte.\n\n## Une section\n\nEncore.\n";
        let (entry, overrides) =
            crate::langage::pipeline::compilation_unit(&root, "#set page(margin: 2cm)\n", source);

        let outcome = crate::typst::render::compile(&root, &entry, &overrides);
        assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);

        // La composition seule connaît les pages : le rattachement doit les
        // garder, sinon le sommaire les perdrait en chemin.
        let pages_composees: Vec<usize> = outcome.outline.iter().map(|e| e.page).collect();

        let mapped = map_outline_to_source(
            std::path::PathBuf::from("document.tw"),
            source,
            outcome.outline,
        );

        assert_eq!(
            mapped.len(),
            2,
            "les deux titres se rattachent : {:?}",
            mapped
                .iter()
                .map(|entree| (entree.text.clone(), entree.line))
                .collect::<Vec<_>>()
        );
        assert_eq!(mapped[0].line, 1);
        assert_eq!(mapped[1].line, 5);

        assert_eq!(
            mapped.iter().map(|entree| entree.page).collect::<Vec<_>>(),
            pages_composees,
            "les pages composées traversent le rattachement"
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    /// Une page de garde (`{{garde}}`) et un sommaire inséré (`{{s}}`) ne
    /// doivent jamais faire disparaître les sous-titres (H2, H3…) du panneau.
    #[test]
    fn la_garde_et_le_sommaire_n_effacent_pas_les_sous_titres() {
        let root = std::env::temp_dir().join(format!(
            "typst-writer-sommaire-garde-s-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("racine");

        let source = "\
{{garde}}
# Couverture
{{/garde}}
{{s}}

# Le Temple

## Délimitations

### Étendue

### Étape

# L'Alliance
";
        let (entry, overrides) =
            crate::langage::pipeline::compilation_unit(&root, "#set page(margin: 2cm)\n", source);

        let outcome = crate::typst::render::compile(&root, &entry, &overrides);
        assert!(outcome.errors.is_empty(), "{:?}", outcome.errors);

        let mapped = map_outline_to_source(
            std::path::PathBuf::from("document.tw"),
            source,
            outcome.outline,
        );
        let niveaux: Vec<(usize, String)> = mapped
            .iter()
            .map(|e| (e.level, normalise_espace(&e.text)))
            .collect();
        assert_eq!(
            niveaux,
            vec![
                (1, "Le Temple".to_string()),
                (2, "Délimitations".to_string()),
                (3, "Étendue".to_string()),
                (3, "Étape".to_string()),
                (1, "L'Alliance".to_string()),
            ],
            "tous les niveaux H1/H2/H3 sont conservés"
        );

        let _ = std::fs::remove_dir_all(&root);
    }

    /// Un titre dont le texte composé diffère du texte écrit se rattache par
    /// l'ordre.
    ///
    /// Une balise, une citation ou une emphase dans un titre ne se lisent pas
    /// comme elles s'écrivent : exiger l'égalité du texte vidait alors tout
    /// le sommaire, alors que le document a bien des titres.
    /// Sans composition, le sommaire liste quand même les titres écrits.
    ///
    /// C'est le filet : une compilation muette ou fautive ne doit pas vider
    /// le panneau d'un document qui a des titres.
    #[test]
    fn un_sommaire_sans_composition_liste_les_titres_de_la_source() {
        let source = "# Un titre\n\nDu texte.\n\n## Une section\n";

        let titres = sommaire_de_la_source(std::path::PathBuf::from("document.tw"), source);

        assert_eq!(titres.len(), 2);
        assert_eq!(titres[0].line, 1);
        assert_eq!(titres[0].level, 1);
        assert_eq!(titres[1].line, 5);
        assert_eq!(titres[1].level, 2);
        assert!(titres.iter().all(|titre| titre.page == 0));
    }

    #[test]
    fn un_titre_dont_le_texte_change_se_rattache_par_l_ordre() {
        let source = "# La foi, {{b He 11:1}}\n\n## Une section\n";
        let generated = std::path::PathBuf::from("document.generated.typ");

        let outline = vec![
            crate::typst::render::OutlineEntry {
                level: 1,
                text: "La foi, Hébreux 11:1".to_string(),
                file: Some(generated.clone()),
                line: 1,
                page: 0,
            },
            crate::typst::render::OutlineEntry {
                level: 2,
                text: "Une section".to_string(),
                file: Some(generated),
                line: 6,
                page: 1,
            },
        ];

        let path = std::path::PathBuf::from("document.tw");
        let mapped = map_outline_to_source(path.clone(), source, outline);

        assert_eq!(mapped.len(), 2, "les deux titres restent");
        assert_eq!(mapped[0].line, 1);
        assert_eq!(
            mapped[1].line, 3,
            "la section se rattache à sa ligne, malgré le titre précédent"
        );
        assert_eq!(mapped[0].file.as_deref(), Some(path.as_path()));
    }

    /// Un titre d'un autre fichier — la page des sources — garde son fichier
    /// et sa ligne : le remapper l'enverrait au mauvais endroit.
    #[test]
    fn un_titre_d_un_autre_fichier_n_est_pas_remappe() {
        let source = "# Un titre\n\nDu texte.\n";

        let outline = vec![crate::typst::render::OutlineEntry {
            level: 1,
            text: "Sources".to_string(),
            file: Some(std::path::PathBuf::from("main.typ")),
            line: 120,
            page: 4,
        }];

        let path = std::path::PathBuf::from("document.tw");
        let mapped = map_outline_to_source(path, source, outline);

        assert_eq!(mapped.len(), 1);
        assert_eq!(
            mapped[0].file.as_deref(),
            Some(std::path::Path::new("main.typ"))
        );
        assert_eq!(mapped[0].line, 120);
    }

    #[test]
    fn intermediate_outline_targets_editable_source_lines() {
        let source = "# Introduction\n\n## Section\n";
        let generated = std::path::PathBuf::from("document.generated.typ");
        let outline = vec![
            crate::typst::render::OutlineEntry {
                level: 1,
                text: "Introduction".to_string(),
                file: Some(generated.clone()),
                line: 1,
                page: 0,
            },
            crate::typst::render::OutlineEntry {
                level: 1,
                text: "Titre Typst brut".to_string(),
                file: Some(generated.clone()),
                line: 4,
                page: 1,
            },
            crate::typst::render::OutlineEntry {
                level: 2,
                text: "Section".to_string(),
                file: Some(generated),
                line: 8,
                page: 2,
            },
        ];

        let path = std::path::PathBuf::from("document.tw");
        let mapped = map_outline_to_source(path.clone(), source, outline);

        assert_eq!(mapped.len(), 2);
        assert_eq!(mapped[0].file.as_deref(), Some(path.as_path()));
        assert_eq!(mapped[0].line, 1);
        assert_eq!(mapped[0].page, 0);
        assert_eq!(mapped[1].line, 3);
        assert_eq!(mapped[1].page, 2);
    }
}

#[cfg(test)]
mod tests_plan_touche {
    use super::{Action, Message, Situation, plan_touche};
    use iced::keyboard::{Key, Modifiers, key::Named};

    fn touche(caractere: &str) -> Key {
        Key::Character(caractere.into())
    }

    /// `Ctrl+B`, `Ctrl+I` et `Ctrl+U` sont les gestes d'écriture.
    #[test]
    fn ctrl_b_i_u_demandent_la_mise_en_forme() {
        let etat = Situation::default();
        let ctrl = Modifiers::CTRL;

        assert!(matches!(
            plan_touche(etat, &touche("b"), ctrl),
            Action::Message(Message::Format(crate::app::message::FormatAction::Gras))
        ));
        assert!(matches!(
            plan_touche(etat, &touche("i"), ctrl),
            Action::Message(Message::Format(crate::app::message::FormatAction::Italique))
        ));
        assert!(matches!(
            plan_touche(etat, &touche("u"), ctrl),
            Action::Message(Message::Format(crate::app::message::FormatAction::Souligne))
        ));
    }

    /// Une frappe de texte ne lance **aucun** raccourci : les raccourcis
    /// exigent le Contrôleur, et la saisie reste à la saisie (R6, « sans
    /// conflit avec la saisie »).
    #[test]
    fn une_frappe_sans_ctrl_ne_lance_aucun_raccourci() {
        let etat = Situation::default();

        for caractere in [
            "s", "i", "n", "o", "f", "t", "p", "e", "1", "2", "3", "4", "5", "6", "+", "0", "\\",
        ] {
            assert!(
                matches!(
                    plan_touche(etat, &touche(caractere), Modifiers::empty()),
                    Action::Rien
                ),
                "« {caractere} » nu ne doit rien lancer"
            );

            // Même avec Maj : le texte garde ses capitales.
            assert!(
                matches!(
                    plan_touche(etat, &touche(caractere), Modifiers::SHIFT),
                    Action::Rien
                ),
                "« {caractere} » en majuscule ne doit rien lancer"
            );
        }
    }

    /// Les raccourcis annoncés font leur geste — et l'aide a sa touche.
    #[test]
    fn les_raccourcis_ctrl_font_leur_geste() {
        let etat = Situation::default();

        assert!(matches!(
            plan_touche(etat, &touche("s"), Modifiers::CTRL),
            Action::Enregistrer
        ));
        assert!(matches!(
            plan_touche(etat, &touche("f"), Modifiers::CTRL),
            Action::Message(Message::RechercheOuvrir)
        ));
        assert!(matches!(
            plan_touche(etat, &touche("1"), Modifiers::CTRL),
            Action::Message(Message::Format(crate::app::message::FormatAction::Titre(1)))
        ));
        assert!(matches!(
            plan_touche(etat, &Key::Named(Named::F1), Modifiers::empty()),
            Action::Message(Message::AideBasculer)
        ));
    }

    /// Contrôleur + Alt : le raccourci ne part pas — les combinaisons du
    /// système gardent leurs touches.
    #[test]
    fn ctrl_alt_ne_lance_pas_le_raccourci() {
        let etat = Situation::default();

        assert!(matches!(
            plan_touche(etat, &touche("s"), Modifiers::CTRL | Modifiers::ALT),
            Action::Rien
        ));
    }

    /// Dans le rendu, `Ctrl+F` et `F3` appartiennent à la recherche du PDF ;
    /// dans l'éditeur, ils gardent leur sens.
    #[test]
    fn la_recherche_suit_la_vue_active() {
        let edition = Situation::default();
        let apercu = Situation {
            apercu: true,
            ..Situation::default()
        };
        let apercu_ouvert = Situation {
            apercu: true,
            recherche_apercu: true,
            ..Situation::default()
        };

        assert!(matches!(
            plan_touche(edition, &touche("f"), Modifiers::CTRL),
            Action::Message(Message::RechercheOuvrir)
        ));
        assert!(matches!(
            plan_touche(apercu, &touche("f"), Modifiers::CTRL),
            Action::Message(Message::RechercheApercuOuvrir)
        ));
        assert!(matches!(
            plan_touche(apercu_ouvert, &Key::Named(Named::F3), Modifiers::empty()),
            Action::Message(Message::RechercheApercuSuivant)
        ));
        assert!(matches!(
            plan_touche(apercu_ouvert, &Key::Named(Named::F3), Modifiers::SHIFT),
            Action::Message(Message::RechercheApercuPrecedent)
        ));
        assert!(matches!(
            plan_touche(
                apercu_ouvert,
                &Key::Named(Named::Escape),
                Modifiers::empty()
            ),
            Action::Message(Message::RechercheApercuFermer)
        ));
    }
}

#[cfg(test)]
mod tests_des_gestes_de_liste {
    use super::*;

    fn contenu() -> String {
        let saut = &char::from(10).to_string();
        ["- un", "  - sous", "- deux", ""].join(saut)
    }

    /// Le curseur reconnaît une ligne de liste (bug-report-10, 3.2).
    #[test]
    fn le_curseur_reconnait_une_liste() {
        let texte = contenu();
        assert!(
            est_sur_une_liste(&texte, 2),
            "la première ligne est une puce"
        );
        assert!(est_sur_une_liste(&texte, 10), "la ligne indentée aussi");
        assert!(
            est_sur_une_liste(&texte, texte.len() - 1),
            "la dernière l'est encore"
        );

        let paragraphe = "Du texte.".to_string();
        assert!(
            !est_sur_une_liste(&paragraphe, 3),
            "un paragraphe n'est pas une liste"
        );
    }

    /// Tab augmente le niveau, Shift+Tab le diminue (3.2, 3.3).
    #[test]
    fn le_niveau_monte_et_redescend() {
        let texte = contenu();

        let (indente, curseur) = indenter_la_ligne(&texte, 2);
        assert!(
            indente.starts_with("  - un"),
            "le niveau monte : {indente:?}"
        );
        assert_eq!(curseur, 4, "le curseur suit son texte");

        let (revient, curseur) = desindenter_la_ligne(&indente, curseur);
        assert_eq!(revient, texte, "le retour est exact");
        assert_eq!(curseur, 2, "le curseur revient");
    }

    /// Le même geste vaut pour une liste numérotée : le marqueur `1.` n'est
    /// pas un cas à part, seule l'indentation décide du niveau.
    #[test]
    fn le_niveau_change_aussi_une_liste_numerotee() {
        let saut = &char::from(10).to_string();
        let texte = ["1. premier", "2. second", ""].join(saut);
        let offset = texte.find("2. second").expect("la seconde ligne") + 3;

        let (indente, curseur) = indenter_la_ligne(&texte, offset);
        assert_eq!(
            indente,
            ["1. premier", "  2. second", ""].join(saut),
            "la ligne numérotée prend un niveau"
        );

        let (revient, curseur) = desindenter_la_ligne(&indente, curseur);
        assert_eq!(revient, texte, "le retour est exact");
        assert_eq!(curseur, offset, "le curseur revient à sa place");
    }

    /// `Entrée` crée l'élément suivant (3.4) : la marque suit — la puce
    /// reste, le numéro avance.
    #[test]
    fn la_suite_de_la_liste_se_continue() {
        let saut = &char::from(10).to_string();
        let contenu = ["- un", "1. deux", ""].join(saut);

        // Le curseur vient de poser son saut au milieu : la ligne d'avant
        // porte le marqueur, la suivante reçoit le sien.
        let apres_un = contenu.find("1. deux").unwrap();
        assert_eq!(
            marque_suivante(&contenu, apres_un),
            Some("- ".to_string()),
            "la puce continue la puce"
        );
        assert_eq!(
            marque_suivante(&contenu, contenu.len()),
            Some("2. ".to_string()),
            "le numéro avance"
        );

        let paragraphe = ["Du texte.", ""].join(saut);
        assert_eq!(
            marque_suivante(&paragraphe, paragraphe.len()),
            None,
            "hors liste, rien ne s'enchaîne"
        );
    }

    /// L'élément se déplace, et le curseur le suit (3.6).
    #[test]
    fn l_element_se_deplace() {
        let texte = contenu();
        let offset = 2; // le curseur sur « - un »

        let (bas, curseur) = deplacer_la_ligne(&texte, offset, false);
        assert!(bas.starts_with("  - sous"), "le premier descend : {bas:?}");
        assert_eq!(curseur, 11, "le curseur suit sa ligne");

        let (haut, _) = deplacer_la_ligne(&bas, curseur, true);
        assert_eq!(haut, texte, "le déplacement inverse est exact");
    }
}

/// Les projets marqués comme modèles : ce sont eux qui servent de base
/// à un nouveau projet (demande de l'auteur).
pub fn projet_bases(state: &State) -> Vec<String> {
    let mut bases: Vec<String> = state
        .projects
        .iter()
        .filter(|projet| crate::project::metadonnees::Metadonnees::charger(&projet.dir).est_modele)
        .map(|projet| projet.name.clone())
        .collect();
    bases.sort();
    bases
}
