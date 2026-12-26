//! Le catalogue des commandes, et la palette qui les rend accessibles.
//!
//! Deux entrées, un seul moteur :
//!
//! - `,,` dans le texte ouvre les **balises et snippets** insérables ;
//! - `/`, `Ctrl+K` ouvre toutes les **commandes**.
//!
//! Un `Message` n'est pas une commande : c'est ce que la commande produit.
//! Le catalogue porte le nom, l'icône, la description et l'alias ; la palette
//! les cherche, et l'exécuteur les transforme en message ou en insertion.

use iced::Task;
use iced_code_editor::Message as EditorMessage;

use super::atelier::{Atelier, Geste};
use crate::app::message::FormatAction;
use crate::app::{Message, State};
use crate::base::texte::{normaliser_recherche as normaliser, offset_sur_caractere};

/// Le mode de la palette : ce qu'elle cherche.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModePalette {
    /// Les balises et les snippets insérables.
    Balises,
    /// Toutes les commandes.
    Systeme,
    /// Les éléments linkables du document (`[[`).
    Liens,
    /// Choisir une commande, puis la touche à lui attribuer.
    Clavier(Option<Geste>),
}

/// L'icône d'une commande. Le rendu la traduit en icône Lucide.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icone {
    Fichier,
    Dossier,
    Bibliotheque,
    Disquette,
    Telecharger,
    Mode,
    Focus,
    Recherche,
    Aide,
    Note,
    Image,
    Citation,
    Tableau,
    Graphique,
    Encadre,
    Glossaire,
    Bible,
    Etiquette,
    Lien,
    Calendrier,
    Palette,
    EtiquetteMeta,
    Fragment,
    Reglages,
    Parametres,
    Puzzle,
    Panneau,
    Numeros,
    Texte,
    Gras,
    Italique,
    Souligne,
    Barre,
    Code,
    Titre,
    Teinte,
    Importer,
    Theme,
    Norme,
    Plugin,
}

/// La famille d'une commande — ce qui donne un premier classement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Categorie {
    Fichier,
    Projet,
    Insertion,
    Texte,
    Affichage,
    Recherche,
    Aide,
    Reglage,
}

/// L'identité d'une commande système.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandeId {
    Enregistrer,
    Ouvrir,
    NouveauProjet,
    ExporterPdf,
    BasculerRendu,
    NumerosDeLigne,
    Focus,
    Bibliotheque,
    Normes,
    Plugins,
    ParametresApplication,
    Recherche,
    Aide,
    Citation,
    Insecable,
    GlossaireFenetre,
    PersonnesFenetre,
    BasculerPanneau,
    ThemeSuivant,
    ThemesLivresRestaurer,
    ModeTypst,
    ExporterMarkdown,
    ExporterMarkdownStandard,
    ExporterDocx,
    ExporterProjetTw,
    ExporterProjetPortable,
    OuvrirDossierDonnees,
    SauverSous,
    NavigateurBiblique,
    OrthographeSuivante,
    OrthographePrecedente,
    // Mise en forme du texte.
    Gras,
    Italique,
    Souligne,
    Barre,
    GrasItalique,
    Code,
    Formule,
    Titre1,
    Titre2,
    Titre3,
    Titre4,
    Titre5,
    Titre6,
    ListePuce,
    ListeNumero,
    CitationBloc,
    Note,
    BlocTypst,
    ChoisirCouleur,
    CouleurOrange,
    CouleurVert,
    CouleurDerniere,
    CouleurRouge,
    CouleurBleu,
    CouleurViolet,
    CouleurGris,
    CouleurNoir,
    // Déplacements dans le texte.
    BlocMonter,
    BlocDescendre,
    TitreSuivant,
    TitrePrecedent,
    ListeIndenter,
    ListeDesindenter,
    ListeMonter,
    ListeDescendre,
    /// Aligner les colonnes des tableaux du document.
    BeautifierTableaux,
    // Import et export de fichiers.
    NouveauFichier,
    ImporterTw,
    ImporterSauvegarde,
    ImporterNormeFichier,
    ExporterNormes,
    ImporterTheme,
    EditeurTheme,
    DossierThemes,
    RafraichirThemes,
    ImporterBibliographie,
    ImporterVersionBiblique,
    ImporterStyleCsl,
    ImporterGraphique,
    BasculerApercu,
    SuiviApercu,
    ScinderDroite,
    ScinderBas,
    FermerOnglet,
    DupliquerVue,
    OngletSuivant,
    PanneauSuivant,
    RechercherRemplacer,
    RestaurerVersion,
    Corbeille,
    Sauvegardes,
    CompteurMots,
    ZoomPlus,
    ZoomMoins,
    ZoomAjuster,
    DefinirModele,
    // Plugins.
    PluginBibliographie,
    PluginGlossaire,
    PluginPersonnes,
    PluginGraphiques,
    PluginCallouts,
    PluginReferencesBibliques,
}

/// Une balise insérable. Les balises qui ouvrent un panneau gardent leur
/// panneau : c'est lui qui porte les champs, pas une copie du formulaire.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TagId {
    Couleur,
    Date,
    Glossaire,
    Bible,
    Note,
    Figure,
    Image,
    Lien,
    Renvoi,
    Etiquette,
    Tableau,
    Graphique,
    Encadre,
    Extension,
    Sommaire,
    Bibliographie,
    GlossaireSection,
    IndexBiblique,
    Personne,
    IndexPersonnes,
    Garde,
    Place,
    Meta,
    /// Une balise dont le formulaire spécialisé n'est pas ouvert par le
    /// clic droit : sa source complète est montrée telle quelle.
    Brut,
}

/// Un fragment de texte prêt à poser.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnippetId {
    These,
    Partie,
    Section,
    Citation,
    Tableau,
    SautDePage,
    CalloutNote,
    CalloutImportant,
    CalloutAttention,
    CalloutAstuce,
    CalloutCitation,
    PlaceHaut,
    PlaceCentre,
    PlaceBas,
    PlaceGauche,
    PlaceDroite,
    ChartBar,
    ChartPie,
    ChartLine,
    ChartScatter,
    ChartBox,
    BibleSimple,
    PersonneSimple,
    PersonneComplete,
    PersonneAlias,
    PersonneAuto,
    PersonneImage,
    GlossairePluriel,
    GlossaireMajuscule,
    GlossaireMajusculePluriel,
    BibleLongue,
    BibleCourte,
    PlaceHautGauche,
    PlaceHautDroite,
    PlaceBasGauche,
    PlaceBasDroite,
    DateAujourdhui,
}

/// L'effet d'une commande.
#[derive(Clone, Copy)]
pub enum Action {
    Geste(Geste),
    Message(fn() -> Message),
}

/// Une commande du catalogue.
pub struct Commande {
    pub id: CommandeId,
    pub titre: &'static str,
    pub description: &'static str,
    pub alias: &'static [&'static str],
    pub categorie: Categorie,
    pub icone: Icone,
    pub raccourci: Option<&'static str>,
    pub action: Action,
}

/// Une balise du catalogue.
pub struct Balise {
    pub id: TagId,
    pub titre: &'static str,
    pub description: &'static str,
    pub alias: &'static [&'static str],
    pub icone: Icone,
}

/// Un snippet du catalogue.
pub struct Snippet {
    pub id: SnippetId,
    pub titre: &'static str,
    pub description: &'static str,
    pub alias: &'static [&'static str],
    pub icone: Icone,
}

/// Le catalogue des commandes système.
pub const COMMANDES: &[Commande] = &[
    Commande {
        id: CommandeId::Enregistrer,
        titre: "Enregistrer",
        description: "Écrire le document sur le disque",
        alias: &["save", "sauver"],
        categorie: Categorie::Fichier,
        icone: Icone::Disquette,
        raccourci: Some("Ctrl+S"),
        action: Action::Message(|| Message::SaveFile),
    },
    Commande {
        id: CommandeId::Ouvrir,
        titre: "Ouvrir / Importer un document",
        description: "Ouvrir un document .tw ou .typ dans le projet",
        alias: &["open", "ouvrir", "importer typ", "typ"],
        categorie: Categorie::Fichier,
        icone: Icone::Dossier,
        raccourci: Some("Ctrl+O"),
        action: Action::Message(|| Message::OpenFile),
    },
    Commande {
        id: CommandeId::NouveauProjet,
        titre: "Nouveau projet",
        description: "Créer un projet d'écriture",
        alias: &["projet", "project"],
        categorie: Categorie::Projet,
        icone: Icone::Bibliotheque,
        raccourci: None,
        action: Action::Message(|| Message::ProjetCreer),
    },
    Commande {
        id: CommandeId::ExporterPdf,
        titre: "Exporter en PDF",
        description: "Composer et enregistrer le document",
        alias: &["export", "pdf"],
        categorie: Categorie::Fichier,
        icone: Icone::Telecharger,
        raccourci: None,
        action: Action::Message(|| Message::ExportPdf),
    },
    Commande {
        id: CommandeId::BasculerRendu,
        titre: Geste::Rendu.nom(),
        description: "Voir le document composé ou revenir au texte",
        alias: &["rendu", "apercu", "preview", "basculer"],
        categorie: Categorie::Affichage,
        icone: Icone::Mode,
        raccourci: None,
        action: Action::Geste(Geste::Rendu),
    },
    Commande {
        id: CommandeId::NumerosDeLigne,
        titre: "Afficher les numéros de ligne",
        description: "Montrer ou masquer les numéros dans l'éditeur",
        alias: &["numeros", "ligne", "line numbers"],
        categorie: Categorie::Affichage,
        icone: Icone::Numeros,
        raccourci: None,
        action: Action::Message(|| Message::NumerosDeLigneBascule),
    },
    Commande {
        id: CommandeId::Focus,
        titre: "Mode focus",
        description: "Masquer les panneaux et écrire seul",
        alias: &["focus", "plein écran"],
        categorie: Categorie::Affichage,
        icone: Icone::Focus,
        raccourci: Some("F11"),
        action: Action::Message(|| Message::ToggleFocusMode),
    },
    Commande {
        id: CommandeId::Bibliotheque,
        titre: "Bibliothèque des projets",
        description: "Ouvrir la liste des projets et des étagères",
        alias: &["projets", "library"],
        categorie: Categorie::Projet,
        icone: Icone::Bibliotheque,
        raccourci: None,
        action: Action::Message(|| Message::ProjetsVue),
    },
    Commande {
        id: CommandeId::Normes,
        titre: "Normes du document",
        description: "Papier, marges, titres, métadonnées",
        alias: &["normes", "mise en page", "metadata"],
        categorie: Categorie::Reglage,
        icone: Icone::Reglages,
        raccourci: Some("Ctrl+P"),
        action: Action::Message(|| Message::MiseEnPageOuvrir),
    },
    Commande {
        id: CommandeId::Plugins,
        titre: "Paramètres des plugins",
        description: "Bibliographie, biblique, glossaire, graphiques",
        alias: &["plugins", "extensions"],
        categorie: Categorie::Reglage,
        icone: Icone::Puzzle,
        raccourci: None,
        action: Action::Message(|| Message::PluginsOuvrir),
    },
    Commande {
        id: CommandeId::ParametresApplication,
        titre: "Paramètres de l'application",
        description: "Barre d'outils, éditeur et apparence",
        alias: &["parametres", "préférences", "reglages", "settings"],
        categorie: Categorie::Reglage,
        icone: Icone::Parametres,
        raccourci: Some("Ctrl+,"),
        action: Action::Message(|| Message::ParametresOuvrir),
    },
    Commande {
        id: CommandeId::NavigateurBiblique,
        titre: "Navigateur biblique",
        description: "Lire, comparer des versions, insérer une citation et voir les statistiques",
        alias: &["bible", "navigateur", "verset", "comparer", "statistiques"],
        categorie: Categorie::Insertion,
        icone: Icone::Bible,
        raccourci: None,
        action: Action::Message(|| Message::BibleNavigateurOuvrir),
    },
    Commande {
        id: CommandeId::OrthographeSuivante,
        titre: "Faute d'orthographe suivante",
        description: "Aller à la prochaine anomalie détectée",
        alias: &["orthographe", "faute", "suivante", "spell"],
        categorie: Categorie::Recherche,
        icone: Icone::Recherche,
        raccourci: Some("F2"),
        action: Action::Message(|| Message::OrthographeSuivante),
    },
    Commande {
        id: CommandeId::OrthographePrecedente,
        titre: "Faute d'orthographe précédente",
        description: "Revenir à l'anomalie précédente",
        alias: &["orthographe", "faute", "precedente", "spell"],
        categorie: Categorie::Recherche,
        icone: Icone::Recherche,
        raccourci: Some("Maj+F2"),
        action: Action::Message(|| Message::OrthographePrecedente),
    },
    Commande {
        id: CommandeId::Recherche,
        titre: "Rechercher dans le document",
        description: "Trouver un mot ou une expression",
        alias: &["chercher", "find", "search"],
        categorie: Categorie::Recherche,
        icone: Icone::Recherche,
        raccourci: Some("Ctrl+F"),
        action: Action::Message(|| Message::RechercheOuvrir),
    },
    Commande {
        id: CommandeId::Aide,
        titre: "Aide et raccourcis",
        description: "Voir la carte des gestes",
        alias: &["aide", "help", "raccourcis"],
        categorie: Categorie::Aide,
        icone: Icone::Aide,
        raccourci: Some("F1"),
        action: Action::Message(|| Message::AideBasculer),
    },
    Commande {
        id: CommandeId::Insecable,
        titre: Geste::Insecable.nom(),
        description: "Garder les deux mots sur la même ligne",
        alias: &["insécable", "espace", "nbsp"],
        categorie: Categorie::Insertion,
        icone: Icone::Texte,
        raccourci: None,
        action: Action::Geste(Geste::Insecable),
    },
    Commande {
        id: CommandeId::Citation,
        titre: Geste::Citer.nom(),
        description: "Composer une référence bibliographique",
        alias: &["citation", "référence", "zotero", "insérer une citation"],
        categorie: Categorie::Insertion,
        icone: Icone::Citation,
        raccourci: None,
        action: Action::Geste(Geste::Citer),
    },
    Commande {
        id: CommandeId::GlossaireFenetre,
        titre: "Ouvrir le glossaire",
        description: "Voir et gérer les termes du projet",
        alias: &["glossaire", "glossary"],
        categorie: Categorie::Projet,
        icone: Icone::Glossaire,
        raccourci: None,
        action: Action::Message(|| Message::GlossaireFenetreOuvrir),
    },
    Commande {
        id: CommandeId::PersonnesFenetre,
        titre: "Ouvrir les personnes citées",
        description: "Gérer le registre et insérer une mention",
        alias: &["personnes", "personnes citées", "index nominum", "auteurs"],
        categorie: Categorie::Projet,
        icone: Icone::Etiquette,
        raccourci: None,
        action: Action::Message(|| Message::PersonnesFenetreOuvrir),
    },
    Commande {
        id: CommandeId::BasculerPanneau,
        titre: "Afficher ou masquer le panneau",
        description: "Le panneau de travail à gauche",
        alias: &["panneau", "sidebar", "latéral"],
        categorie: Categorie::Affichage,
        icone: Icone::Panneau,
        raccourci: None,
        action: Action::Message(|| Message::ToggleSidebar),
    },
    Commande {
        id: CommandeId::ThemeSuivant,
        titre: "Changer de thème",
        description: "Système, clair, sombre, puis système",
        alias: &["thème", "apparence", "theme"],
        categorie: Categorie::Affichage,
        icone: Icone::Mode,
        raccourci: None,
        action: Action::Message(|| Message::CycleTheme),
    },
    Commande {
        id: CommandeId::ThemesLivresRestaurer,
        titre: "Restaurer les thèmes livrés",
        description: "Réécrit les onze thèmes de l'application",
        alias: &["thème", "theme", "restaurer", "livrés", "livres"],
        categorie: Categorie::Affichage,
        icone: Icone::Mode,
        raccourci: None,
        action: Action::Message(|| Message::ThemesLivresRestaurer),
    },
    Commande {
        id: CommandeId::ModeTypst,
        titre: Geste::Typst.nom(),
        description: "Le code que l'application écrit vraiment",
        alias: &["typst", "source", "code"],
        categorie: Categorie::Affichage,
        icone: Icone::Fichier,
        raccourci: None,
        action: Action::Geste(Geste::Typst),
    },
    Commande {
        id: CommandeId::ExporterMarkdown,
        titre: "Exporter en Markdown",
        description: "Un document Markdown à partager",
        alias: &["markdown", "md", "export"],
        categorie: Categorie::Fichier,
        icone: Icone::Telecharger,
        raccourci: None,
        action: Action::Message(|| Message::ExportMarkdown),
    },
    Commande {
        id: CommandeId::ExporterMarkdownStandard,
        titre: "Exporter en Markdown standard",
        description: "Notes de bas de page et citations Pandoc",
        alias: &["markdown", "pandoc", "md", "export"],
        categorie: Categorie::Fichier,
        icone: Icone::Telecharger,
        raccourci: None,
        action: Action::Message(|| Message::ExportMarkdownStandard),
    },
    Commande {
        id: CommandeId::ExporterDocx,
        titre: "Exporter en DOCX",
        description: "Un document Word, notes comprises",
        alias: &["docx", "word", "export"],
        categorie: Categorie::Fichier,
        icone: Icone::Telecharger,
        raccourci: None,
        action: Action::Message(|| Message::ExportDocx),
    },
    Commande {
        id: CommandeId::ExporterProjetTw,
        titre: "Exporter le projet en .tw unique",
        description: "Un seul fichier transportable",
        alias: &["tw", "projet", "unique"],
        categorie: Categorie::Projet,
        icone: Icone::Telecharger,
        raccourci: None,
        action: Action::Message(|| Message::ProjetExportTw),
    },
    Commande {
        id: CommandeId::ExporterProjetPortable,
        titre: "Exporter le projet en archive",
        description: "Tout le projet dans une archive portable",
        alias: &["archive", "portable", "projet"],
        categorie: Categorie::Projet,
        icone: Icone::Telecharger,
        raccourci: None,
        action: Action::Message(|| Message::ProjetExportPortable),
    },
    Commande {
        id: CommandeId::OuvrirDossierDonnees,
        titre: "Ouvrir le dossier de données",
        description: "Les projets et leurs fichiers",
        alias: &["dossier", "données", "data"],
        categorie: Categorie::Reglage,
        icone: Icone::Dossier,
        raccourci: None,
        action: Action::Message(|| Message::OuvrirDossierDonnees),
    },
    Commande {
        id: CommandeId::SauverSous,
        titre: "Enregistrer sous…",
        description: "Écrire le document à un autre chemin",
        alias: &["sauver sous", "save as", "copie"],
        categorie: Categorie::Fichier,
        icone: Icone::Disquette,
        raccourci: None,
        action: Action::Message(|| Message::SaveAs),
    },
    Commande {
        id: CommandeId::Gras,
        titre: "Gras",
        description: "Mettre la sélection en gras",
        alias: &["gras", "bold", "b"],
        categorie: Categorie::Texte,
        icone: Icone::Gras,
        raccourci: Some("Ctrl+B"),
        action: Action::Message(|| Message::Format(FormatAction::Gras)),
    },
    Commande {
        id: CommandeId::Italique,
        titre: "Italique",
        description: "Mettre la sélection en italique",
        alias: &["italique", "italic", "i"],
        categorie: Categorie::Texte,
        icone: Icone::Italique,
        raccourci: Some("Ctrl+I"),
        action: Action::Message(|| Message::Format(FormatAction::Italique)),
    },
    Commande {
        id: CommandeId::Souligne,
        titre: "Souligné",
        description: "Souligner la sélection",
        alias: &["souligné", "souligne", "underline"],
        categorie: Categorie::Texte,
        icone: Icone::Souligne,
        raccourci: Some("Ctrl+U"),
        action: Action::Message(|| Message::Format(FormatAction::Souligne)),
    },
    Commande {
        id: CommandeId::Barre,
        titre: "Barré",
        description: "Barrer la sélection",
        alias: &["barré", "barre", "strike", "strikethrough"],
        categorie: Categorie::Texte,
        icone: Icone::Barre,
        raccourci: None,
        action: Action::Message(|| Message::Format(FormatAction::Barre)),
    },
    Commande {
        id: CommandeId::GrasItalique,
        titre: "Gras et italique",
        description: "Mettre la sélection en gras italique",
        alias: &["gras italique", "bold italic", "bi"],
        categorie: Categorie::Texte,
        icone: Icone::Gras,
        raccourci: None,
        action: Action::Message(|| Message::Format(FormatAction::GrasItalique)),
    },
    Commande {
        id: CommandeId::Code,
        titre: "Code en ligne",
        description: "Entourer la sélection de code",
        alias: &["code", "inline code", "monospace"],
        categorie: Categorie::Texte,
        icone: Icone::Code,
        raccourci: None,
        action: Action::Message(|| Message::Format(FormatAction::Code)),
    },
    Commande {
        id: CommandeId::Formule,
        titre: "Formule en ligne",
        description: "Entourer la sélection d'une formule",
        alias: &["formule", "math", "équation", "equation"],
        categorie: Categorie::Texte,
        icone: Icone::Code,
        raccourci: None,
        action: Action::Message(|| Message::Format(FormatAction::Formule)),
    },
    Commande {
        id: CommandeId::Titre1,
        titre: "Titre de niveau 1",
        description: "Transformer le bloc en titre de niveau 1",
        alias: &["titre 1", "h1", "partie"],
        categorie: Categorie::Texte,
        icone: Icone::Titre,
        raccourci: Some("Ctrl+1"),
        action: Action::Message(|| Message::Format(FormatAction::Titre(1))),
    },
    Commande {
        id: CommandeId::Titre2,
        titre: "Titre de niveau 2",
        description: "Transformer le bloc en sous-titre",
        alias: &["titre 2", "h2", "section"],
        categorie: Categorie::Texte,
        icone: Icone::Titre,
        raccourci: Some("Ctrl+2"),
        action: Action::Message(|| Message::Format(FormatAction::Titre(2))),
    },
    Commande {
        id: CommandeId::Titre3,
        titre: "Titre de niveau 3",
        description: "Transformer le bloc en titre de niveau 3",
        alias: &["titre 3", "h3"],
        categorie: Categorie::Texte,
        icone: Icone::Titre,
        raccourci: Some("Ctrl+3"),
        action: Action::Message(|| Message::Format(FormatAction::Titre(3))),
    },
    Commande {
        id: CommandeId::Titre4,
        titre: "Titre de niveau 4",
        description: "Transformer le bloc en titre de niveau 4",
        alias: &["titre 4", "h4"],
        categorie: Categorie::Texte,
        icone: Icone::Titre,
        raccourci: Some("Ctrl+4"),
        action: Action::Message(|| Message::Format(FormatAction::Titre(4))),
    },
    Commande {
        id: CommandeId::Titre5,
        titre: "Titre de niveau 5",
        description: "Transformer le bloc en titre de niveau 5",
        alias: &["titre 5", "h5"],
        categorie: Categorie::Texte,
        icone: Icone::Titre,
        raccourci: Some("Ctrl+5"),
        action: Action::Message(|| Message::Format(FormatAction::Titre(5))),
    },
    Commande {
        id: CommandeId::Titre6,
        titre: "Titre de niveau 6",
        description: "Transformer le bloc en titre de niveau 6",
        alias: &["titre 6", "h6"],
        categorie: Categorie::Texte,
        icone: Icone::Titre,
        raccourci: Some("Ctrl+6"),
        action: Action::Message(|| Message::Format(FormatAction::Titre(6))),
    },
    Commande {
        id: CommandeId::ListePuce,
        titre: "Liste à puces",
        description: "Basculer la ligne ou les lignes sélectionnées en liste à puces",
        alias: &["puce", "liste", "bullet"],
        categorie: Categorie::Texte,
        icone: Icone::Texte,
        raccourci: None,
        action: Action::Message(|| Message::Format(FormatAction::ListePuce)),
    },
    Commande {
        id: CommandeId::ListeNumero,
        titre: "Liste numérotée",
        description: "Basculer la ligne ou les lignes sélectionnées en liste numérotée",
        alias: &["numérotée", "liste", "numbered", "ol"],
        categorie: Categorie::Texte,
        icone: Icone::Texte,
        raccourci: None,
        action: Action::Message(|| Message::Format(FormatAction::ListeNumero)),
    },
    Commande {
        id: CommandeId::CitationBloc,
        titre: "Citation de bloc",
        description: "Basculer le bloc en citation",
        alias: &["citation", "citation de bloc", "quote", "blockquote"],
        categorie: Categorie::Texte,
        icone: Icone::Texte,
        raccourci: None,
        action: Action::Message(|| Message::Format(FormatAction::CitationBloc)),
    },
    Commande {
        id: CommandeId::Note,
        titre: "Transformer la sélection en note",
        description: "Mettre le texte sélectionné en note de bas de page",
        alias: &["sélection en note"],
        categorie: Categorie::Texte,
        icone: Icone::Note,
        raccourci: None,
        action: Action::Message(|| Message::Format(FormatAction::Note)),
    },
    Commande {
        id: CommandeId::BlocTypst,
        titre: "Bloc Typst brut",
        description: "Entourer la sélection de Typst",
        alias: &["typst", "brut", "raw"],
        categorie: Categorie::Texte,
        icone: Icone::Fragment,
        raccourci: None,
        action: Action::Message(|| Message::Format(FormatAction::BlocTypst)),
    },
    Commande {
        id: CommandeId::ChoisirCouleur,
        titre: "Choisir une couleur…",
        description: "Ouvrir la roue des couleurs pour la sélection",
        alias: &["couleur", "roue", "picker", "teinte personnalisée"],
        categorie: Categorie::Texte,
        icone: Icone::Palette,
        raccourci: None,
        action: Action::Message(|| Message::PickerCouleurOuvrir),
    },
    Commande {
        id: CommandeId::CouleurOrange,
        titre: "Teinter en orange",
        description: "Appliquer la couleur orange à la sélection",
        alias: &["orange", "teinte orange", "couleur orange"],
        categorie: Categorie::Texte,
        icone: Icone::Teinte,
        raccourci: None,
        action: Action::Message(|| Message::Format(FormatAction::Couleur("orange".to_string()))),
    },
    Commande {
        id: CommandeId::CouleurVert,
        titre: "Teinter en vert",
        description: "Appliquer la couleur verte à la sélection",
        alias: &["vert", "green", "teinte verte", "couleur verte"],
        categorie: Categorie::Texte,
        icone: Icone::Teinte,
        raccourci: None,
        action: Action::Message(|| Message::Format(FormatAction::Couleur("green".to_string()))),
    },
    Commande {
        id: CommandeId::CouleurDerniere,
        titre: "Dernière couleur choisie",
        description: "Teinter avec la dernière couleur utilisée",
        alias: &["dernière couleur", "last color", "couleur courante"],
        categorie: Categorie::Texte,
        icone: Icone::Teinte,
        raccourci: None,
        action: Action::Message(|| Message::FormatDerniereCouleur),
    },
    Commande {
        id: CommandeId::CouleurRouge,
        titre: "Teinter en rouge",
        description: "Appliquer la couleur rouge à la sélection",
        alias: &["rouge", "red", "teinte rouge"],
        categorie: Categorie::Texte,
        icone: Icone::Teinte,
        raccourci: None,
        action: Action::Message(|| Message::Format(FormatAction::Couleur("red".to_string()))),
    },
    Commande {
        id: CommandeId::CouleurBleu,
        titre: "Teinter en bleu",
        description: "Appliquer la couleur bleue à la sélection",
        alias: &["bleu", "blue", "teinte bleue"],
        categorie: Categorie::Texte,
        icone: Icone::Teinte,
        raccourci: None,
        action: Action::Message(|| Message::Format(FormatAction::Couleur("blue".to_string()))),
    },
    Commande {
        id: CommandeId::CouleurViolet,
        titre: "Teinter en violet",
        description: "Appliquer la couleur violette à la sélection",
        alias: &["violet", "purple", "teinte violette"],
        categorie: Categorie::Texte,
        icone: Icone::Teinte,
        raccourci: None,
        action: Action::Message(|| Message::Format(FormatAction::Couleur("purple".to_string()))),
    },
    Commande {
        id: CommandeId::CouleurGris,
        titre: "Teinter en gris",
        description: "Appliquer la couleur grise à la sélection",
        alias: &["gris", "gray", "grey", "teinte grise"],
        categorie: Categorie::Texte,
        icone: Icone::Teinte,
        raccourci: None,
        action: Action::Message(|| Message::Format(FormatAction::Couleur("gray".to_string()))),
    },
    Commande {
        id: CommandeId::CouleurNoir,
        titre: "Teinter en noir",
        description: "Appliquer la couleur noire à la sélection",
        alias: &["noir", "black", "teinte noire"],
        categorie: Categorie::Texte,
        icone: Icone::Teinte,
        raccourci: None,
        action: Action::Message(|| Message::Format(FormatAction::Couleur("black".to_string()))),
    },
    Commande {
        id: CommandeId::BlocMonter,
        titre: "Monter le bloc",
        description: "Déplacer le bloc courant vers le haut",
        alias: &["monter", "bloc", "haut", "move up"],
        categorie: Categorie::Texte,
        icone: Icone::Texte,
        raccourci: None,
        action: Action::Message(|| Message::BlocMonter),
    },
    Commande {
        id: CommandeId::BlocDescendre,
        titre: "Descendre le bloc",
        description: "Déplacer le bloc courant vers le bas",
        alias: &["descendre", "bloc", "bas", "move down"],
        categorie: Categorie::Texte,
        icone: Icone::Texte,
        raccourci: None,
        action: Action::Message(|| Message::BlocDescendre),
    },
    Commande {
        id: CommandeId::TitreSuivant,
        titre: "Titre suivant",
        description: "Aller au titre suivant",
        alias: &["titre suivant", "heading next"],
        categorie: Categorie::Texte,
        icone: Icone::Titre,
        raccourci: Some("Ctrl+T"),
        action: Action::Message(|| Message::TitreSuivant),
    },
    Commande {
        id: CommandeId::TitrePrecedent,
        titre: "Titre précédent",
        description: "Aller au titre précédent",
        alias: &["titre précédent", "heading previous"],
        categorie: Categorie::Texte,
        icone: Icone::Titre,
        raccourci: Some("Ctrl+Maj+T"),
        action: Action::Message(|| Message::TitrePrecedent),
    },
    Commande {
        id: CommandeId::ListeIndenter,
        titre: "Indenter la ligne",
        description: "Enfoncer la ligne de liste courante",
        alias: &["indenter", "liste", "tab"],
        categorie: Categorie::Texte,
        icone: Icone::Texte,
        raccourci: Some("Tab"),
        action: Action::Message(|| Message::ListeIndenter),
    },
    Commande {
        id: CommandeId::ListeDesindenter,
        titre: "Désindenter la ligne",
        description: "Remonter la ligne de liste courante",
        alias: &["désindenter", "desindenter", "liste", "shift tab"],
        categorie: Categorie::Texte,
        icone: Icone::Texte,
        raccourci: Some("Maj+Tab"),
        action: Action::Message(|| Message::ListeDesindenter),
    },
    Commande {
        id: CommandeId::BeautifierTableaux,
        titre: "Aligner les tableaux",
        description: "Égaliser les colonnes et conserver les alignements",
        alias: &[
            "beautifier",
            "aligner",
            "tableaux",
            "tableau",
            "mise en forme tableau",
        ],
        categorie: Categorie::Texte,
        icone: Icone::Tableau,
        raccourci: None,
        action: Action::Message(|| Message::BeautifierTableaux),
    },
    Commande {
        id: CommandeId::ListeMonter,
        titre: "Monter la ligne de liste",
        description: "Échanger avec la ligne de liste précédente",
        alias: &["liste monter", "ligne haut"],
        categorie: Categorie::Texte,
        icone: Icone::Texte,
        raccourci: None,
        action: Action::Message(|| Message::ListeMonter),
    },
    Commande {
        id: CommandeId::ListeDescendre,
        titre: "Descendre la ligne de liste",
        description: "Échanger avec la ligne de liste suivante",
        alias: &["liste descendre", "ligne bas"],
        categorie: Categorie::Texte,
        icone: Icone::Texte,
        raccourci: None,
        action: Action::Message(|| Message::ListeDescendre),
    },
    Commande {
        id: CommandeId::NouveauFichier,
        titre: "Nouveau document",
        description: "Ouvrir un nouveau document d'écriture",
        alias: &["nouveau", "document", "new file"],
        categorie: Categorie::Fichier,
        icone: Icone::Fichier,
        raccourci: Some("Ctrl+N"),
        action: Action::Message(|| Message::NewFile),
    },
    Commande {
        id: CommandeId::ImporterTw,
        titre: "Importer un .tw unique",
        description: "Reconstruire un projet depuis un fichier .tw",
        alias: &["importer tw", "import tw"],
        categorie: Categorie::Projet,
        icone: Icone::Importer,
        raccourci: None,
        action: Action::Message(|| Message::ProjetImportTw),
    },
    Commande {
        id: CommandeId::ImporterSauvegarde,
        titre: "Importer une sauvegarde",
        description: "Restaurer un projet depuis une archive",
        alias: &["importer sauvegarde", "archive", "import backup"],
        categorie: Categorie::Projet,
        icone: Icone::Importer,
        raccourci: None,
        action: Action::Message(|| Message::ProjetImportSauvegarde),
    },
    Commande {
        id: CommandeId::ImporterNormeFichier,
        titre: "Importer un fichier de normes",
        description: "Ajouter une norme TOML à la bibliothèque",
        alias: &["importer norme", "norme toml", "import norme"],
        categorie: Categorie::Reglage,
        icone: Icone::Importer,
        raccourci: None,
        action: Action::Message(|| Message::NormesFichierImporter),
    },
    Commande {
        id: CommandeId::ExporterNormes,
        titre: "Exporter les normes du document",
        description: "Écrire les normes courantes dans un fichier TOML",
        alias: &["exporter normes", "normes toml", "export normes"],
        categorie: Categorie::Reglage,
        icone: Icone::Telecharger,
        raccourci: None,
        action: Action::Message(|| Message::MiseEnPageExporter),
    },
    Commande {
        id: CommandeId::ImporterTheme,
        titre: "Charger un thème",
        description: "Importer un thème depuis un fichier TOML",
        alias: &[
            "charger thème",
            "importer thème",
            "load theme",
            "theme toml",
        ],
        categorie: Categorie::Reglage,
        icone: Icone::Theme,
        raccourci: None,
        action: Action::Message(|| Message::LoadTheme),
    },
    Commande {
        id: CommandeId::EditeurTheme,
        titre: "Customiser un thème",
        description: "Ouvrir l'éditeur du thème actif",
        alias: &["éditeur thème", "customiser thème", "theme editor"],
        categorie: Categorie::Reglage,
        icone: Icone::Theme,
        raccourci: None,
        action: Action::Message(|| Message::ThemeEditeurOuvrir),
    },
    Commande {
        id: CommandeId::DossierThemes,
        titre: "Ouvrir le dossier des thèmes",
        description: "Voir les fichiers de thèmes sur le disque",
        alias: &["dossier thèmes", "themes folder"],
        categorie: Categorie::Reglage,
        icone: Icone::Dossier,
        raccourci: None,
        action: Action::Message(|| Message::OpenThemesFolder),
    },
    Commande {
        id: CommandeId::RafraichirThemes,
        titre: "Recharger les thèmes",
        description: "Relire les thèmes du dossier",
        alias: &["recharger thèmes", "refresh themes"],
        categorie: Categorie::Reglage,
        icone: Icone::Theme,
        raccourci: None,
        action: Action::Message(|| Message::RefreshThemes),
    },
    Commande {
        id: CommandeId::ImporterBibliographie,
        titre: "Importer une bibliographie",
        description: "Ajouter un fichier BibLaTeX au projet",
        alias: &["importer bibliographie", "bib", "biblatex"],
        categorie: Categorie::Fichier,
        icone: Icone::Importer,
        raccourci: None,
        action: Action::Message(|| Message::BibliographieImporter),
    },
    Commande {
        id: CommandeId::ImporterVersionBiblique,
        titre: "Importer une version biblique",
        description: "Ajouter une version JSON au registre",
        alias: &["importer bible", "version biblique", "bible json"],
        categorie: Categorie::Fichier,
        icone: Icone::Importer,
        raccourci: None,
        action: Action::Message(|| Message::BibleVersionImporter),
    },
    Commande {
        id: CommandeId::ImporterStyleCsl,
        titre: "Importer un style CSL",
        description: "Ajouter un style de citation au projet",
        alias: &["importer csl", "style citation", "csl"],
        categorie: Categorie::Fichier,
        icone: Icone::Importer,
        raccourci: None,
        action: Action::Message(|| Message::StyleCslImporter),
    },
    Commande {
        id: CommandeId::ImporterGraphique,
        titre: "Importer des données de graphique",
        description: "Charger un CSV dans le panneau graphique",
        alias: &["importer csv", "graphique csv", "chart csv"],
        categorie: Categorie::Fichier,
        icone: Icone::Importer,
        raccourci: None,
        action: Action::Message(|| Message::ChartImporter),
    },
    Commande {
        id: CommandeId::BasculerApercu,
        titre: "Afficher ou masquer l'aperçu",
        description: "Le panneau de rendu à côté du texte",
        alias: &["aperçu", "preview", "rendu"],
        categorie: Categorie::Affichage,
        icone: Icone::Mode,
        raccourci: None,
        action: Action::Message(|| Message::TogglePreview),
    },
    Commande {
        id: CommandeId::SuiviApercu,
        titre: "Suivre le curseur dans l'aperçu",
        description: "Faire défiler le rendu avec l'écriture",
        alias: &["suivi aperçu", "sync preview"],
        categorie: Categorie::Affichage,
        icone: Icone::Mode,
        raccourci: Some("Ctrl+Maj+L"),
        action: Action::Message(|| Message::TogglePreviewSync),
    },
    Commande {
        id: CommandeId::ScinderDroite,
        titre: "Scinder la vue à droite",
        description: "Ouvrir un second panneau côte à côte",
        alias: &["scinder", "split", "droite", "panneau"],
        categorie: Categorie::Affichage,
        icone: Icone::Panneau,
        raccourci: Some("Ctrl+Maj+D"),
        action: Action::Message(|| Message::Scinder(iced::widget::pane_grid::Edge::Right)),
    },
    Commande {
        id: CommandeId::ScinderBas,
        titre: "Scinder la vue en bas",
        description: "Ouvrir un second panneau l'un sous l'autre",
        alias: &["scinder", "split", "bas", "horizontal"],
        categorie: Categorie::Affichage,
        icone: Icone::Panneau,
        raccourci: Some("Ctrl+Maj+H"),
        action: Action::Message(|| Message::Scinder(iced::widget::pane_grid::Edge::Bottom)),
    },
    Commande {
        id: CommandeId::FermerOnglet,
        titre: "Fermer l'onglet actif",
        description: "Enregistrer puis fermer l'onglet courant",
        alias: &["fermer", "onglet", "close"],
        categorie: Categorie::Affichage,
        icone: Icone::Fichier,
        raccourci: Some("Ctrl+W"),
        action: Action::Message(|| Message::VueFermer(0)),
    },
    Commande {
        id: CommandeId::DupliquerVue,
        titre: "Dupliquer la vue",
        description: "Ouvrir une seconde vue du document actif",
        alias: &["dupliquer", "vue", "onglet"],
        categorie: Categorie::Affichage,
        icone: Icone::Panneau,
        raccourci: None,
        action: Action::Message(|| Message::VueDupliquer),
    },
    Commande {
        id: CommandeId::OngletSuivant,
        titre: "Onglet suivant",
        description: "Basculer vers l'onglet suivant du panneau actif",
        alias: &["onglet", "suivant", "tab"],
        categorie: Categorie::Affichage,
        icone: Icone::Panneau,
        raccourci: Some("Ctrl+Tab"),
        action: Action::Message(|| Message::OngletSuivant),
    },
    Commande {
        id: CommandeId::PanneauSuivant,
        titre: "Panneau suivant",
        description: "Déplacer le focus vers le panneau suivant",
        alias: &["panneau", "focus", "split"],
        categorie: Categorie::Affichage,
        icone: Icone::Panneau,
        raccourci: Some("Ctrl+Maj+Tab"),
        action: Action::Message(|| Message::PanneauSuivant),
    },
    Commande {
        id: CommandeId::RechercherRemplacer,
        titre: "Rechercher et remplacer",
        description: "Ouvrir la recherche avec le champ de remplacement",
        alias: &["remplacer", "replace", "chercher"],
        categorie: Categorie::Recherche,
        icone: Icone::Recherche,
        raccourci: Some("Ctrl+H"),
        action: Action::Message(|| Message::RechercheOuvrirRemplacer),
    },
    Commande {
        id: CommandeId::RestaurerVersion,
        titre: "Restaurer une version antérieure",
        description: "Parcourir les sauvegardes automatiques du document",
        alias: &["restaurer", "version", "historique", "sauvegarde"],
        categorie: Categorie::Projet,
        icone: Icone::Fichier,
        raccourci: None,
        action: Action::Message(|| Message::RestaurationOuvrir),
    },
    Commande {
        id: CommandeId::Corbeille,
        titre: "Ouvrir la corbeille",
        description: "Retrouver et restaurer un projet ou fichier supprimé",
        alias: &["corbeille", "suppressions", "trash"],
        categorie: Categorie::Projet,
        icone: Icone::Dossier,
        raccourci: None,
        action: Action::Message(|| Message::CorbeilleOuvrir),
    },
    Commande {
        id: CommandeId::Sauvegardes,
        titre: "Ouvrir les sauvegardes du projet",
        description: "Afficher le dossier des copies locales",
        alias: &["sauvegardes", "backup"],
        categorie: Categorie::Projet,
        icone: Icone::Dossier,
        raccourci: None,
        action: Action::Message(|| Message::OuvrirSauvegardes),
    },
    Commande {
        id: CommandeId::CompteurMots,
        titre: "Compteur de mots",
        description: "Afficher le détail et personnaliser le comptage",
        alias: &["mots", "compteur", "volume", "stats"],
        categorie: Categorie::Aide,
        icone: Icone::Texte,
        raccourci: None,
        action: Action::Message(|| Message::CompteurBasculer),
    },
    Commande {
        id: CommandeId::ZoomPlus,
        titre: "Zoom avant (aperçu)",
        description: "Agrandir les pages du rendu PDF",
        alias: &["zoom", "agrandir", "plus"],
        categorie: Categorie::Affichage,
        icone: Icone::Mode,
        raccourci: Some("Ctrl+="),
        action: Action::Message(|| Message::PreviewZoomStep(1)),
    },
    Commande {
        id: CommandeId::ZoomMoins,
        titre: "Zoom arrière (aperçu)",
        description: "Réduire les pages du rendu PDF",
        alias: &["zoom", "reduire", "moins"],
        categorie: Categorie::Affichage,
        icone: Icone::Mode,
        raccourci: Some("Ctrl+-"),
        action: Action::Message(|| Message::PreviewZoomStep(-1)),
    },
    Commande {
        id: CommandeId::ZoomAjuster,
        titre: "Ajuster le zoom à la largeur",
        description: "Rétablir le zoom adapté à la largeur du panneau",
        alias: &["zoom", "ajuster", "largeur", "reset"],
        categorie: Categorie::Affichage,
        icone: Icone::Mode,
        raccourci: Some("Ctrl+0"),
        action: Action::Message(|| {
            Message::PreviewZoom(crate::app::state::PreviewZoomMode::FitWidth)
        }),
    },
    Commande {
        id: CommandeId::DefinirModele,
        titre: "Définir comme modèle de projet",
        description: "Marquer ou retirer ce projet de la liste des modèles",
        alias: &["modele", "template", "projet"],
        categorie: Categorie::Projet,
        icone: Icone::Bibliotheque,
        raccourci: None,
        action: Action::Message(|| Message::ProjetModeleBascule),
    },
    Commande {
        id: CommandeId::PluginBibliographie,
        titre: "Activer ou désactiver la bibliographie",
        description: "Brancher ou débrancher le plugin bibliographie",
        alias: &["plugin bibliographie", "bibliographie"],
        categorie: Categorie::Reglage,
        icone: Icone::Plugin,
        raccourci: None,
        action: Action::Message(|| Message::BasculerFonctionnalite("bibliographie".to_string())),
    },
    Commande {
        id: CommandeId::PluginGlossaire,
        titre: "Activer ou désactiver le glossaire",
        description: "Brancher ou débrancher le plugin glossaire",
        alias: &["plugin glossaire", "glossaire"],
        categorie: Categorie::Reglage,
        icone: Icone::Plugin,
        raccourci: None,
        action: Action::Message(|| Message::BasculerFonctionnalite("glossaire".to_string())),
    },
    Commande {
        id: CommandeId::PluginPersonnes,
        titre: "Activer ou désactiver les personnes citées",
        description: "Brancher ou débrancher le plugin des personnes",
        alias: &["plugin personnes", "personnes", "index nominum"],
        categorie: Categorie::Reglage,
        icone: Icone::Plugin,
        raccourci: None,
        action: Action::Message(|| Message::BasculerFonctionnalite("personnes".to_string())),
    },
    Commande {
        id: CommandeId::PluginGraphiques,
        titre: "Activer ou désactiver les graphiques",
        description: "Brancher ou débrancher le plugin graphiques",
        alias: &["plugin graphiques", "graphiques", "charts"],
        categorie: Categorie::Reglage,
        icone: Icone::Plugin,
        raccourci: None,
        action: Action::Message(|| Message::BasculerFonctionnalite("graphiques".to_string())),
    },
    Commande {
        id: CommandeId::PluginCallouts,
        titre: "Activer ou désactiver les callouts",
        description: "Brancher ou débrancher le plugin des encadrés",
        alias: &["plugin callouts", "encadrés", "callouts"],
        categorie: Categorie::Reglage,
        icone: Icone::Plugin,
        raccourci: None,
        action: Action::Message(|| Message::BasculerFonctionnalite("callouts".to_string())),
    },
    Commande {
        id: CommandeId::PluginReferencesBibliques,
        titre: "Activer ou désactiver les références bibliques",
        description: "Brancher ou débrancher le plugin biblique",
        alias: &["plugin biblique", "références bibliques", "bible"],
        categorie: Categorie::Reglage,
        icone: Icone::Plugin,
        raccourci: None,
        action: Action::Message(|| {
            Message::BasculerFonctionnalite("references_bibliques".to_string())
        }),
    },
];

/// Le catalogue des balises.
pub const BALISES: &[Balise] = &[
    Balise {
        id: TagId::Couleur,
        titre: "Couleur",
        description: "Teinter un passage",
        alias: &["c", "couleur", "color", "teinte"],
        icone: Icone::Palette,
    },
    Balise {
        id: TagId::Date,
        titre: "Date",
        description: "Écrire une date selon les normes",
        alias: &["d", "date", "calendrier"],
        icone: Icone::Calendrier,
    },
    Balise {
        id: TagId::Glossaire,
        titre: "Terme du glossaire",
        description: "Appeler un terme défini dans le projet",
        alias: &["g", "glossaire", "glo", "terme"],
        icone: Icone::Glossaire,
    },
    Balise {
        id: TagId::Bible,
        titre: Geste::Bible.nom(),
        description: "Composer une référence ou un groupe",
        alias: &["b", "bible", "verset", "référence"],
        icone: Icone::Bible,
    },
    Balise {
        id: TagId::Garde,
        titre: "Page de garde",
        description: "Composer des pages avant le sommaire, sans numéro",
        alias: &["garde", "page de garde", "front", "front matter"],
        icone: Icone::Fichier,
    },
    Balise {
        id: TagId::Place,
        titre: "Bloc placé",
        description: "Poser plusieurs blocs à un endroit de la page",
        alias: &["place", "position", "bloc placé", "haut", "centre", "bas"],
        icone: Icone::Fichier,
    },
    Balise {
        id: TagId::Meta,
        titre: "Métadonnée",
        description: "Appeler une valeur de metadonnees.toml",
        alias: &["métadonnée", "metadata", "meta", "m"],
        icone: Icone::EtiquetteMeta,
    },
    Balise {
        id: TagId::Note,
        titre: Geste::Note.nom(),
        description: "Écrire une note au curseur",
        alias: &["note", "footnote"],
        icone: Icone::Note,
    },
    Balise {
        id: TagId::Figure,
        titre: "Figure",
        description: "Insérer une image légendée",
        alias: &["figure", "image", "légende"],
        icone: Icone::Image,
    },
    Balise {
        id: TagId::Image,
        titre: "Image",
        description: "Choisir une image du projet",
        alias: &["image", "photo"],
        icone: Icone::Image,
    },
    Balise {
        id: TagId::Lien,
        titre: "Lien",
        description: "Écrire un lien avec son texte",
        alias: &["lien", "link", "url"],
        icone: Icone::Lien,
    },
    Balise {
        id: TagId::Renvoi,
        titre: "Renvoi",
        description: "Appeler une étiquette du document",
        alias: &["renvoi", "référence croisée", "ref"],
        icone: Icone::Etiquette,
    },
    Balise {
        id: TagId::Etiquette,
        titre: "Étiquette",
        description: "Poser une étiquette sur une figure",
        alias: &["étiquette", "label", "ancre"],
        icone: Icone::Etiquette,
    },
    Balise {
        id: TagId::Tableau,
        titre: Geste::Tableau.nom(),
        description: "Choisir la taille et insérer la grille",
        alias: &["t", "tableau", "table"],
        icone: Icone::Tableau,
    },
    Balise {
        id: TagId::Graphique,
        titre: "Graphique",
        description: "Composer un graphique avec ses données",
        alias: &["gr", "ch", "graphique", "chart", "diagramme"],
        icone: Icone::Graphique,
    },
    Balise {
        id: TagId::Encadre,
        titre: "Encadré",
        description: "Habiller une citation d'un encadré",
        alias: &["e", "encadré", "callout", "encadre"],
        icone: Icone::Encadre,
    },
    Balise {
        id: TagId::Extension,
        titre: "Extension",
        description: "Insérer un fragment Typst paramétré",
        alias: &["extension", "typst"],
        icone: Icone::Fragment,
    },
    Balise {
        id: TagId::Sommaire,
        titre: "Sommaire",
        description: "Poser la table des matières",
        alias: &["s", "sommaire", "toc", "matières"],
        icone: Icone::Tableau,
    },
    Balise {
        id: TagId::Bibliographie,
        titre: "Bibliographie",
        description: "Poser la section bibliographie",
        alias: &["bib", "bibliographie", "biblio"],
        icone: Icone::Citation,
    },
    Balise {
        id: TagId::GlossaireSection,
        titre: "Section glossaire",
        description: "Poser la liste finale du glossaire",
        alias: &["gs", "glossaire", "section"],
        icone: Icone::Glossaire,
    },
    Balise {
        id: TagId::IndexBiblique,
        titre: "Index biblique",
        description: "Poser l'index des citations bibliques",
        alias: &["idx", "index", "bible", "citations"],
        icone: Icone::Bible,
    },
    Balise {
        id: TagId::Personne,
        titre: "Personne citée",
        description: "Nommer une personne du registre",
        alias: &["p", "personne", "personnes", "auteur", "index nominum"],
        icone: Icone::Etiquette,
    },
    Balise {
        id: TagId::IndexPersonnes,
        titre: "Index des personnes",
        description: "Poser l'index des personnes citées",
        alias: &["ip", "index-personnes", "index nominum"],
        icone: Icone::Etiquette,
    },
];

/// Le catalogue des snippets.
pub const SNIPPETS: &[Snippet] = &[
    Snippet {
        id: SnippetId::These,
        titre: "Structure de thèse",
        description: "Titre, introduction et cadre de travail",
        alias: &["thèse", "these", "structure"],
        icone: Icone::Fragment,
    },
    Snippet {
        id: SnippetId::Partie,
        titre: "Nouvelle partie",
        description: "Titre de niveau 1 et espace de rédaction",
        alias: &["partie", "titre", "titre 1"],
        icone: Icone::Fichier,
    },
    Snippet {
        id: SnippetId::Section,
        titre: "Nouvelle section",
        description: "Titre de niveau 2 et espace de rédaction",
        alias: &["section", "sous-titre"],
        icone: Icone::Fichier,
    },
    Snippet {
        id: SnippetId::Citation,
        titre: "Bloc de citation",
        description: "Une citation à compléter",
        alias: &["citation", "quote"],
        icone: Icone::Citation,
    },
    Snippet {
        id: SnippetId::Tableau,
        titre: "Tableau simple",
        description: "Grille de deux colonnes à compléter",
        alias: &["tableau", "grille"],
        icone: Icone::Tableau,
    },
    Snippet {
        id: SnippetId::SautDePage,
        titre: "Saut de page",
        description: "Commencer une nouvelle page",
        alias: &["saut de page", "page break", "nouvelle page", "==="],
        icone: Icone::Fichier,
    },
    Snippet {
        id: SnippetId::CalloutNote,
        titre: "Callout · note",
        description: "Encadré de note, prêt à remplir",
        alias: &["callout note", "encadré note", "note encadrée", "e note"],
        icone: Icone::Encadre,
    },
    Snippet {
        id: SnippetId::CalloutImportant,
        titre: "Callout · important",
        description: "Encadré important, prêt à remplir",
        alias: &["callout important", "encadré important", "important"],
        icone: Icone::Encadre,
    },
    Snippet {
        id: SnippetId::CalloutAttention,
        titre: "Callout · attention",
        description: "Encadré d'attention, prêt à remplir",
        alias: &[
            "callout attention",
            "encadré attention",
            "attention",
            "warning",
        ],
        icone: Icone::Encadre,
    },
    Snippet {
        id: SnippetId::CalloutAstuce,
        titre: "Callout · astuce",
        description: "Encadré d'astuce, prêt à remplir",
        alias: &["callout astuce", "encadré astuce", "astuce", "tip"],
        icone: Icone::Encadre,
    },
    Snippet {
        id: SnippetId::CalloutCitation,
        titre: "Callout · citation",
        description: "Encadré de citation, prêt à remplir",
        alias: &["callout citation", "encadré citation", "citation encadrée"],
        icone: Icone::Encadre,
    },
    Snippet {
        id: SnippetId::PlaceHaut,
        titre: "Bloc placé · haut",
        description: "Groupe de blocs en haut de la page",
        alias: &["place haut", "bloc en haut", "haut de page"],
        icone: Icone::Fichier,
    },
    Snippet {
        id: SnippetId::PlaceCentre,
        titre: "Bloc placé · centre",
        description: "Groupe de blocs au centre de la page",
        alias: &["place centre", "bloc au centre", "centre de page"],
        icone: Icone::Fichier,
    },
    Snippet {
        id: SnippetId::PlaceBas,
        titre: "Bloc placé · bas",
        description: "Groupe de blocs en bas de la page",
        alias: &["place bas", "bloc en bas", "bas de page"],
        icone: Icone::Fichier,
    },
    Snippet {
        id: SnippetId::PlaceGauche,
        titre: "Bloc placé · gauche",
        description: "Groupe de blocs à gauche de la page",
        alias: &["place gauche", "bloc à gauche", "gauche de page"],
        icone: Icone::Fichier,
    },
    Snippet {
        id: SnippetId::PlaceDroite,
        titre: "Bloc placé · droite",
        description: "Groupe de blocs à droite de la page",
        alias: &["place droite", "bloc à droite", "droite de page"],
        icone: Icone::Fichier,
    },
    Snippet {
        id: SnippetId::ChartBar,
        titre: "Graphique · barres",
        description: "Graphique à barres avec un CSV à remplir",
        alias: &["graphique barres", "chart bar", "barres", "bar"],
        icone: Icone::Graphique,
    },
    Snippet {
        id: SnippetId::ChartPie,
        titre: "Graphique · secteurs",
        description: "Graphique en secteurs avec un CSV à remplir",
        alias: &["graphique secteurs", "chart pie", "camembert", "pie"],
        icone: Icone::Graphique,
    },
    Snippet {
        id: SnippetId::ChartLine,
        titre: "Graphique · lignes",
        description: "Graphique en lignes avec un CSV à remplir",
        alias: &["graphique lignes", "chart line", "ligne", "line"],
        icone: Icone::Graphique,
    },
    Snippet {
        id: SnippetId::ChartScatter,
        titre: "Graphique · nuage",
        description: "Nuage de points avec un CSV à remplir",
        alias: &[
            "graphique nuage",
            "chart scatter",
            "nuage de points",
            "scatter",
        ],
        icone: Icone::Graphique,
    },
    Snippet {
        id: SnippetId::ChartBox,
        titre: "Graphique · boîtes",
        description: "Boîtes à moustaches avec un CSV à remplir",
        alias: &["graphique boîtes", "chart box", "boîte", "box"],
        icone: Icone::Graphique,
    },
    Snippet {
        id: SnippetId::BibleSimple,
        titre: "Référence biblique · exemple",
        description: "Une référence courte, à compléter",
        alias: &["référence biblique", "verset", "bible", "b"],
        icone: Icone::Bible,
    },
    Snippet {
        id: SnippetId::PersonneSimple,
        titre: "Personne citée",
        description: "Une mention simple, à compléter",
        alias: &["personne", "auteur", "index nominum", "p"],
        icone: Icone::Etiquette,
    },
    Snippet {
        id: SnippetId::PersonneComplete,
        titre: "Personne citée · forme complète",
        description: "Une mention avec sa forme affichée",
        alias: &["personne complète", "personne forme", "p complet"],
        icone: Icone::Etiquette,
    },
    Snippet {
        id: SnippetId::GlossairePluriel,
        titre: "Glossaire · pluriel",
        description: "Appeler un terme au pluriel",
        alias: &["glossaire pluriel", "terme pluriel", "g pluriel"],
        icone: Icone::Glossaire,
    },
    Snippet {
        id: SnippetId::GlossaireMajuscule,
        titre: "Glossaire · majuscule",
        description: "Appeler un terme avec une majuscule",
        alias: &["glossaire majuscule", "terme majuscule", "g majuscule"],
        icone: Icone::Glossaire,
    },
    Snippet {
        id: SnippetId::GlossaireMajusculePluriel,
        titre: "Glossaire · majuscule pluriel",
        description: "Appeler un terme au pluriel avec une majuscule",
        alias: &["glossaire majuscule pluriel", "terme majuscule pluriel"],
        icone: Icone::Glossaire,
    },
    Snippet {
        id: SnippetId::PersonneAlias,
        titre: "Personne citée · alias",
        description: "Une mention avec l'alias du registre",
        alias: &["personne alias", "p alias"],
        icone: Icone::Etiquette,
    },
    Snippet {
        id: SnippetId::PersonneAuto,
        titre: "Personne citée · auto",
        description: "Laisser les normes choisir la forme",
        alias: &["personne auto", "p auto"],
        icone: Icone::Etiquette,
    },
    Snippet {
        id: SnippetId::PersonneImage,
        titre: "Personne citée · image",
        description: "Insérer le portrait associé à la fiche",
        alias: &["personne image", "portrait", "p image", "image personne"],
        icone: Icone::Image,
    },
    Snippet {
        id: SnippetId::BibleLongue,
        titre: "Référence biblique · nom long",
        description: "Une référence avec le nom long du livre",
        alias: &["bible long", "référence longue", "b long"],
        icone: Icone::Bible,
    },
    Snippet {
        id: SnippetId::BibleCourte,
        titre: "Référence biblique · nom court",
        description: "Une référence avec le nom court du livre",
        alias: &["bible court", "référence courte", "b court"],
        icone: Icone::Bible,
    },
    Snippet {
        id: SnippetId::PlaceHautGauche,
        titre: "Bloc placé · haut gauche",
        description: "Groupe de blocs dans le coin supérieur gauche",
        alias: &["place haut gauche", "coin haut gauche"],
        icone: Icone::Fichier,
    },
    Snippet {
        id: SnippetId::PlaceHautDroite,
        titre: "Bloc placé · haut droite",
        description: "Groupe de blocs dans le coin supérieur droit",
        alias: &["place haut droite", "coin haut droite"],
        icone: Icone::Fichier,
    },
    Snippet {
        id: SnippetId::PlaceBasGauche,
        titre: "Bloc placé · bas gauche",
        description: "Groupe de blocs dans le coin inférieur gauche",
        alias: &["place bas gauche", "coin bas gauche"],
        icone: Icone::Fichier,
    },
    Snippet {
        id: SnippetId::PlaceBasDroite,
        titre: "Bloc placé · bas droite",
        description: "Groupe de blocs dans le coin inférieur droit",
        alias: &["place bas droite", "coin bas droite"],
        icone: Icone::Fichier,
    },
    Snippet {
        id: SnippetId::DateAujourdhui,
        titre: "Date · aujourd'hui",
        description: "La date du jour, composée au rendu",
        alias: &["date aujourd'hui", "date du jour", "d aujourd'hui"],
        icone: Icone::Calendrier,
    },
];

/// Un résultat de la palette : une commande, une balise, un snippet ou une
/// métadonnée du projet.
#[derive(Debug, Clone)]
pub struct Item {
    pub titre: String,
    pub description: String,
    pub alias: String,
    pub categorie: Categorie,
    pub icone: Icone,
    pub raccourci: Option<&'static str>,
    pub action: ItemAction,
}

#[derive(Debug, Clone)]
pub enum ItemAction {
    Clavier(Option<Geste>),
    Affecter(Geste, &'static str),
    Atelier(Atelier),
    Extrait(Box<Message>),
    /// Le formulaire du plugin reprend la consultation sans rendre le focus au texte.
    Formulaire(Box<Message>),
    Commande(CommandeId),
    Tag(TagId),
    Snippet(SnippetId),
    Meta(String),
    LienInterne {
        reference: String,
    },
    /// Appliquer une norme de la bibliothèque au document.
    Norme(String),
    /// Exporter une norme de la bibliothèque dans un fichier TOML.
    ExporterNorme(String),
    /// Choisir un thème par son nom.
    Theme(String),
}

/// L'état de la palette ouverte.
#[derive(Debug, Clone)]
pub struct Palette {
    pub mode: ModePalette,
    pub requete: String,
    pub selection: usize,
    /// La plage du déclencheur (`,,` ou `/`) à retirer à l'insertion.
    pub remplacement: Option<(usize, usize)>,
    /// Déclencheur retiré temporairement à l'ouverture (`/`) pour pouvoir le
    /// restituer si l'utilisateur appuie sur Échap.
    pub declencheur_origine: Option<(usize, &'static str)>,
    /// Les métadonnées visibles au moment de l'ouverture : la palette ne
    /// relit pas `metadonnees.toml` à chaque image.
    pub metadonnees: Vec<(String, String)>,
    /// Les normes de la bibliothèque, lues à l'ouverture : les commandes de
    /// chargement ne fouillent pas le disque à chaque frappe.
    pub normes: Vec<String>,
    /// L’extrait est produit à la frappe, pas à chaque dessin de la palette.
    pub lecture: Option<crate::plugins::Lecture>,
}

/// Un champ du formulaire d'une balise simple.
#[derive(Debug, Clone)]
pub struct ChampBalise {
    pub cle: &'static str,
    pub libelle: &'static str,
    pub valeur: String,
}

/// Le formulaire d'une balise simple : les champs suffisent, le panneau
/// spécialisé n'est pas nécessaire.
#[derive(Debug, Clone)]
pub struct BaliseDialogue {
    pub tag: TagId,
    pub champs: Vec<ChampBalise>,
    /// La plage de la balise à modifier ; `None` pour une insertion neuve.
    pub remplacement: Option<std::ops::Range<usize>>,
}

impl BaliseDialogue {
    /// Le formulaire d'une balise, ou `None` si elle a déjà son panneau.
    pub fn depuis(tag: TagId) -> Option<Self> {
        let champs = match tag {
            TagId::Couleur => vec![
                champ("couleur", "Couleur (red, #e74c3c…)", "red"),
                champ("contenu", "Texte à teinter", ""),
            ],
            TagId::Date => vec![champ("spec", "Date (1789.07.14, XIXs…)", "")],
            TagId::Glossaire => vec![champ("cle", "Clé du terme", "")],
            TagId::Meta => vec![champ("cle", "Clé de la métadonnée", "auteur")],
            TagId::Lien => vec![
                champ("texte", "Texte du lien", ""),
                champ("cible", "Adresse (https://…)", ""),
            ],
            // Le titre d'un tableau est une balise d'une ligne : il se
            // recharge sans ouvrir le panneau de création de la grille.
            TagId::Tableau => vec![champ("titre", "Titre du tableau (facultatif)", "")],
            TagId::Personne => vec![
                champ("cle", "Clé de la personne", ""),
                champ("forme", "Forme affichée (facultatif)", ""),
            ],
            TagId::Place => vec![champ(
                "position",
                "Position (centre, haut, bas, gauche, droite…)",
                "centre",
            )],
            TagId::Garde => vec![champ(
                "contenu",
                "Contenu de la page de garde (facultatif)",
                "",
            )],
            TagId::Etiquette => vec![champ("nom", "Nom de l'étiquette (ex. : fig:schema)", "")],
            TagId::Renvoi => vec![champ("cible", "Étiquette cible (ex. : fig:schema)", "")],
            TagId::Brut => vec![champ("source", "Source de la balise", "")],
            _ => return None,
        };

        Some(Self {
            tag,
            champs,
            remplacement: None,
        })
    }

    /// Le formulaire d'une balise déjà écrite, rempli de ses valeurs.
    ///
    /// Le clic droit ne doit pas obliger l'auteur à connaître la syntaxe :
    /// il retrouve les mêmes champs que le panneau d'insertion, et valider
    /// remplace la balise au lieu d'en ajouter une seconde.
    pub fn depuis_balise(balise: &crate::langage::balise::BaliseSous) -> Option<Self> {
        let tag = match balise.nom.as_str() {
            "c" => TagId::Couleur,
            "d" => TagId::Date,
            "g" => TagId::Glossaire,
            "m" => TagId::Meta,
            "t" => TagId::Tableau,
            "p" => TagId::Personne,
            _ => TagId::Brut,
        };
        let mut dialogue = Self::depuis(tag)?;
        if tag == TagId::Brut
            && let Some(champ) = dialogue
                .champs
                .iter_mut()
                .find(|champ| champ.cle == "source")
        {
            champ.valeur = format!("{{{{{}}}}}", balise.interieur);
        }
        let reste = balise
            .interieur
            .split_once(|c: char| c.is_whitespace() || c == '|' || c == '=')
            .map(|(_, reste)| reste.trim())
            .unwrap_or("");

        match tag {
            TagId::Couleur => {
                let (couleur, contenu) = reste.split_once('|').unwrap_or((reste, ""));
                if let Some(champ) = dialogue
                    .champs
                    .iter_mut()
                    .find(|champ| champ.cle == "couleur")
                {
                    champ.valeur = couleur.trim().to_string();
                }
                if let Some(champ) = dialogue
                    .champs
                    .iter_mut()
                    .find(|champ| champ.cle == "contenu")
                {
                    champ.valeur = contenu.to_string();
                }
            }
            TagId::Date => {
                if let Some(champ) = dialogue.champs.iter_mut().find(|champ| champ.cle == "spec") {
                    champ.valeur = reste.to_string();
                }
            }
            TagId::Glossaire | TagId::Meta => {
                let cle = reste.split_once('|').map_or(reste, |(cle, _)| cle).trim();
                if let Some(champ) = dialogue.champs.iter_mut().find(|champ| champ.cle == "cle") {
                    champ.valeur = cle.to_string();
                }
            }
            TagId::Personne => {
                let (cle, forme) = reste.split_once('|').unwrap_or((reste, ""));
                if let Some(champ) = dialogue.champs.iter_mut().find(|champ| champ.cle == "cle") {
                    champ.valeur = cle.trim().to_string();
                }
                if let Some(champ) = dialogue
                    .champs
                    .iter_mut()
                    .find(|champ| champ.cle == "forme")
                {
                    champ.valeur = forme.to_string();
                }
            }
            TagId::Tableau => {
                let titre = reste.trim().trim_matches('"');
                if let Some(champ) = dialogue
                    .champs
                    .iter_mut()
                    .find(|champ| champ.cle == "titre")
                {
                    champ.valeur = titre.to_string();
                }
            }
            _ => {}
        }

        dialogue.remplacement = Some(balise.plage.clone());
        Some(dialogue)
    }

    pub fn id_champ(index: usize) -> iced::widget::Id {
        iced::widget::Id::from(format!("balise-champ-{index}"))
    }

    pub fn valeur(&self, cle: &str) -> &str {
        self.champs
            .iter()
            .find(|champ| champ.cle == cle)
            .map(|champ| champ.valeur.as_str())
            .unwrap_or("")
    }

    /// Le texte canonique, ou le motif qui empêche l'insertion.
    pub fn texte(&self) -> Result<String, String> {
        match self.tag {
            TagId::Couleur => {
                let couleur = self.valeur("couleur").trim();
                if couleur.is_empty() {
                    return Err("La couleur ne peut pas être vide.".to_string());
                }
                Ok(format!("{{{{c {couleur}|{}}}}}", self.valeur("contenu")))
            }
            TagId::Date => {
                let spec = self.valeur("spec").trim();
                if spec.is_empty() {
                    return Err("La date ne peut pas être vide.".to_string());
                }
                Ok(format!("{{{{d {spec}}}}}"))
            }
            TagId::Glossaire => {
                let cle = self.valeur("cle").trim();
                if cle.is_empty() {
                    return Err("La clé du terme ne peut pas être vide.".to_string());
                }
                Ok(format!("{{{{g {cle}}}}}"))
            }
            TagId::Personne => {
                let cle = self.valeur("cle").trim();
                if !crate::project::personnes::EntreePersonne::cle_valide(cle) {
                    return Err("La clé d'une personne est un identifiant : lettres, chiffres, - _ . — sans espace.".to_string());
                }
                let forme = self.valeur("forme");
                if forme.is_empty() {
                    Ok(format!("{{{{p {cle}}}}}"))
                } else {
                    Ok(format!("{{{{p {cle}|{forme}}}}}"))
                }
            }
            TagId::Meta => {
                let cle = self.valeur("cle").trim();
                if cle.is_empty() {
                    return Err("La clé de la métadonnée ne peut pas être vide.".to_string());
                }
                Ok(format!("{{{{m {cle}}}}}"))
            }
            TagId::Lien => {
                let texte = self.valeur("texte");
                let cible = self.valeur("cible").trim();
                if cible.is_empty() {
                    return Err("L'adresse du lien ne peut pas être vide.".to_string());
                }
                Ok(format!("[{texte}]({cible})"))
            }
            TagId::Tableau => {
                let titre = self.valeur("titre").trim();
                if titre.is_empty() {
                    Ok("{{t}}".to_string())
                } else {
                    Ok(format!("{{{{t \"{}\"}}}}", titre.replace('"', "\\\"")))
                }
            }
            TagId::Place => {
                let position = self.valeur("position").trim();
                if position.is_empty() {
                    return Err("La position ne peut pas être vide.".to_string());
                }
                Ok(format!("{{{{place {position}}}}}\n\n{{{{/place}}}}\n"))
            }
            TagId::Garde => {
                let contenu = self.valeur("contenu");
                Ok(format!("{{{{garde}}}}\n{contenu}\n{{{{/garde}}}}"))
            }
            TagId::Etiquette => {
                let nom = self.valeur("nom").trim();
                if nom.is_empty() {
                    return Err("Le nom de l'étiquette ne peut pas être vide.".to_string());
                }
                Ok(format!(" <{nom}>"))
            }
            TagId::Renvoi => {
                let cible = self.valeur("cible").trim();
                if cible.is_empty() {
                    return Err("La cible du renvoi ne peut pas être vide.".to_string());
                }
                Ok(format!("@{cible}"))
            }
            TagId::Brut => {
                let source = self.valeur("source").trim();
                if source.is_empty() {
                    Err("La source de la balise ne peut pas être vide.".to_string())
                } else {
                    Ok(source.to_string())
                }
            }
            _ => Err("Cette balise n'a pas de formulaire simple.".to_string()),
        }
    }
}

fn champ(cle: &'static str, libelle: &'static str, valeur: &str) -> ChampBalise {
    ChampBalise {
        cle,
        libelle,
        valeur: valeur.to_string(),
    }
}

impl Palette {
    /// L'identifiant du champ de recherche.
    pub const ID_CHAMP: &'static str = "palette-commande";

    pub fn id_champ() -> iced::widget::Id {
        iced::widget::Id::new(Self::ID_CHAMP)
    }

    /// Ouvre la palette, en retenant le déclencheur qui vient d'être tapé.
    fn depuis(mode: ModePalette, contenu: &str, curseur: usize) -> Self {
        let remplacement = declencheur(contenu, curseur, mode);
        // La barre n'ouvre la palette qu'une fois le premier caractère de la
        // commande saisi : ce caractère est déjà une requête, et disparaît
        // avec le déclencheur quand un résultat est choisi.
        let requete = match (mode, remplacement) {
            (ModePalette::Systeme, Some((debut, fin))) => {
                contenu.get(debut + 1..fin).unwrap_or_default().to_string()
            }
            _ => String::new(),
        };
        Self::construire(mode, requete, remplacement)
    }

    /// Construit une palette à partir d'un contenu et d'une plage déjà
    /// ajustée : c'est ce chemin qui sert quand le déclencheur a été
    /// retiré du document à l'ouverture.
    fn construire(
        mode: ModePalette,
        requete: String,
        remplacement: Option<(usize, usize)>,
    ) -> Self {
        Self {
            mode,
            requete,
            selection: 0,
            remplacement,
            declencheur_origine: None,
            metadonnees: Vec::new(),
            normes: Vec::new(),
            lecture: None,
        }
    }

    /// Les résultats visibles, filtrés par la requête et par les plugins
    /// réellement branchés dans le document.
    pub fn resultats(&self, state: &State) -> Vec<Item> {
        if let Some(lecture) = &self.lecture {
            return lecture.fiche(state, self.selection).into_iter().collect();
        }
        let mut items = Vec::new();

        if let ModePalette::Clavier(cible) = self.mode {
            items = choix_clavier(state, cible);
        } else if self.mode == ModePalette::Liens {
            let document = crate::langage::parse(&state.editor.content());
            for element in crate::langage::liens::collecter(&document) {
                items.push(Item {
                    titre: element.libelle,
                    description: element.description,
                    alias: element.reference.clone(),
                    categorie: Categorie::Insertion,
                    icone: Icone::Lien,
                    raccourci: None,
                    action: ItemAction::LienInterne {
                        reference: element.reference,
                    },
                });
            }
        } else {
            if self.mode == ModePalette::Systeme {
                for commande in COMMANDES.iter().filter(|commande| {
                    commande_active(&state.reglages.fonctionnalites, commande.id)
                }) {
                    let mut item = item_de_commande(commande);
                    if let Action::Geste(geste) = commande.action {
                        item.raccourci = Some(state.raccourcis.touche(geste));
                    }
                    items.push(item);
                }
                if self.remplacement.is_none() {
                    items.push(Item {
                        titre: "Raccourcis".into(),
                        description: "Personnaliser les touches sans quitter le clavier".into(),
                        alias: "clavier modifier touches raccourci personnaliser".into(),
                        categorie: Categorie::Reglage,
                        icone: Icone::Reglages,
                        raccourci: None,
                        action: ItemAction::Clavier(None),
                    });
                }
                for atelier in Atelier::TOUS {
                    items.push(Item {
                        titre: format!("Atelier · {atelier}"),
                        alias: format!("{atelier} atelier mode espace de travail"),
                        description: atelier.description().into(),
                        categorie: Categorie::Affichage,
                        icone: Icone::Panneau,
                        raccourci: Some(state.raccourcis.touche(Geste::Bureau(atelier))),
                        action: ItemAction::Atelier(atelier),
                    });
                }

                // Les normes de la bibliothèque sont des commandes de
                // chargement direct : choisir un nom l'applique au document.
                for nom in &self.normes {
                    items.push(Item {
                        titre: format!("Norme · {nom}"),
                        description: "Charger et appliquer cette norme au document".to_string(),
                        alias: format!("norme {nom} charger appliquer"),
                        categorie: Categorie::Reglage,
                        icone: Icone::Norme,
                        raccourci: None,
                        action: ItemAction::Norme(nom.clone()),
                    });
                    items.push(Item {
                        titre: format!("Exporter la norme · {nom}"),
                        description: "Écrire cette norme dans un fichier TOML".to_string(),
                        alias: format!("exporter norme {nom} toml"),
                        categorie: Categorie::Reglage,
                        icone: Icone::Telecharger,
                        raccourci: None,
                        action: ItemAction::ExporterNorme(nom.clone()),
                    });
                }

                // Chaque thème disponible est une commande de choix.
                for theme in &state.themes {
                    items.push(Item {
                        titre: format!("Thème · {}", theme.name),
                        description: "Choisir ce thème".to_string(),
                        alias: format!("thème {} theme {}", theme.name, theme.name),
                        categorie: Categorie::Affichage,
                        icone: Icone::Theme,
                        raccourci: None,
                        action: ItemAction::Theme(theme.name.clone()),
                    });
                }
            }

            for balise in BALISES
                .iter()
                .filter(|balise| balise_active(&state.reglages.fonctionnalites, balise.id))
            {
                let mut item = item_de_balise(balise);
                item.raccourci = balise.id.geste().map(|g| state.raccourcis.touche(g));
                items.push(item);
            }
            for snippet in SNIPPETS {
                if snippet
                    .id
                    .balise()
                    .is_some_and(|id| !balise_active(&state.reglages.fonctionnalites, id))
                {
                    continue;
                }
                items.push(item_de_snippet(snippet));
            }

            // Les métadonnées du projet sont des balises comme les autres :
            // `{{m auteur}}` est aussi naturel que `{{{d ...}}}`.
            for (cle, valeur) in &self.metadonnees {
                items.push(Item {
                    titre: format!("Métadonnée · {cle}"),
                    description: valeur.clone(),
                    alias: cle.clone(),
                    categorie: Categorie::Insertion,
                    icone: Icone::EtiquetteMeta,
                    raccourci: None,
                    action: ItemAction::Meta(cle.clone()),
                });
            }
        }

        let requete = normaliser(self.requete.trim());
        if !requete.is_empty() {
            // Une seule normalisation par champ, plutôt qu'une par comparaison
            // de tri. Les mots peuvent être répartis entre titre et alias.
            let mut trouves = Vec::new();
            for item in items {
                let titre = normaliser(&item.titre);
                let alias = normaliser(&item.alias);
                let description = std::cell::OnceCell::new();
                let dans_nom = |mot: &str| titre.contains(mot) || alias.contains(mot);
                let rang = if titre == requete || alias == requete {
                    0
                } else if titre.starts_with(&requete) || alias.starts_with(&requete) {
                    1
                } else if requete.split_whitespace().all(dans_nom) {
                    2
                } else if !matches!(self.mode, ModePalette::Clavier(Some(_)))
                    && requete.split_whitespace().all(|mot| {
                        dans_nom(mot)
                            || description
                                .get_or_init(|| normaliser(&item.description))
                                .contains(mot)
                    })
                {
                    3
                } else {
                    continue;
                };
                trouves.push((rang, item));
            }
            trouves.sort_by_key(|(rang, _)| *rang);
            return trouves.into_iter().map(|(_, item)| item).collect();
        }

        items
    }

    /// L'élément sélectionné, s'il existe encore après un filtre.
    pub fn selectionne(&self, state: &State) -> Option<Item> {
        if let Some(lecture) = &self.lecture {
            return lecture.fiche(state, self.selection);
        }
        let items = self.resultats(state);
        items
            .get(self.selection.min(items.len().saturating_sub(1)))
            .cloned()
    }
}

/// Une commande explicite ne possède aucun caractère du document, même
/// lorsque le mot précédent commence par une barre oblique.
pub fn ouvrir(state: &mut State, mode: ModePalette) -> Task<Message> {
    poser(state, Palette::depuis(mode, "", 0))
}

/// Installe une palette ouverte et lui donne le focus.
fn poser(state: &mut State, mut palette: Palette) -> Task<Message> {
    if !matches!(palette.mode, ModePalette::Clavier(_)) {
        palette.metadonnees = metadonnees_visibles(state);
    }
    if palette.mode == ModePalette::Systeme {
        palette.normes = crate::project::noms_de_normes();
    }
    state.palette = Some(palette);
    state.plugins.personnes.completion = None;
    state.composeur = None;
    state.editor.editor.lose_focus();
    iced::widget::operation::focus(Palette::id_champ())
}

/// Ouvre la palette si la frappe vient de poser un déclencheur.
///
/// Le déclencheur est retiré du document dès l'ouverture : le champ de
/// recherche ne doit pas laisser de caractère de geste derrière lui, et
/// la plage de remplacement est ajustée pour que le résultat choisi
/// remplace le texte de commande restant (ou s'insère au curseur pour une
/// balise ou un lien). Une annulation ne rend pas le déclencheur.
pub fn ouvrir_si_declencheur(state: &mut State) -> Task<Message> {
    if state.palette.is_some() || !state.editor.is_intermediate() {
        return Task::none();
    }

    let contenu = state.editor.content();
    let curseur = state.editor.cursor_offset();

    // Ne jamais ouvrir la palette au milieu d'un bloc de code.
    if crate::langage::balise::dans_un_bloc_de_code(&contenu, curseur) {
        return Task::none();
    }

    let mode = if declencheur(&contenu, curseur, ModePalette::Liens).is_some() {
        ModePalette::Liens
    } else if declencheur(&contenu, curseur, ModePalette::Systeme).is_some() {
        ModePalette::Systeme
    } else if declencheur(&contenu, curseur, ModePalette::Balises).is_some() {
        ModePalette::Balises
    } else {
        return Task::none();
    };
    let (debut, fin) =
        declencheur(&contenu, curseur, mode).expect("le déclencheur vient d'être reconnu");

    // Le déclencheur disparaît du document à l'ouverture ; la requête, elle,
    // reste pour `/commande`, et `/` est mémorisé pour être restitué si
    // l'utilisateur annule avec Échap.
    let (requete, remplacement, declencheur_origine) = match mode {
        ModePalette::Systeme => {
            let requete = contenu[debut + 1..fin].to_string();
            (requete, Some((debut, fin - 1)), Some((debut, "/")))
        }
        _ => (String::new(), Some((fin - 2, fin - 2)), None),
    };
    let mut palette = Palette::construire(mode, requete, remplacement);
    palette.declencheur_origine = declencheur_origine;
    // Ne retirer que le déclencheur : pour `/commande`, le texte de
    // commande reste dans le document et dans la requête, et la plage de
    // remplacement devient ce texte.
    let fin_retrait = match mode {
        ModePalette::Systeme => debut + 1,
        _ => fin,
    };
    let retrait = state
        .editor
        .replace_span(debut, fin_retrait, "")
        .map(Message::Editor);
    let focus = poser(state, palette);
    Task::batch([retrait, focus])
}

/// Le déclencheur reconnu à la fin du texte, avec sa plage.
pub fn declencheur(contenu: &str, curseur: usize, mode: ModePalette) -> Option<(usize, usize)> {
    let curseur = offset_sur_caractere(contenu, curseur.min(contenu.len()));

    match mode {
        ModePalette::Clavier(_) => None,
        ModePalette::Liens => {
            let debut = offset_sur_caractere(contenu, curseur.saturating_sub(2));
            if &contenu[debut..curseur] != "[[" {
                return None;
            }
            if !frontiere(contenu, debut) {
                return None;
            }
            Some((debut, curseur))
        }
        ModePalette::Balises => {
            // Les deux virgules sont un geste d'écriture : elles doivent
            // ouvrir la palette **partout**, y compris après un mot ou une
            // ponctuation. Aucune frontière n'est exigée.
            let debut = offset_sur_caractere(contenu, curseur.saturating_sub(2));
            if &contenu[debut..curseur] != ",," {
                return None;
            }
            Some((debut, curseur))
        }
        ModePalette::Systeme => {
            // La barre reste un préfixe de mot, et n'ouvre qu'une fois le
            // premier caractère de la commande saisi : une barre seule peut
            // être une division ou le début d'une URL et ne doit rien ouvrir.
            if curseur == 0 {
                return None;
            }
            let debut = contenu[..curseur].rfind('/')?;
            let apres = contenu.get(debut + 1..curseur)?;
            if apres.is_empty()
                || apres.chars().any(char::is_whitespace)
                || !frontiere(contenu, debut)
            {
                return None;
            }
            Some((debut, curseur))
        }
    }
}

/// Le début d'un déclencheur est-il une frontière de mot ?
fn frontiere(contenu: &str, debut: usize) -> bool {
    if debut == 0 {
        return true;
    }

    contenu[..debut]
        .chars()
        .next_back()
        .is_some_and(char::is_whitespace)
}

/// Les métadonnées visibles du projet, sans les vides.
fn metadonnees_visibles(state: &State) -> Vec<(String, String)> {
    if let Some(dialogue) = state.mise_en_page.as_ref() {
        return dialogue
            .metadonnees
            .paires
            .iter()
            .filter(|(_, valeur)| !valeur.trim().is_empty())
            .cloned()
            .collect();
    }

    crate::project::metadonnees::Metadonnees::charger(&state.project.dir)
        .paires
        .into_iter()
        .filter(|(_, valeur)| !valeur.trim().is_empty())
        .collect()
}

/// Une commande n'apparaît que si le plugin qu'elle pilote est branché.
fn commande_active(
    fonctionnalites: &crate::mise_en_page::modele::Fonctionnalites,
    id: CommandeId,
) -> bool {
    use crate::base::valeurs::{
        CLE_BIBLIOGRAPHIE, CLE_GLOSSAIRE, CLE_GRAPHIQUES, CLE_PERSONNES, CLE_REFERENCES_BIBLIQUES,
    };

    match id {
        CommandeId::Citation | CommandeId::ImporterBibliographie | CommandeId::ImporterStyleCsl => {
            fonctionnalites.actif(CLE_BIBLIOGRAPHIE)
        }
        CommandeId::GlossaireFenetre => fonctionnalites.actif(CLE_GLOSSAIRE),
        CommandeId::PersonnesFenetre => fonctionnalites.actif(CLE_PERSONNES),
        CommandeId::ImporterVersionBiblique | CommandeId::NavigateurBiblique => {
            fonctionnalites.actif(CLE_REFERENCES_BIBLIQUES)
        }
        CommandeId::ImporterGraphique => fonctionnalites.actif(CLE_GRAPHIQUES),
        _ => true,
    }
}

/// Une balise n'apparaît que si son plugin est branché. Les balises de base
/// (couleur, date, tableau, lien…) restent toujours disponibles.
fn balise_active(
    fonctionnalites: &crate::mise_en_page::modele::Fonctionnalites,
    id: TagId,
) -> bool {
    use crate::base::valeurs::{
        CLE_BIBLIOGRAPHIE, CLE_CALLOUTS, CLE_GLOSSAIRE, CLE_GRAPHIQUES, CLE_PERSONNES,
        CLE_REFERENCES_BIBLIQUES,
    };

    let plugin = match id {
        TagId::Bible | TagId::IndexBiblique => Some(CLE_REFERENCES_BIBLIQUES),
        TagId::Glossaire | TagId::GlossaireSection => Some(CLE_GLOSSAIRE),
        TagId::Bibliographie => Some(CLE_BIBLIOGRAPHIE),
        TagId::Graphique => Some(CLE_GRAPHIQUES),
        TagId::Encadre => Some(CLE_CALLOUTS),
        TagId::Personne | TagId::IndexPersonnes => Some(CLE_PERSONNES),
        _ => None,
    };

    plugin.is_none_or(|cle| fonctionnalites.actif(cle))
}

/// Les deux étapes du réglage ont leur propre liste, sans le plafond des
/// suggestions courantes. Aucun changement tant que la touche n'est pas validée.
fn choix_clavier(state: &State, cible: Option<Geste>) -> Vec<Item> {
    let clavier = &state.raccourcis;
    if let Some(geste) = cible {
        let actuelle = clavier.touche(geste);
        let mut touches = super::atelier::touches();
        touches.sort_by_key(|t| *t != actuelle);
        return touches
            .into_iter()
            .map(|touche| {
                let titulaire = clavier.titulaire(touche);
                let description = if titulaire == geste {
                    "Touche actuelle · conserver".to_owned()
                } else {
                    format!("{} recevra {actuelle}", titulaire.nom())
                };
                Item {
                    titre: touche.into(),
                    description,
                    alias: touche.replace('+', " "),
                    categorie: Categorie::Reglage,
                    icone: Icone::Reglages,
                    raccourci: None,
                    action: ItemAction::Affecter(geste, touche),
                }
            })
            .collect();
    }
    super::atelier::gestes()
        .map(|geste| {
            let touche = clavier.touche(geste);
            let description = if !geste.actif(state) {
                "Plugin inactif dans ce projet"
            } else {
                match geste {
                    Geste::Bureau(_) => "Atelier",
                    Geste::Rendu | Geste::Typst => "Vue du document",
                    _ => "Insertion",
                }
            };
            Item {
                titre: geste.nom().into(),
                description: description.into(),
                alias: format!("{touche} {}", touche.replace('+', " ")),
                categorie: Categorie::Reglage,
                icone: Icone::Reglages,
                raccourci: Some(touche),
                action: ItemAction::Clavier(Some(geste)),
            }
        })
        .collect()
}

impl TagId {
    fn geste(self) -> Option<Geste> {
        match self {
            Self::Note => Some(Geste::Note),
            Self::Bible => Some(Geste::Bible),
            Self::Tableau => Some(Geste::Tableau),
            _ => None,
        }
    }
}

fn item_de_commande(commande: &Commande) -> Item {
    Item {
        titre: commande.titre.to_string(),
        description: commande.description.to_string(),
        alias: commande.alias.join(" "),
        categorie: commande.categorie,
        icone: commande.icone,
        raccourci: commande.raccourci,
        action: ItemAction::Commande(commande.id),
    }
}

fn item_de_balise(balise: &Balise) -> Item {
    Item {
        titre: balise.titre.to_string(),
        description: balise.description.to_string(),
        alias: balise.alias.join(" "),
        categorie: Categorie::Insertion,
        icone: balise.icone,
        raccourci: None,
        action: ItemAction::Tag(balise.id),
    }
}

impl SnippetId {
    /// Les exemples obéissent aux mêmes activations que leurs balises et
    /// ouvrent l'utilitaire correspondant sur Tab.
    fn balise(self) -> Option<TagId> {
        use SnippetId::*;
        Some(match self {
            BibleSimple | BibleLongue | BibleCourte => TagId::Bible,
            PersonneSimple | PersonneComplete | PersonneAuto | PersonneAlias | PersonneImage => {
                TagId::Personne
            }
            GlossairePluriel | GlossaireMajuscule | GlossaireMajusculePluriel => TagId::Glossaire,
            ChartBar | ChartPie | ChartLine | ChartScatter | ChartBox => TagId::Graphique,
            CalloutNote | CalloutImportant | CalloutAttention | CalloutAstuce | CalloutCitation => {
                TagId::Encadre
            }
            Tableau => TagId::Tableau,
            PlaceHaut | PlaceCentre | PlaceBas | PlaceGauche | PlaceDroite | PlaceHautGauche
            | PlaceHautDroite | PlaceBasGauche | PlaceBasDroite => TagId::Place,
            DateAujourdhui => TagId::Date,
            _ => return None,
        })
    }
}

fn item_de_snippet(snippet: &Snippet) -> Item {
    Item {
        titre: snippet.titre.to_string(),
        description: snippet.description.to_string(),
        alias: snippet.alias.join(" "),
        categorie: Categorie::Insertion,
        icone: snippet.icone,
        raccourci: None,
        action: ItemAction::Snippet(snippet.id),
    }
}

/// Traite les messages de la palette. `None` : ce message ne la concerne pas.
pub fn traiter(state: &mut State, message: &Message) -> Option<Task<Message>> {
    match message {
        Message::PaletteOuvrir(mode) => Some(ouvrir(state, *mode)),
        Message::PaletteFermer => {
            let restauration = state.palette.take().and_then(|palette| {
                palette.declencheur_origine.map(|(debut, marque)| {
                    let fin_apres = palette
                        .remplacement
                        .map(|(_, fin)| fin + marque.len())
                        .unwrap_or(debut + marque.len());
                    (debut, marque, fin_apres)
                })
            });
            let tache = if let Some((debut, marque, fin_apres)) = restauration {
                let inserer = state
                    .editor
                    .replace_span(debut, debut, marque)
                    .map(Message::Editor);
                let curseur = state
                    .editor
                    .selectionner_plage(fin_apres, fin_apres)
                    .map(Message::Editor);
                Task::batch([inserer, curseur])
            } else {
                Task::none()
            };
            Some(Task::batch([tache, redonner_le_clavier(state)]))
        }
        Message::PaletteRecherche(requete) => {
            if let Some(mut palette) = state.palette.take() {
                if palette.mode == ModePalette::Systeme {
                    palette.lecture = crate::plugins::proposer(
                        state,
                        requete.trim(),
                        palette.remplacement.is_none(),
                        palette.lecture.take(),
                    );
                }
                palette.requete = requete.clone();
                palette.selection = 0;
                state.palette = Some(palette);
            }
            Some(iced::widget::operation::snap_to(
                iced::widget::Id::new("palette-liste"),
                iced::widget::scrollable::RelativeOffset::START,
            ))
        }
        Message::PaletteDeplacer(delta) => {
            let mut defil = Task::none();
            if let Some(mut palette) = state.palette.take() {
                let total = palette.lecture.as_ref().map_or_else(
                    || palette.resultats(state).len(),
                    crate::plugins::Lecture::total,
                );
                if total > 0 {
                    palette.selection = (palette.selection as i64 + i64::from(*delta))
                        .rem_euclid(total as i64) as usize;
                    if palette.lecture.is_none() && total > 1 {
                        let ratio = palette.selection as f32 / (total - 1) as f32;
                        defil = iced::widget::operation::snap_to(
                            iced::widget::Id::new("palette-liste"),
                            iced::widget::scrollable::RelativeOffset {
                                x: 0.0,
                                y: ratio.clamp(0.0, 1.0),
                            },
                        );
                    }
                }
                state.palette = Some(palette);
            }
            Some(defil)
        }
        Message::PaletteChoisir(rang) => Some(choisir_rang(state, Some(*rang), false)),
        Message::PaletteExecuter => Some(choisir(state, false)),
        Message::PaletteConfigurer => Some(choisir(state, true)),
        Message::BaliseChamp(cle, valeur) => {
            if let Some(dialogue) = state.balise_dialogue.as_mut()
                && let Some(champ) = dialogue.champs.iter_mut().find(|champ| champ.cle == cle)
            {
                champ.valeur = valeur.clone();
            }
            Some(Task::none())
        }
        Message::BaliseInserer => {
            let Some(dialogue) = state.balise_dialogue.take() else {
                return Some(Task::none());
            };
            match dialogue.texte() {
                Ok(texte) => {
                    let recul = if dialogue.remplacement.is_none() && dialogue.tag == TagId::Place {
                        "\n{{/place}}\n".len()
                    } else if dialogue.remplacement.is_none()
                        && dialogue.tag == TagId::Garde
                        && dialogue.valeur("contenu").is_empty()
                    {
                        "\n{{/garde}}".len()
                    } else {
                        0
                    };
                    let tache = match dialogue.remplacement.clone() {
                        Some(plage) => state
                            .editor
                            .replace_span(plage.start, plage.end, &texte)
                            .map(Message::Editor),
                        None if recul > 0 => state
                            .editor
                            .insert_avec_curseur(&texte, recul)
                            .map(Message::Editor),
                        None => state.editor.insert_at_cursor(&texte).map(Message::Editor),
                    };
                    Some(Task::batch([tache, redonner_le_clavier(state)]))
                }
                Err(motif) => {
                    state.balise_dialogue = Some(dialogue);
                    state.note = Some(crate::app::state::Note::erreur(motif));
                    Some(Task::none())
                }
            }
        }
        Message::BaliseAnnuler => {
            state.balise_dialogue = None;
            Some(redonner_le_clavier(state))
        }
        _ => None,
    }
}

/// Choisit l'élément sélectionné, puis l'exécute.
fn choisir(state: &mut State, configurer: bool) -> Task<Message> {
    choisir_rang(state, None, configurer)
}

/// Choisit un rang précis — le clic sur une ligne — ou la sélection
/// courante quand aucun rang n'est donné.
fn choisir_rang(state: &mut State, rang: Option<usize>, configurer: bool) -> Task<Message> {
    let Some(palette) = state.palette.as_ref() else {
        return Task::none();
    };

    let item = match rang {
        Some(rang) => palette.resultats(state).get(rang).cloned(),
        None => palette.selectionne(state),
    };
    let Some(item) = item else {
        if configurer
            && let Some((_, message)) = palette.lecture.as_ref().and_then(|l| l.remede(state))
        {
            state.palette = None;
            return Task::batch([redonner_le_clavier(state), super::update(state, message)]);
        }
        return Task::none();
    };

    // Tab sert à ouvrir l'utilitaire d'une balise configurable, jamais à
    // exécuter silencieusement une commande système ou un réglage.
    if configurer
        && (matches!(item.action, ItemAction::Affecter(..)) || !item_a_utilitaire(&item.action))
    {
        return iced::widget::operation::focus(Palette::id_champ());
    }
    if palette.lecture.is_some() && !extrait_inserable(state) {
        // Consultation seule : Échap ferme, Entrée ne déplace pas le clavier.
        return Task::none();
    }
    if matches!(
        item.action,
        ItemAction::Formulaire(_) | ItemAction::Clavier(_)
    ) {
        return executer_item(state, &item, configurer);
    }
    let remplacement = palette.remplacement;
    state.palette = None;
    let ouvre_utilitaire = configurer && item_a_utilitaire(&item.action);

    let retrait = remplacement
        .map(|(debut, fin)| {
            state
                .editor
                .replace_span(debut, fin, "")
                .map(Message::Editor)
        })
        .unwrap_or_else(Task::none);

    let action = executer_item(state, &item, configurer);
    let refocus = if ouvre_utilitaire {
        Task::none()
    } else {
        redonner_le_clavier(state)
    };
    Task::batch([retrait, action, refocus])
}

/// Indique si cette entrée de palette dispose d'un utilitaire de création
/// ouvrable avec `Tab`.
pub(crate) fn item_a_utilitaire(action: &ItemAction) -> bool {
    match action {
        ItemAction::Tag(tag) => tag_a_utilitaire(*tag),
        ItemAction::Snippet(snippet) => snippet.balise().is_some_and(tag_a_utilitaire),
        _ => false,
    }
}

fn tag_a_utilitaire(tag: TagId) -> bool {
    matches!(
        tag,
        TagId::Couleur
            | TagId::Date
            | TagId::Glossaire
            | TagId::Bible
            | TagId::Personne
            | TagId::Meta
            | TagId::Note
            | TagId::Figure
            | TagId::Image
            | TagId::Lien
            | TagId::Renvoi
            | TagId::Etiquette
            | TagId::Tableau
            | TagId::Graphique
            | TagId::Encadre
            | TagId::Extension
            | TagId::Place
            | TagId::Garde
    )
}

pub fn extrait_inserable(state: &State) -> bool {
    state.mode == super::state::ModeVue::Edition
        && state.editor.is_intermediate()
        && state.projet_verrouille(&state.project.dir)
}

/// Exécute une entrée du catalogue.
fn executer_item(state: &mut State, item: &Item, configurer: bool) -> Task<Message> {
    match &item.action {
        ItemAction::Clavier(cible) => ouvrir(state, ModePalette::Clavier(*cible)),
        ItemAction::Affecter(geste, touche) => {
            super::update(state, Message::RaccourciAffecter(*geste, touche))
        }
        ItemAction::Atelier(atelier) => Task::done(Geste::Bureau(*atelier).message()),
        ItemAction::Extrait(message) | ItemAction::Formulaire(message) => {
            super::update(state, *message.clone())
        }
        ItemAction::Commande(id) => COMMANDES
            .iter()
            .find(|commande| commande.id == *id)
            .map(|commande| match commande.action {
                Action::Geste(geste) => Task::done(geste.message()),
                Action::Message(message) => Task::done(message()),
            })
            .unwrap_or_else(Task::none),
        ItemAction::Tag(tag) => {
            if configurer {
                configurer_tag(state, *tag)
            } else {
                inserer_tag(state, *tag)
            }
        }
        ItemAction::Snippet(snippet) => {
            if configurer && let Some(tag) = snippet.balise() {
                configurer_tag(state, tag)
            } else {
                inserer_snippet(state, *snippet)
            }
        }
        ItemAction::Meta(cle) => inserer_texte(state, &format!("{{{{m {cle}}}}}"), 0),
        ItemAction::LienInterne { reference, .. } => {
            inserer_texte(state, &format!("[[{reference}|]]"), 2)
        }
        ItemAction::Norme(nom) => Task::done(Message::NormesAppliquerAuDocument(nom.clone())),
        ItemAction::ExporterNorme(nom) => Task::done(Message::NormesExporter(nom.clone())),
        ItemAction::Theme(nom) => Task::done(Message::SelectTheme(nom.clone())),
    }
}

/// L'insertion directe d'une balise (`Entrée`) : le gabarit minimal est
/// posé immédiatement dans le document, curseur à l'intérieur.
fn inserer_tag(state: &mut State, tag: TagId) -> Task<Message> {
    let intermediaire = state.editor.is_intermediate();
    match tag {
        TagId::Couleur => inserer_texte(state, "{{c red|}}", 2),
        TagId::Date => inserer_texte(state, "{{d }}", 2),
        TagId::Glossaire => inserer_texte(state, "{{g }}", 2),
        TagId::Personne => inserer_texte(state, "{{p }}", 2),
        TagId::Bible => inserer_texte(state, "{{b }}", 2),
        TagId::Lien => inserer_texte(state, "[]()", 3),
        TagId::Meta => inserer_texte(state, "{{m }}", 2),
        TagId::Note => {
            if intermediaire {
                inserer_texte(state, "^[]", 1)
            } else {
                inserer_texte(state, "#footnote[]", 1)
            }
        }
        TagId::Figure => {
            if intermediaire {
                inserer_texte(state, "![]()", 3)
            } else {
                let suffixe = "],\n) <fig:>\n";
                inserer_texte(
                    state,
                    "#figure(\n  rect(width: 100%),\n  caption: [],\n) <fig:>\n",
                    suffixe.len(),
                )
            }
        }
        TagId::Image => {
            if intermediaire {
                inserer_texte(state, "![]()", 1)
            } else {
                inserer_texte(state, "#image(\"\")", 2)
            }
        }
        TagId::Renvoi => super::update(state, Message::RenvoiInserer),
        TagId::Etiquette => super::update(state, Message::EtiquetteInserer),
        TagId::Tableau => {
            if intermediaire {
                let grille = "{{t}}\n|  |  |\n| --- | --- |\n|  |  |\n";
                let recul = grille.len() - "{{t}}\n| ".len();
                inserer_texte(state, grille, recul)
            } else {
                let grille = "#table(\n  columns: 2,\n  [], [],\n  [], [],\n)\n";
                let recul = grille.len() - "#table(\n  columns: 2,\n  [".len();
                inserer_texte(state, grille, recul)
            }
        }
        TagId::Graphique => inserer_texte(state, "{{ch bar \"Titre\"}}\nÉtiquette,Valeur\n", 0),
        TagId::Encadre => inserer_texte(state, "{{e type=note titre=\"Note\"|}}", 2),
        TagId::Extension => {
            if let Some(ext) = crate::extensions::extensions().into_iter().next() {
                let valeurs = ext
                    .parametres()
                    .iter()
                    .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
                    .collect();
                let code = ext.inserer(&valeurs);
                inserer_texte(state, &code, 0)
            } else {
                Task::none()
            }
        }
        TagId::Sommaire => super::update(state, Message::SommaireInserer),
        TagId::Bibliographie => super::update(state, Message::BibliographieSectionInserer),
        TagId::GlossaireSection => super::update(state, Message::GlossaireSectionInserer),
        TagId::IndexBiblique => super::update(state, Message::BibleIndexInserer),
        TagId::IndexPersonnes => super::update(state, Message::PersonnesIndexInserer),
        TagId::Garde => inserer_texte(state, "{{garde}}\n\n{{/garde}}", 11),
        TagId::Place => {
            let (texte, recul) = place_snippet("centre");
            inserer_texte(state, texte, recul)
        }
        TagId::Brut => Task::none(),
    }
}

/// L'utilitaire de création d'une balise (`Tab`) : ouvre le panneau dédié
/// lorsqu'il existe, sinon le formulaire simple `BaliseDialogue`.
fn configurer_tag(state: &mut State, tag: TagId) -> Task<Message> {
    match tag {
        TagId::Personne => return super::update(state, Message::PersonnePanneauOuvrir),
        TagId::Bible => return super::update(state, Geste::Bible.message()),
        TagId::Note => return super::update(state, Geste::Note.message()),
        TagId::Tableau => return super::update(state, Geste::Tableau.message()),
        TagId::Graphique => return super::update(state, Message::ChartOuvrir),
        TagId::Encadre => return super::update(state, Message::CalloutOuvrir),
        TagId::Extension => return super::update(state, Message::ChartOuvrir),
        TagId::Figure => return super::update(state, Message::FigureInserer),
        TagId::Image => return super::update(state, Message::ImageInserer),
        _ => {}
    }

    if let Some(dialogue) = BaliseDialogue::depuis(tag) {
        state.balise_dialogue = Some(dialogue);
        state.editor.editor.lose_focus();
        return iced::widget::operation::focus(BaliseDialogue::id_champ(0));
    }

    inserer_tag(state, tag)
}

fn inserer_snippet(state: &mut State, snippet: SnippetId) -> Task<Message> {
    let (texte, recul) = match snippet {
        SnippetId::These => (
            "# Titre de la thèse\n\n## Introduction\n\nLe propos s'ouvre ici.\n\n",
            0,
        ),
        SnippetId::Partie => ("\n\n# Titre de la partie\n\n", 0),
        SnippetId::Section => ("\n\n## Titre de la section\n\n", 0),
        SnippetId::Citation => ("\n\n> ", 0),
        SnippetId::Tableau => ("\n\n{{t}}\n| A | B |\n| --- | --- |\n|  |  |\n\n", 0),
        SnippetId::SautDePage => ("===\n\n", 0),
        SnippetId::CalloutNote => ("{{callout note \"Note\"}}\n> ", 0),
        SnippetId::CalloutImportant => ("{{callout important \"Important\"}}\n> ", 0),
        SnippetId::CalloutAttention => ("{{callout attention \"Attention\"}}\n> ", 0),
        SnippetId::CalloutAstuce => ("{{callout astuce \"Astuce\"}}\n> ", 0),
        SnippetId::CalloutCitation => ("{{callout citation \"Citation\"}}\n> ", 0),
        SnippetId::PlaceHaut => place_snippet("haut"),
        SnippetId::PlaceCentre => place_snippet("centre"),
        SnippetId::PlaceBas => place_snippet("bas"),
        SnippetId::PlaceGauche => place_snippet("gauche"),
        SnippetId::PlaceDroite => place_snippet("droite"),
        SnippetId::ChartBar => ("{{ch bar \"Titre\"}}\nÉtiquette,Valeur\n", 0),
        SnippetId::ChartPie => ("{{ch pie \"Titre\"}}\nÉtiquette,Valeur\n", 0),
        SnippetId::ChartLine => ("{{ch line \"Titre\"}}\nÉtiquette,Valeur\n", 0),
        SnippetId::ChartScatter => ("{{ch scatter \"Titre\"}}\nX,Y\n", 0),
        SnippetId::ChartBox => ("{{ch box \"Titre\"}}\nÉtiquette,Min,Q1,Médiane,Q3,Max\n", 0),
        SnippetId::BibleSimple => ("{{b Jean 3:16}}", 2),
        SnippetId::PersonneSimple => ("{{p cle}}", 2),
        SnippetId::PersonneComplete => ("{{p cle|complet}}", 2),
        SnippetId::GlossairePluriel => ("{{g cle pluriel}}", 2),
        SnippetId::GlossaireMajuscule => ("{{g cle majuscule}}", 2),
        SnippetId::GlossaireMajusculePluriel => ("{{g cle majuscule pluriel}}", 2),
        SnippetId::PersonneAlias => ("{{p cle|alias}}", 2),
        SnippetId::PersonneAuto => ("{{p cle|auto}}", 2),
        SnippetId::PersonneImage => ("{{p |image}}", "|image}}".len()),
        SnippetId::BibleLongue => ("{{b Jean 3:16|long}}", 2),
        SnippetId::BibleCourte => ("{{b Jean 3:16|court}}", 2),
        SnippetId::PlaceHautGauche => place_snippet("haut-gauche"),
        SnippetId::PlaceHautDroite => place_snippet("haut-droite"),
        SnippetId::PlaceBasGauche => place_snippet("bas-gauche"),
        SnippetId::PlaceBasDroite => place_snippet("bas-droite"),
        SnippetId::DateAujourdhui => ("{{d aujourd'hui}}", 2),
    };

    inserer_texte(state, texte, recul)
}

/// Un groupe placé vide, curseur sur la première ligne du contenu.
fn place_snippet(position: &str) -> (&'static str, usize) {
    let (texte, ouverture): (&'static str, &'static str) = match position {
        "haut" => ("{{place haut}}\n\n{{/place}}\n", "{{place haut}}\n"),
        "centre" => ("{{place centre}}\n\n{{/place}}\n", "{{place centre}}\n"),
        "bas" => ("{{place bas}}\n\n{{/place}}\n", "{{place bas}}\n"),
        "gauche" => ("{{place gauche}}\n\n{{/place}}\n", "{{place gauche}}\n"),
        "droite" => ("{{place droite}}\n\n{{/place}}\n", "{{place droite}}\n"),
        "haut-gauche" => (
            "{{place haut-gauche}}\n\n{{/place}}\n",
            "{{place haut-gauche}}\n",
        ),
        "haut-droite" => (
            "{{place haut-droite}}\n\n{{/place}}\n",
            "{{place haut-droite}}\n",
        ),
        "bas-gauche" => (
            "{{place bas-gauche}}\n\n{{/place}}\n",
            "{{place bas-gauche}}\n",
        ),
        "bas-droite" => (
            "{{place bas-droite}}\n\n{{/place}}\n",
            "{{place bas-droite}}\n",
        ),
        _ => ("{{place}}\n\n{{/place}}\n", "{{place}}\n"),
    };
    (texte, texte.len() - ouverture.len())
}

fn inserer_texte(state: &mut State, texte: &str, recul: usize) -> Task<Message> {
    state
        .editor
        .insert_avec_curseur(texte, recul)
        .map(Message::Editor)
}

/// Rend le clavier et le curseur à l'éditeur après une palette ou un
/// formulaire. `request_focus` seul ne suffit pas : le widget garde son
/// drapeau de focus interne, et le curseur restait invisible.
pub(crate) fn redonner_le_clavier(state: &mut State) -> Task<Message> {
    state.editor.editor.request_focus();
    state
        .editor
        .update(EditorMessage::CanvasFocusGained)
        .map(Message::Editor)
}

#[cfg(test)]
mod tests_de_la_palette {
    use super::*;

    #[test]
    fn les_declencheurs_reconnaissent_leurs_gestes() {
        assert_eq!(
            declencheur("Un texte ,,", 11, ModePalette::Balises),
            Some((9, 11)),
            "deux virgules après un blanc ouvrent les balises"
        );
        assert_eq!(
            declencheur("Un texte,,", 10, ModePalette::Balises),
            Some((8, 10)),
            "les deux virgules ouvrent aussi collées à un mot"
        );
        assert_eq!(
            declencheur("phrase ,,", 9, ModePalette::Balises),
            Some((7, 9)),
            "les virgules après un blanc ouvrent les balises"
        );
        assert_eq!(
            declencheur("phrase...", 9, ModePalette::Balises),
            None,
            "une ellipse ne déclenche rien"
        );
        assert_eq!(
            declencheur("/", 1, ModePalette::Systeme),
            None,
            "une barre seule attend le premier caractère de la commande"
        );
        assert_eq!(
            declencheur("/r", 2, ModePalette::Systeme),
            Some((0, 2)),
            "la barre et son premier caractère ouvrent les commandes"
        );
        assert_eq!(
            declencheur("et /r", 5, ModePalette::Systeme),
            Some((3, 5)),
            "la barre après un blanc ouvre les commandes"
        );
        assert_eq!(
            declencheur("et/ou", 5, ModePalette::Systeme),
            None,
            "une barre collée à un mot ne déclenche rien"
        );
        assert_eq!(
            declencheur("http://x", 8, ModePalette::Systeme),
            None,
            "une URL ne déclenche pas la palette"
        );
        assert_eq!(
            declencheur("et / r", 6, ModePalette::Systeme),
            None,
            "un blanc après la barre annule la commande"
        );
    }

    #[test]
    fn la_barre_garde_le_premier_mot_dans_la_requete() {
        let palette = Palette::depuis(ModePalette::Systeme, "/fig", 4);

        assert_eq!(palette.requete, "fig");
        assert_eq!(
            palette.remplacement,
            Some((0, 4)),
            "le déclencheur et son texte seront retirés ensemble"
        );
    }

    #[test]
    fn les_commandes_avec_un_raccourci_global_le_annoncent() {
        let attendu = [
            (CommandeId::Gras, "Ctrl+B"),
            (CommandeId::Italique, "Ctrl+I"),
            (CommandeId::Souligne, "Ctrl+U"),
            (CommandeId::Titre1, "Ctrl+1"),
            (CommandeId::Titre2, "Ctrl+2"),
            (CommandeId::Titre3, "Ctrl+3"),
            (CommandeId::Titre4, "Ctrl+4"),
            (CommandeId::Titre5, "Ctrl+5"),
            (CommandeId::Titre6, "Ctrl+6"),
            (CommandeId::TitreSuivant, "Ctrl+T"),
            (CommandeId::TitrePrecedent, "Ctrl+Maj+T"),
            (CommandeId::ListeIndenter, "Tab"),
            (CommandeId::ListeDesindenter, "Maj+Tab"),
            (CommandeId::SuiviApercu, "Ctrl+Maj+L"),
        ];
        for (id, raccourci) in attendu {
            let commande = COMMANDES
                .iter()
                .find(|commande| commande.id == id)
                .unwrap_or_else(|| panic!("la commande {id:?} manque au catalogue"));
            assert_eq!(
                commande.raccourci,
                Some(raccourci),
                "{id:?} doit afficher {raccourci} dans la palette"
            );
        }
    }

    #[test]
    fn un_decalage_dans_un_accent_n_ouvre_pas_la_palette() {
        // Le curseur peut désigner le milieu d'un caractère accentué ;
        // le déclencheur doit se replier sur la frontière, pas découper
        // la chaîne au milieu de l'accent.
        assert_eq!(
            declencheur("TEXTE NON SAUVÉ ", 15, ModePalette::Balises),
            None,
            "un décalage dans É ne panique pas et n'ouvre rien"
        );
        assert_eq!(
            declencheur("É ,,", 5, ModePalette::Balises),
            Some((3, 5)),
            "un déclencheur après un accent reste reconnu"
        );
    }

    #[test]
    fn une_balise_existante_se_recharge_dans_son_panneau() {
        let source = "Avant {{c red|un mot}} après";
        let balise = crate::langage::balise::balise_au(source, source.find("mot").unwrap())
            .expect("la balise est sous le clic");
        let dialogue = BaliseDialogue::depuis_balise(&balise).expect("formulaire");

        assert_eq!(dialogue.tag, TagId::Couleur);
        assert_eq!(dialogue.valeur("couleur"), "red");
        assert_eq!(dialogue.valeur("contenu"), "un mot");
        assert_eq!(dialogue.remplacement, Some(balise.plage));
        assert_eq!(dialogue.texte().unwrap(), "{{c red|un mot}}");
    }

    #[test]
    fn une_personne_existante_se_recharge_avec_sa_forme() {
        let source = "Avant {{p augustin|Augustin}} après";
        let balise = crate::langage::balise::balise_au(source, source.find("Augustin").unwrap())
            .expect("la balise est sous le clic");
        let dialogue = BaliseDialogue::depuis_balise(&balise).expect("formulaire");

        assert_eq!(dialogue.tag, TagId::Personne);
        assert_eq!(dialogue.valeur("cle"), "augustin");
        assert_eq!(dialogue.valeur("forme"), "Augustin");
        assert_eq!(dialogue.texte().unwrap(), "{{p augustin|Augustin}}");
        assert_eq!(dialogue.remplacement, Some(balise.plage));
    }

    #[test]
    fn le_catalogue_a_des_noms_et_des_icones() {
        assert!(COMMANDES.iter().all(|commande| !commande.titre.is_empty()));
        assert!(BALISES.iter().all(|balise| !balise.titre.is_empty()));
        assert!(SNIPPETS.iter().all(|snippet| !snippet.titre.is_empty()));
        assert!(
            BALISES.iter().any(|balise| balise.id == TagId::Meta),
            "la métadonnée a sa balise"
        );
    }

    #[test]
    fn les_options_prefabriquees_sont_dans_la_palette() {
        for id in [
            SnippetId::CalloutNote,
            SnippetId::CalloutImportant,
            SnippetId::CalloutAttention,
            SnippetId::CalloutAstuce,
            SnippetId::CalloutCitation,
            SnippetId::PlaceHaut,
            SnippetId::PlaceCentre,
            SnippetId::PlaceBas,
            SnippetId::PlaceHautGauche,
            SnippetId::PlaceBasDroite,
            SnippetId::ChartBar,
            SnippetId::ChartPie,
            SnippetId::ChartLine,
            SnippetId::ChartScatter,
            SnippetId::ChartBox,
            SnippetId::BibleSimple,
            SnippetId::BibleLongue,
            SnippetId::BibleCourte,
            SnippetId::PersonneSimple,
            SnippetId::PersonneAlias,
            SnippetId::PersonneImage,
            SnippetId::GlossairePluriel,
            SnippetId::GlossaireMajusculePluriel,
            SnippetId::DateAujourdhui,
            SnippetId::SautDePage,
        ] {
            assert!(
                SNIPPETS.iter().any(|snippet| snippet.id == id),
                "l'option {id:?} manque au catalogue"
            );
        }
    }

    #[test]
    fn le_catalogue_couvre_les_formats_les_imports_et_les_plugins() {
        for id in [
            CommandeId::Gras,
            CommandeId::Italique,
            CommandeId::Souligne,
            CommandeId::Barre,
            CommandeId::CouleurOrange,
            CommandeId::CouleurVert,
            CommandeId::CouleurDerniere,
            CommandeId::ImporterTw,
            CommandeId::ImporterTheme,
            CommandeId::ImporterNormeFichier,
            CommandeId::NouveauFichier,
            CommandeId::EditeurTheme,
            CommandeId::PluginBibliographie,
            CommandeId::PluginGlossaire,
            CommandeId::PluginPersonnes,
            CommandeId::PersonnesFenetre,
        ] {
            assert!(
                COMMANDES.iter().any(|commande| commande.id == id),
                "commande absente du catalogue : {id:?}"
            );
        }
    }

    #[test]
    fn une_balise_specialisee_s_ouvre_en_source_complete() {
        let source = "{{e type=note titre=\"Note\"|Le texte}}";
        let balise = crate::langage::balise::balise_au(source, 4).expect("balise");
        let dialogue = BaliseDialogue::depuis_balise(&balise).expect("formulaire");
        assert_eq!(dialogue.tag, TagId::Brut);
        assert_eq!(dialogue.texte().unwrap(), source);
        assert_eq!(dialogue.remplacement, Some(balise.plage));
    }

    #[test]
    fn un_titre_de_tableau_se_recharge_et_se_reecrit() {
        let source = "{{t \"Taux de réponse\"}}";
        let balise = crate::langage::balise::balise_au(source, 4).expect("balise");
        let dialogue = BaliseDialogue::depuis_balise(&balise).expect("formulaire");
        assert_eq!(dialogue.tag, TagId::Tableau);
        assert_eq!(dialogue.valeur("titre"), "Taux de réponse");
        assert_eq!(dialogue.texte().unwrap(), source);
    }

    #[test]
    fn le_formulaire_d_une_metadonnee_produit_sa_balise() {
        let dialogue = BaliseDialogue::depuis(TagId::Meta).expect("formulaire");
        assert_eq!(dialogue.texte().expect("texte"), "{{m auteur}}");
    }

    #[test]
    fn un_formulaire_incomplet_ne_produit_rien() {
        let mut dialogue = BaliseDialogue::depuis(TagId::Date).expect("formulaire");
        dialogue.champs[0].valeur.clear();
        assert!(dialogue.texte().is_err(), "une date vide est refusée");
    }

    #[test]
    fn le_formulaire_de_couleur_produit_une_balise_courte() {
        let mut dialogue = BaliseDialogue::depuis(TagId::Couleur).expect("formulaire");
        dialogue.champs[0].valeur = "#e74c3c".to_string();
        dialogue.champs[1].valeur = "important".to_string();
        assert_eq!(dialogue.texte().expect("texte"), "{{c #e74c3c|important}}");
    }

    #[test]
    fn seuls_les_plugins_branches_proposent_leurs_commandes() {
        let mut fonctionnalites = crate::mise_en_page::modele::Fonctionnalites::default();
        assert!(commande_active(&fonctionnalites, CommandeId::Citation));
        assert!(balise_active(&fonctionnalites, TagId::Bible));

        fonctionnalites.bibliographie = false;
        fonctionnalites.references_bibliques = false;
        fonctionnalites.glossaire = false;
        fonctionnalites.personnes = false;
        assert!(
            !commande_active(&fonctionnalites, CommandeId::Citation),
            "la citation bibliographique disparaît"
        );
        assert!(
            !commande_active(&fonctionnalites, CommandeId::GlossaireFenetre),
            "la fenêtre du glossaire disparaît"
        );
        assert!(
            !balise_active(&fonctionnalites, TagId::Bible),
            "la balise biblique disparaît"
        );
        assert!(
            !balise_active(&fonctionnalites, TagId::Glossaire),
            "la balise de glossaire disparaît"
        );
        assert!(
            !balise_active(&fonctionnalites, TagId::Personne),
            "la balise de personne disparaît"
        );
        assert!(
            !commande_active(&fonctionnalites, CommandeId::PersonnesFenetre),
            "la fenêtre des personnes disparaît"
        );
        assert!(
            balise_active(&fonctionnalites, TagId::Couleur),
            "les balises de base restent"
        );
    }
}
