//! Le panneau de la note de bas de page.
//!
//! Le geste de note n'écrit rien dans la ligne : il ouvre ce panneau, la
//! note s'y écrit, et la **seule marque** vient se poser au curseur
//! (bug-report-7, point 15 — « je n'aime pas qu'il y ait le texte de
//! renvoi qui soit affiché »).

use iced::widget::{Space, column, container, row};
use iced::{Alignment, Element, Length, Theme};

use crate::app::Message;
use crate::app::state::State;
use crate::ui::theme::{self, Palette};

/// Le panneau — vide quand aucune note n'est en cours.
pub fn view(state: &State) -> Element<'_, Message> {
    let Some(note) = state.note_dialogue.as_ref() else {
        return Space::new().into();
    };
    let palette: Palette = state.resolved.palette;

    let largeur = 500.0_f32.min(state.window_size.width - 32.0).max(320.0);
    let carte = container(
        column![
            theme::entete_dialogue_icone(
                palette,
                lucide_icons::iced::icon_message_square_plus::<Theme>(),
                "Note de bas de page",
                None::<&str>,
            ),
            theme::champ(palette, "Écrivez le texte de la note…", note)
                .id(iced::widget::Id::new(crate::app::state::ID_NOTE_CHAMP))
                .on_input(Message::NoteTexte)
                .on_submit(Message::NoteValider)
                .width(Length::Fill),
            row![
                theme::touche_clavier(palette, "Échap"),
                Space::new().width(Length::Fill),
                theme::action_secondaire(palette, "Annuler", Message::NoteAnnuler),
                theme::action_principale(
                    palette,
                    "Insérer la note",
                    (!note.trim().is_empty()).then_some(Message::NoteValider),
                ),
            ]
            .spacing(theme::jetons::PAS)
            .align_y(Alignment::Center),
        ]
        .spacing(12),
    )
    .width(Length::Fixed(largeur))
    .padding(theme::jetons::PAD_DIALOGUE)
    .style(theme::panneau(palette));

    crate::ui::voile(
        container(carte)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
}
