//! La bibliothèque encadre une grille de panneaux internes, jamais de fenêtres OS.
use crate::app::espace::{Panneau, VueId};
use crate::app::state::{ModeVue, Splitter};
use crate::app::{Message, State};
use iced::widget::{container, mouse_area, pane_grid, responsive, row, rule};
use iced::{Element, Length};

pub fn view(state: &State) -> Element<'_, Message> {
    if state.layout.focus_mode {
        // Le focus maximise la vue active — pas seulement l'éditeur.
        // Ctrl+E bascule rendu/édition, même en focus.
        return match state.mode {
            ModeVue::Edition => super::editor::view(state),
            ModeVue::Rendu => {
                let pages = super::preview::pages_de_la_vue(&state.render);
                let (first, last) = state.render.visible.unwrap_or((
                    pages.first().copied().unwrap_or(0),
                    pages
                        .get(2)
                        .copied()
                        .or_else(|| pages.last().copied())
                        .unwrap_or(0),
                ));
                iced::widget::container(
                    iced::widget::sensor::Sensor::new(super::preview::vue(
                        state,
                        &state.render,
                        &state.editor,
                        None,
                    ))
                    .on_show(move |size| {
                        Message::ViewportChanged(
                            first,
                            last,
                            iced::Rectangle::new(iced::Point::ORIGIN, size),
                            None,
                        )
                    })
                    .on_resize(move |size| {
                        Message::ViewportChanged(
                            first,
                            last,
                            iced::Rectangle::new(iced::Point::ORIGIN, size),
                            None,
                        )
                    }),
                )
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .into()
            }
            ModeVue::Typst => {
                super::onglets::source_typst(state.resolved.palette, &state.typst_genere)
            }
        };
    }
    let grille = pane_grid::PaneGrid::new(&state.espace.grille, |pane, panneau, _| {
        pane_grid::Content::new(panneau_vue(state, pane, panneau))
    })
    // TOPBAR-10 : une fine ligne de séparation entre les fenêtres —
    // l'espacement du réseau la laisse voir (bug-report-10, 5.5).
    .spacing(1)
    .min_size(120)
    .on_click(Message::PanneauChoisir)
    .on_resize(8, Message::PanneauRedimensionner);
    let grille = iced::widget::container(grille).style(move |_| iced::widget::container::Style {
        background: Some(state.resolved.palette.border.into()),
        ..Default::default()
    });
    let mut ligne = row![].spacing(0);
    if state.layout.sidebar_visible {
        ligne = ligne.push(
            container(super::sidebar::view(state))
                .width(crate::app::state::LayoutState::clamp_sidebar_width(
                    state.layout.sidebar_width,
                ))
                .height(Length::Fill),
        );
        ligne = ligne.push(
            mouse_area(
                container(rule::vertical(1))
                    .width(crate::app::state::LayoutState::SPLITTER_WIDTH)
                    .height(Length::Fill),
            )
            .on_press(Message::SplitterPressed(Splitter::Sidebar))
            .interaction(iced::mouse::Interaction::ResizingHorizontally),
        );
    }
    ligne
        .push(grille)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn panneau_vue<'a>(
    state: &'a State,
    pane: pane_grid::Pane,
    panneau: &'a Panneau,
) -> Element<'a, Message> {
    let id = panneau.onglets.get(panneau.actif).copied();
    let palette = state.resolved.palette;
    // Les coordonnées locales viennent de la vraie géométrie iced. Le bord
    // cible a une épaisseur constante, quelle que soit la profondeur d'arbre.
    responsive(move |taille| {
        let bordure = state.espace.glisse.is_some();
        let cible_bord = state
            .espace
            .cible
            .filter(|(p, _)| *p == pane)
            .and_then(|(_, bord)| bord);
        let corps: iced::Element<'a, Message> =
            contenu_vue_panneau(state, panneau, id, pane == state.espace.focus);
        let corps: iced::Element<'a, Message> = match cible_bord {
            Some(bord) => {
                let bande =
                    container(iced::widget::Space::new()).style(move |_| container::Style {
                        background: Some(palette.accent.into()),
                        ..Default::default()
                    });
                match bord {
                    pane_grid::Edge::Left => iced::widget::row![
                        bande.width(Length::Fixed(4.0)).height(Length::Fill),
                        corps
                    ]
                    .into(),
                    pane_grid::Edge::Right => iced::widget::row![
                        corps,
                        bande.width(Length::Fixed(4.0)).height(Length::Fill)
                    ]
                    .into(),
                    pane_grid::Edge::Top => iced::widget::column![
                        bande.width(Length::Fill).height(Length::Fixed(4.0)),
                        corps
                    ]
                    .into(),
                    pane_grid::Edge::Bottom => iced::widget::column![
                        corps,
                        bande.width(Length::Fill).height(Length::Fixed(4.0))
                    ]
                    .into(),
                }
            }
            None => corps,
        };
        mouse_area(
            container(corps)
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| {
                    let mut s = container::Style::default();
                    // Le liseré de glissement reste utile — il montre la cible.
                    // Le liseré de focus, lui, est porté par la barre d'onglets.
                    s.border.width = if bordure { 1.0 } else { 0.0 };
                    s.border.color = palette.border;
                    s
                }),
        )
        .on_move(move |position| Message::OngletCible(pane, bord_du_panneau(position, taille)))
        .on_enter(Message::OngletCible(pane, None))
        .into()
    })
    .into()
}

fn contenu_vue_panneau<'a>(
    state: &'a State,
    panneau: &'a Panneau,
    id: Option<VueId>,
    focus: bool,
) -> Element<'a, Message> {
    let corps = match id {
        Some(id) => contenu_vue(state, id).map(move |m| message_vue(id, m)),
        None => accueil(state),
    };
    iced::widget::column![super::onglets::panneau(state, panneau, focus), corps]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// La page d'accueil d'un panneau vide : les gestes de base, à portée de clic.
fn accueil<'a>(state: &'a State) -> Element<'a, Message> {
    let palette = state.resolved.palette;

    let embleme = container(crate::ui::theme::icon(
        lucide_icons::iced::icon_book_open::<iced::Theme>(),
        26.0,
        palette.accent,
    ))
    .width(Length::Fixed(54.0))
    .height(Length::Fixed(54.0))
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .style(move |_| container::Style {
        background: Some(crate::ui::theme::teinte(palette.surface, palette.accent, 0.16).into()),
        border: iced::Border {
            color: iced::Color {
                a: 0.35,
                ..palette.accent
            },
            width: 1.0,
            radius: crate::ui::theme::jetons::RAYON.into(),
        },
        ..Default::default()
    });

    let carte_action = |titre: &'static str,
                        detail: &'static str,
                        icone: iced::widget::Text<'a, iced::Theme>,
                        raccourci: Option<&'static str>,
                        principal: bool,
                        msg: Message| {
        let couleur_texte = if principal {
            crate::ui::theme::lisible_sur(palette.accent)
        } else {
            palette.text
        };
        let couleur_detail = if principal {
            iced::Color {
                a: 0.85,
                ..couleur_texte
            }
        } else {
            palette.text_muted
        };
        let couleur_icone = if principal {
            couleur_texte
        } else {
            palette.accent
        };

        let mut contenu = iced::widget::row![
            crate::ui::theme::icon(icone, 18.0, couleur_icone),
            iced::widget::column![
                palette
                    .label_gras(titre)
                    .size(crate::ui::theme::jetons::CORPS)
                    .color(couleur_texte),
                palette
                    .label(detail)
                    .size(crate::ui::theme::jetons::DETAIL)
                    .color(couleur_detail),
            ]
            .spacing(2)
            .width(Length::Fill),
        ]
        .spacing(12)
        .align_y(iced::Alignment::Center);

        if let Some(touche) = raccourci {
            contenu = contenu.push(crate::ui::theme::touche_clavier(palette, touche));
        }

        iced::widget::button(contenu)
            .on_press(msg)
            .padding([12, 16])
            .width(Length::Fill)
            .style(move |_, statut| {
                if principal {
                    crate::ui::theme::bouton_principal(statut, palette)
                } else {
                    crate::ui::theme::bouton_secondaire(statut, palette)
                }
            })
    };

    let corps = iced::widget::column![
        embleme,
        iced::widget::Space::new().height(4.0),
        palette
            .label_gras("Prêt à écrire")
            .size(crate::ui::theme::jetons::HERO),
        palette
            .label("Choisissez un point de départ pour ouvrir un document dans ce panneau.")
            .size(crate::ui::theme::jetons::DETAIL)
            .color(palette.text_muted),
        iced::widget::Space::new().height(10.0),
        carte_action(
            "Créer un projet",
            "Démarrer un nouveau document ou partir d'un modèle",
            lucide_icons::iced::icon_file_plus::<iced::Theme>(),
            None,
            true,
            Message::ProjetCreer,
        ),
        carte_action(
            "Parcourir la bibliothèque",
            "Retrouver vos projets et leurs étagères",
            lucide_icons::iced::icon_library::<iced::Theme>(),
            None,
            false,
            Message::ProjetsVue,
        ),
        carte_action(
            "Ouvrir la palette de commandes",
            "Accéder à toutes les commandes, sources et ateliers",
            lucide_icons::iced::icon_command::<iced::Theme>(),
            Some("Ctrl+K"),
            false,
            Message::PaletteOuvrir(crate::app::palette::ModePalette::Systeme),
        ),
        iced::widget::Space::new().height(8.0),
        iced::widget::row![
            crate::ui::theme::touche_clavier(palette, "F1"),
            palette
                .label("Raccourcis")
                .size(crate::ui::theme::jetons::CHAPEAU)
                .color(palette.text_muted),
            iced::widget::Space::new().width(8.0),
            crate::ui::theme::touche_clavier(palette, "Ctrl+,"),
            palette
                .label("Paramètres")
                .size(crate::ui::theme::jetons::CHAPEAU)
                .color(palette.text_muted),
        ]
        .spacing(6)
        .align_y(iced::Alignment::Center),
    ]
    .spacing(10)
    .align_x(iced::Alignment::Center)
    .max_width(400.0);

    container(corps)
        .padding(24)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(move |_| container::Style {
            background: Some(palette.background.into()),
            ..Default::default()
        })
        .into()
}

pub(crate) fn bord_du_panneau(
    position: iced::Point,
    taille: iced::Size,
) -> Option<pane_grid::Edge> {
    // La zone de bord est mince (8px) : la barre d'onglets (32px) et le
    // corps du panneau servent de zone d'empilement — déposer sur un
    // onglet y ajoute un onglet, au lieu de scinder.
    let bord = 8.0_f32.min(taille.width / 4.0).min(taille.height / 4.0);
    if position.x < bord {
        Some(pane_grid::Edge::Left)
    } else if position.x > taille.width - bord {
        Some(pane_grid::Edge::Right)
    } else if position.y < bord {
        Some(pane_grid::Edge::Top)
    } else if position.y > taille.height - bord {
        Some(pane_grid::Edge::Bottom)
    } else {
        None
    }
}

fn message_vue(id: VueId, message: Message) -> Message {
    // Un saut vers un diagnostic doit toujours atteindre l'éditeur du document
    // actif (même s'il vient d'un panneau d'aperçu scindé).
    if matches!(&message, Message::GotoError(_, _)) {
        return message;
    }
    let fond = match &message {
        Message::ViewportChanged(..) | Message::RetourVue(..) | Message::RetourDocument(..) => true,
        Message::Editor(message) => !matches!(
            message,
            iced_code_editor::Message::MouseClick(..)
                | iced_code_editor::Message::DoubleClick(..)
                | iced_code_editor::Message::TripleClick(..)
                | iced_code_editor::Message::ContextMenuRequested(..)
                | iced_code_editor::Message::JumpClick(..)
        ),
        _ => false,
    };
    if fond {
        Message::RetourVue(id, Box::new(message))
    } else {
        Message::VersVue(id, Box::new(message))
    }
}

fn contenu_vue(state: &State, id: VueId) -> Element<'_, Message> {
    let active = id == state.espace.active;
    let (editor, render, mode, genere) = if active {
        (
            &state.editor,
            &state.render,
            state.mode,
            state.typst_genere.as_str(),
        )
    } else if let Some(vue) = state.espace.vues.get(&id) {
        (&vue.editor, &vue.render, vue.mode, vue.typst.as_str())
    } else {
        return iced::widget::Space::new().into();
    };
    match mode {
        ModeVue::Edition => super::editor::vue(state, editor, active),
        ModeVue::Rendu => {
            let pages = super::preview::pages_de_la_vue(render);
            let (first, last) = render.visible.unwrap_or((
                pages.first().copied().unwrap_or(0),
                pages
                    .get(2)
                    .copied()
                    .or_else(|| pages.last().copied())
                    .unwrap_or(0),
            ));
            iced::widget::sensor::Sensor::new(super::preview::vue(state, render, editor, Some(id)))
                .key(id)
                .on_show(move |size| {
                    Message::ViewportChanged(
                        first,
                        last,
                        iced::Rectangle::new(iced::Point::ORIGIN, size),
                        None,
                    )
                })
                .on_resize(move |size| {
                    Message::ViewportChanged(
                        first,
                        last,
                        iced::Rectangle::new(iced::Point::ORIGIN, size),
                        None,
                    )
                })
                .into()
        }
        ModeVue::Typst => super::onglets::source_typst(state.resolved.palette, genere),
    }
}
