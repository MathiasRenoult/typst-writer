pub mod accueil;
pub mod aide;
pub mod apercu;
pub mod balise;
pub mod bible;
pub mod bible_navigateur;
pub mod callout;
pub mod chart;
pub mod completion;
pub mod compteur;
pub mod confirmation;
pub mod corbeille;
pub mod editor;
pub mod glossaire;
pub mod glossaire_fenetre;
pub mod layout;
pub mod menu_contextuel;
pub mod normes_fichiers;
pub mod normes_lot;
pub mod note;
pub mod onglets;
pub mod palette;
pub mod parametres;
pub mod personne_completion;
pub mod personne_panneau;
pub mod personnes;
pub mod personnes_fenetre;
pub mod picker_couleur;
pub mod plugins;
pub mod preview;
pub mod projet;
pub mod projets;
pub mod recherche;
pub mod reference;
pub(crate) mod reglages;
pub mod restauration;
pub(crate) mod sidebar;
mod statistiques;
pub mod status_bar;
pub mod tableau;
pub use crate::design::theme;
pub mod theme_editeur;
pub mod toolbar;
pub mod zotero;

use crate::app::{Message, State};
use iced::widget::{column, stack};
use iced::{Element, Length};

/// Compose l'interface : barre d'outils, espace de travail, barre d'état.
///
/// La barre d'outils et la barre d'état sont fixes ; tout l'espace qui reste
/// appartient à la disposition des panneaux, qui gère seule ce qui est
/// redimensionnable. La fenêtre de suggestions et celle de mise en page sont
/// des **couches** posées par-dessus, toujours en place dans l'arbre.
/// Le voile d'une fenêtre : il avale les clics.
///
/// Sans lui, un clic non traité par la fenêtre passait à ce qui est
/// derrière — le texte, un bouton de la barre — et la fenêtre ouverte
/// faisait travailler l'application à travers elle.
pub fn voile<'a>(arriere_plan: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    // Un vrai écran : **tout** ce qui est pointeur s'y arrête — clics
    // gauche, droit, molette, défilement — sinon l'interface derrière
    // reste jouable à travers les fenêtres (bug-report-9, T1.1).
    // Un léger voile assombri détache la fenêtre modale du texte sans heurter.
    let ecran = iced::widget::container(arriere_plan.into())
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::voile_style());
    iced::widget::mouse_area(ecran)
        .on_press(Message::Rien)
        .on_right_press(Message::Rien)
        .on_middle_press(Message::Rien)
        .on_scroll(|_| Message::Rien)
        .into()
}

/// Voile fermable au clic extérieur pour les modales non destructives.
///
/// La fenêtre interne absorbe ses propres clics afin qu'un clic dans le
/// contenu ne ferme jamais le dialogue ; seul un clic sur le voile extérieur
/// déclenche `fermer`.
pub fn voile_fermable<'a>(
    fenetre: impl Into<Element<'a, Message>>,
    fermer: Message,
) -> Element<'a, Message> {
    let contenu_protege = iced::widget::mouse_area(fenetre.into())
        .on_press(Message::Rien)
        .on_right_press(Message::Rien)
        .on_middle_press(Message::Rien);
    let ecran = iced::widget::container(contenu_protege)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(theme::voile_style());
    iced::widget::mouse_area(ecran)
        .on_press(fermer)
        .on_right_press(Message::Rien)
        .on_middle_press(Message::Rien)
        .on_scroll(|_| Message::Rien)
        .into()
}

pub fn view(state: &State) -> Element<'_, Message> {
    // Le focus retire les barres, pas les dialogues : une commande au
    // clavier doit toujours présenter sa fenêtre, même en plein écran.
    let bureau: Element<'_, Message> = if state.layout.focus_mode {
        layout::view(state)
    } else {
        column![
            toolbar::view(state),
            layout::view(state),
            status_bar::view(state)
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    };
    stack![
        bureau,
        recherche::view(state),
        completion::view(state),
        projets::view(state),
        parametres::view(state),
        normes_lot::view(state),
        reference::view(state),
        bible_navigateur::view(state),
        glossaire_fenetre::view(state),
        glossaire::view(state),
        zotero::view(state),
        restauration::view(state),
        corbeille::view(state),
        reglages::view(state),
        personnes_fenetre::view(state),
        personnes::view(state),
        personne_panneau::view(state),
        aide::view(state),
        projet::view(state),
        balise::view(state),
        note::view(state),
        callout::view(state),
        chart::view(state),
        tableau::view(state),
        theme_editeur::view(state),
        picker_couleur::view(state, state.resolved.palette),
        confirmation::view(state),
        compteur::view(state),
        palette::view(state),
        accueil::view(state),
        badge_focus(state),
        toast_notification(state),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// Pilule discrète en haut à droite en mode Focus (`F11`) pour revenir à
/// l'interface complète à la souris.
fn badge_focus(state: &State) -> Element<'_, Message> {
    if !state.layout.focus_mode
        || crate::app::fenetre_ouverte(state)
        || state.projets_vue
        || state.parametres_vue
    {
        return iced::widget::Space::new().into();
    }
    let palette = state.resolved.palette;
    let pilule = iced::widget::button(
        iced::widget::row![
            theme::icon(
                lucide_icons::iced::icon_minimize_2::<iced::Theme>(),
                12.0,
                palette.text_muted,
            ),
            palette
                .label("Quitter le focus (F11)")
                .size(theme::jetons::CHAPEAU)
                .color(palette.text_muted),
        ]
        .spacing(5)
        .align_y(iced::Alignment::Center),
    )
    .on_press(Message::ToggleFocusMode)
    .padding([4, 9])
    .style(move |_, s| theme::bouton_secondaire(s, palette));

    iced::widget::container(pilule)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced::alignment::Horizontal::Right)
        .align_y(iced::alignment::Vertical::Top)
        .padding(10)
        .into()
}

/// Bannière flottante placée tout au-dessus des modales : aucune erreur ou
/// confirmation ne reste cachée derrière un voile ou une vue plein écran.
fn toast_notification(state: &State) -> Element<'_, Message> {
    let surcouche = crate::app::fenetre_ouverte(state)
        || state.projets_vue
        || state.parametres_vue
        || state.layout.focus_mode;
    if !surcouche {
        return iced::widget::Space::new().into();
    }

    let (texte, est_erreur) = if let Some(note) = state.note.as_ref() {
        (note.texte.clone(), note.erreur)
    } else if let Some(statut) = state.export_status.as_deref().filter(|s| !s.is_empty()) {
        let lower = statut.to_lowercase();
        if lower.contains("erreur") || lower.contains("échec") || lower.contains("impossible") {
            (statut.to_string(), true)
        } else {
            return iced::widget::Space::new().into();
        }
    } else {
        return iced::widget::Space::new().into();
    };

    let palette = state.resolved.palette;
    let accent = if est_erreur {
        palette.danger
    } else {
        palette.success
    };
    let icone = if est_erreur {
        lucide_icons::iced::icon_circle_alert::<iced::Theme>()
    } else {
        lucide_icons::iced::icon_circle_check::<iced::Theme>()
    };

    let carte = iced::widget::container(
        iced::widget::row![
            theme::icon(icone, 15.0, accent),
            palette
                .label(texte)
                .size(theme::jetons::CORPS)
                .wrapping(iced::widget::text::Wrapping::Word)
                .width(Length::Shrink),
            theme::infobulle(
                palette,
                iced::widget::button(theme::icon(
                    lucide_icons::iced::icon_x::<iced::Theme>(),
                    13.0,
                    palette.text_muted,
                ))
                .on_press(Message::NoteFermer)
                .padding([3, 5])
                .style(move |_, s| theme::bouton_discret(s, palette)),
                "Fermer la notification",
                iced::widget::tooltip::Position::Bottom,
            ),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center),
    )
    .max_width(560.0)
    .padding([9, 14])
    .style(move |_| iced::widget::container::Style {
        background: Some(palette.surface.into()),
        border: iced::Border {
            color: accent,
            width: 1.5,
            radius: theme::jetons::RAYON.into(),
        },
        shadow: theme::ombre_modale(),
        ..Default::default()
    });

    iced::widget::container(carte)
        .padding(16)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced::alignment::Horizontal::Center)
        .align_y(iced::alignment::Vertical::Top)
        .into()
}

pub mod rename;
