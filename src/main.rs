mod app;
mod base;
mod design;
mod editor;
// L'architecture des extensions (bug-report-7, point 4) : le registre
// et son composeur générique ; le panneau `{{ch}` est le chemin complet.
#[allow(dead_code)]
mod extensions;
mod langage;
mod mise_en_page;
mod plugins;
mod project;
mod services;
mod theming;
mod typst;
mod ui;
mod zotero;

/// Allocateur global.
///
/// `mimalloc` rend au système la mémoire qu'on lui rend, au lieu de la garder
/// dans des arènes par fil. L'application alloue par gros blocs et par à-coups —
/// chaque page rasterisée pèse plusieurs mégaoctets, et chaque image en alloue
/// pour la vue — et l'allocateur de la glibc conserve ces blocs libérés, un
/// arène par fil de travail : la mémoire résidente enfle alors qu'aucune
/// structure ne retient rien.
#[global_allocator]
static ALLOCATEUR: mimalloc::MiMalloc = mimalloc::MiMalloc;

const ICONE_FENETRE_PNG: &[u8] = include_bytes!("../assets/typst-writer.png");

fn charger_icone_fenetre() -> Option<iced::window::Icon> {
    let image = image::load_from_memory(ICONE_FENETRE_PNG)
        .ok()?
        .into_rgba8();
    let (largeur, hauteur) = image.dimensions();
    iced::window::icon::from_rgba(image.into_raw(), largeur, hauteur).ok()
}

fn titre_fenetre(state: &app::State) -> String {
    let titre_projet = state.project.name.trim();
    let fichier = state
        .editor
        .path
        .as_ref()
        .and_then(|chemin| chemin.file_name())
        .and_then(|nom| nom.to_str())
        .unwrap_or("");

    let libelle = if fichier.is_empty() || fichier == "document.tw" {
        if titre_projet.is_empty() {
            "Sans titre".to_string()
        } else {
            titre_projet.to_string()
        }
    } else if titre_projet.is_empty() {
        fichier.to_string()
    } else {
        format!("{titre_projet} — {fichier}")
    };

    format!("{libelle} — Typst Writer")
}

fn main() -> iced::Result {
    // Le fichier avec lequel l'application est lancée — double-clic, « Ouvrir
    // avec… » : un `.tw` de projet, un `.typ`, un `.tw` à importer.
    let argument = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    let a_ouvrir = argument.as_ref().and_then(|chemin| {
        let valide = chemin
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| {
                extension.eq_ignore_ascii_case("tw") || extension.eq_ignore_ascii_case("typ")
            });
        valide.then(|| chemin.clone())
    });
    let argument_rejete = argument.filter(|_| a_ouvrir.is_none());

    iced::application(
        move || {
            let mut state = app::State::new();
            if let Some(ref chemin) = argument_rejete {
                state.note = Some(app::state::Note::erreur(format!(
                    "Format non pris en charge au lancement : {} (attendu : .tw ou .typ).",
                    chemin.display()
                )));
            }
            (state, app::startup(a_ouvrir.clone()))
        },
        app::update,
        ui::view,
    )
    // Le titre nomme le projet ouvert — jamais un nom technique interne par défaut.
    .title(titre_fenetre)
    .window(iced::window::Settings {
        // Une taille de départ qui montre l'éditeur, le panneau de travail et
        // l'aperçu côte à côte : la mesure de lecture fait 760 px, les panneaux
        // prennent le reste.
        size: iced::Size::new(1180.0, 780.0),
        // Sans minimum, la fenêtre pouvait être réduite à rien, et la
        // disposition n'a plus de sens dès que la mesure ne tient plus.
        min_size: Some(iced::Size::new(820.0, 540.0)),
        icon: charger_icone_fenetre(),
        // La fermeture attend que l'application ait sauvé ses documents.
        exit_on_close_request: false,
        ..Default::default()
    })
    // Police sans-serif unique pour tout ce qui n'en précise pas explicitement
    // (infobulles, menus déroulants, fragments de texte riche).
    .default_font(design::theme::police_interface_defaut())
    // Police Lucide embarquée : les icônes s'affichent sans dépendre des
    // polices installées sur le système.
    .font(lucide_icons::LUCIDE_FONT_BYTES)
    .subscription(app::subscription)
    .theme(theme)
    .centered()
    .run()
}

/// Thème à appliquer, recalculé à chaque rendu : il suit la préférence de
/// couleur du système tant que l'utilisateur n'a pas choisi clair ou sombre.
fn theme(state: &app::State) -> iced::Theme {
    // Le thème est déjà résolu au changement, jamais à chaque image : le
    // reconstruire ici ferait, soixante fois par seconde, un travail qui ne
    // change qu'au clic.
    state.resolved.iced.clone()
}
