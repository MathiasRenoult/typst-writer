//! L'accueil de première ouverture.
//!
//! Une carte unique : ce qu'est Typst Writer, trois gestes pour comprendre
//! le document, et les deux métadonnées qui servent dès la page de titre.
//! Tout est facultatif ; « Plus tard » laisse le projet tel qu'il est.

use crate::app::Message;
use crate::ui::theme;
use iced::widget::{Space, button, column, container, row, text_input};
use iced::{Alignment, Element, Length};

/// La largeur confortable de la carte : le texte respire, la fenêtre garde
/// ses marges même sur un écran étroit.
const LARGEUR: f32 = 620.0;

pub fn view(state: &crate::app::State) -> Element<'_, Message> {
    let Some(accueil) = state.accueil.as_ref() else {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    };

    let palette = state.resolved.palette;

    let entete = column![
        palette
            .label("Bienvenue dans Typst Writer")
            .size(26)
            .color(palette.text),
        palette
            .label("Un studio d'écriture pour les textes qui comptent.")
            .size(theme::jetons::CORPS)
            .color(palette.accent),
        palette
            .label(
                "Vous écrivez dans un fichier texte simple, document.tw. Typst compose la page — marges, notes, citations et pagination — et l'aperçu montre le PDF réel. Tout reste sur cette machine."
            )
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(6);

    let etapes = column![
        palette
            .label("Comment ça marche")
            .size(theme::jetons::TITRE),
        etape(
            palette,
            "1",
            "Écrivez",
            "Une ligne est un paragraphe. Les titres, notes, citations et références bibliques restent dans le fil du texte."
        ),
        etape(
            palette,
            "2",
            "Réglez",
            "Les marges, les polices et les styles vivent dans les normes du document, pas dans le texte."
        ),
        etape(
            palette,
            "3",
            "Composez et exportez",
            "L'aperçu est le PDF final. Exportez en PDF, Markdown ou DOCX quand le document est prêt."
        ),
    ]
    .spacing(8);

    let mut metadonnees = column![
        palette
            .label("Vos premières métadonnées")
            .size(theme::jetons::TITRE),
        palette
            .label(
                "Elles alimentent la page de titre et les en-têtes. Vous pourrez les modifier dans Normes → Métadonnées."
            )
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        text_input("Titre du document", &accueil.titre)
            .on_input(Message::AccueilTitre)
            .on_submit(Message::AccueilCommencer)
            .padding(8)
            .width(Length::Fill),
        text_input("Votre nom", &accueil.auteur)
            .on_input(Message::AccueilAuteur)
            .on_submit(Message::AccueilCommencer)
            .padding(8)
            .width(Length::Fill),
    ]
    .spacing(6);

    if let Some(erreur) = &accueil.erreur {
        metadonnees = metadonnees.push(
            palette
                .label(erreur)
                .size(theme::jetons::DETAIL)
                .color(palette.danger),
        );
    }

    let actions = row![
        button(
            palette
                .label("Commencer à écrire")
                .size(theme::jetons::DETAIL)
                .color(palette.surface)
        )
        .on_press(Message::AccueilCommencer)
        .padding([8, 14])
        .style(move |_, statut| bouton_principal(statut, palette)),
        button(palette.label("Plus tard").size(theme::jetons::DETAIL))
            .on_press(Message::AccueilPasser)
            .padding([8, 14])
            .style(move |_, statut| bouton_secondaire(statut, palette)),
    ]
    .spacing(theme::jetons::PAS);

    let pied = palette
        .label("Votre projet est déjà prêt. Vous pouvez commencer maintenant, ou passer et prendre vos marques.")
        .size(theme::jetons::DETAIL)
        .color(palette.text_muted);

    let corps = column![entete, etapes, metadonnees, actions, pied]
        .spacing(theme::jetons::GRAND_PAS)
        .width(Length::Fill);

    let fenetre = container(corps)
        .padding(24)
        .width(Length::Fill)
        .max_width(LARGEUR)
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

/// Une étape : son numéro, son verbe et une phrase qui dit le geste.
fn etape<'a>(
    palette: theme::Palette,
    numero: &'static str,
    titre: &'a str,
    detail: &'a str,
) -> Element<'a, Message> {
    row![
        container(palette.label(numero).size(theme::jetons::DETAIL))
            .padding([4, 7])
            .style(move |_| container::Style {
                background: Some(palette.accent.into()),
                border: iced::Border {
                    radius: 10.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            }),
        column![
            palette.label(titre).size(theme::jetons::CORPS),
            palette
                .label(detail)
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        ]
        .spacing(2)
        .width(Length::Fill),
    ]
    .spacing(10)
    .align_y(Alignment::Start)
    .into()
}

fn bouton_principal(statut: button::Status, palette: theme::Palette) -> button::Style {
    let fond = if matches!(statut, button::Status::Hovered) {
        palette.accent.scale_alpha(0.85)
    } else {
        palette.accent
    };

    button::Style {
        background: Some(fond.into()),
        text_color: palette.surface,
        border: iced::Border {
            color: palette.accent,
            width: 1.0,
            radius: theme::jetons::RAYON.into(),
        },
        ..Default::default()
    }
}

fn bouton_secondaire(statut: button::Status, palette: theme::Palette) -> button::Style {
    button::Style {
        background: matches!(statut, button::Status::Hovered).then(|| palette.surface_hover.into()),
        text_color: palette.text,
        border: iced::Border {
            color: palette.border,
            width: 1.0,
            radius: theme::jetons::RAYON.into(),
        },
        ..Default::default()
    }
}
