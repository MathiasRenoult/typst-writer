//! La fenêtre de projet : créer, ou renommer.
//!
//! Un champ, une action, et `Échap` qui annule — le panneau de gauche
//! garde un seul bouton, et c'est ici que le nom s'écrit.

use crate::app::Message;
use crate::ui::theme;
use iced::widget::{Space, button, column, container, row, scrollable};
use iced::{Alignment, Element, Length, Theme};

/// L'identifiant du champ du nom : la fenêtre s'ouvre dessus.
pub fn id_du_nom() -> iced::widget::Id {
    iced::widget::Id::new("projet-nom")
}

/// La fenêtre, quand un projet attend son nom.
pub fn view(state: &crate::app::State) -> Element<'_, Message> {
    let Some(dialogue) = state.projet_dialogue.as_ref() else {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    };

    let palette = state.resolved.palette;
    let creation = dialogue.cible.is_none();

    let embleme = container(theme::icon(
        if creation {
            lucide_icons::iced::icon_file_plus::<Theme>()
        } else {
            lucide_icons::iced::icon_pencil::<Theme>()
        },
        18.0,
        palette.accent,
    ))
    .width(Length::Fixed(36.0))
    .height(Length::Fixed(36.0))
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .style(move |_| container::Style {
        background: Some(theme::teinte(palette.surface, palette.accent, 0.16).into()),
        border: iced::Border {
            color: iced::Color {
                a: 0.35,
                ..palette.accent
            },
            width: 1.0,
            radius: theme::jetons::RAYON_CONTROLE.into(),
        },
        ..Default::default()
    });

    let entete = row![
        embleme,
        column![
            palette
                .label_gras(if creation {
                    "Un nouveau projet"
                } else {
                    "Renommer le projet"
                })
                .size(theme::jetons::TITRE),
            palette
                .label(if creation {
                    "Un document neuf, à votre image. Donnez-lui un nom — le reste se règle plus tard."
                } else {
                    "Un nouveau nom, et le projet continue exactement comme avant."
                })
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        ]
        .spacing(2),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    let mut champs = column![
        palette
            .label_gras("Comment s'appelle votre projet ?")
            .size(theme::jetons::DETAIL),
        theme::champ(palette, "Par exemple : ma thèse", &dialogue.nom)
            .id(id_du_nom())
            .on_input(Message::ProjetNom)
            .on_submit(Message::ProjetValider)
            .width(Length::Fill),
    ]
    .spacing(6);

    if creation {
        let mut bases: Vec<String> = vec!["Projet vide".to_string()];
        bases.extend(dialogue.bases.iter().cloned());
        let choisie = if dialogue.base.trim().is_empty() {
            Some("Projet vide".to_string())
        } else {
            Some(dialogue.base.clone())
        };

        let mut modules = column![].spacing(6);
        for desc in crate::base::valeurs::PLUGINS {
            let actif = dialogue.fonctionnalites.actif(desc.cle);
            let nom = desc.cle;
            let libelle = desc.nom;
            modules = modules.push(
                theme::case(palette, actif)
                    .label(libelle)
                    .text_size(theme::jetons::DETAIL)
                    .on_toggle(move |v| Message::ProjetFonctionnalite(nom.to_string(), v)),
            );
        }

        champs = champs.push(Space::new().height(4));
        champs = champs.push(
            container(
                column![
                    palette
                        .label_gras("Base et modules")
                        .size(theme::jetons::DETAIL),
                    row![
                        palette
                            .label("Modèle :")
                            .size(theme::jetons::DETAIL)
                            .color(palette.text_muted),
                        theme::selecteur(palette, bases, choisie, |choix| {
                            if choix == "Projet vide" {
                                Message::ProjetBase(String::new())
                            } else {
                                Message::ProjetBase(choix)
                            }
                        })
                        .text_size(theme::jetons::DETAIL)
                        .width(Length::Fill),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                    Space::new().height(2),
                    modules,
                ]
                .spacing(8),
            )
            .padding(12)
            .width(Length::Fill)
            .style(theme::surface_douce(palette)),
        );
    }

    champs = champs.push(Space::new().height(4));
    champs = champs.push(
        container(
            column![
                palette
                    .label_gras("En-tête, métadonnées et normes")
                    .size(theme::jetons::DETAIL),
                theme::champ(palette, "Titre du document (facultatif)", &dialogue.titre)
                    .on_input(|v| Message::ProjetMeta("titre".to_string(), v))
                    .on_submit(Message::ProjetValider)
                    .size(theme::jetons::DETAIL)
                    .width(Length::Fill),
                theme::champ(palette, "Votre nom (facultatif)", &dialogue.auteur)
                    .on_input(|v| Message::ProjetMeta("auteur".to_string(), v))
                    .on_submit(Message::ProjetValider)
                    .size(theme::jetons::DETAIL)
                    .width(Length::Fill),
                row![
                    palette
                        .label("Norme :")
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                    theme::selecteur(
                        palette,
                        crate::project::noms_de_normes(),
                        Some(dialogue.norme.clone()),
                        Message::ProjetNorme,
                    )
                    .text_size(theme::jetons::DETAIL)
                    .width(Length::Fill),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
                palette
                    .label("Vide : reprend les normes de la base choisie.")
                    .size(theme::jetons::CHAPEAU)
                    .color(palette.text_muted),
            ]
            .spacing(8),
        )
        .padding(12)
        .width(Length::Fill)
        .style(theme::surface_douce(palette)),
    );

    let pied = row![
        theme::touche_clavier(palette, "Échap"),
        palette
            .label("Annuler")
            .size(theme::jetons::CHAPEAU)
            .color(palette.text_muted),
        Space::new().width(Length::Fill),
        button(palette.label("Annuler").size(theme::jetons::CORPS))
            .on_press(Message::ProjetAnnuler)
            .padding(theme::jetons::PAD_BOUTON)
            .style(move |_, s| theme::bouton_secondaire(s, palette)),
        button(
            palette
                .label_gras(if creation {
                    "Créer le projet"
                } else {
                    "Renommer"
                })
                .size(theme::jetons::CORPS)
                .color(theme::lisible_sur(palette.accent)),
        )
        .on_press(Message::ProjetValider)
        .padding(theme::jetons::PAD_BOUTON)
        .style(move |_, s| theme::bouton_principal(s, palette)),
    ]
    .spacing(theme::jetons::PAS)
    .align_y(Alignment::Center);

    let corps = column![
        entete,
        theme::separateur_horizontal(palette),
        scrollable(champs).height(Length::Shrink),
        theme::separateur_horizontal(palette),
        pied,
    ]
    .spacing(14);

    let hauteur_max = (state.window_size.height - 48.0).max(240.0);
    let fenetre = container(corps)
        .padding(22)
        .width(Length::Fill)
        .max_width(480.0)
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
