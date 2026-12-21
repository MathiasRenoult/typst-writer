//! Le panneau flottant d'édition d'une référence biblique.
//!
//! Il est ouvert depuis « La référence cliquée » du panneau gauche. Le
//! formulaire est une fenêtre à part : le panneau latéral garde sa liste, et
//! le clavier ne peut pas continuer à écrire dans l'éditeur derrière elle.

use crate::app::Message;
use crate::plugins::bible::{ReferenceEdition, Traduction, livres};
use crate::ui::theme::{self, Palette};
use iced::widget::{Space, column, container, row};
use iced::{Alignment, Element, Length};

/// Le premier champ du formulaire : le chapitre, qui reçoit le clavier.
pub fn id_premier_champ() -> iced::widget::Id {
    iced::widget::Id::new("bible-edition-chapitre")
}

/// La couche flottante : la fenêtre quand une édition est ouverte, sinon rien.
pub fn view(state: &crate::app::State) -> Element<'_, Message> {
    let Some(edition) = state.plugins.bible.edition.as_ref() else {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    };

    fenetre(
        edition,
        state.resolved.palette,
        state.plugins.bible.traduction,
    )
}

fn fenetre<'a>(
    edition: &'a ReferenceEdition,
    palette: Palette,
    traduction: Traduction,
) -> Element<'a, Message> {
    let tous = livres(traduction);
    let options: Vec<String> = tous.iter().map(|livre| livre.nom.clone()).collect();
    let courant = edition
        .livre
        .and_then(|index| tous.get(index))
        .map(|livre| livre.nom.clone());

    let entete = row![
        palette
            .label_gras("Modifier la référence")
            .size(theme::jetons::TITRE),
        Space::new().width(Length::Fill),
        palette
            .label("La balise sera réécrite")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(theme::jetons::PAS)
    .align_y(Alignment::Center);

    let formulaire = column![
        theme::selecteur(palette, options, courant, move |nom| {
            let index = tous.iter().position(|livre| livre.nom == nom).unwrap_or(0);
            Message::BibleEditionLivre(index)
        })
        .width(Length::Fill)
        .placeholder("Choisir un livre"),
        row![
            theme::champ(palette, "Chapitre (1-11)", &edition.chapitre)
                .id(id_premier_champ())
                .on_input(Message::BibleEditionChapitre)
                .on_submit(Message::BibleEditionEnregistrer)
                .width(Length::Fixed(130.0)),
            theme::champ(palette, "Versets (16, 16-18)", &edition.versets)
                .on_input(Message::BibleEditionVersets)
                .on_submit(Message::BibleEditionEnregistrer)
                .width(Length::Fill),
        ]
        .spacing(8),
    ]
    .spacing(10);

    let pied = row![
        theme::touche_clavier(palette, "Entrée"),
        palette
            .label("Enregistrer")
            .size(theme::jetons::CHAPEAU)
            .color(palette.text_muted),
        Space::new().width(Length::Fill),
        theme::action_secondaire(palette, "Annuler", Message::BibleEditionAnnuler),
        theme::action_principale(
            palette,
            "Enregistrer",
            Some(Message::BibleEditionEnregistrer),
        ),
    ]
    .spacing(theme::jetons::PAS)
    .align_y(Alignment::Center);

    let fenetre = container(
        column![
            entete,
            theme::separateur_horizontal(palette),
            formulaire,
            theme::separateur_horizontal(palette),
            pied,
        ]
        .spacing(theme::jetons::GRAND_PAS),
    )
    .width(Length::Fixed(460.0))
    .padding(theme::jetons::PAD_DIALOGUE)
    .style(theme::panneau(palette));

    crate::ui::voile(
        container(fenetre)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
}
