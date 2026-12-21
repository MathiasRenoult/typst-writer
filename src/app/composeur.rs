//! Le composeur de notes de références.
//!
//! La fenêtre de suggestions n'est plus une liste qu'on accepte : c'est un
//! composeur, à étapes, où Tab avance. On choisit une référence ; Tab propose
//! son numéro de page ; Tab propose une autre référence **dans la même note** ;
//! et ainsi de suite. Le document ne reçoit la note qu'à la fin, d'un seul
//! tenant. Échap ne laisse rien.
//!
//! Une note peut réunir plusieurs références, et chacune se reprend : la
//! fenêtre montre la note, et choisir une de ses lignes remet sa clé et sa
//! page sous les doigts — **à son rang**, sans jamais déranger l'ordre.
//!
//! Tout ce qui décide vit ici, en pur : les touches arrivent en transitions,
//! et rien n'y touche à l'interface. C'est ce qui rend la boucle
//! « référence → page → autre référence » éprouvable sans écran.

use crate::app::Message;
use crate::app::State;
use crate::app::update;
use crate::base::texte::normaliser_recherche;
use crate::langage::schema::Reference;
use iced::Task;
use std::path::Path;

/// L'étape où est le composeur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Etape {
    /// Choisir une référence : la première, ou une de plus dans la note.
    Reference,
    /// Donner sa page à la référence qui vient d'être choisie.
    Page,
}

/// Le composeur, tenu ouvert tant que la note n'est pas écrite.
#[derive(Debug, Clone)]
pub struct Composeur {
    /// L'étape courante.
    pub etape: Etape,

    /// Les clés citables du projet, avec leur genre et leur texte de
    /// recherche (auteurs, titre, année), telles qu'elles étaient à
    /// l'ouverture : le composeur n'écoute personne, il filtre sa liste.
    pub cles: Vec<(String, String, String)>,

    /// Une normalisation par notice à l'ouverture, un filtrage par saisie.
    /// Ni les flèches ni le dessin de la liste ne reparcourent le catalogue.
    index_recherche: Vec<String>,
    resultats: Vec<usize>,

    /// La note, entière, dans l'ordre où elle s'écrira.
    pub references: Vec<Reference>,

    /// La référence qu'on tient : sa clé au champ de l'étape « référence »,
    /// sa page à celle de l'étape « page ».
    pub brouillon: Reference,

    /// Où le brouillon se rangera : l'index qu'il **remplace** dans la note,
    /// ou `None` pour une référence de plus, en bout.
    pub rang: Option<usize>,

    /// Ce qui est tapé dans le champ de l'étape : le filtre des clés à
    /// l'étape « référence », la mention de page à l'étape « page ».
    pub saisie: String,

    /// À l'étape page, Maj+Tab rend la recherche et la sélection intactes.
    recherche: String,

    /// La ligne surlignée dans la liste des clés.
    pub selection: usize,

    /// La rangée tenue par les flèches, dans l'ordre de la fenêtre : les
    /// lignes de la note d'abord, puis les clés filtrées.
    ///
    /// Poser les flèches sur une ligne de note la **remet sous les doigts** ;
    /// poser sur une clé la surligne. Une seule liste, un seul geste.
    pub position: usize,

    /// L'offset, dans le document, où la citation s'insérera ou commencera à
    /// être remplacée. Le texte source n'est jamais retiré à l'ouverture.
    pub ancre: usize,

    /// La fin de la plage que la note remplacera, en édition d'une citation
    /// déjà écrite.
    ///
    /// `None` en création : la note s'écrit à l'ancre. `Some(fin)` en
    /// édition : la citation d'origine **reste en place** dans le document
    /// tant qu'on ne l'a pas réécrite — Échap ne la touche donc pas.
    pub edition: Option<usize>,
}

impl Composeur {
    /// L'identifiant du champ de saisie du composeur.
    ///
    /// Un seul champ pour les deux étapes — le filtre des clés, puis la
    /// mention de page. La forme de l'arbre de widgets ne change donc jamais
    /// quand l'étape change, et le focus y reste : c'est la règle de la
    /// fenêtre flottante, appliquée à son champ.
    pub const fn champ_id() -> iced::widget::Id {
        iced::widget::Id::new("composeur-champ")
    }

    /// Ouvre le composeur sur la liste entière des clés du projet.
    pub fn ouvert(cles: Vec<(String, String, String)>, ancre: usize) -> Self {
        Self {
            etape: Etape::Reference,
            index_recherche: cles
                .iter()
                .map(|(cle, _, details)| normaliser_recherche(&format!("{cle} {details}")))
                .collect(),
            resultats: (0..cles.len()).collect(),
            cles,
            references: Vec::new(),
            brouillon: Reference::new(""),
            rang: None,
            saisie: String::new(),
            recherche: String::new(),
            selection: 0,
            position: 0,
            ancre,
            edition: None,
        }
    }

    /// Charge une note déjà écrite, pour la rééditer.
    ///
    /// La note entière se tient dans la fenêtre, et sa **dernière** référence
    /// est celle qu'on regarde d'abord — la plus fréquemment reprise. Choisir
    /// une autre ligne la remettra sous les doigts.
    pub fn charger(&mut self, references: Vec<Reference>) {
        self.references = references;

        if let Some(dernier) = self.references.len().checked_sub(1) {
            self.choisir(dernier);
        }
    }

    /// Remet sous les doigts la référence d'une ligne de la note.
    ///
    /// Elle reste **à son rang** : c'est sa clé et sa page qui reviennent au
    /// champ, et la réécriture la remettra à la même place.
    pub fn choisir(&mut self, index: usize) {
        let Some(reference) = self.references.get(index).cloned() else {
            return;
        };

        self.brouillon = reference;
        self.rang = Some(index);
        self.etape = Etape::Reference;
        self.saisir(self.brouillon.cle.clone());
        self.position = index;
    }

    /// Les indices des clés qui correspondent à ce qui est tapé.
    pub fn visibles(&self) -> &[usize] {
        &self.resultats
    }

    /// Tous les mots, dans n'importe quel ordre, sur la clé, les auteurs,
    /// le titre et l'année. Une clé exacte précède les préfixes, puis les
    /// autres notices, dans l'ordre du projet.
    fn filtrer(&mut self) {
        self.resultats.clear();
        let filtre = normaliser_recherche(self.saisie.trim());
        let mots: Vec<_> = filtre.split_whitespace().collect();
        let Some(premier) = mots.first() else {
            self.resultats.extend(0..self.cles.len());
            return;
        };
        let mut autres = Vec::new();
        for (index, notice) in self.index_recherche.iter().enumerate() {
            if !mots.iter().all(|mot| notice.contains(mot)) {
                continue;
            }
            if self.cles[index].0 == self.saisie.trim() {
                self.resultats.insert(0, index);
            } else if notice.starts_with(premier) {
                self.resultats.push(index);
            } else {
                autres.push(index);
            }
        }
        self.resultats.extend(autres);
    }

    /// La clé surlignée, s'il en reste une après filtrage.
    pub fn choisie(&self) -> Option<&str> {
        let visibles = self.visibles();
        visibles
            .get(self.selection)
            .map(|index| self.cles[*index].0.as_str())
    }

    /// La clé que prendrait la prise : la ligne surlignée affine, le texte du
    /// champ sert de recours — une clé absente de la bibliographie ne se perd
    /// jamais en silence.
    fn cle_tenue(&self) -> Option<String> {
        self.choisie().map(str::to_string).or_else(|| {
            let tape = self.saisie.trim();
            crate::langage::citation::cle_valide(tape).then(|| tape.to_string())
        })
    }

    /// Ce qui est tapé dans le champ de l'étape courante.
    pub fn saisir(&mut self, texte: String) {
        self.saisie = texte;
        if self.etape == Etape::Reference {
            self.filtrer();
            self.selection = 0;
            self.position = self.references.len();
        }
    }

    /// La sélection des flèches est-elle sur les clés, plutôt que sur une
    /// ligne de la note ?
    pub const fn sur_palette(&self) -> bool {
        self.position >= self.references.len()
    }

    /// Déplace la sélection, sans jamais sortir de la fenêtre.
    ///
    /// Les flèches parcourent **les rangées de la fenêtre** dans leur ordre :
    /// les lignes de la note d'abord — et poser sur l'une d'elles la remet
    /// sous les doigts, prête à s'éditer — puis les clés filtrées.
    pub fn deplacer(&mut self, delta: isize) {
        if self.etape == Etape::Page {
            return;
        }
        let total = (self.references.len() + self.visibles().len()) as isize;

        if total == 0 {
            return;
        }

        let suivant = (self.position as isize + delta).clamp(0, total - 1) as usize;

        if suivant < self.references.len() {
            self.choisir(suivant);
        } else {
            self.selection = suivant - self.references.len();
            self.position = suivant;
        }
    }

    /// Tab : prendre la clé tenue, ou valider la page saisie.
    ///
    /// La boucle est celle du composeur : référence → page → référence → …
    pub fn avancer(&mut self) {
        match self.etape {
            Etape::Reference => self.prendre(),
            Etape::Page => self.valider_page(),
        }
    }

    /// Prend la clé tenue dans le champ, et propose son numéro de page.
    fn prendre(&mut self) {
        let Some(cle) = self.cle_tenue() else {
            return;
        };

        self.brouillon.cle = cle;
        self.recherche = std::mem::replace(
            &mut self.saisie,
            self.brouillon.page.clone().unwrap_or_default(),
        );
        self.etape = Etape::Page;
    }

    /// Revenir au choix sans ajouter la référence ni perdre la page saisie.
    fn revenir(&mut self) {
        self.brouillon.page = self.page_saisie();
        self.saisie = std::mem::take(&mut self.recherche);
        self.etape = Etape::Reference;
    }

    fn page_saisie(&self) -> Option<String> {
        let page = self.saisie.trim();
        (!page.is_empty()).then(|| page.to_owned())
    }

    /// Valide la mention de page — même vide, une page n'est pas obligatoire
    /// — range la référence à son rang, et propose une autre référence dans la
    /// même note.
    fn valider_page(&mut self) {
        self.brouillon.page = self.page_saisie();
        let reference = std::mem::replace(&mut self.brouillon, Reference::new(""));
        Self::ranger(&mut self.references, self.rang.take(), reference);
        self.etape = Etape::Reference;
        self.saisir(String::new());
    }

    /// Une correction remplace la référence à son rang, sans déplacer les autres.
    fn ranger(references: &mut Vec<Reference>, rang: Option<usize>, reference: Reference) {
        if let Some(ligne) = rang.and_then(|i| references.get_mut(i)) {
            *ligne = reference;
        } else {
            references.push(reference);
        }
    }

    /// Après Tab sur la page, la première suggestion n'est pas un ajout :
    /// Entrée termine la note tant qu'on n'a pas cherché ou déplacé le choix.
    pub fn ajout_en_attente(&self) -> bool {
        self.etape == Etape::Reference
            && !self.references.is_empty()
            && self.saisie.trim().is_empty()
            && self.selection == 0
            && self.brouillon.cle.is_empty()
    }

    /// Entrée et l'aperçu utilisent la même projection. On ne copie que les
    /// quelques références de l'appel, jamais le catalogue du projet.
    pub fn terminer(&self, intermediaire: bool) -> Option<String> {
        if self.ajout_en_attente() {
            return Some(texte_des(&self.references, intermediaire));
        }
        let mut reference = self.brouillon.clone();
        match self.etape {
            Etape::Reference => reference.cle = self.cle_tenue()?,
            Etape::Page => reference.page = self.page_saisie(),
        }
        let mut references = self.references.clone();
        Self::ranger(&mut references, self.rang, reference);
        Some(texte_des(&references, intermediaire))
    }

    pub fn apercu(&self, intermediaire: bool) -> String {
        self.terminer(intermediaire).unwrap_or_default()
    }
}

/// Le texte d'une note, dans la syntaxe du fichier ouvert.
fn texte_des(references: &[Reference], intermediaire: bool) -> String {
    if intermediaire {
        crate::langage::serialiser::texte_appel(references)
    } else {
        crate::langage::serialiser::texte_citation(references)
    }
}

#[allow(dead_code)] // Rebranché par la complétion locale (feuille de route).
pub fn reserved_keys() -> Vec<iced::keyboard::Key> {
    use iced::keyboard::{Key, key::Named};

    vec![
        Key::Named(Named::ArrowUp),
        Key::Named(Named::ArrowDown),
        Key::Named(Named::Enter),
        Key::Named(Named::Tab),
        Key::Named(Named::Escape),
    ]
}

/// Ouvre le menu contextuel de citation si le curseur est dans un appel.
///
/// C'est le geste `Tab` demandé par l'auteur : `@exemple` est encore en cours
/// d'écriture, et le menu s'ouvre **sans rien consommer**. Le texte source
/// reste intact ; le menu ne fait que proposer la bibliothèque, la page et les
/// références supplémentaires. Aucun menu ne s'ouvre dans du code ou une
/// adresse électronique.
pub fn ouvrir_si_citation_au_curseur(state: &mut State) -> Option<Task<Message>> {
    if state.composeur.is_some()
        || crate::app::pointeur_bloque(state)
        || state
            .editor
            .editor
            .selected_text()
            .is_some_and(|texte| !texte.is_empty())
    {
        return None;
    }

    if !state
        .reglages
        .fonctionnalites
        .actif(crate::base::valeurs::CLE_BIBLIOGRAPHIE)
    {
        return None;
    }

    rafraichir_bibliographie_si_vide(state);

    let contenu = state.editor.content();
    let offset = state.editor.cursor_offset();

    if crate::langage::citation::dans_une_bande_opaque(&contenu, offset) {
        return None;
    }

    if let Some((references, debut, fin)) = crate::langage::parse::appel_autour(&contenu, offset) {
        let prefixe_en_cours = references.len() == 1
            && references[0].page.is_none()
            && !state.bibliography.is_empty()
            && !state
                .bibliography
                .iter()
                .any(|entree| entree.key == references[0].cle);
        if prefixe_en_cours {
            return Some(ouvrir_plage(state, debut, fin));
        }
        return Some(ouvrir_edition(state, references, debut, fin));
    }

    crate::langage::citation::appel_incomplet_au_curseur(&contenu, offset)
        .map(|(debut, fin)| ouvrir_plage(state, debut, fin))
}

/// Recharge la bibliographie depuis le disque si la mémoire est encore vide
/// alors qu'un fichier `.bib` existe dans le projet (ex. synchro Zotero ou
/// fichier ajouté après ouverture).
fn rafraichir_bibliographie_si_vide(state: &mut State) {
    if !state.bibliography.is_empty() {
        return;
    }
    let candidats = [
        state.project.bibliography.clone(),
        Some(state.project.dir.join("references-zotero.bib")),
        Some(state.project.dir.join("references.bib")),
    ];
    for chemin in candidats.into_iter().flatten() {
        if chemin.is_file() {
            let entrees = crate::project::parse_bibliography(&chemin);
            if !entrees.is_empty() {
                state.bibliography = entrees;
                state.project.bibliography = Some(chemin);
                state.project.bibliography_entries = state.bibliography.len();
                return;
            }
        }
    }
}

/// Ouvre le composeur sur une plage de citation incomplète.
///
/// La plage reste dans le document ; elle ne sera remplacée qu'à la
/// validation. C'est ce qui permet à `Tab` d'ouvrir un menu après `@exemple`
/// sans jamais perdre le texte déjà tapé, tout en pré-filtrant les références
/// correspondant au préfixe saisi.
fn ouvrir_plage(state: &mut State, debut: usize, fin: usize) -> Task<Message> {
    let contenu = state.editor.content();
    let prefixe = contenu
        .get(debut.saturating_add(1)..fin.min(contenu.len()))
        .unwrap_or("")
        .trim()
        .to_string();

    let cles = cles_du_projet(state);
    state.editor.editor.lose_focus();
    state.completion = None;
    state.plugins.personnes.completion = None;

    let mut composeur = Composeur::ouvert(cles, debut);
    composeur.edition = Some(fin);
    let a_prefixe = !prefixe.is_empty();
    if a_prefixe {
        composeur.saisir(prefixe);
    }
    state.composeur = Some(composeur);

    if a_prefixe {
        champ_composeur_fin()
    } else {
        champ_composeur()
    }
}

/// Ouvre le composeur au curseur — ou sur la citation qui s'y trouve.
///
/// C'est le geste explicite : aucun `@` n'est consommé, aucun texte n'est
/// modifié avant la validation. Si le curseur est dans un appel existant,
/// le composeur le recharge pour le réécrire ; sinon il s'ouvre à la
/// position du curseur et la citation sera insérée à la fermeture.
pub fn ouvrir_au_curseur(state: &mut State) -> Task<Message> {
    rafraichir_bibliographie_si_vide(state);

    let contenu = state.editor.content();
    let offset = state.editor.cursor_offset();

    if crate::langage::citation::dans_une_bande_opaque(&contenu, offset) {
        return Task::none();
    }

    if let Some((references, debut, fin)) = crate::langage::parse::appel_autour(&contenu, offset) {
        let prefixe_en_cours = references.len() == 1
            && references[0].page.is_none()
            && !state.bibliography.is_empty()
            && !state
                .bibliography
                .iter()
                .any(|entree| entree.key == references[0].cle);
        if prefixe_en_cours {
            return ouvrir_plage(state, debut, fin);
        }
        return ouvrir_edition(state, references, debut, fin);
    }

    if let Some((debut, fin)) =
        crate::langage::citation::appel_incomplet_au_curseur(&contenu, offset)
    {
        return ouvrir_plage(state, debut, fin);
    }

    let cles = cles_du_projet(state);
    state.editor.editor.lose_focus();
    state.completion = None;
    state.plugins.personnes.completion = None;

    let composeur = Composeur::ouvert(cles, offset);
    state.composeur = Some(composeur);

    champ_composeur()
}

/// Les clés citables du projet, avec leur genre et leur texte de recherche.
///
/// Une seule collecte pour le geste de création et celui d'édition : les
/// deux fenêtres montrent exactement la même bibliographie.
pub(crate) fn cles_du_projet(state: &State) -> Vec<(String, String, String)> {
    state
        .bibliography
        .iter()
        .map(|entry| {
            let auteurs = entry.noms_auteurs();
            let recherche = [
                auteurs.as_str(),
                entry.annee.as_deref().unwrap_or_default(),
                &entry.titre,
            ]
            .into_iter()
            .filter(|champ| !champ.is_empty())
            .collect::<Vec<_>>()
            .join(" · ");
            (entry.key.clone(), entry.kind.clone(), recherche)
        })
        .collect()
}

/// Ouvre le composeur **sur une citation déjà écrite**, pour la réécrire.
///
/// Rien n'est mangé : la citation d'origine reste en place dans le document
/// tant qu'on ne l'a pas réécrite. Échap ne la touche donc pas — c'est la
/// même promesse qu'en création, tenue par un autre bout.
pub fn ouvrir_edition(
    state: &mut State,
    references: Vec<crate::langage::schema::Reference>,
    debut: usize,
    fin: usize,
) -> Task<Message> {
    let cles = cles_du_projet(state);

    // Toute réponse tinymist encore en vol n'a plus lieu d'être.
    state.editor.editor.lose_focus();
    state.completion = None;
    state.plugins.personnes.completion = None;

    let mut composeur = Composeur::ouvert(cles, debut);
    composeur.charger(references);
    composeur.edition = Some(fin);
    state.composeur = Some(composeur);

    champ_composeur()
}

/// Le champ de saisie du composeur, prêt à recevoir la frappe.
fn champ_composeur() -> Task<Message> {
    // Une clé ou une page rechargée se remplace dès la première frappe.
    iced::widget::operation::focus(Composeur::champ_id())
        .chain(iced::widget::operation::select_all(Composeur::champ_id()))
}

/// Focus sur le champ du composeur avec le curseur placé en fin de saisie
/// (utilisé lors d'un pré-remplissage ou d'une frappe rapide pendant la
/// transition de focus).
fn champ_composeur_fin() -> Task<Message> {
    iced::widget::operation::focus(Composeur::champ_id()).chain(
        iced::widget::operation::move_cursor_to_end(Composeur::champ_id()),
    )
}

/// Les touches du composeur, quand il est ouvert.
///
/// Tab avance d'une étape, Entrée insère la note, Échap ne laisse rien, et
/// les flèches déplacent la sélection. Elles arrivent d'autant plus sûrement
/// qu'elles ne servent à rien dans le champ de saisie — qui, lui, prend la
/// frappe entière. Si une frappe arrive dans la fenêtre de transition avant
/// que le champ ait reçu le focus, elle est reprise ici pour n'en perdre aucune.
pub fn composeur_touche(
    state: &mut State,
    key: &iced::keyboard::Key,
    modifiers: iced::keyboard::Modifiers,
) -> Option<Task<Message>> {
    use iced::keyboard::{Key, key::Named};

    // Le composeur fermé ne prend rien : sans cette garde, il volait
    // Tab, Entrée et Échap à toutes les fenêtres — la fiche de
    // référence ne pouvait ni naviguer, ni valider, ni fermer.
    let composeur = state.composeur.as_mut()?;

    let message = match key {
        Key::Named(Named::Tab) if modifiers.shift() && composeur.etape == Etape::Page => {
            Message::ComposeurRevenir
        }
        Key::Named(Named::Tab) => Message::ComposeurAvancer,
        Key::Named(Named::Enter) => Message::ComposeurTerminer,
        Key::Named(Named::Escape) => Message::ComposeurFermer,
        Key::Named(Named::ArrowUp) => Message::ComposeurDeplacer(-1),
        Key::Named(Named::ArrowDown) => Message::ComposeurDeplacer(1),
        Key::Named(Named::Space) if modifiers == iced::keyboard::Modifiers::CTRL => {
            Message::ComposeurTerminer
        }
        Key::Character(texte) if modifiers.control() && texte.as_str() == " " => {
            Message::ComposeurTerminer
        }
        // Frappe rapide juste après `@`, avant la fin de l'opération de focus :
        // `RawKey` n'arrive ici que si `text_input` n'a PAS capturé la touche.
        Key::Character(texte)
            if !modifiers.control()
                && !modifiers.alt()
                && !modifiers.logo()
                && !texte.is_empty()
                && !texte.chars().any(char::is_control) =>
        {
            let mut nouvelle = composeur.saisie.clone();
            nouvelle.push_str(texte.as_str());
            composeur.saisir(nouvelle);
            return Some(champ_composeur_fin());
        }
        Key::Named(Named::Space)
            if !modifiers.control() && !modifiers.alt() && !modifiers.logo() =>
        {
            let mut nouvelle = composeur.saisie.clone();
            nouvelle.push(' ');
            composeur.saisir(nouvelle);
            return Some(champ_composeur_fin());
        }
        Key::Named(Named::Backspace)
            if !modifiers.control() && !modifiers.alt() && !modifiers.logo() =>
        {
            let mut nouvelle = composeur.saisie.clone();
            nouvelle.pop();
            composeur.saisir(nouvelle);
            return Some(champ_composeur_fin());
        }
        _ => return None,
    };

    Some(update(state, message))
}

/// Les messages du composeur de notes.
pub fn composeur_update(state: &mut State, message: Message) -> Task<Message> {
    let intermediaire = state.editor.is_intermediate();

    let Some(composeur) = state.composeur.as_mut() else {
        return Task::none();
    };

    match message {
        Message::ComposeurSaisie(texte) => {
            composeur.saisir(texte);

            Task::none()
        }
        Message::ComposeurDeplacer(delta) => {
            composeur.deplacer(delta);
            if composeur.etape == Etape::Reference && !composeur.sur_palette() {
                champ_composeur()
            } else {
                Task::none()
            }
        }
        Message::ComposeurPrendre(index) => {
            if composeur.etape != Etape::Reference || index >= composeur.visibles().len() {
                return Task::none();
            }
            composeur.selection = index;
            composeur.position = composeur.references.len() + index;
            composeur.avancer();
            champ_composeur()
        }
        Message::ComposeurChoisir(index) => {
            composeur.choisir(index);
            champ_composeur()
        }
        Message::ComposeurAvancer => {
            composeur.avancer();
            champ_composeur()
        }
        Message::ComposeurRevenir => {
            if composeur.etape == Etape::Page {
                composeur.revenir();
            }
            champ_composeur()
        }
        Message::ComposeurTerminer => {
            let Some(texte) = composeur.terminer(intermediaire) else {
                // Une recherche sans résultat n'est pas une clé : laisser corriger.
                return Task::none();
            };
            fermer_composeur(state, Some(texte))
        }
        Message::ComposeurFermer => fermer_composeur(state, None),
        _ => Task::none(),
    }
}

/// Ferme le composeur, et écrit la citation s'il y en a une.
///
/// C'est le **seul** endroit où le document reçoit quelque chose du
/// composeur : aucun texte n'a été retiré à l'ouverture, la citation
/// s'insère donc à l'ancre. Quand il n'y a rien — Échap —, rien ne s'écrit.
pub fn fermer_composeur(state: &mut State, texte: Option<String>) -> Task<Message> {
    let Some(composeur) = state.composeur.take() else {
        return Task::none();
    };

    // L'identifiant de l'éditeur actif et le focus du canevas sont distincts.
    state.editor.editor.request_focus();
    let refocus = state
        .editor
        .update(iced_code_editor::Message::CanvasFocusGained)
        .map(Message::Editor);

    let Some(texte) = texte else {
        return refocus;
    };

    state.mots_a_recalculer();
    let fin = composeur
        .edition
        .unwrap_or_else(|| state.editor.cursor_offset());
    let texte = separer(state, composeur.ancre, fin, texte);
    let edition = state
        .editor
        .replace_span(composeur.ancre, fin, &texte)
        .map(Message::Editor);
    Task::batch([edition, refocus])
}

/// La grammaire `.tw` lit `mot@cle` comme une adresse et `@cleMot` comme
/// une seule clé. Ajouter les séparateurs à la validation, jamais à l'ouverture.
pub(super) fn separer(state: &State, debut: usize, fin: usize, mut texte: String) -> String {
    let contenu = state.editor.content();
    if state.editor.is_intermediate()
        && texte.starts_with('@')
        && let Some(avant) = contenu.get(..debut)
        && !crate::langage::citation::frontiere(avant)
    {
        texte.insert(0, ' ');
    }
    let suite = contenu.get(fin..).and_then(|reste| reste.chars().next());
    if suite.is_some_and(|c| c.is_alphanumeric() || c == '-' || c == '_') {
        texte.push(' ');
    }
    texte
}

/// Va d'un endroit à un autre : le même document, ou un autre chapitre.
///
/// Un aller à la définition peut traverser le projet. Le trajet se fait donc en
/// deux temps lorsque le fichier visé n'est pas celui qui est ouvert : on retient
/// l'endroit, on ouvre le chapitre, et c'est son ouverture qui y pose le curseur.
pub fn jump_to(state: &mut State, path: &Path, line: usize, column: usize) -> Task<Message> {
    let current = state.editor.path.clone();

    if current.is_some_and(|open| crate::project::same_file(&open, path)) {
        let pose = state.editor.set_cursor(line, column).map(Message::Editor);
        let defilement = state
            .editor
            .defiler_vers_la_ligne(line)
            .map(Message::Editor);

        // Le saut devient l'ancre de la vue : un réaffichage ou un retour en
        // édition restaure ce défilement-là, jamais celui d'avant le saut.
        state.editor.memoriser_defilement();

        return Task::batch([pose, defilement]);
    }

    // Ailleurs : il faut que ce soit un chapitre du projet — sinon nous n'aurions
    // rien pour l'ouvrir.
    if !state.project.owns(path) {
        state.export_status = Some("La définition est hors du projet".to_string());

        return Task::none();
    }

    state.jump = Some((line, column));

    update(state, Message::OpenChapter(path.to_path_buf()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un composeur sur trois clés, ouvert au déclencheur.
    ///
    /// Chaque clé porte son genre et son texte de recherche (auteurs, titre,
    /// année) — comme le construit l'application.
    fn composeur() -> Composeur {
        Composeur::ouvert(
            vec![
                (
                    "dupont2023".to_string(),
                    "article".to_string(),
                    "dupont jean théologie 2023".to_string(),
                ),
                (
                    "martin2020".to_string(),
                    "book".to_string(),
                    "martin marie histoire 2020".to_string(),
                ),
                (
                    "bernard2021".to_string(),
                    "article".to_string(),
                    "bernard paul droit 2021".to_string(),
                ),
            ],
            4,
        )
    }

    /// La recherche trouve un auteur, un titre ou une année — pas seulement
    /// la clé (R3 : « recherche auteur/titre/année/clé »).
    #[test]
    fn le_filtre_cherche_auteur_titre_et_annee() {
        let mut note = composeur();

        note.saisir("théologie".to_string());
        assert_eq!(note.visibles(), vec![0], "le titre se trouve");
        note.saisir("marie".to_string());
        assert_eq!(note.visibles(), vec![1], "l'auteur se trouve");
        note.saisir("2021".to_string());
        assert_eq!(note.visibles(), vec![2], "l'année se trouve");
        note.saisir("martin2020".to_string());
        assert_eq!(note.visibles(), vec![1], "la clé se trouve");
        note.saisir("nulle part".to_string());
        assert!(note.visibles().is_empty(), "rien d'autre ne ment");
    }

    #[test]
    fn la_recherche_croise_les_mots_sans_ordre_ni_accents() {
        let mut note = composeur();
        note.saisir("  2023  THEOlogie  jéan  ".into());
        assert_eq!(note.visibles(), vec![0]);
        assert_eq!(note.choisie(), Some("dupont2023"));
        note.saisir("theo 2020".into());
        assert!(
            note.visibles().is_empty(),
            "tous les mots doivent correspondre"
        );
        note.saisir("  ".into());
        assert_eq!(note.visibles(), vec![0, 1, 2]);
    }

    #[test]
    #[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
    fn le_clavier_va_de_la_recherche_a_la_page_puis_reprend_la_phrase() {
        use iced::keyboard::{Key, Modifiers, key::Named};
        use iced_code_editor::Message::{CharacterInput, Paste};

        assert_eq!(
            std::env::var("TYPST_WRITER_TEST_ESPACE").as_deref(),
            Ok("1")
        );
        assert!(Path::new(&std::env::var_os("HOME").unwrap()).starts_with(std::env::temp_dir()));
        let mut state = State::new();
        if state.accueil.is_some() {
            let _ = update(&mut state, Message::AccueilPasser);
        }
        state.reglages.fonctionnalites.bibliographie = true;
        std::fs::write(
            state.project.dir.join("references.bib"),
            "@book{dup23, title = {Théologie}, author = {Dupont, Jean}, year = {2023}}\n",
        )
        .unwrap();
        let _ = update(&mut state, Message::RefreshProject);
        let _ = update(&mut state, Message::Editor(Paste("Voir ".into())));
        let _ = update(&mut state, Message::CitationOuvrir);
        let touche = |touche| Message::RawKey(Key::Named(touche), Modifiers::empty());
        let _ = update(
            &mut state,
            Message::ComposeurSaisie("theo 2023 dupont".into()),
        );
        let _ = update(&mut state, touche(Named::Tab));
        assert_eq!(state.composeur.as_ref().unwrap().brouillon.cle, "dup23");
        let _ = update(&mut state, Message::ComposeurSaisie("42".into()));
        let _ = update(
            &mut state,
            Message::RawKey(Key::Named(Named::Tab), Modifiers::SHIFT),
        );
        assert_eq!(state.composeur.as_ref().unwrap().saisie, "theo 2023 dupont");
        let _ = update(&mut state, touche(Named::Tab));
        assert_eq!(state.composeur.as_ref().unwrap().saisie, "42");
        assert_eq!(state.editor.content(), "Voir ");
        // Même si un autre champ a reçu le clavier, le document le récupère.
        let autre = iced_code_editor::CodeEditor::new("", "tw");
        autre.request_focus();
        let _ = update(&mut state, touche(Named::Enter));
        assert!(state.composeur.is_none());
        assert!(state.editor.editor.is_focused());
        assert_eq!(state.editor.cursor_offset(), "Voir @dup23[42]".len());
        let _ = update(&mut state, Message::Editor(CharacterInput(',')));
        assert_eq!(state.editor.content(), "Voir @dup23[42],");

        let _ = update(&mut state, Message::CitationOuvrir);
        let _ = update(&mut state, Message::ComposeurSaisie("theo 1890".into()));
        let _ = update(&mut state, touche(Named::Enter));
        assert!(state.composeur.is_some(), "le filtre reste à corriger");
        let _ = update(&mut state, touche(Named::Escape));
        assert!(state.composeur.is_none());
        assert!(state.editor.editor.is_focused());
        assert_eq!(state.editor.content(), "Voir @dup23[42],");

        let _ = update(&mut state, Message::Editor(CharacterInput(' ')));
        let _ = update(&mut state, Message::CitationOuvrir);
        let _ = update(&mut state, Message::ComposeurSaisie("dup23".into()));
        let _ = update(
            &mut state,
            Message::RawKey(Key::Named(Named::Space), Modifiers::CTRL),
        );
        assert_eq!(state.editor.content(), "Voir @dup23[42], @dup23");
    }

    #[test]
    fn entree_insere_exactement_l_apercu_sans_reference_fantome() {
        let mut note = composeur();
        note.deplacer(1);
        assert_eq!(note.apercu(true), "@martin2020");
        assert_eq!(note.terminer(true).as_deref(), Some("@martin2020"));

        let mut note = composeur();
        note.avancer();
        note.saisir("42–44".into());
        note.avancer();
        assert_eq!(note.apercu(true), "@dupont2023[42–44]");
        assert_eq!(note.terminer(true), Some(note.apercu(true)));
    }

    #[test]
    fn une_recherche_infructueuse_ne_devient_pas_une_cle() {
        let mut note = composeur();
        note.saisir("théologie 1890".into());
        assert!(note.apercu(true).is_empty());
        note.avancer();
        assert_eq!(note.etape, Etape::Reference);
        assert_eq!(note.terminer(true), None);
        note.saisir("hors-catalogue:1890".into());
        assert_eq!(note.terminer(true).as_deref(), Some("@hors-catalogue:1890"));
    }

    /// La boucle complète : Tab donne la page, Tab propose une autre
    /// référence, et la note entière s'écrit à la fin.
    #[test]
    fn la_boucle_compose_une_note_a_plusieurs_references() {
        let mut note = composeur();

        note.saisir("dup".to_string());
        note.avancer(); // prendre dupont2023 → étape page

        assert_eq!(note.etape, Etape::Page);

        note.saisir("p. 45".to_string());
        note.avancer(); // valider la page → étape référence

        assert_eq!(note.etape, Etape::Reference);
        assert_eq!(note.saisie, "");

        note.saisir("mar".to_string());
        note.avancer(); // prendre martin2020 → étape page

        assert_eq!(note.etape, Etape::Page);

        let texte = note.terminer(true); // la page reste vide, on insère

        assert_eq!(
            texte.as_deref(),
            Some("@dupont2023[p. 45]; @martin2020"),
            "une seule note, ses deux références, la page de la première"
        );
    }

    /// Les flèches parcourent les lignes de la note, puis les clés : poser
    /// sur une ligne la remet sous les doigts.
    #[test]
    fn les_fleches_parcourent_la_note_puis_les_cles() {
        let mut note = composeur();
        note.saisir("dup".to_string());
        note.avancer();
        note.saisir("p. 45".to_string());
        note.avancer();
        note.saisir("mar".to_string());
        note.avancer();
        note.saisir("p. 7".to_string());
        note.avancer(); // la note tient deux références

        assert_eq!(note.references.len(), 2);
        assert!(
            note.sur_palette(),
            "après la page, la sélection attend sur les clés"
        );

        note.deplacer(-1); // remonte sur la dernière ligne de la note

        assert_eq!(
            note.rang,
            Some(1),
            "la deuxième référence est sous les doigts"
        );
        assert_eq!(note.brouillon.cle, "martin2020");

        note.deplacer(-1); // puis la première

        assert_eq!(note.rang, Some(0));
        assert_eq!(
            note.saisie, "dupont2023",
            "sa clé revient au champ, prête à s'éditer"
        );

        note.deplacer(1);
        note.deplacer(1); // au-delà des lignes, les clés

        assert!(note.sur_palette(), "la sélection est sur les clés");
    }

    /// Les flèches ne sortent jamais de la fenêtre.
    #[test]
    fn les_fleches_ne_sortent_pas_de_la_fenetre() {
        let mut note = composeur();

        note.deplacer(-1);
        assert_eq!(note.position, 0, "pas au-dessus de la première rangée");

        note.deplacer(1);
        note.deplacer(1);
        note.deplacer(1);
        note.deplacer(1);
        note.deplacer(1);
        assert_eq!(
            note.position,
            note.visibles().len().saturating_sub(1),
            "pas sous la dernière rangée"
        );
    }

    /// Le geste d'hier survit : `@dup` + Entrée insère la clé choisie.
    #[test]
    fn entree_avec_une_note_vide_prend_la_reference() {
        let mut note = composeur();
        note.saisir("martin".to_string());

        assert_eq!(
            note.terminer(true).as_deref(),
            Some("@martin2020"),
            "la première référence se prend d'Entrée, sans passer par la page"
        );
    }

    /// Proposer une autre référence est une proposition : Entrée termine la
    /// note **sans** prendre la ligne surlignée.
    #[test]
    fn entree_apres_une_note_commencee_ne_prend_plus_rien() {
        let mut note = composeur();

        note.avancer(); // prendre dupont2023
        note.avancer(); // valider sa page (vide)

        assert_eq!(note.etape, Etape::Reference);
        assert_eq!(
            note.terminer(true).as_deref(),
            Some("@dupont2023"),
            "la dernière liste n'était qu'une proposition"
        );
    }

    /// Échap ne laisse rien : rien n'est jamais écrit sans `terminer`.
    #[test]
    fn rien_ne_s_ecrit_sans_terminer() {
        let note = composeur();

        // Le composeur ne porte aucune tâche d'écriture : c'est son absence
        // de méthode d'insertion qui le garantit, et l'appelant referme.
        assert!(note.references.is_empty());
    }

    /// Le filtre garde ce qui commence par la saisie devant ce qui la contient,
    /// et la sélection ne sort jamais de la liste.
    #[test]
    fn le_filtre_et_la_selection_restent_bornes() {
        let mut note = composeur();

        note.saisir("2020".to_string());
        assert_eq!(note.visibles(), vec![1]);

        note.deplacer(1);
        assert_eq!(note.selection, 0, "pas au-delà de la liste");

        note.saisir(String::new());
        note.deplacer(1);
        note.deplacer(1);
        note.deplacer(1);
        assert_eq!(note.selection, 2, "dernière ligne, pas plus");
    }

    /// Un fichier Typst brut reçoit les appels qui rendent la même note.
    #[test]
    fn un_fichier_brut_recoit_les_appels_de_cite() {
        let mut note = composeur();

        note.avancer(); // prendre dupont2023 → étape page
        note.saisir("p. 45".to_string());
        note.avancer(); // valider la page → étape référence
        note.saisir("mar".to_string());
        note.avancer(); // prendre martin2020 → étape page

        // C'est Entrée qui range : le texte lu est celui qu'elle écrirait.
        assert_eq!(
            note.terminer(false).as_deref(),
            Some("#cite(<dupont2023>, supplement: [p. 45]) #cite(<martin2020>)")
        );
    }

    /// Revenir sur une citation déjà écrite : sa dernière référence se tient
    /// sous les doigts, et sa page survit même à une Entrée immédiate.
    #[test]
    fn une_citation_ecrite_se_recharge_pour_etre_reecrite() {
        let mut note = composeur();

        note.charger(vec![
            Reference::new("dupont2023").avec_page("p. 45"),
            Reference::new("martin2020").avec_page("pp. 12-15"),
        ]);

        assert_eq!(note.references.len(), 2, "la note entière est là");
        assert_eq!(note.rang, Some(1), "et l'on tient la dernière");
        assert_eq!(note.saisie, "martin2020", "sa clé tient dans le champ");

        // Entrée tout de suite : la page existe déjà, elle ne se perd pas.
        assert_eq!(
            note.terminer(true).as_deref(),
            Some("@dupont2023[p. 45]; @martin2020[pp. 12-15]"),
            "la note ressort entière, inchangée"
        );
    }

    /// Choisir une référence de la note la remet sous les doigts **à son
    /// rang** : la réécriture ne dérange pas l'ordre de la note.
    #[test]
    fn choisir_une_reference_garde_sa_place() {
        let mut note = composeur();

        note.charger(vec![
            Reference::new("dupont2023").avec_page("p. 1"),
            Reference::new("martin2020"),
        ]);

        note.choisir(0); // la première, pas la dernière

        assert_eq!(note.saisie, "dupont2023");
        assert_eq!(note.etape, Etape::Reference);

        note.avancer(); // → étape page, sa page sous les doigts
        assert_eq!(note.saisie, "p. 1");

        note.saisir("p. 9".to_string());
        note.avancer(); // valider : rang 0, l'ordre tient

        assert_eq!(
            note.terminer(true).as_deref(),
            Some("@dupont2023[p. 9]; @martin2020"),
            "la première corrigée, la seconde à sa suite — rien n'a bougé"
        );
    }
}
