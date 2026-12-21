//! La fenêtre du glossaire : la liste des termes, et les gestes qui
//! les conduisent — consulter, ajouter, modifier, supprimer, et
//! insérer au curseur (bug-report-10, 5.3).
//!
//! Elle remplace la liste déroulante de la barre : un terme se
//! cherche, se lit, se corrige — la barre garde un seul geste,
//! ouvrir la fenêtre.

use crate::app::Message;
use crate::app::state::State;
use crate::ui::theme;
use iced::widget::{Space, button, column, container, row};
use iced::{Element, Length};

/// La largeur de la fenêtre.
const LARGEUR: f32 = 420.0;

/// La couche : la fenêtre quand elle est ouverte, rien sinon.
pub fn view(state: &State) -> Element<'_, Message> {
    if !state.plugins.glossaire.fenetre {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    }

    let palette = state.resolved.palette;
    let filtre = state.plugins.glossaire.filtre.trim().to_lowercase();

    let mut liste = column![].spacing(4);

    let mut trouve = false;
    for entree in &state.plugins.glossaire.entrees {
        let cherche = filtre.is_empty()
            || entree.key.to_lowercase().contains(&filtre)
            || entree
                .short
                .as_deref()
                .is_some_and(|forme| forme.to_lowercase().contains(&filtre))
            || entree
                .long
                .as_deref()
                .is_some_and(|forme| forme.to_lowercase().contains(&filtre));

        if !cherche {
            continue;
        }
        trouve = true;

        let formes = [entree.short.as_deref(), entree.long.as_deref()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" — ");

        let mut rang = row![
            column![
                palette
                    .label_gras(entree.key.as_str())
                    .size(theme::jetons::SAILLANT),
                palette
                    .label(formes)
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            ]
            .spacing(2),
            Space::new().width(Length::Fill),
            button(palette.label("Insérer").size(theme::jetons::DETAIL))
                .on_press(Message::GlossaireInserer(entree.key.clone()))
                .padding([5, 10])
                .style(move |_, s| theme::bouton_secondaire(s, palette)),
            button(theme::icon(
                lucide_icons::iced::icon_pencil::<iced::Theme>(),
                12.0,
                palette.text_muted,
            ))
            .on_press(Message::GlossaireModifier(entree.key.clone()))
            .padding(6)
            .style(move |_, s| theme::bouton_discret(s, palette)),
            button(theme::icon(
                lucide_icons::iced::icon_trash_2::<iced::Theme>(),
                12.0,
                palette.text_muted,
            ))
            .on_press(Message::GlossaireSupprimer(entree.key.clone()))
            .padding(6)
            .style(move |_, s| theme::bouton_danger(s, palette)),
        ]
        .spacing(6)
        .align_y(iced::Alignment::Center);

        // Rangée pleine largeur : la liste lit d'un bout à l'autre.
        rang = rang.width(Length::Fill);
        liste = liste.push(
            container(rang)
                .padding([6, 8])
                .style(theme::surface_douce(palette)),
        );
    }

    if !trouve {
        let message = if state.plugins.glossaire.entrees.is_empty() {
            "Aucun terme encore : ajoutez le premier, puis citez-le par {{g clé}}."
        } else {
            "Aucun terme ne correspond à cette recherche."
        };
        liste = liste.push(
            container(
                palette
                    .label(message)
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            )
            .padding(20)
            .width(Length::Fill)
            .center_x(Length::Fill),
        );
    }

    let gestes = row![
        theme::action_principale(palette, "Ajouter une entrée", Some(Message::GlossaireCreer)),
        Space::new().width(Length::Fill),
        theme::action_secondaire(palette, "Fermer", Message::GlossaireFenetreFermer),
    ]
    .spacing(theme::jetons::PAS)
    .align_y(iced::Alignment::Center);

    let carte = column![
        theme::entete_dialogue(
            palette,
            "Glossaire",
            Some("Les termes et définitions du projet."),
        ),
        theme::champ(
            palette,
            "Chercher un terme…",
            &state.plugins.glossaire.filtre
        )
        .on_input(Message::GlossaireFiltrer),
        iced::widget::scrollable(liste).height(Length::Fixed(300.0)),
        theme::separateur_horizontal(palette),
        gestes,
    ]
    .spacing(theme::jetons::GRAND_PAS)
    .width(Length::Fixed(LARGEUR));

    // Centré dans la fenêtre — jamais rejeté dans un coin.
    crate::ui::voile(
        container(
            container(carte)
                .padding(theme::jetons::PAD_DIALOGUE)
                .style(theme::panneau(palette)),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill),
    )
}
