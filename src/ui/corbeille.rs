//! L'écran de la corbeille : voir ce qui a été supprimé, le remettre en place.

use crate::app::Message;
use crate::ui::theme;
use iced::widget::{Space, button, column, container, row, scrollable};
use iced::{Alignment, Element, Length, Theme};

pub fn view(state: &crate::app::State) -> Element<'_, Message> {
    let Some(corbeille) = state.corbeille.as_ref() else {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    };
    let palette = state.resolved.palette;

    let mut liste = column![].spacing(4);
    for (index, entree) in corbeille.entrees.iter().enumerate() {
        let choisi = corbeille.choisie == Some(index);
        let genre = if entree.est_dossier {
            "dossier".to_string()
        } else {
            format!("{} o", entree.taille)
        };
        let origine = entree
            .origine
            .as_ref()
            .map(|origine| origine.display().to_string())
            .unwrap_or_else(|| "origine inconnue".to_string());

        let contenu = row![
            theme::icon(
                if entree.est_dossier {
                    lucide_icons::iced::icon_folder::<Theme>()
                } else {
                    lucide_icons::iced::icon_file::<Theme>()
                },
                14.0,
                if choisi {
                    palette.accent
                } else {
                    palette.text_muted
                },
            ),
            column![
                row![
                    palette
                        .label_gras(&entree.nom)
                        .size(theme::jetons::CORPS)
                        .color(if choisi { palette.accent } else { palette.text }),
                    theme::pastille(palette, genre, palette.text_muted),
                    Space::new().width(Length::Fill),
                    palette
                        .label(&entree.date)
                        .size(theme::jetons::CHAPEAU)
                        .color(palette.text_muted),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
                palette
                    .label(origine)
                    .size(theme::jetons::CHAPEAU)
                    .color(palette.text_muted),
            ]
            .spacing(2)
            .width(Length::Fill),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        liste = liste.push(
            button(contenu)
                .on_press(Message::CorbeilleChoisir(index))
                .padding([8, 10])
                .width(Length::Fill)
                .style(move |_, s| theme::bouton_liste(s, palette, choisi)),
        );
    }

    if corbeille.entrees.is_empty() {
        liste = liste.push(
            container(
                column![
                    theme::icon(
                        lucide_icons::iced::icon_trash_2::<Theme>(),
                        24.0,
                        palette.text_muted,
                    ),
                    palette
                        .label("La corbeille est vide.")
                        .size(theme::jetons::CORPS)
                        .color(palette.text_muted),
                ]
                .spacing(8)
                .align_x(Alignment::Center),
            )
            .padding(28)
            .width(Length::Fill)
            .center_x(Length::Fill),
        );
    }

    if corbeille.illisibles > 0 {
        let msg = if corbeille.illisibles == 1 {
            "1 entrée illisible.".to_string()
        } else {
            format!("{} entrées illisibles.", corbeille.illisibles)
        };
        liste = liste.push(
            palette
                .label(msg)
                .size(theme::jetons::DETAIL)
                .color(palette.warning),
        );
    }

    let choisie = corbeille
        .choisie
        .and_then(|index| corbeille.entrees.get(index));
    let peut_restaurer = choisie.is_some_and(|entree| entree.origine.is_some());
    let restaurer = theme::action_principale(
        palette,
        "Restaurer à l'emplacement d'origine",
        peut_restaurer.then_some(Message::CorbeilleRestaurer),
    );

    let mut pied = row![theme::action_secondaire(
        palette,
        "Ouvrir le dossier",
        Message::CorbeilleDossier
    ),]
    .spacing(theme::jetons::PAS)
    .align_y(Alignment::Center);
    if !corbeille.entrees.is_empty() {
        pied = pied.push(theme::action_danger(
            palette,
            "Vider la corbeille",
            Message::CorbeilleVider,
        ));
    }
    let pied = pied
        .push(Space::new().width(Length::Fill))
        .push(theme::action_secondaire(
            palette,
            "Fermer",
            Message::CorbeilleFermer,
        ))
        .push(restaurer);

    let corps = column![
        theme::entete_dialogue_icone(
            palette,
            lucide_icons::iced::icon_trash_2::<Theme>(),
            "Corbeille",
            Some("Une suppression reste réversible ; rien n'est écrasé au retour."),
        ),
        theme::separateur_horizontal(palette),
        container(scrollable(liste).height(Length::Fixed(260.0)))
            .padding(8)
            .width(Length::Fill)
            .style(theme::surface_douce(palette)),
        theme::separateur_horizontal(palette),
        pied,
    ]
    .spacing(theme::jetons::GRAND_PAS);

    let largeur = 780.0_f32.min(state.window_size.width - 40.0).max(320.0);
    let fenetre = container(corps)
        .width(Length::Fixed(largeur))
        .padding(theme::jetons::PAD_DIALOGUE)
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
