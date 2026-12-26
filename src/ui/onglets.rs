//! Chaque onglet nomme une vue d'un document, jamais un projet déguisé.
//!
//! L'onglet actif se lit d'un coup d'œil : fond relié à la page, texte en pleine
//! couleur, repère d'accent. Les inactifs restent calmes et sans bordure jusqu'au
//! survol, pour laisser la lecture respirer.

use crate::app::espace::Panneau;
use crate::app::state::ModeVue;
use crate::app::{Message, State};
use crate::ui::theme::{self, Palette};
use iced::widget::{Space, button, column, container, mouse_area, row, scrollable, text, tooltip};
use iced::{Alignment, Element, Length, Padding, Theme};

/// La barre d'onglets d'un panneau.
pub fn panneau<'a>(state: &'a State, panneau: &'a Panneau, focus: bool) -> Element<'a, Message> {
    let palette = state.resolved.palette;
    let mut barre = row![].spacing(4).align_y(Alignment::Center);

    for (index, &id) in panneau.onglets.iter().enumerate() {
        let (projet, chemin, mode, render) = if id == state.espace.active {
            (
                &state.project,
                state.editor.path.as_deref(),
                state.mode,
                &state.render,
            )
        } else if let Some(vue) = state.espace.vues.get(&id) {
            (
                &vue.project,
                vue.editor.path.as_deref(),
                vue.mode,
                &vue.render,
            )
        } else {
            continue;
        };
        let fichier = chemin
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned());
        let nom = match fichier.as_deref() {
            Some("main.typ") => format!("{} · Code Typst", projet.name),
            Some("document.tw") | None => match mode {
                ModeVue::Rendu => format!("{} · Aperçu", projet.name),
                ModeVue::Typst => format!("{} · Typst", projet.name),
                ModeVue::Edition => projet.name.clone(),
            },
            Some(fichier) => format!("{} · {fichier}", projet.name),
        };
        let courant = index == panneau.actif;
        let actif = id == state.espace.active;
        let survole = state.survol_onglet == Some(id);

        let point_couleur = match mode {
            ModeVue::Edition => palette.accent,
            ModeVue::Rendu => match render.statut_live() {
                crate::app::state::StatutRenduLive::AJour => palette.success,
                crate::app::state::StatutRenduLive::EnAttenteCompilation
                | crate::app::state::StatutRenduLive::CompilationEnCours
                | crate::app::state::StatutRenduLive::RenduPagesEnCours => palette.warning,
                crate::app::state::StatutRenduLive::ErreurVersionPrecedente
                | crate::app::state::StatutRenduLive::ErreurSansApercu => palette.danger,
                crate::app::state::StatutRenduLive::Initialisation => palette.text_muted,
            },
            ModeVue::Typst => palette.warning,
        };
        let point = container(
            container(Space::new().width(7.0).height(7.0)).style(move |_| container::Style {
                background: Some(point_couleur.into()),
                border: iced::Border {
                    radius: theme::jetons::RAYON_PILULE.into(),
                    ..Default::default()
                },
                ..Default::default()
            }),
        )
        .padding(Padding::new(0.0).right(6.0));

        let etiquette = if actif {
            palette
                .label_gras(nom)
                .size(theme::jetons::CORPS)
                .color(palette.text)
        } else {
            palette
                .label(nom)
                .size(theme::jetons::CORPS)
                .color(if courant || survole {
                    palette.text
                } else {
                    palette.text_muted
                })
        };

        // La fermeture ne se montre qu'au survol ou sur l'onglet actif ; l'espace
        // reste réservé pour qu'aucun onglet ne saute en largeur.
        let fermer: Element<'a, Message> = if survole || actif {
            theme::infobulle(
                palette,
                button(theme::icon(
                    lucide_icons::iced::icon_x::<Theme>(),
                    11.0,
                    palette.text_muted,
                ))
                .on_press(Message::VueFermer(id))
                .padding([3, 4])
                .style(move |_, status| theme::bouton_discret(status, palette)),
                "Fermer l'onglet",
                tooltip::Position::Bottom,
            )
            .into()
        } else {
            Space::new().width(19.0).height(17.0).into()
        };

        let contenu = row![point, etiquette, Space::new().width(6.0), fermer]
            .spacing(0)
            .align_y(Alignment::Center);

        let fond = container(contenu)
            .padding(Padding {
                top: 6.0,
                right: 8.0,
                bottom: 6.0,
                left: 11.0,
            })
            .style(move |_: &Theme| {
                if actif {
                    container::Style {
                        background: Some(palette.background.into()),
                        border: iced::Border {
                            color: palette.border,
                            width: 1.0,
                            radius: iced::border::Radius {
                                top_left: theme::jetons::RAYON_CONTROLE,
                                top_right: theme::jetons::RAYON_CONTROLE,
                                bottom_right: 0.0,
                                bottom_left: 0.0,
                            },
                        },
                        ..Default::default()
                    }
                } else if courant {
                    container::Style {
                        background: Some(
                            theme::melange(palette.surface, palette.background, 0.5).into(),
                        ),
                        border: iced::Border {
                            color: iced::Color {
                                a: 0.65,
                                ..palette.border
                            },
                            width: 1.0,
                            radius: iced::border::Radius {
                                top_left: theme::jetons::RAYON_CONTROLE,
                                top_right: theme::jetons::RAYON_CONTROLE,
                                bottom_right: 0.0,
                                bottom_left: 0.0,
                            },
                        },
                        ..Default::default()
                    }
                } else {
                    container::Style {
                        background: survole.then(|| palette.surface_hover.into()),
                        border: iced::Border {
                            radius: iced::border::Radius {
                                top_left: theme::jetons::RAYON_CONTROLE,
                                top_right: theme::jetons::RAYON_CONTROLE,
                                bottom_right: 0.0,
                                bottom_left: 0.0,
                            },
                            ..Default::default()
                        },
                        ..Default::default()
                    }
                }
            });

        let onglet = mouse_area(fond)
            .on_press(Message::OngletPrendre(id))
            .on_enter(Message::SurvolOnglet(Some(id)))
            .on_exit(Message::SurvolOnglet(None))
            .interaction(iced::mouse::Interaction::Grab);

        barre = barre.push(onglet);
    }

    let plus = theme::infobulle(
        palette,
        button(theme::icon(
            lucide_icons::iced::icon_plus::<Theme>(),
            14.0,
            palette.text_muted,
        ))
        .on_press(Message::VueDupliquer)
        .padding([5, 7])
        .style(move |_, statut| theme::bouton_discret(statut, palette)),
        "Ouvrir une nouvelle vue du document",
        tooltip::Position::Bottom,
    );

    let bande = container(
        row![
            scrollable(barre)
                .direction(scrollable::Direction::Horizontal(
                    scrollable::Scrollbar::new().width(0).scroller_width(0),
                ))
                .width(Length::Fill),
            plus,
        ]
        .spacing(4)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .padding(Padding {
        top: 5.0,
        right: 8.0,
        bottom: 0.0,
        left: 8.0,
    })
    .width(Length::Fill)
    .style(move |_| container::Style {
        background: Some(palette.surface.into()),
        ..Default::default()
    });

    // Le liseré du panneau actif vit sous sa barre d'onglets : fin et net.
    let lisere: Element<'a, Message> = if focus {
        container(Space::new().height(2.0))
            .width(Length::Fill)
            .style(move |_: &Theme| container::Style {
                background: Some(palette.accent.into()),
                ..Default::default()
            })
            .into()
    } else {
        theme::separateur_horizontal(palette)
    };

    column![bande, lisere].into()
}

pub fn source_typst(palette: Palette, genere: &str) -> Element<'_, Message> {
    let entete = container(
        row![
            theme::icon(
                lucide_icons::iced::icon_code::<Theme>(),
                13.0,
                palette.warning,
            ),
            palette
                .label_gras("Typst généré")
                .size(theme::jetons::DETAIL)
                .color(palette.text),
            theme::pastille(palette, "Lecture seule", palette.text_muted),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([8, 14])
    .width(Length::Fill)
    .style(move |_| container::Style {
        background: Some(palette.surface.into()),
        ..Default::default()
    });

    column![
        entete,
        theme::separateur_horizontal(palette),
        scrollable(
            container(
                text(genere)
                    .size(theme::jetons::CORPS)
                    .font(iced::Font::MONOSPACE),
            )
            .padding(16)
            .width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
