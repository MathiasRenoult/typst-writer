//! Bulle flottante d'autocomplétion des balises de personnes (`{{p …`).
//!
//! Posée près du curseur par `ui::editor`, elle ne vole pas la frappe :
//! l'auteur continue d'écrire sa recherche dans le texte et choisit au clavier
//! (`↑`/`↓`, `Tab`/`Entrée`, `Échap`) ou à la souris.

use iced::mouse::ScrollDelta;
use iced::widget::{Space, button, column, container, mouse_area, row};
use iced::{Alignment, Element, Length};

use crate::app::message::Message;
use crate::plugins::personnes::completion::PersonneCompletion;
use crate::ui::editor::bubble_style;
use crate::ui::theme::{self, Palette};

/// Largeur de la bulle de complétion.
const LARGEUR: f32 = 430.0;

/// Nombre maximal de lignes dessinées simultanément.
const LIGNES_VISIBLES: usize = 6;

/// Construit le contenu de la bulle flottante de complétion des personnes.
pub(crate) fn contenu<'a>(
    completion: &'a PersonneCompletion,
    palette: Palette,
) -> Element<'a, Message> {
    let mut entete = row![
        palette
            .label_gras("Personne")
            .size(theme::jetons::TITRE)
            .color(palette.text),
    ]
    .spacing(theme::jetons::PAS)
    .align_y(Alignment::Center);

    if !completion.suggestions.is_empty() {
        entete = entete.push(
            palette
                .label(format!(
                    "{} / {}",
                    completion.selection + 1,
                    completion.total
                ))
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    }

    let entete = entete.push(Space::new().width(Length::Fill)).push(
        palette
            .label("↑↓ · Tab/Entrée · Échap")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    );

    let corps: Element<'a, Message> = if completion.suggestions.is_empty() {
        palette
            .label("Aucune personne correspondante dans le registre ou le catalogue.")
            .size(theme::jetons::CORPS)
            .color(palette.text_muted)
            .into()
    } else {
        let debut = completion
            .selection
            .saturating_sub(LIGNES_VISIBLES / 2)
            .min(completion.suggestions.len().saturating_sub(LIGNES_VISIBLES));

        let mut liste = column![].spacing(2).width(Length::Fill);

        for (index, suggestion) in completion
            .suggestions
            .iter()
            .enumerate()
            .skip(debut)
            .take(LIGNES_VISIBLES)
        {
            let selectionnee = index == completion.selection;

            let mut ligne_haut = row![ligne_courte(
                palette
                    .label_gras(suggestion.entree.nom_affiche())
                    .size(theme::jetons::SAILLANT)
            ),]
            .spacing(6)
            .align_y(Alignment::Center);

            if !suggestion.dates.is_empty() {
                ligne_haut = ligne_haut.push(
                    palette
                        .label(format!("({})", suggestion.dates))
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                );
            }

            if suggestion.dans_projet {
                ligne_haut = ligne_haut.push(theme::pastille(palette, "Projet", palette.accent));
            }

            ligne_haut = ligne_haut.push(
                palette
                    .label(format!("{{{{p {}}}}}", suggestion.entree.cle))
                    .size(theme::jetons::DETAIL)
                    .color(if selectionnee {
                        palette.accent
                    } else {
                        palette.text_muted
                    }),
            );

            let mut bloc = column![ligne_haut].spacing(2).width(Length::Fill);

            let mut sous_details = Vec::new();
            if let Some(alias) = suggestion.entree.alias.as_deref()
                && !alias.is_empty()
                && alias != suggestion.entree.nom_affiche()
            {
                sous_details.push(format!("dit {alias}"));
            }
            if let Some(qualite) = suggestion.entree.qualite_affichee() {
                sous_details.push(qualite.to_string());
            }
            if !sous_details.is_empty() {
                bloc = bloc.push(ligne_courte(
                    palette
                        .label(sous_details.join(" · "))
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                ));
            }

            liste = liste.push(
                button(bloc)
                    .width(Length::Fill)
                    .padding([5, 8])
                    .style(move |_, status| style_ligne(palette, selectionnee, status))
                    .on_press(Message::PersonneCompletionAccepter(index)),
            );
        }

        mouse_area(liste)
            .on_scroll(move |delta| {
                let y = match delta {
                    ScrollDelta::Lines { y, .. } | ScrollDelta::Pixels { y, .. } => y,
                };
                if y < 0.0 {
                    Message::PersonneCompletionDeplacer(1)
                } else if y > 0.0 {
                    Message::PersonneCompletionDeplacer(-1)
                } else {
                    Message::Rien
                }
            })
            .into()
    };

    container(column![entete, corps].spacing(8))
        .width(Length::Fixed(LARGEUR))
        .padding(12)
        .style(bubble_style(palette))
        .into()
}

fn ligne_courte(texte: iced::widget::Text<'_>) -> Element<'_, Message> {
    container(texte.wrapping(iced::widget::text::Wrapping::None))
        .width(Length::Fill)
        .clip(true)
        .into()
}

fn style_ligne(palette: Palette, selection: bool, status: button::Status) -> button::Style {
    theme::bouton_liste(status, palette, selection)
}
