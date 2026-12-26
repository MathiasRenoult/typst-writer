//! Routage transactionnel : une réponse garde l'identité de sa vue, même
//! quand le clavier travaille déjà dans un autre projet.
use super::espace::{Disposition, Document, Ouverture, Vue, VueId, VueSauvee};
use super::state::{ModeVue, Note};
use super::{Message, State};
use iced::Task;
use std::path::PathBuf;

#[cfg(test)]
#[path = "espace_epreuves.rs"]
mod epreuves;

#[cfg(test)]
fn espace_isole() -> State {
    assert_eq!(
        std::env::var("TYPST_WRITER_TEST_ESPACE").as_deref(),
        Ok("1")
    );
    assert!(PathBuf::from(std::env::var_os("HOME").unwrap()).starts_with(std::env::temp_dir()));
    let mut state = State::new();
    let _ = update(&mut state, Message::AccueilPasser);
    state
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_onglet_masque_est_sauve_mais_ne_compose_pas() {
    let mut state = espace_isole();
    let premier = state.espace.active;
    let chemin = state.editor.path.clone().unwrap();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("FOND ".into())),
    );
    let contenu = state.editor.content();
    assert!(contenu.contains("FOND "));
    state.ouvrir_projet_espace(crate::project::create("second").unwrap(), Ouverture::Nouvel);
    let second = state.espace.active;
    assert_ne!(second, premier);
    state.layout.sidebar_visible = true;
    state.sommaire_replie = false;
    let _ = update(&mut state, Message::RenderTick);
    assert!(
        !state.render.seen.is_empty(),
        "le sommaire actif demande ses pages"
    );
    assert!(
        state.espace.vues[&premier].render.seen.is_empty(),
        "aucune empreinte à calculer pour le document masqué"
    );
    let _ = update(&mut state, Message::SaveTick);
    assert_eq!(std::fs::read_to_string(chemin).unwrap(), contenu);
    // Une scission rend l'autre document visible même sans lui donner le clavier.
    state.espace.deplacer(
        second,
        state.espace.focus,
        Some(iced::widget::pane_grid::Edge::Right),
    );
    let _ = update(&mut state, Message::RenderTick);
    assert!(!state.espace.vues[&premier].render.seen.is_empty());
    assert_eq!(state.espace.active, second);
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_fond_emprunte_les_normes_sans_relire_les_projets() {
    let mut state = espace_isole();
    let premier = state.espace.active;
    let cle = state.cle_document().unwrap();
    assert!(state.reglages.fonctionnalites.bibliographie);
    let second = crate::project::create("sans-bibliographie").unwrap();
    let mut norme = state.reglages.clone();
    norme.fonctionnalites.bibliographie = false;
    let fichier = norme.ecrire().unwrap();
    std::fs::write(second.join(crate::mise_en_page::REGLAGES), &fichier).unwrap();
    state.ouvrir_projet_espace(second.clone(), Ouverture::Nouvel);
    let actif = state.espace.active;
    assert_ne!(actif, premier);
    assert!(!state.reglages.fonctionnalites.bibliographie);
    state.layout.sidebar_visible = false;

    // Le disque a changé après l'ouverture. Seul un vrai changement de
    // projet doit le relire : le fond garde les normes chargées du premier.
    std::fs::write(cle.0.join(crate::mise_en_page::REGLAGES), fichier).unwrap();
    let debut = std::time::Instant::now();
    for _ in 0..32 {
        let _ = update(&mut state, Message::RenderTick);
        let _ = update(&mut state, Message::SaveTick);
        let _ = update(
            &mut state,
            Message::RetourVue(
                premier,
                Box::new(Message::SurvolReference(Some("vue".into()))),
            ),
        );
        let _ = update(
            &mut state,
            Message::RetourDocument(
                cle.clone(),
                Box::new(Message::ReferencesFiltrer("document".into())),
            ),
        );
    }
    eprintln!("32 cycles de fond sur deux projets : {:?}", debut.elapsed());
    assert_eq!(state.espace.active, actif);
    assert_eq!(state.project.dir, second);
    assert!(!state.reglages.fonctionnalites.bibliographie);
    let biblio = &state.espace.vues[&premier].plugins.bibliographie;
    assert_eq!(biblio.survol.as_deref(), Some("vue"));
    assert_eq!(biblio.filtre, "document");
    let _ = update(&mut state, Message::VueChoisir(premier));
    assert_eq!(state.project.dir, cle.0);
    assert!(!state.reglages.fonctionnalites.bibliographie);
}

#[derive(PartialEq)]
enum Bascule {
    Activation,
    Fond,
}

impl State {
    pub(crate) fn initialiser_espace(&mut self, disposition: Option<Disposition>) {
        if let Some(verrou) = self.verrou.take() {
            self.espace.verrous.insert(self.project.dir.clone(), verrou);
        }
        self.espace.initialise = true;
        self.espace
            .grille
            .get_mut(self.espace.focus)
            .unwrap()
            .onglets = vec![1];
        self.enregistrer_source();
        self.actualiser_typst();
        let Some(disposition) = disposition else {
            return;
        };
        let sauvees = disposition.vues.clone();
        if sauvees.is_empty() {
            return;
        }
        // Charger d'abord tous les documents dans un espace temporaire. Un
        // chemin absent ou étranger ne remplace jamais un document utilisable.
        let mut vues = std::collections::BTreeMap::new();
        for vue in sauvees {
            if vue.id == 0 || vues.contains_key(&vue.id) || !vue.projet.is_dir() {
                continue;
            }
            let projet = crate::project::load(&vue.projet);
            if !projet.owns(&vue.document) {
                continue;
            }
            let Ok(contenu) = std::fs::read_to_string(&vue.document) else {
                continue;
            };
            vues.insert(
                vue.id,
                Vue::nouvelle(projet, vue.document, contenu, vue.mode, &self.resolved),
            );
        }
        if vues.is_empty() {
            return;
        }
        let verrous = std::mem::take(&mut self.espace.verrous);
        self.espace = super::espace::Espace::depuis_disposition(disposition);
        self.espace.verrous = verrous;
        self.espace.initialise = true;
        for (_, panneau) in self.espace.grille.iter_mut() {
            panneau.onglets.retain(|id| vues.contains_key(id));
            panneau.actif = panneau.actif.min(panneau.onglets.len().saturating_sub(1));
        }
        let wanted = self
            .espace
            .grille
            .get(self.espace.focus)
            .and_then(|p| p.onglets.get(p.actif))
            .copied()
            .or_else(|| {
                self.espace
                    .grille
                    .iter()
                    .find_map(|(_, p)| p.onglets.first().copied())
            });
        let Some(wanted) = wanted else {
            return;
        };
        self.espace.prochain = vues.keys().max().copied().unwrap_or(1).saturating_add(1);
        for vue in vues.values() {
            if !self.espace.verrous.contains_key(&vue.project.dir) {
                match crate::project::Verrou::prendre(&vue.project.dir) {
                    Ok(v) => {
                        self.espace.verrous.insert(vue.project.dir.clone(), v);
                    }
                    Err(e) => {
                        self.note = Some(Note::erreur(format!("{e} Projet en lecture seule.")));
                    }
                }
            }
        }
        let mut active = vues.remove(&wanted).unwrap();
        active.echanger(self);
        // Le focus restauré peut différer du dernier projet de la session.
        if active.project.dir != self.project.dir {
            self.refresh_context();
        }
        self.espace.active = wanted;
        self.espace.vues = vues;
        self.enregistrer_source();
        let ids: Vec<_> = self.espace.vues.keys().copied().collect();
        for id in ids {
            self.changer_contexte(id, Bascule::Activation);
            self.enregistrer_source();
            self.actualiser_typst();
        }
        self.changer_contexte(wanted, Bascule::Activation);
        self.actualiser_typst();
    }

    pub(crate) fn cle_document(&self) -> Option<(PathBuf, PathBuf)> {
        Some((self.project.dir.clone(), self.editor.path.clone()?))
    }

    fn enregistrer_source(&mut self) {
        if let Some(cle) = self.cle_document() {
            // Première ouverture : ce que le tampon contient vient du disque,
            // et c'est la référence dont tout changement extérieur s'écartera.
            self.espace.disques.entry(cle.clone()).or_insert_with(|| {
                crate::project::empreinte_contenu(self.editor.content().as_bytes())
            });
            self.espace
                .documents
                .entry(cle)
                .or_insert_with(|| Document {
                    source: iced_code_editor::SourcePartagee::nouvelle(&self.editor.editor),
                });
        }
    }

    pub(crate) fn actualiser_typst(&mut self) {
        // Personne ne regarde le source Typst : ne pas rejouer le pipeline
        // complet à chaque frappe. La vue Typst le demandera en s'ouvrant.
        if !crate::app::a_une_vue_typst(self) {
            return;
        }

        // Le vrai pipeline du projet : décor, normes et bibliographie ne sont
        // pas réinventés par la vue de lecture seule.
        self.editor.actualiser_document();
        let (entry, overrides) = self.compilation_unit();
        // Le texte complet, pas le `#include` du point d'entrée : la vue
        // Typst montre ce que le compilateur reçoit vraiment.
        let genere = overrides
            .iter()
            .find(|(chemin, _)| {
                chemin
                    .file_name()
                    .is_some_and(|n| n == crate::langage::pipeline::GENERATED_FILE)
            })
            .map(|(_, contenu)| contenu.clone())
            .unwrap_or(entry);
        self.typst_genere = genere;
    }

    pub(crate) fn disposition_complete(&self) -> Option<Disposition> {
        if !self.espace.initialise {
            return None;
        }
        let mut disposition = self.espace.disposition();
        if let Some(document) = &self.editor.path {
            disposition.vues.push(VueSauvee {
                id: self.espace.active,
                projet: self.project.dir.clone(),
                document: document.clone(),
                mode: self.mode,
            });
        }
        for (&id, vue) in &self.espace.vues {
            // Les vues orphelines (onglet remplacé) ne sont pas sauvées.
            if !self
                .espace
                .grille
                .iter()
                .any(|(_, p)| p.onglets.contains(&id))
            {
                continue;
            }
            if let Some(document) = &vue.editor.path {
                disposition.vues.push(VueSauvee {
                    id,
                    projet: vue.project.dir.clone(),
                    document: document.clone(),
                    mode: vue.mode,
                });
            }
        }
        Some(disposition)
    }

    /// Déplace les contextes, pas leur texte. Ne change pas le focus logique :
    /// les tâches de fond empruntent une vue puis rendent immédiatement la main.
    fn changer_contexte(&mut self, id: VueId, bascule: Bascule) -> bool {
        if id == self.espace.active {
            return true;
        }
        let Some(mut vue) = self.espace.vues.remove(&id) else {
            return false;
        };
        let ancien = self.espace.active;
        vue.echanger(self);
        self.espace.active = id;
        let mut relire = false;
        if self.project.dir != vue.project.dir {
            // Les normes suivent le projet, pas l'onglet. Réutiliser la boîte
            // libérée par le projet entrant pour ranger celles du sortant.
            let reserve = self.espace.normes_en_reserve.remove(&self.project.dir);
            relire = bascule == Bascule::Activation || reserve.is_none();
            let mut normes = reserve.unwrap_or_default();
            std::mem::swap(&mut normes.reglages, &mut self.reglages);
            std::mem::swap(&mut normes.norme_document, &mut self.norme_document);
            self.espace
                .normes_en_reserve
                .insert(vue.project.dir.clone(), normes);
        }
        self.espace.vues.insert(ancien, vue);
        // Une activation réelle ou une invalidation relit le contexte. Un
        // emprunt ordinaire ne rescanne ni le projet ni la bibliothèque.
        if relire {
            self.refresh_context();
        }
        true
    }

    /// Sauvegarde les vues d'un projet avant son déplacement vers la corbeille.
    /// Si une écriture échoue, aucun déplacement ne doit avoir lieu.
    pub(crate) fn sauvegarder_avant_deplacer(
        &mut self,
        projet: &std::path::Path,
    ) -> Result<(), String> {
        let ancien = self.espace.active;
        let mut ids: Vec<_> = self.espace.vues.keys().copied().collect();
        ids.push(ancien);
        let mut erreur = None;
        for id in ids {
            if !self.changer_contexte(id, Bascule::Activation)
                || self.project.dir != projet
                || !self.editor.is_modified()
            {
                continue;
            }
            let _ = transaction(self, Message::SaveFile);
            if self.editor.is_modified() {
                let chemin = self.editor.path.as_ref().map_or_else(
                    || "document sans chemin".to_string(),
                    |chemin| chemin.display().to_string(),
                );
                let detail = self
                    .note
                    .as_ref()
                    .map_or("sauvegarde impossible", |note| &note.texte);
                erreur = Some(format!("{chemin} : {detail}"));
                break;
            }
        }
        self.changer_contexte(ancien, Bascule::Activation);
        if let Some(erreur) = erreur {
            Err(erreur)
        } else {
            Ok(())
        }
    }

    /// Avant de supprimer la vue active, rejoindre un autre projet utilisable.
    /// En cas d'échec, le projet ciblé n'a pas encore été déplacé.
    pub(crate) fn preparer_suppression_projet(
        &mut self,
        cible: &std::path::Path,
    ) -> Result<(), String> {
        if self.project.dir != cible {
            return Ok(());
        }
        let autre_vue = self.espace.vues.iter().find_map(|(&id, vue)| {
            (vue.project.dir != cible
                && self
                    .espace
                    .grille
                    .iter()
                    .any(|(_, p)| p.onglets.contains(&id)))
            .then_some(id)
        });
        if let Some(id) = autre_vue {
            self.choisir_vue(id);
        }
        if self.project.dir != cible {
            return Ok(());
        }

        self.projects = crate::project::list_projects();
        self.etageres = crate::project::etageres();
        self.etageres_ordre = crate::project::etageres_ordonnees();
        let autre = self
            .projects
            .iter()
            .find(|projet| projet.dir != cible)
            .map(|projet| projet.dir.clone());
        let autre = match autre {
            Some(autre) => autre,
            None => {
                let nom = super::next_project_name(&self.projects);
                let nouveau = crate::project::create(&nom)
                    .map_err(|e| format!("création du projet de remplacement : {e}"))?;
                self.projects = crate::project::list_projects();
                self.etageres = crate::project::etageres();
                self.etageres_ordre = crate::project::etageres_ordonnees();
                nouveau
            }
        };
        self.ouvrir_projet_espace(autre, Ouverture::Nouvel);
        if self.project.dir == cible {
            return Err("impossible d'ouvrir un autre projet avant la suppression".to_string());
        }
        Ok(())
    }

    /// Retire les vues d'un projet déjà sauvegardé et déplacé à la corbeille.
    pub(crate) fn retirer_projet_supprime(&mut self, projet: &std::path::Path) {
        let ids: std::collections::BTreeSet<_> = self
            .espace
            .vues
            .iter()
            .filter_map(|(&id, vue)| (vue.project.dir == projet).then_some(id))
            .collect();
        self.espace.vues.retain(|id, _| !ids.contains(id));
        for (_, panneau) in self.espace.grille.iter_mut() {
            let actif = panneau.onglets.get(panneau.actif).copied();
            panneau.onglets.retain(|id| !ids.contains(id));
            panneau.actif = actif
                .and_then(|id| panneau.onglets.iter().position(|v| *v == id))
                .unwrap_or_else(|| panneau.actif.min(panneau.onglets.len().saturating_sub(1)));
        }
        let vides: Vec<_> = self
            .espace
            .grille
            .iter()
            .filter_map(|(&id, p)| p.onglets.is_empty().then_some(id))
            .collect();
        for panneau in vides {
            if self.espace.grille.len() > 1 {
                self.espace.grille.close(panneau);
            }
        }
        self.espace.normes_en_reserve.remove(projet);
        self.espace.documents.retain(|(dir, _), _| dir != projet);
        self.espace.disques.retain(|(dir, _), _| dir != projet);
        self.espace.compilations.retain(|(dir, _)| dir != projet);
        self.onglets.retain(|dir| dir != projet);
        if self.espace.glisse.is_some_and(|id| ids.contains(&id)) {
            self.espace.glisse = None;
            self.espace.cible = None;
        }
        if self
            .renaming
            .as_ref()
            .is_some_and(|renommage| renommage.path.starts_with(projet))
        {
            self.renaming = None;
        }
        self.save_session();
    }

    /// Suit le nouveau dossier dans toutes les vues sans remplacer leur texte
    /// ni leur historique partagé. Les réponses LSP et rendus de l'ancien
    /// chemin deviennent périmés.
    pub(crate) fn suivre_projet_renomme(
        &mut self,
        ancien: &std::path::Path,
        nouveau: &std::path::Path,
    ) {
        if let Some(normes) = self.espace.normes_en_reserve.remove(ancien) {
            self.espace
                .normes_en_reserve
                .insert(nouveau.to_owned(), normes);
        }
        let projet = crate::project::load(nouveau);
        let chemin_deplace = |chemin: &std::path::Path| {
            chemin
                .strip_prefix(ancien)
                .ok()
                .map(|relatif| nouveau.join(relatif))
        };
        if self.project.dir == ancien {
            if let Some(chemin) = self.editor.path.as_deref().and_then(chemin_deplace) {
                self.editor.set_path(chemin);
            }
            self.project = projet.clone();
            self.bibliography = projet
                .bibliography
                .as_deref()
                .map(crate::project::parse_bibliography)
                .unwrap_or_default();
            self.render.reset();
        }
        for vue in self.espace.vues.values_mut() {
            if vue.project.dir != ancien {
                continue;
            }
            if let Some(chemin) = vue.editor.path.as_deref().and_then(chemin_deplace) {
                vue.editor.set_path(chemin);
            }
            vue.project = projet.clone();
            vue.bibliography = projet
                .bibliography
                .as_deref()
                .map(crate::project::parse_bibliography)
                .unwrap_or_default();
            vue.render.reset();
        }
        let documents = std::mem::take(&mut self.espace.documents);
        for ((dossier, chemin), document) in documents {
            let cle = if dossier == ancien {
                (
                    nouveau.to_path_buf(),
                    chemin_deplace(&chemin).unwrap_or(chemin),
                )
            } else {
                (dossier, chemin)
            };
            self.espace.documents.insert(cle, document);
        }
        let disques = std::mem::take(&mut self.espace.disques);
        for ((dossier, chemin), empreinte) in disques {
            let cle = if dossier == ancien {
                (
                    nouveau.to_path_buf(),
                    chemin_deplace(&chemin).unwrap_or(chemin),
                )
            } else {
                (dossier, chemin)
            };
            self.espace.disques.insert(cle, empreinte);
        }
        self.espace
            .compilations
            .retain(|(dossier, _)| dossier != ancien);
        for onglet in &mut self.onglets {
            if onglet == ancien {
                *onglet = nouveau.to_path_buf();
            }
        }
        if self.project.dir == nouveau {
            self.actualiser_typst();
        }
    }

    pub(crate) fn choisir_vue(&mut self, id: VueId) {
        if id == self.espace.active {
            return;
        }
        if !self.changer_contexte(id, Bascule::Activation) {
            return;
        }
        for (p, panneau) in self.espace.grille.iter_mut() {
            if let Some(index) = panneau.onglets.iter().position(|v| *v == id) {
                panneau.actif = index;
                self.espace.focus = *p;
                break;
            }
        }
        self.editor.retheme(&self.resolved);
        self.editor.editor.request_focus();
        self.save_session();
    }

    /// Ouvre un document dans l'espace de travail.
    ///
    /// `nouvel_onglet = false` (clic simple) : le document remplace le contenu
    /// de l'onglet actif, ou rejoint son onglet existant s'il est déjà ouvert.
    /// Ouvre un document dans l'espace de travail.
    ///
    /// Les règles de clic sont strictes — WINDOWS-02 :
    /// - **Clic simple** (`Ouverture::Remplacer`) : ouvre dans l'onglet actuel ;
    ///   si le document est déjà ouvert, bascule vers son onglet existant.
    /// - **Maj+clic** (`Ouverture::Nouvel`) : toujours un nouvel onglet, même si
    ///   le document est déjà ouvert. C'est le geste explicite de « montrer
    ///   côte à côte », pas un simple basculement.
    pub(crate) fn ouvrir_vue(
        &mut self,
        projet: crate::project::Project,
        chemin: PathBuf,
        contenu: String,
        ouverture: Ouverture,
    ) {
        if !projet.owns(&chemin) {
            self.note = Some(Note::erreur("Ce fichier n'appartient pas au projet."));
            return;
        }
        // Une écriture interrompue a pu laisser un temporaire qui porte la
        // dernière version du document : il devient récupérable, à condition
        // de détenir le verrou — un projet en lecture seule ne s'écrit pas.
        if self.projet_verrouille(&projet.dir) {
            crate::project::recuperer_temporaires_perdus(&projet.dir, &chemin);
        }
        if ouverture != Ouverture::Nouvel {
            if self.project.dir == projet.dir && self.editor.path.as_ref() == Some(&chemin) {
                return;
            }
            if let Some(id) = self.espace.vues.iter().find_map(|(&id, v)| {
                (self
                    .espace
                    .grille
                    .iter()
                    .any(|(_, p)| p.onglets.contains(&id))
                    && v.project.dir == projet.dir
                    && v.editor.path.as_ref() == Some(&chemin))
                .then_some(id)
            }) {
                self.choisir_vue(id);
                return;
            }
        }
        let id = self.espace.prochain;
        self.espace.prochain = self.espace.prochain.saturating_add(1);
        let mut vue = Vue::nouvelle(projet, chemin, contenu, ModeVue::Edition, &self.resolved);
        vue.editor
            .afficher_les_numeros_de_ligne(self.numeros_de_ligne);
        let cle = (vue.project.dir.clone(), vue.editor.path.clone().unwrap());
        if let Some(document) = self.espace.documents.get(&cle) {
            document.source.projeter_force(&mut vue.editor.editor);
            vue.editor.synchroniser_source();
        }
        self.espace.vues.insert(id, vue);
        match ouverture {
            Ouverture::Nouvel => {
                let panneau = self.espace.grille.get_mut(self.espace.focus).unwrap();
                panneau.onglets.push(id);
                panneau.actif = panneau.onglets.len() - 1;
            }
            Ouverture::Remplacer => {
                let ancien = self.espace.active;
                let panneau = self.espace.focus;
                let position = self
                    .espace
                    .grille
                    .get(panneau)
                    .and_then(|p| p.onglets.iter().position(|v| *v == ancien));
                if let (Some(position), Some(p)) = (position, self.espace.grille.get_mut(panneau)) {
                    p.onglets[position] = id;
                    p.actif = position;
                } else {
                    let p = self.espace.grille.get_mut(self.espace.focus).unwrap();
                    p.onglets.push(id);
                    p.actif = p.onglets.len() - 1;
                }
            }
        }
        self.choisir_vue(id);
        self.enregistrer_source();
        self.actualiser_typst();
        self.save_session();
    }

    pub(super) fn ouvrir_projet_espace(&mut self, dir: PathBuf, ouverture: Ouverture) {
        let projet = crate::project::load(&dir);
        if !self.espace.verrous.contains_key(&dir) {
            match crate::project::Verrou::prendre(&dir) {
                Ok(v) => {
                    self.espace.verrous.insert(dir.clone(), v);
                }
                Err(e) => {
                    self.note = Some(Note::erreur(format!("{e} Projet en lecture seule.")));
                }
            }
        }
        if self.espace.verrous.contains_key(&dir)
            && let Err(e) = crate::project::migrate_to_document(&projet)
        {
            self.note = Some(Note::erreur(format!("Ouverture du projet : {e}")));
            return;
        }
        let projet = crate::project::load(&dir);
        let chemin = projet
            .document
            .clone()
            .unwrap_or_else(|| projet.main.clone());
        match std::fs::read_to_string(&chemin) {
            Ok(contenu) => {
                self.ouvrir_vue(projet, chemin, contenu, ouverture);
                if self.project.dir == dir {
                    self.projets_vue = false;
                    self.vignettes_generation
                        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                }
            }
            Err(e) => self.note = Some(Note::erreur(format!("Ouverture : {e}"))),
        }
    }
}

fn etiqueter(id: VueId, message: Message) -> Message {
    match message {
        Message::RetourDocument(..) | Message::RetourVue(..) | Message::VersVue(..) => message,
        _ => Message::RetourVue(id, Box::new(message)),
    }
}

fn transaction(state: &mut State, message: Message) -> Task<Message> {
    if state.espace.transaction {
        return super::update_interne(state, message);
    }
    let id = state.espace.active;
    let cle = state.cle_document();
    // Une compilation peut se terminer après que sa vue a été fermée : son
    // résultat n'a alors plus de destinataire, et `pending` restait levé
    // pour toujours. La vue tournait alors en « compilation » sans qu'aucune
    // tâche ne travaille — le redémarrage était le seul remède. Le drapeau
    // n'a de sens que si la compilation de **ce** document est encore dans
    // le registre partagé.
    if state.render.pending
        && cle
            .as_ref()
            .is_some_and(|c| !state.espace.compilations.contains(c))
    {
        state.render.pending = false;
        // La demande n'a plus de tâche : elle doit pouvoir repartir. Sans
        // cela, `compile_due` refuserait la même empreinte et l'aperçu
        // resterait définitivement en arrière.
        state.render.derniere_demande = None;
    }
    if matches!(message, Message::RenderTick)
        && cle
            .as_ref()
            .is_some_and(|c| state.espace.compilations.contains(c))
    {
        state.render.pending = true;
    }
    let etait_en_cours = state.render.pending;
    let mut document = cle.as_ref().and_then(|c| state.espace.documents.remove(c));
    if let Some(d) = &mut document {
        d.source.ouvrir_transaction(&mut state.editor.editor);
    }
    state.espace.transaction = true;
    let task = super::update_interne(state, message);
    state.espace.transaction = false;
    if !etait_en_cours
        && state.render.pending
        && let Some(cle) = &cle
    {
        state.espace.compilations.insert(cle.clone());
    } else if etait_en_cours
        && !state.render.pending
        && let Some(cle) = &cle
    {
        state.espace.compilations.remove(cle);
    }
    if let (Some(cle), Some(mut document)) = (cle, document) {
        let editor = if state.espace.active == id {
            Some(&mut state.editor)
        } else {
            state.espace.vues.get_mut(&id).map(|v| &mut v.editor)
        };
        let change =
            editor.is_some_and(|editor| document.source.fermer_transaction(&mut editor.editor));
        if change {
            if state.espace.active == id {
                state.mots_a_recalculer();
                state.actualiser_typst();
            }
            for vue in state.espace.vues.values_mut() {
                if vue.project.dir == cle.0 {
                    if vue.editor.path.as_ref() == Some(&cle.1) {
                        vue.render.source_modifiee = true;
                        document.source.projeter(&mut vue.editor.editor);
                        vue.editor.synchroniser_source();
                        vue.render.mots_a_recalculer();
                        if state.espace.active == id {
                            vue.typst.clone_from(&state.typst_genere);
                        }
                    } else {
                        // Une modification d'un autre fichier du projet (chapitre,
                        // bibliographie, assemblage…) n'altère pas l'empreinte
                        // propre de cette vue si elle lit sur disque : forcer
                        // la recompilation.
                        vue.render.marquer_recompilation();
                    }
                }
            }
        }
        state.espace.documents.insert(cle, document);
    }
    let destinataire = state.espace.active;
    task.map(move |m| etiqueter(destinataire, m))
}

pub(super) fn update(state: &mut State, message: Message) -> Task<Message> {
    match message {
        // Ces gestes déplacent ou retirent les clés des documents : aucune
        // source ne doit être empruntée par une transaction pendant l'opération.
        Message::ProjetValider => super::update_interne(state, Message::ProjetValider),
        Message::NormesLotAppliquer => {
            // Un lot peut modifier un projet sans activer aucune de ses vues.
            if let Some(lot) = &state.normes_lot {
                for dir in &lot.cibles {
                    state.espace.normes_en_reserve.remove(dir);
                }
            }
            transaction(state, Message::NormesLotAppliquer)
        }
        Message::ProjetSupprimer(dir) => {
            super::update_interne(state, Message::ProjetSupprimer(dir))
        }
        Message::ConfirmationConfirmer
            if state
                .confirmation
                .as_ref()
                .is_some_and(|c| matches!(c.action, Message::ProjetSupprimer(_))) =>
        {
            super::update_interne(state, Message::ConfirmationConfirmer)
        }
        Message::FermetureDemandee => {
            let ancien = state.espace.active;
            let mut ids: Vec<_> = state.espace.vues.keys().copied().collect();
            ids.push(ancien);
            let note_precedente = state.note.take();
            let mut probleme = None;
            for id in ids {
                if !state.changer_contexte(id, Bascule::Activation) || !state.editor.is_modified() {
                    continue;
                }
                let _ = transaction(state, Message::SaveFile);
                if state.editor.is_modified() {
                    let chemin = state.editor.path.as_ref().map_or_else(
                        || "document sans chemin".to_string(),
                        |chemin| chemin.display().to_string(),
                    );
                    let detail = state.note.take().map_or_else(
                        || "Le projet est peut-être ouvert en lecture seule.".to_string(),
                        |note| note.texte,
                    );
                    probleme = Some(format!(
                        "Fermeture annulée : {chemin}. {detail} Le texte reste ouvert ; corrigez le problème puis réessayez."
                    ));
                    break;
                }
            }
            state.changer_contexte(ancien, Bascule::Activation);
            if let Some(probleme) = probleme {
                state.note = Some(Note::erreur(probleme));
                return Task::none();
            }
            state.note = note_precedente;
            state.save_session();
            if let Some(fenetre) = state.window {
                iced::window::close(fenetre)
            } else {
                state.note = Some(Note::erreur("Fenêtre introuvable : réessayez de fermer."));
                Task::none()
            }
        }
        Message::RetourDocument(cle, message) => {
            state.espace.compilations.remove(&cle);
            let ancien = state.espace.active;
            let mut ids: Vec<_> = state
                .espace
                .vues
                .iter()
                .filter_map(|(&id, v)| {
                    (v.project.dir == cle.0 && v.editor.path.as_ref() == Some(&cle.1)).then_some(id)
                })
                .collect();
            if state.cle_document().as_ref() == Some(&cle) {
                ids.push(ancien);
            }
            let mut tasks = Vec::new();
            for id in ids {
                state.changer_contexte(id, Bascule::Fond);
                tasks.push(transaction(state, (*message).clone()));
            }
            state.changer_contexte(ancien, Bascule::Fond);
            Task::batch(tasks)
        }
        Message::RetourVue(id, message) => {
            // Une vue remplacée peut rester en mémoire pour sauver son texte,
            // mais ses tâches ne peuvent plus modifier le projet en arrière-plan.
            if !state
                .espace
                .grille
                .iter()
                .any(|(_, p)| p.onglets.contains(&id))
            {
                return Task::none();
            }
            let ancien = state.espace.active;
            if !state.changer_contexte(id, Bascule::Fond) {
                return Task::none();
            }
            // Les résultats des tâches reviennent à la vue qui les a
            // lancées : étiquetés, ils ne se perdent pas dans la vue
            // active (bug-report-9).
            let task = update(state, *message).map(move |m| etiqueter(id, m));
            state.changer_contexte(ancien, Bascule::Fond);
            task
        }
        Message::VersVue(id, message) => {
            state.choisir_vue(id);
            if state.espace.active != id {
                return Task::none();
            }
            let tache = update(state, *message);
            let rendu = if state.mode == crate::app::state::ModeVue::Rendu {
                crate::app::assurer_rendu_a_jour(state, false)
            } else {
                Task::none()
            };
            Task::batch([tache, rendu])
        }
        Message::VueChoisir(id) => {
            state.choisir_vue(id);
            crate::app::assurer_rendu_a_jour(state, false)
        }
        Message::PanneauChoisir(p) => {
            if let Some(id) = state
                .espace
                .grille
                .get(p)
                .and_then(|p| p.onglets.get(p.actif))
                .copied()
            {
                // Le panneau cliqué devient le panneau focal, même quand sa
                // vue est déjà la vue active : sinon le focus restait sur le
                // panneau de rendu et F11 ne maximisait jamais l'éditeur.
                state.espace.focus = p;

                if id == state.espace.active {
                    if state.mode == crate::app::state::ModeVue::Edition {
                        state.editor.editor.request_focus();
                    }
                    return crate::app::assurer_rendu_a_jour(state, false);
                }

                state.choisir_vue(id);
                return crate::app::assurer_rendu_a_jour(state, false);
            }
            Task::none()
        }
        Message::PanneauSuivant => {
            // WINDOWS-01 : le focus passe au panneau suivant, cycliquement.
            let panneaux: Vec<_> = state.espace.grille.iter().map(|(&id, _)| id).collect();
            if let Some(position) = panneaux.iter().position(|&id| id == state.espace.focus) {
                let suivant = panneaux[(position + 1) % panneaux.len()];
                if let Some(id) = state
                    .espace
                    .grille
                    .get(suivant)
                    .and_then(|p| p.onglets.get(p.actif))
                    .copied()
                {
                    state.choisir_vue(id);
                    return crate::app::assurer_rendu_a_jour(state, false);
                }
            }
            Task::none()
        }
        Message::PanneauRedimensionner(e) => {
            state.espace.grille.resize(e.split, e.ratio.clamp(0.1, 0.9));
            state.save_session();
            Task::none()
        }
        Message::OngletPrendre(id) => {
            state.choisir_vue(id);
            state.espace.glisse = Some(id);
            state.espace.origine_glisse = state.layout.cursor;
            state.espace.cible = None;
            Task::none()
        }
        Message::OngletCible(p, bord) => {
            if state.espace.glisse.is_some()
                && state.layout.cursor.distance(state.espace.origine_glisse) >= 6.0
            {
                state.espace.cible = Some((p, bord));
            }
            Task::none()
        }
        Message::SplitterReleased if state.espace.glisse.is_some() => {
            update(state, Message::OngletPoser)
        }
        // Le relâchement est écouté à la fenêtre : c'est le seul endroit qui
        // voit la fin d'un geste commencé sur une poignée de module.
        Message::SplitterReleased if state.panneau_glisse.is_some() => {
            update(state, Message::PanneauPoser)
        }
        // Fin d'un clic ou d'un glisser-déposer de projet dans la bibliothèque.
        Message::SplitterReleased if state.drag_projet.is_some() => {
            if state.drag_projet_actif {
                let Some(cible) = state.drag_etagere.clone() else {
                    state.annuler_drag_projet();
                    return Task::none();
                };
                return update(state, Message::DragPoser(cible));
            }
            let dir = state.drag_projet_dir.clone();
            state.annuler_drag_projet();
            if let Some(dir) = dir {
                update(state, Message::ProjetCliquer(dir))
            } else {
                Task::none()
            }
        }
        Message::OngletPoser => {
            let glisse = state.espace.glisse.take();
            let cible = state.espace.cible.take();
            let distance = state.layout.cursor.distance(state.espace.origine_glisse);
            if let (Some(id), Some((p, bord))) = (glisse, cible) {
                state.espace.deplacer(id, p, bord);
                state.choisir_vue(id);
            } else if let Some(id) = glisse
                && distance >= 6.0
            {
                // WINDOWS-04 : dépôt hors panneau = nouveau panneau à droite.
                // Un clic sans déplacement ne split pas la fenêtre.
                let focus = state.espace.focus;
                state
                    .espace
                    .deplacer(id, focus, Some(iced::widget::pane_grid::Edge::Right));
                state.choisir_vue(id);
            }
            state.save_session();
            crate::app::assurer_rendu_a_jour(state, false)
        }
        Message::VueDupliquer => {
            if let Some(path) = state.editor.path.clone() {
                let mode = state.mode;
                state.ouvrir_vue(
                    state.project.clone(),
                    path,
                    state.editor.content(),
                    Ouverture::Nouvel,
                );
                state.mode = mode;
                state.save_session();
                return crate::app::assurer_rendu_a_jour(state, false);
            }
            Task::none()
        }
        Message::Scinder(bord) => {
            if let Some(path) = state.editor.path.clone() {
                let mode = state.mode;
                let focus = state.espace.focus;
                state.ouvrir_vue(
                    state.project.clone(),
                    path,
                    state.editor.content(),
                    Ouverture::Nouvel,
                );
                state.mode = mode;
                let id = state.espace.active;
                state.espace.deplacer(id, focus, Some(bord));
                state.choisir_vue(id);
                state.save_session();
                return crate::app::assurer_rendu_a_jour(state, false);
            }
            Task::none()
        }
        Message::OngletSuivant => {
            if let Some(p) = state.espace.grille.get(state.espace.focus)
                && !p.onglets.is_empty()
            {
                let id = p.onglets[(p.actif + 1) % p.onglets.len()];
                state.choisir_vue(id);
                return crate::app::assurer_rendu_a_jour(state, false);
            }
            Task::none()
        }
        Message::VueFermer(id) => {
            let id = if id == 0 { state.espace.active } else { id };
            if state.espace.vues.is_empty() {
                // Dernier onglet : enregistrer proprement et ouvrir la bibliothèque
                // pour que l'utilisateur retrouve ses projets sans bouton muet.
                let task = transaction(state, Message::SaveFile);
                if state.editor.is_modified() {
                    return task;
                }
                state.projets_vue = false;
                return crate::app::routeur::projets::traiter(state, Message::ProjetsVue);
            }
            let ancien = state.espace.active;
            if !state.changer_contexte(id, Bascule::Activation) {
                return Task::none();
            }
            // Sauvegarde réussie avant de retirer la dernière projection.
            let task = transaction(state, Message::SaveFile);
            if state.editor.is_modified() {
                state.changer_contexte(ancien, Bascule::Activation);
                return task;
            }
            let voisin_meme_panneau = state.espace.grille.iter().find_map(|(_, c)| {
                let pos = c.onglets.iter().position(|v| *v == id)?;
                if c.onglets.len() <= 1 {
                    return None;
                }
                if pos + 1 < c.onglets.len() {
                    Some(c.onglets[pos + 1])
                } else {
                    Some(c.onglets[pos - 1])
                }
            });
            let suivant = voisin_meme_panneau
                .or_else(|| state.espace.vues.keys().copied().find(|v| *v != id))
                .unwrap();
            state.changer_contexte(suivant, Bascule::Activation);
            if let Some(fermee) = state.espace.vues.remove(&id)
                && !state
                    .espace
                    .vues
                    .values()
                    .any(|v| v.project.dir == fermee.project.dir)
            {
                state.espace.normes_en_reserve.remove(&fermee.project.dir);
            }
            let origine = state
                .espace
                .grille
                .iter()
                .find_map(|(p, c)| c.onglets.contains(&id).then_some(*p));
            if let Some(p) = origine {
                let panneau = state.espace.grille.get_mut(p).unwrap();
                panneau.onglets.retain(|v| *v != id);
                panneau.actif = panneau.actif.min(panneau.onglets.len().saturating_sub(1));
                if panneau.onglets.is_empty() && state.espace.grille.len() > 1 {
                    state.espace.grille.close(p);
                }
            }
            state.choisir_vue(if ancien == id { suivant } else { ancien });
            state.save_session();
            task
        }
        Message::OpenProject(dir) => {
            // NAV-06-01 : Shift ou Ctrl = nouvel onglet, sans remplacer l'actif.
            let ouverture = if state.maj_tenu || state.controle_tenu {
                Ouverture::Nouvel
            } else {
                Ouverture::Remplacer
            };
            state.ouvrir_projet_espace(dir, ouverture);
            state.reglages = crate::mise_en_page::charger(&state.project.dir);
            Task::none()
        }
        Message::OngletChoisir(dir) => {
            state.ouvrir_projet_espace(dir, Ouverture::Remplacer);
            Task::none()
        }
        Message::NewProject => {
            let nom = super::next_project_name(&state.projects);
            match crate::project::create(&nom) {
                Ok(dir) => {
                    state.projects = crate::project::list_projects();
                    state.etageres = crate::project::etageres();
                    state.etageres_ordre = crate::project::etageres_ordonnees();
                    state.ouvrir_projet_espace(dir, Ouverture::Remplacer);
                }
                Err(e) => state.note = Some(Note::erreur(format!("Création du projet : {e}"))),
            }
            Task::none()
        }
        Message::ProjetModeleBascule => {
            // Un modèle est un projet comme un autre : la bascule ne
            // touche qu'à sa marque (demande de l'auteur).
            let dir = state.project.dir.clone();
            let mut meta = crate::project::metadonnees::Metadonnees::charger(&dir);
            meta.est_modele = !meta.est_modele;
            let est_modele = meta.est_modele;
            let _ = meta.sauver(&dir);
            state.note = Some(Note::info(if est_modele {
                "Ce projet est un modèle : il servira de base à vos prochains projets."
            } else {
                "Ce projet n'est plus un modèle."
            }));

            Task::none()
        }
        Message::SaveTick | Message::RenderTick if !state.espace.transaction => {
            let ancien = state.espace.active;
            // Le calcul de l'empreinte de rendu relit l'assemblage. Seuls
            // les onglets visibles (un par panneau) en ont besoin. La
            // sauvegarde, elle, passe aussi sur les vues masquées ou remplacées.
            let mut ids: Vec<_> = if matches!(message, Message::RenderTick) {
                state
                    .espace
                    .grille
                    .iter()
                    .filter_map(|(_, p)| p.onglets.get(p.actif).copied())
                    .filter(|&id| id != ancien)
                    .collect()
            } else {
                state.espace.vues.keys().copied().collect()
            };
            ids.push(ancien);
            let mut tasks = Vec::new();
            for id in ids {
                if state.changer_contexte(id, Bascule::Fond) {
                    tasks.push(transaction(state, message.clone()));
                }
            }
            state.changer_contexte(ancien, Bascule::Fond);
            Task::batch(tasks)
        }
        message => {
            let sauver = matches!(message, Message::ModeBasculer | Message::ModeTypst);
            let task = transaction(state, message);
            if sauver {
                state.actualiser_typst();
                state.save_session();
            }
            task
        }
    }
}
