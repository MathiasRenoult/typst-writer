//! La confirmation d'un geste qui défait quelque chose.
//!
//! Une question, deux réponses, et `Échap` qui est une réponse — le
//! geste part ou s'efface, jamais entre les deux.

use crate::app::Message;
use crate::ui::theme;
use iced::widget::{Space, button, column, container, row};
use iced::{Alignment, Element, Length, Theme};

/// La fenêtre, quand un geste attend son mot.
pub fn view(state: &crate::app::State) -> Element<'_, Message> {
    let Some(confirmation) = state.confirmation.as_ref() else {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    };

    let palette = state.resolved.palette;
    let q = confirmation.question.to_lowercase();
    let destructif = q.contains("supprimer")
        || q.contains("corbeille")
        || q.contains("écraser")
        || q.contains("retirer")
        || q.contains("vider");

    let accent_icone = if destructif {
        palette.danger
    } else {
        palette.warning
    };

    let badge = container(theme::icon(
        if destructif {
            lucide_icons::iced::icon_trash_2::<Theme>()
        } else {
            lucide_icons::iced::icon_sliders_horizontal::<Theme>()
        },
        18.0,
        accent_icone,
    ))
    .width(Length::Fixed(36.0))
    .height(Length::Fixed(36.0))
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .style(move |_| container::Style {
        background: Some(theme::teinte(palette.surface, accent_icone, 0.16).into()),
        border: iced::Border {
            color: iced::Color {
                a: 0.35,
                ..accent_icone
            },
            width: 1.0,
            radius: theme::jetons::RAYON_CONTROLE.into(),
        },
        ..Default::default()
    });

    let couleur_confirmer = if destructif {
        theme::lisible_sur(palette.danger)
    } else {
        theme::lisible_sur(palette.accent)
    };

    let corps = column![
        row![
            badge,
            column![
                palette
                    .label_gras("Confirmation")
                    .size(theme::jetons::TITRE),
                palette
                    .label(&confirmation.question)
                    .size(theme::jetons::CORPS)
                    .color(palette.text_muted),
            ]
            .spacing(4)
            .width(Length::Fill),
        ]
        .spacing(12)
        .align_y(Alignment::Start),
        theme::separateur_horizontal(palette),
        row![
            theme::touche_clavier(palette, "Échap"),
            Space::new().width(Length::Fill),
            theme::action_secondaire(palette, "Annuler", Message::ConfirmationAnnuler),
            button(
                palette
                    .label_gras("Confirmer")
                    .size(theme::jetons::CORPS)
                    .color(couleur_confirmer),
            )
            .on_press(Message::ConfirmationConfirmer)
            .padding(theme::jetons::PAD_BOUTON)
            .style(move |_, s| {
                if destructif {
                    theme::bouton_danger_plein(s, palette)
                } else {
                    theme::bouton_principal(s, palette)
                }
            }),
        ]
        .spacing(theme::jetons::PAS)
        .align_y(Alignment::Center),
    ]
    .spacing(14);

    let fenetre = container(corps)
        .padding(theme::jetons::PAD_DIALOGUE)
        .width(Length::Fill)
        .max_width(460.0)
        .style(theme::panneau(palette));

    crate::ui::voile(
        container(fenetre)
            .padding(20)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
}
