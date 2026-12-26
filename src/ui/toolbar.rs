//! La barre supérieure : les domaines de l'application, séparés.
//!
//! Trois groupes, et un seul ordre : à gauche le projet et le document, au
//! centre les gestes d'écriture, à droite les outils du document et de
//! l'application. Les commandes qui ne se destinent pas au même domaine ne
//! partagent jamais un bouton — ni une icône.

use crate::app::atelier::{Atelier, Geste};
use crate::app::message::FormatAction;
use crate::app::{Message, State};
use crate::ui::theme::{self, Palette};
use iced::widget::{Space, button, column, container, row};
use iced::{Alignment, Element, Length, Theme};

/// Taille des icônes de la barre.
const ICON_SIZE: f32 = 17.0;

/// Espacement entre les boutons.
const SPACING: f32 = 3.0;

/// Côté d'un bouton-icône : carré, pour que la cible de clic soit généreuse
/// sans que l'icône elle-même prenne de la place.
const BUTTON: f32 = 30.0;

/// Largeur des menus déroulants : assez pour les libellés longs, assez
/// étroite pour ne pas devenir une bande à travers la fenêtre.
const MENU_WIDTH: f32 = 252.0;

/// Hauteur de la barre.
pub(crate) const BAR_HEIGHT: f32 = 42.0;

/// La barre d'outils : des icônes, pas des mots. Les trois menus nomment
/// leur domaine et restent des pastilles compactes ; leur contenu porte
/// toute la largeur réglée, pas la largeur de la fenêtre.
pub fn view(state: &State) -> Element<'_, Message> {
    let palette = state.resolved.palette;

    let mut bar = row![]
        .spacing(SPACING)
        .align_y(Alignment::Center)
        .width(Length::Fill);

    // -- Projet et document, à gauche -------------------------------------
    // La bibliothèque des projets précède le projet ouvert : c'est le chemin
    // naturel de qui arrive dans l'application.
    let largeur = state.window_size.width;
    if largeur >= 920.0 {
        let biblio_actif = state.projets_vue;
        let couleur = if biblio_actif {
            palette.accent
        } else {
            palette.text
        };
        let bouton_biblio = button(
            row![
                theme::icon(
                    lucide_icons::iced::icon_library::<Theme>(),
                    15.0,
                    if biblio_actif {
                        palette.accent
                    } else {
                        palette.text_muted
                    },
                ),
                palette
                    .label("Bibliothèque")
                    .size(theme::jetons::DETAIL)
                    .color(couleur),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .on_press(Message::ProjetsVue)
        .padding([5, 10])
        .style(move |_, statut| theme::bouton_pilule(statut, palette, biblio_actif));
        bar = bar.push(avec_indication(
            bouton_biblio.into(),
            palette,
            "Les projets et leurs étagères",
        ));
    } else {
        bar = bar.push(icon_button(
            lucide_icons::iced::icon_library::<Theme>(),
            "Les projets et leurs étagères",
            Message::ProjetsVue,
            palette,
            state.projets_vue,
        ));
    }

    if largeur >= 650.0 {
        bar = bar.push(projet_menu(palette));
    }
    bar = bar.push(menu_atelier(state, palette));

    if largeur >= 1040.0 {
        bar = bar.push(icon_button(
            lucide_icons::iced::icon_save::<Theme>(),
            "Enregistrer le document (Ctrl+S)",
            Message::SaveFile,
            palette,
            state.editor.is_modified(),
        ));
        bar = bar.push(icon_button(
            lucide_icons::iced::icon_undo::<Theme>(),
            "Annuler (Ctrl+Z)",
            Message::Editor(iced_code_editor::Message::Undo),
            palette,
            false,
        ));
        bar = bar.push(icon_button(
            lucide_icons::iced::icon_redo::<Theme>(),
            "Rétablir (Ctrl+Y)",
            Message::Editor(iced_code_editor::Message::Redo),
            palette,
            false,
        ));
    }

    if largeur >= 980.0 {
        let en_rendu = matches!(state.mode, crate::app::state::ModeVue::Rendu);
        let recherche_msg = if en_rendu {
            Message::RechercheApercuOuvrir
        } else {
            Message::RechercheOuvrir
        };
        bar = bar.push(icon_button(
            lucide_icons::iced::icon_search::<Theme>(),
            if en_rendu {
                "Rechercher dans le rendu (Ctrl+F)"
            } else {
                "Rechercher et remplacer (Ctrl+F / Ctrl+H)"
            },
            recherche_msg,
            palette,
            state.recherche.is_some() || state.render.recherche_apercu.visible,
        ));
    }

    if largeur >= 1280.0 {
        bar = bar.push(icon_button(
            lucide_icons::iced::icon_file_text::<Theme>(),
            "Document principal (Ctrl+N)",
            Message::NewFile,
            palette,
            false,
        ));

        // Une flèche de fichier, jamais une flèche de téléchargement : celle-ci
        // appartient aux thèmes, dans les paramètres.
        bar = bar.push(icon_button(
            lucide_icons::iced::icon_file_down::<Theme>(),
            "Exporter en PDF",
            Message::ExportPdf,
            palette,
            false,
        ));

        bar = bar.push(icon_button(
            lucide_icons::iced::icon_x::<Theme>(),
            "Fermer l'onglet actif (Ctrl+W)",
            Message::VueFermer(state.espace.active),
            palette,
            false,
        ));
    }
    bar = bar.push(spacer());

    // -- Écriture, au centre ----------------------------------------------
    let sur_rendu = matches!(state.mode, crate::app::state::ModeVue::Rendu);

    let edition = state.mode == crate::app::state::ModeVue::Edition;
    if largeur >= 765.0 {
        let mut actions = Vec::new();
        let mut action = |titre: &'static str, aide: &'static str, message| {
            let bouton = button(palette.label(titre).size(theme::jetons::DETAIL))
                .padding([6, 9])
                .on_press(message)
                .style(move |_, statut| button_style(statut, palette));
            actions.push(avec_indication(bouton.into(), palette, aide));
        };
        match state.atelier {
            Atelier::Recherche | Atelier::Redaction if edition && state.outils_insertion => {
                for (geste, titre) in [
                    (Geste::Citer, "Citer"),
                    (Geste::Bible, "Verset"),
                    (Geste::Note, "Note"),
                ] {
                    if geste.actif(state)
                        && (geste != Geste::Bible || state.atelier == Atelier::Recherche)
                    {
                        actions.push(bouton_geste(state, palette, geste, titre));
                    }
                }
            }
            Atelier::Relecture => {
                action(
                    "Chercher",
                    "Rechercher dans le texte (Ctrl+F)",
                    if sur_rendu {
                        Message::RechercheApercuOuvrir
                    } else {
                        Message::RechercheOuvrir
                    },
                );
                if edition {
                    action(
                        "Titre suivant",
                        "Aller au titre suivant (Ctrl+T)",
                        Message::TitreSuivant,
                    );
                }
            }
            Atelier::Organisation => {
                if edition {
                    action(
                        "Titre suivant",
                        "Aller au titre suivant (Ctrl+T)",
                        Message::TitreSuivant,
                    );
                }
            }
            Atelier::Publication => {
                action(
                    "Exporter en PDF",
                    "Exporter le document composé en PDF",
                    Message::ExportPdf,
                );
            }
            _ => {}
        }
        bar = bar.push(iced::widget::Row::with_children(actions).spacing(SPACING));
    }
    if sur_rendu && largeur >= 1010.0 {
        bar = bar.push(icon_button(
            lucide_icons::iced::icon_zoom_out::<Theme>(),
            "Réduire le zoom",
            Message::PreviewZoomStep(-1),
            palette,
            false,
        ));
        bar = bar.push(icon_button(
            lucide_icons::iced::icon_arrow_left_right::<Theme>(),
            "Ajuster à la largeur",
            Message::PreviewZoom(crate::app::state::PreviewZoomMode::FitWidth),
            palette,
            false,
        ));
        bar = bar.push(icon_button(
            lucide_icons::iced::icon_arrow_up_down::<Theme>(),
            "Ajuster à la hauteur",
            Message::PreviewZoom(crate::app::state::PreviewZoomMode::FitHeight),
            palette,
            false,
        ));
        bar = bar.push(icon_button(
            lucide_icons::iced::icon_zoom_in::<Theme>(),
            "Augmenter le zoom (Ctrl+=)",
            Message::PreviewZoomStep(1),
            palette,
            false,
        ));
        bar = bar.push(
            palette
                .label(crate::ui::preview::zoom_percent(state).unwrap_or_else(|| "—".to_string()))
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    } else if edition && state.editor.is_intermediate() {
        if state.outils_mise_en_page && largeur >= 980.0 {
            bar = bar.push(format_menu(palette));
        }

        if state
            .reglages
            .fonctionnalites
            .actif(crate::base::valeurs::CLE_REFERENCES_BIBLIQUES)
            && largeur >= 560.0
        {
            let ouvert = state.plugins.bible.navigateur.is_some();
            bar = bar.push(avec_indication(
                button(
                    row![
                        theme::icon(
                            lucide_icons::iced::icon_book_open_text::<Theme>(),
                            14.0,
                            if ouvert {
                                palette.accent
                            } else {
                                palette.text_muted
                            },
                        ),
                        palette
                            .label("Bible")
                            .size(theme::jetons::DETAIL)
                            .color(if ouvert { palette.accent } else { palette.text }),
                    ]
                    .spacing(5)
                    .align_y(Alignment::Center),
                )
                .padding([5, 8])
                .on_press(Message::BibleNavigateurOuvrir)
                .style(move |_, s| theme::bouton_pilule(s, palette, ouvert))
                .into(),
                palette,
                "Ouvrir le navigateur biblique".to_string(),
            ));
        }

        if state.outils_insertion && largeur >= 1220.0 {
            bar = bar.push(icon_button(
                lucide_icons::iced::icon_quote::<Theme>(),
                "Insérer une citation bibliographique (@)",
                Message::InsertCitation(String::new()),
                palette,
                state.composeur.is_some(),
            ));
            bar = bar.push(icon_button(
                lucide_icons::iced::icon_message_square_plus::<Theme>(),
                "Insérer une note de bas de page (Ctrl+Maj+N)",
                Message::NoteInserer,
                palette,
                state.note_dialogue.is_some(),
            ));
            bar = bar.push(icon_button(
                lucide_icons::iced::icon_image::<Theme>(),
                "Insérer une image",
                Message::ImageInserer,
                palette,
                false,
            ));
            bar = bar.push(icon_button(
                lucide_icons::iced::icon_table::<Theme>(),
                "Insérer un tableau",
                Message::TableauOuvrir,
                palette,
                state.tableau.is_some(),
            ));
        }

        if state.outils_insertion && largeur >= 650.0 {
            bar = bar.push(inserer_menu(state, palette));
        }
    }

    if largeur < 1280.0 {
        bar = bar.push(overflow_menu(state, palette, largeur));
    }

    bar = bar.push(spacer());

    // La vue est indépendante de l’atelier, y compris en publication.
    if largeur >= 480.0 {
        let en_rendu = !edition;
        let icone_mode = if edition {
            lucide_icons::iced::icon_book_open::<Theme>()
        } else {
            lucide_icons::iced::icon_pencil::<Theme>()
        };
        let bouton_mode = button(
            row![
                theme::icon(
                    icone_mode,
                    14.0,
                    if en_rendu {
                        palette.accent
                    } else {
                        palette.text_muted
                    },
                ),
                palette
                    .label(if edition { "Rendu" } else { "Écrire" })
                    .size(theme::jetons::DETAIL)
                    .color(if en_rendu {
                        palette.accent
                    } else {
                        palette.text
                    }),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([5, 10])
        .on_press(Geste::Rendu.message())
        .style(move |_, statut| theme::bouton_pilule(statut, palette, en_rendu));
        bar = bar.push(avec_indication(
            bouton_mode.into(),
            palette,
            format!(
                "{} · {}",
                Geste::Rendu.nom(),
                state.raccourcis.touche(Geste::Rendu)
            ),
        ));
    }
    // -- Document et application, à droite --------------------------------
    bar = bar.push(icon_button(
        lucide_icons::iced::icon_command::<Theme>(),
        "Commandes (Ctrl+K) · Balises (,,)",
        Message::PaletteOuvrir(crate::app::palette::ModePalette::Systeme),
        palette,
        state.palette.is_some(),
    ));

    if largeur >= 540.0 {
        bar = bar.push(icon_button(
            lucide_icons::iced::icon_sliders_horizontal::<Theme>(),
            "Normes & Plugins : mise en page, typographie, titres, bibliographie, bible, glossaire, graphiques, encadrés, personnes (Ctrl+P)",
            Message::MiseEnPageOuvrir,
            palette,
            state.mise_en_page.is_some(),
        ));

        bar = bar.push(separation(palette));
    }
    if !state.layout.focus_mode {
        bar = bar.push(icon_button(
            if state.layout.sidebar_visible {
                lucide_icons::iced::icon_panel_left_close::<Theme>()
            } else {
                lucide_icons::iced::icon_panel_left_open::<Theme>()
            },
            if state.layout.sidebar_visible {
                "Masquer le panneau de travail"
            } else {
                "Afficher le panneau de travail"
            },
            Message::ToggleSidebar,
            palette,
            state.layout.sidebar_visible,
        ));
    }

    if largeur >= 435.0 {
        bar = bar.push(icon_button(
            if state.layout.focus_mode {
                lucide_icons::iced::icon_minimize_2::<Theme>()
            } else {
                lucide_icons::iced::icon_maximize_2::<Theme>()
            },
            if state.layout.focus_mode {
                "Quitter le mode focus (F11)"
            } else {
                "Mode focus — le texte seul (F11)"
            },
            Message::ToggleFocusMode,
            palette,
            state.layout.focus_mode,
        ));
    }
    if largeur >= 1280.0 {
        bar = bar.push(icon_button(
            lucide_icons::iced::icon_columns_2::<Theme>(),
            "Scinder la vue à droite (Ctrl+Maj+D)",
            Message::Scinder(iced::widget::pane_grid::Edge::Right),
            palette,
            state.espace.grille.len() > 1,
        ));
    }
    if largeur >= 1280.0 {
        bar = bar.push(icon_button(
            lucide_icons::iced::icon_circle_help::<Theme>(),
            "Aide et raccourcis (F1)",
            Message::AideBasculer,
            palette,
            state.aide,
        ));
    }

    bar = bar.push(icon_button(
        lucide_icons::iced::icon_settings::<Theme>(),
        "Paramètres de l'application (Ctrl+,)",
        Message::ParametresOuvrir,
        palette,
        state.parametres_vue,
    ));

    column![
        container(bar)
            .width(Length::Fill)
            .height(Length::Fixed(BAR_HEIGHT - 1.0))
            .padding([0, 12])
            .center_y(BAR_HEIGHT - 1.0)
            .style(move |_| container::Style {
                background: Some(palette.surface.into()),
                ..Default::default()
            }),
        theme::separateur_horizontal(palette),
    ]
    .width(Length::Fill)
    .height(Length::Fixed(BAR_HEIGHT))
    .into()
}

fn menu_atelier(state: &State, palette: Palette) -> Element<'_, Message> {
    let items = Atelier::TOUS
        .into_iter()
        .map(|atelier| {
            let touche = state.raccourcis.touche(Geste::Bureau(atelier));
            let actif = state.atelier == atelier;
            iced_aw::menu::Item::new(
                button(
                    row![
                        palette
                            .label(atelier.nom())
                            .size(theme::jetons::CORPS)
                            .color(if actif { palette.accent } else { palette.text }),
                        Space::new().width(Length::Fill),
                        palette
                            .label(touche)
                            .size(theme::jetons::DETAIL)
                            .color(palette.text_muted),
                    ]
                    .align_y(Alignment::Center),
                )
                .on_press(Message::AtelierChoisir(atelier))
                .padding([9, 12])
                .width(Length::Fill)
                .style(move |_, status| menu_item_style(status, palette)),
            )
        })
        .collect();
    iced_aw::menu::MenuBar::new(vec![iced_aw::menu::Item::with_menu(
        menu_declencheur(
            palette,
            lucide_icons::iced::icon_layout::<Theme>(),
            state.atelier.nom(),
        ),
        iced_aw::menu::Menu::new(items).width(Length::Fixed(MENU_WIDTH)),
    )])
    .style(menu_bar_style(palette))
    .into()
}

/// Le menu du projet : les gestes de fichier et d'archive, sans les gestes
/// d'écriture qui ont leur propre menu.
fn projet_menu<'a>(palette: Palette) -> Element<'a, Message> {
    let items = vec![
        menu_item(palette, "Nouveau projet…", Message::ProjetCreer),
        menu_item(palette, "Enregistrer sous…", Message::SaveAs),
        menu_item(
            palette,
            "Définir comme modèle, ou l'en retirer",
            Message::ProjetModeleBascule,
        ),
        menu_item(
            palette,
            "Restaurer une version…",
            Message::RestaurationOuvrir,
        ),
        menu_item(palette, "Sauvegardes du projet", Message::OuvrirSauvegardes),
        menu_item(palette, "Corbeille…", Message::CorbeilleOuvrir),
        menu_item(palette, "Exporter en .tw unique…", Message::ProjetExportTw),
        menu_item(palette, "Importer un .tw unique…", Message::ProjetImportTw),
        menu_item(palette, "Ouvrir / Importer un document…", Message::OpenFile),
        menu_item(
            palette,
            "Exporter le projet (archive)…",
            Message::ProjetExportPortable,
        ),
        menu_item(
            palette,
            "Importer une sauvegarde…",
            Message::ProjetImportSauvegarde,
        ),
        menu_item(palette, "Exporter en Markdown…", Message::ExportMarkdown),
        menu_item(
            palette,
            "Exporter en Markdown standard…",
            Message::ExportMarkdownStandard,
        ),
        menu_item(palette, "Exporter en DOCX…", Message::ExportDocx),
    ];

    iced_aw::menu::MenuBar::new(vec![iced_aw::menu::Item::with_menu(
        menu_declencheur(
            palette,
            lucide_icons::iced::icon_folder::<Theme>(),
            "Projet",
        ),
        iced_aw::menu::Menu::new(items).width(Length::Fixed(MENU_WIDTH)),
    )])
    .style(menu_bar_style(palette))
    .into()
}

/// Un déclencheur de menu de la barre : une petite surface, une icône et un
/// libellé court, plutôt qu'un simple mot posé à plat.
fn menu_declencheur<'a>(
    palette: Palette,
    icone: iced::widget::Text<'a, Theme>,
    titre: &'a str,
) -> Element<'a, Message> {
    container(
        row![
            theme::icon(icone, 14.0, palette.text_muted),
            palette.label(titre).size(theme::jetons::DETAIL),
            theme::icon(
                lucide_icons::iced::icon_chevron_down::<Theme>(),
                10.0,
                palette.text_muted
            ),
        ]
        .spacing(4)
        .align_y(Alignment::Center),
    )
    .padding([5, 8])
    .style(move |_| container::Style {
        background: Some(palette.surface_hover.into()),
        border: iced::Border {
            color: palette.border,
            width: 1.0,
            radius: theme::jetons::RAYON_CONTROLE.into(),
        },
        ..Default::default()
    })
    .into()
}

/// Le style des menus de la barre.
///
/// Le style par défaut d'`iced_aw` peint la racine active avec la couleur
/// primaire du thème : elle devenait une grande plaque d'accent sous le
/// bouton. La barre reste transparente et seule la carte du menu porte une
/// surface, avec la bordure des panneaux de l'application.
fn menu_bar_style(
    palette: Palette,
) -> impl Fn(&Theme, iced_aw::style::Status) -> iced_aw::style::menu_bar::Style {
    move |_, _| iced_aw::style::menu_bar::Style {
        bar_background: iced::Color::TRANSPARENT.into(),
        bar_border: iced::Border::default(),
        bar_shadow: iced::Shadow::default(),
        menu_background: palette.surface.into(),
        menu_border: iced::Border {
            color: palette.border,
            width: 1.0,
            radius: theme::jetons::RAYON_CONTROLE.into(),
        },
        menu_shadow: theme::ombre_carte(),
        path: palette.surface_hover.into(),
        path_border: iced::Border {
            color: palette.border,
            width: 1.0,
            radius: theme::jetons::RAYON_PETIT.into(),
        },
    }
}

/// Le menu des gestes de contenu.
///
/// Il est le seul endroit où les insertions se rangent : une icône par outil
/// faisait de la barre une planche de pictogrammes, et la même icône servait
/// à deux gestes différents.
fn inserer_menu<'a>(state: &State, palette: Palette) -> Element<'a, Message> {
    let mut items = Vec::new();

    // Les insertions de texte : elles restent accessibles même quand les
    // boutons de mise en page sont masqués.
    let entree = |geste: Geste| {
        let libelle = if geste == Geste::Insecable {
            geste.nom().to_owned()
        } else {
            format!("{}…", geste.nom())
        };
        let ligne = row![
            palette
                .label(libelle)
                .size(theme::jetons::DETAIL)
                .width(Length::Fill),
            palette
                .label(state.raccourcis.touche(geste))
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        ]
        .spacing(10)
        .align_y(Alignment::Center);
        iced_aw::menu::Item::new(
            button(ligne)
                .padding([5, 10])
                .width(Length::Fill)
                .on_press(geste.message())
                .style(move |_, statut| menu_item_style(statut, palette)),
        )
    };
    items.push(entree(Geste::Note));
    if Geste::Citer.actif(state) {
        items.push(entree(Geste::Citer));
    }
    items.push(menu_item(
        palette,
        "Bloc Typst brut",
        Message::Format(crate::app::message::FormatAction::BlocTypst),
    ));

    items.push(menu_item(palette, "Sommaire", Message::SommaireInserer));
    if state
        .reglages
        .fonctionnalites
        .actif(crate::base::valeurs::CLE_BIBLIOGRAPHIE)
    {
        items.push(menu_item(
            palette,
            "Section bibliographie",
            Message::BibliographieSectionInserer,
        ));
    }
    if state
        .reglages
        .fonctionnalites
        .actif(crate::base::valeurs::CLE_GLOSSAIRE)
    {
        items.push(menu_item(
            palette,
            "Section glossaire",
            Message::GlossaireSectionInserer,
        ));
    }
    if state
        .reglages
        .fonctionnalites
        .actif(crate::base::valeurs::CLE_REFERENCES_BIBLIQUES)
    {
        items.push(entree(Geste::Bible));
        items.push(menu_item(
            palette,
            "Index des citations bibliques",
            Message::BibleIndexInserer,
        ));
    }
    if state
        .reglages
        .fonctionnalites
        .actif(crate::base::valeurs::CLE_GLOSSAIRE)
    {
        items.push(menu_item(
            palette,
            "Consulter le glossaire",
            Message::GlossaireFenetreOuvrir,
        ));
    }
    if state
        .reglages
        .fonctionnalites
        .actif(crate::base::valeurs::CLE_PERSONNES)
    {
        items.push(menu_item(
            palette,
            "Personne citée…",
            Message::PersonnePanneauOuvrir,
        ));
        items.push(menu_item(
            palette,
            "Registre des personnes…",
            Message::PersonnesFenetreOuvrir,
        ));
        items.push(menu_item(
            palette,
            "Index des personnes",
            Message::PersonnesIndexInserer,
        ));
    }

    items.push(menu_item(palette, "Image…", Message::ImageInserer));
    items.push(entree(Geste::Tableau));
    items.push(entree(Geste::Insecable));
    items.push(menu_item(
        palette,
        "Aligner les tableaux",
        Message::BeautifierTableaux,
    ));
    if state.reglages.fonctionnalites.graphiques {
        items.push(menu_item(palette, "Graphique…", Message::ChartOuvrir));
    }
    if state.reglages.fonctionnalites.callouts {
        items.push(menu_item(palette, "Encadré…", Message::CalloutOuvrir));
    }

    iced_aw::menu::MenuBar::new(vec![iced_aw::menu::Item::with_menu(
        menu_declencheur(palette, lucide_icons::iced::icon_plus::<Theme>(), "Insérer"),
        iced_aw::menu::Menu::new(items).width(Length::Fixed(MENU_WIDTH)),
    )])
    .style(menu_bar_style(palette))
    .into()
}

fn menu_item<'a>(
    palette: Palette,
    label: impl Into<String>,
    message: Message,
) -> iced_aw::menu::Item<'a, Message, Theme, iced::Renderer> {
    iced_aw::menu::Item::new(
        button(palette.label(label.into()).size(theme::jetons::DETAIL))
            .on_press(message)
            .padding([5, 10])
            .width(Length::Fill)
            .style(move |_, status| menu_item_style(status, palette)),
    )
}

fn menu_item_raccourci<'a>(
    palette: Palette,
    label: impl Into<String>,
    raccourci: &'static str,
    message: Message,
) -> iced_aw::menu::Item<'a, Message, Theme, iced::Renderer> {
    iced_aw::menu::Item::new(
        button(
            row![
                palette.label(label.into()).size(theme::jetons::DETAIL),
                Space::new().width(Length::Fill),
                theme::touche_clavier(palette, raccourci),
            ]
            .align_y(Alignment::Center),
        )
        .on_press(message)
        .padding([5, 10])
        .width(Length::Fill)
        .style(move |_, status| menu_item_style(status, palette)),
    )
}

/// Une ligne de menu : neutre au repos, une surface douce au survol.
///
/// Le style de bouton par défaut d'iced prenait la couleur primaire du
/// thème au survol : les choix paraissaient tous « actifs » et formaient
/// une grande plaque d'accent dans le menu.
fn menu_item_style(status: button::Status, palette: Palette) -> button::Style {
    button::Style {
        background: match status {
            button::Status::Hovered => Some(palette.surface_hover.into()),
            button::Status::Pressed => Some(palette.surface_active.into()),
            _ => None,
        },
        text_color: palette.text,
        border: iced::Border {
            radius: theme::jetons::RAYON_PETIT.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Un bouton-icône, sans bordure et sans fond au repos.
///
/// `active` ne signale pas une action mais un état : panneau ouvert,
/// document modifié.
fn icon_button<'a>(
    glyph: iced::widget::Text<'a, Theme>,
    tooltip: &'static str,
    message: Message,
    palette: Palette,
    active: bool,
) -> Element<'a, Message> {
    let color = if active {
        palette.accent
    } else {
        palette.text_muted
    };

    let button = button(theme::icon(glyph, ICON_SIZE, color))
        .on_press(message)
        .padding([6, 7])
        .width(Length::Fixed(BUTTON))
        .height(Length::Fixed(BUTTON))
        .style(move |_, status| {
            if active {
                theme::bouton_pilule(status, palette, true)
            } else {
                button_style(status, palette)
            }
        });

    avec_indication(button.into(), palette, tooltip)
}

fn bouton_geste<'a>(
    state: &State,
    palette: Palette,
    geste: Geste,
    titre: &'static str,
) -> Element<'a, Message> {
    let bouton = button(palette.label(titre).size(theme::jetons::DETAIL))
        .padding([6, 9])
        .on_press(geste.message())
        .style(move |_, statut| button_style(statut, palette));
    avec_indication(
        bouton.into(),
        palette,
        format!("{} · {}", geste.nom(), state.raccourcis.touche(geste)),
    )
}

fn avec_indication<'a>(
    bouton: Element<'a, Message>,
    palette: Palette,
    texte: impl Into<String>,
) -> Element<'a, Message> {
    theme::infobulle(
        palette,
        bouton,
        texte.into(),
        iced::widget::tooltip::Position::Bottom,
    )
    .into()
}

fn overflow_menu<'a>(state: &State, palette: Palette, largeur: f32) -> Element<'a, Message> {
    let mut items = Vec::new();
    if largeur < 1040.0 {
        items.push(menu_item_raccourci(
            palette,
            "Enregistrer",
            "Ctrl+S",
            Message::SaveFile,
        ));
        items.push(menu_item_raccourci(
            palette,
            "Annuler",
            "Ctrl+Z",
            Message::Editor(iced_code_editor::Message::Undo),
        ));
        items.push(menu_item_raccourci(
            palette,
            "Rétablir",
            "Ctrl+Y",
            Message::Editor(iced_code_editor::Message::Redo),
        ));
    }
    if largeur < 980.0 {
        let msg = if matches!(state.mode, crate::app::state::ModeVue::Rendu) {
            Message::RechercheApercuOuvrir
        } else {
            Message::RechercheOuvrir
        };
        items.push(menu_item_raccourci(palette, "Rechercher…", "Ctrl+F", msg));
    }
    if largeur < 1280.0 {
        items.push(menu_item_raccourci(
            palette,
            "Document principal",
            "Ctrl+N",
            Message::NewFile,
        ));
        items.push(menu_item(palette, "Exporter en PDF…", Message::ExportPdf));
        items.push(menu_item(palette, "Exporter en DOCX…", Message::ExportDocx));
        items.push(menu_item_raccourci(
            palette,
            "Fermer l'onglet actif",
            "Ctrl+W",
            Message::VueFermer(state.espace.active),
        ));
    }
    if largeur < 1280.0 {
        items.push(menu_item_raccourci(
            palette,
            "Scinder la vue à droite",
            "Ctrl+Maj+D",
            Message::Scinder(iced::widget::pane_grid::Edge::Right),
        ));
    }
    if largeur < 1280.0 {
        items.push(menu_item_raccourci(
            palette,
            "Aide et raccourcis",
            "F1",
            Message::AideBasculer,
        ));
    }
    if largeur < 980.0
        && state.outils_mise_en_page
        && state.mode == crate::app::state::ModeVue::Edition
        && state.editor.is_intermediate()
    {
        items.push(menu_item_raccourci(
            palette,
            "Gras",
            "Ctrl+B",
            Message::Format(FormatAction::Gras),
        ));
        items.push(menu_item_raccourci(
            palette,
            "Italique",
            "Ctrl+I",
            Message::Format(FormatAction::Italique),
        ));
        items.push(menu_item_raccourci(
            palette,
            "Souligné",
            "Ctrl+U",
            Message::Format(FormatAction::Souligne),
        ));
        items.push(menu_item(
            palette,
            "Note de bas de page",
            Message::NoteInserer,
        ));
        items.push(menu_item(palette, "Image…", Message::ImageInserer));
        items.push(menu_item(palette, "Tableau…", Message::TableauOuvrir));
    }
    if (980.0..1220.0).contains(&largeur)
        && state.outils_insertion
        && state.mode == crate::app::state::ModeVue::Edition
        && state.editor.is_intermediate()
    {
        items.push(menu_item_raccourci(
            palette,
            "Citation bibliographique",
            "Ctrl+Maj+J",
            Message::InsertCitation(String::new()),
        ));
        items.push(menu_item(
            palette,
            "Note de bas de page",
            Message::NoteInserer,
        ));
        items.push(menu_item(palette, "Image…", Message::ImageInserer));
        items.push(menu_item(palette, "Tableau…", Message::TableauOuvrir));
    }
    if largeur < 650.0 {
        items.push(menu_item(palette, "Nouveau projet…", Message::ProjetCreer));
    }
    if largeur < 540.0 {
        items.push(menu_item_raccourci(
            palette,
            "Normes & Plugins…",
            "Ctrl+P",
            Message::MiseEnPageOuvrir,
        ));
    }
    if largeur < 480.0 {
        items.push(menu_item_raccourci(
            palette,
            if state.mode == crate::app::state::ModeVue::Edition {
                "Basculer vers Rendu"
            } else {
                "Basculer vers Écrire"
            },
            state.raccourcis.touche(Geste::Rendu),
            Geste::Rendu.message(),
        ));
    }
    if largeur < 435.0 {
        items.push(menu_item_raccourci(
            palette,
            "Mode focus",
            "F11",
            Message::ToggleFocusMode,
        ));
    }

    avec_indication(
        iced_aw::menu::MenuBar::new(vec![iced_aw::menu::Item::with_menu(
            container(theme::icon(
                lucide_icons::iced::icon_ellipsis::<Theme>(),
                15.0,
                palette.text_muted,
            ))
            .padding([6, 8])
            .style(move |_| container::Style {
                background: Some(palette.surface.into()),
                border: iced::Border {
                    color: palette.border,
                    width: 1.0,
                    radius: theme::jetons::RAYON_PETIT.into(),
                },
                ..Default::default()
            }),
            iced_aw::menu::Menu::new(items).width(Length::Fixed(MENU_WIDTH)),
        )])
        .style(menu_bar_style(palette))
        .into(),
        palette,
        "Plus d'actions",
    )
}

/// Largeur du menu de mise en forme : assez pour les libellés de titres,
/// sans qu'il devienne une bande.
const FORMAT_MENU_WIDTH: f32 = 300.0;

/// Le menu de mise en forme, toujours accessible pendant l'édition `.tw`.
fn format_menu(palette: Palette) -> Element<'static, Message> {
    let mut choix = vec![
        menu_item_raccourci(
            palette,
            "Gras",
            "Ctrl+B",
            Message::Format(FormatAction::Gras),
        ),
        menu_item_raccourci(
            palette,
            "Italique",
            "Ctrl+I",
            Message::Format(FormatAction::Italique),
        ),
        menu_item_raccourci(
            palette,
            "Souligné",
            "Ctrl+U",
            Message::Format(FormatAction::Souligne),
        ),
        menu_item(palette, "Barré", Message::Format(FormatAction::Barre)),
        menu_item(
            palette,
            "Gras et italique",
            Message::Format(FormatAction::GrasItalique),
        ),
        menu_item(
            palette,
            "Code en ligne",
            Message::Format(FormatAction::Code),
        ),
        menu_item(
            palette,
            "Formule en ligne",
            Message::Format(FormatAction::Formule),
        ),
        menu_item(palette, "Dernière couleur", Message::FormatDerniereCouleur),
        menu_item(
            palette,
            "Choisir une couleur…",
            Message::PickerCouleurOuvrir,
        ),
    ];

    for niveau in 1..=6u8 {
        let raccourci = match niveau {
            1 => "Ctrl+1",
            2 => "Ctrl+2",
            3 => "Ctrl+3",
            4 => "Ctrl+4",
            5 => "Ctrl+5",
            _ => "Ctrl+6",
        };
        choix.push(menu_item_raccourci(
            palette,
            format!("Titre {niveau}"),
            raccourci,
            Message::Format(FormatAction::Titre(niveau)),
        ));
    }

    choix.push(menu_item(
        palette,
        "Liste à puces",
        Message::Format(FormatAction::ListePuce),
    ));
    choix.push(menu_item(
        palette,
        "Liste numérotée",
        Message::Format(FormatAction::ListeNumero),
    ));
    choix.push(menu_item(
        palette,
        "Citation de bloc",
        Message::Format(FormatAction::CitationBloc),
    ));

    iced_aw::menu::MenuBar::new(vec![iced_aw::menu::Item::with_menu(
        menu_declencheur(
            palette,
            lucide_icons::iced::icon_type::<Theme>(),
            "Mise en forme",
        ),
        iced_aw::menu::Menu::new(choix).width(Length::Fixed(FORMAT_MENU_WIDTH)),
    )])
    .style(menu_bar_style(palette))
    .into()
}

/// Bouton-icône : invisible au repos, un fond doux au survol.
fn button_style(status: button::Status, palette: Palette) -> button::Style {
    let background = match status {
        button::Status::Active => None,
        button::Status::Hovered => Some(palette.surface_hover),
        button::Status::Pressed => Some(palette.surface_active),
        button::Status::Disabled => None,
    };

    button::Style {
        background: background.map(Into::into),
        text_color: palette.text_muted,
        border: iced::Border {
            radius: theme::jetons::RAYON_PETIT.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Un filet entre deux clusters : les sépare sans les couper.
fn separation(palette: Palette) -> Element<'static, Message> {
    iced::widget::container(iced::widget::Space::new())
        .width(Length::Fixed(1.0))
        .height(Length::Fixed(18.0))
        .style(move |_| container::Style {
            background: Some(palette.border.into()),
            ..Default::default()
        })
        .into()
}

/// Espacement élastique : pousse ce qui suit vers la droite.
fn spacer() -> Space {
    Space::new().width(Length::Fill).height(Length::Shrink)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le menu ne doit jamais prendre la couleur d'accent comme fond : elle
    /// transformait les déclencheurs en grandes plaques colorées.
    #[test]
    fn le_fond_du_menu_n_est_pas_l_accent() {
        let palette = Palette::from_theme(&iced::Theme::Dark);
        let style = menu_bar_style(palette)(&iced::Theme::Dark, iced_aw::style::Status::Active);

        assert_ne!(
            style.path,
            iced::Background::from(palette.accent),
            "le chemin actif reste une surface neutre"
        );
        assert_eq!(
            style.path,
            iced::Background::from(palette.surface_hover),
            "le chemin actif suit la surface de survol"
        );
        assert_eq!(
            style.bar_background,
            iced::Background::from(iced::Color::TRANSPARENT),
            "la barre elle-même ne peint rien"
        );
    }

    /// Les lignes du menu ne prennent pas l'accent au survol : elles restent
    /// une surface neutre, sinon le menu paraît entièrement sélectionné.
    #[test]
    fn une_ligne_de_menu_ne_prend_pas_l_accent() {
        let palette = Palette::from_theme(&iced::Theme::Dark);
        let style = menu_item_style(button::Status::Hovered, palette);

        assert_eq!(
            style.background,
            Some(palette.surface_hover.into()),
            "la ligne survolée reste une surface"
        );
        assert_ne!(
            style.background,
            Some(palette.accent.into()),
            "l'accent ne doit pas peindre une ligne de menu"
        );
    }
}
