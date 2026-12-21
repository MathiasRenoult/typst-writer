//! L'accueil de première ouverture.
//!
//! Une carte unique : ce qu'est Typst Writer, trois gestes pour comprendre
//! le document, et les deux métadonnées qui servent dès la page de titre.
//! Tout est facultatif ; « Plus tard » laisse le projet tel qu'il est.

use crate::app::Message;
use crate::ui::theme;
use iced::widget::{Space, column, container, row, scrollable};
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
            .label_gras("Bienvenue dans Typst Writer")
            .size(theme::jetons::HERO)
            .color(palette.text),
        palette
            .label("Un studio d'écriture pour les textes qui comptent.")
            .size(theme::jetons::CORPS)
            .color(palette.accent),
        palette
            .label(
                "Votre texte reste enregistré localement dans un format ouvert, et l'aperçu affiche le véritable document PDF composé — marges, notes, citations et pagination comprises."
            )
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(6);

    let etapes = column![
        palette
            .label_gras("Comment ça marche")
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
            .label_gras("Vos premières métadonnées")
            .size(theme::jetons::TITRE),
        palette
            .label(
                "Elles alimentent la page de titre et les en-têtes. Vous pourrez les modifier dans Normes → Métadonnées."
            )
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        theme::champ(palette, "Titre du document", &accueil.titre)
            .on_input(Message::AccueilTitre)
            .on_submit(Message::AccueilCommencer)
            .width(Length::Fill),
        theme::champ(palette, "Votre nom", &accueil.auteur)
            .on_input(Message::AccueilAuteur)
            .on_submit(Message::AccueilCommencer)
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
        Space::new().width(Length::Fill),
        theme::action_secondaire(palette, "Plus tard", Message::AccueilPasser),
        theme::action_principale(
            palette,
            "Commencer à écrire",
            Some(Message::AccueilCommencer)
        ),
    ]
    .spacing(theme::jetons::PAS)
    .align_y(Alignment::Center);

    let pied = palette
        .label("Votre projet est déjà prêt. Vous pouvez commencer maintenant, ou passer et prendre vos marques.")
        .size(theme::jetons::DETAIL)
        .color(palette.text_muted);

    let hauteur_max = (state.window_size.height - 40.0).max(240.0);
    let largeur_max = LARGEUR.min((state.window_size.width - 40.0).max(280.0));

    let corps = column![
        entete,
        etapes,
        metadonnees,
        pied,
        theme::separateur_horizontal(palette),
        actions,
    ]
    .spacing(theme::jetons::GRAND_PAS)
    .width(Length::Fill);

    let fenetre = container(scrollable(corps).height(Length::Shrink))
        .padding(24)
        .width(Length::Fill)
        .max_width(largeur_max)
        .max_height(hauteur_max)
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
        container(
            palette
                .label_gras(numero)
                .size(theme::jetons::DETAIL)
                .color(theme::lisible_sur(palette.accent))
        )
        .padding([4, 8])
        .style(move |_| container::Style {
            background: Some(palette.accent.into()),
            border: iced::Border {
                radius: theme::jetons::RAYON_PILULE.into(),
                ..Default::default()
            },
            ..Default::default()
        }),
        column![
            palette.label_gras(titre).size(theme::jetons::CORPS),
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
