//! L'outil de tableau : la grille s'écrit, il n'y a qu'à choisir sa taille.
//!
//! Comme sur les outils d'écriture qui aident sans s'imposer : formats rapides
//! en un clic ou dimensions libres, et la forme markdown se pose au curseur.

use crate::app::Message;
use crate::ui::theme;
use iced::widget::{Space, button, column, container, row};
use iced::{Alignment, Element, Length, Theme};

/// L'identifiant du premier champ : la fenêtre s'ouvre dessus.
pub fn id_du_champ() -> iced::widget::Id {
    iced::widget::Id::new("tableau-rangs")
}

/// Formats de tableau fréquents, accessibles en un clic.
const TAILLES_RAPIDES: [(usize, usize); 5] = [(2, 2), (3, 3), (4, 3), (4, 5), (5, 5)];

/// La fenêtre, quand un tableau attend sa taille.
pub fn view(state: &crate::app::State) -> Element<'_, Message> {
    let Some(tableau) = state.tableau.as_ref() else {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    };

    let palette = state.resolved.palette;

    let mut rapides = row![
        palette
            .label("Formats :")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    for (r, c) in TAILLES_RAPIDES {
        let actif =
            tableau.rangs.trim() == r.to_string() && tableau.colonnes.trim() == c.to_string();
        rapides = rapides.push(
            button(
                palette
                    .label(format!("{r}×{c}"))
                    .size(theme::jetons::DETAIL),
            )
            .on_press(Message::TableauTailleRapide(r, c))
            .padding([4, 9])
            .style(move |_, s| theme::bouton_pilule(s, palette, actif)),
        );
    }

    let corps = column![
        row![
            theme::icon(
                lucide_icons::iced::icon_table::<Theme>(),
                17.0,
                palette.accent,
            ),
            palette
                .label_gras("Insérer un tableau")
                .size(theme::jetons::TITRE),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        rapides,
        row![
            palette
                .label("Lignes")
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
            theme::champ(palette, "3", &tableau.rangs)
                .id(id_du_champ())
                .on_input(Message::TableauRangs)
                .on_submit(Message::TableauInserer)
                .width(Length::Fixed(76.0)),
            Space::new().width(8),
            palette
                .label("Colonnes")
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
            theme::champ(palette, "3", &tableau.colonnes)
                .on_input(Message::TableauColonnes)
                .on_submit(Message::TableauInserer)
                .width(Length::Fixed(76.0)),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        theme::champ(palette, "Titre du tableau (facultatif)", &tableau.titre)
            .on_input(Message::TableauTitre)
            .on_submit(Message::TableauInserer)
            .width(Length::Fill),
        palette
            .label(
                tableau
                    .erreur
                    .unwrap_or("Astuce : Tab avance (et ajoute une ligne à la fin) · Clic droit dans le tableau pour tous les outils.")
            )
            .size(theme::jetons::DETAIL)
            .color(if tableau.erreur.is_some() {
                palette.danger
            } else {
                palette.text_muted
            }),
        theme::separateur_horizontal(palette),
        row![
            Space::new().width(Length::Fill),
            button(palette.label("Annuler").size(theme::jetons::CORPS))
                .on_press(Message::TableauAnnuler)
                .padding(theme::jetons::PAD_BOUTON)
                .style(move |_, s| theme::bouton_secondaire(s, palette)),
            button(
                palette
                    .label_gras("Insérer")
                    .size(theme::jetons::CORPS)
                    .color(theme::lisible_sur(palette.accent)),
            )
            .on_press(Message::TableauInserer)
            .padding(theme::jetons::PAD_BOUTON)
            .style(move |_, s| theme::bouton_principal(s, palette)),
        ]
        .spacing(theme::jetons::PAS)
        .align_y(Alignment::Center),
    ]
    .spacing(12);

    let fenetre = container(corps)
        .width(Length::Fill)
        .max_width(480)
        .padding(20)
        .style(theme::panneau(palette));

    crate::ui::voile(
        container(fenetre)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
}
