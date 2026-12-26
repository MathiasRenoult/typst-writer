//! Changer les normes de plusieurs documents sélectionnés dans la
//! bibliothèque : une norme du catalogue, appliquée d'un seul geste.
//!
//! La fenêtre complète des normes règle un document ; ici, le geste est
//! volontairement court — choisir une norme, décider de l'accroche, appliquer.

use crate::app::{Message, State};
use crate::ui::theme;
use iced::widget::{Space, column, container, row, scrollable};
use iced::{Alignment, Element, Length, Theme};

pub fn view(state: &State) -> Element<'_, Message> {
    let Some(lot) = state.normes_lot.as_ref() else {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    };
    let palette = state.resolved.palette;
    let nombre = lot.cibles.len();

    let mut documents = column![].spacing(4);
    for dir in &lot.cibles {
        let nom = dir
            .file_name()
            .map(|nom| nom.to_string_lossy().to_string())
            .unwrap_or_else(|| "document".to_string());
        documents = documents.push(
            row![
                theme::icon(
                    lucide_icons::iced::icon_file_text::<Theme>(),
                    12.0,
                    palette.accent,
                ),
                palette
                    .label(nom)
                    .size(theme::jetons::DETAIL)
                    .color(palette.text),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        );
    }

    let choix = (!lot.norme.is_empty()).then(|| lot.norme.clone());
    let peut_appliquer = !lot.norme.trim().is_empty();
    let largeur = 520.0_f32.min(state.window_size.width - 32.0).max(320.0);
    let corps = column![
        theme::entete_dialogue_icone(
            palette,
            lucide_icons::iced::icon_file_cog::<Theme>(),
            "Changer les normes",
            Some(format!(
                "Appliquer un modèle de normes à {nombre} document{} sélectionné{}.",
                if nombre > 1 { "s" } else { "" },
                if nombre > 1 { "s" } else { "" },
            )),
        ),
        theme::separateur_horizontal(palette),
        container(scrollable(documents).height(Length::Shrink))
            .padding(10)
            .max_height((state.window_size.height - 260.0).clamp(80.0, 150.0))
            .width(Length::Fill)
            .style(theme::surface_douce(palette)),
        row![
            palette.label_gras("Norme :").size(theme::jetons::DETAIL),
            theme::selecteur(
                palette,
                crate::project::noms_de_normes(),
                choix,
                Message::NormesLotChoisir,
            )
            .text_size(theme::jetons::DETAIL)
            .width(Length::Fill),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        theme::case(palette, lot.accrocher)
            .label("Écrire l'accroche des normes dans les main.typ qui ne l'ont pas encore")
            .text_size(theme::jetons::DETAIL)
            .on_toggle(Message::NormesLotAccrocher),
        theme::separateur_horizontal(palette),
        row![
            theme::touche_clavier(palette, "Échap"),
            Space::new().width(Length::Fill),
            theme::action_secondaire(palette, "Annuler", Message::NormesLotFermer),
            theme::action_principale(
                palette,
                "Appliquer aux documents",
                peut_appliquer.then_some(Message::NormesLotAppliquer),
            ),
        ]
        .spacing(theme::jetons::PAS)
        .align_y(Alignment::Center),
    ]
    .spacing(14);

    let fenetre = container(scrollable(corps).height(Length::Shrink))
        .padding(theme::jetons::PAD_DIALOGUE)
        .width(Length::Fixed(largeur))
        .max_height((state.window_size.height - 48.0).max(260.0))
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
