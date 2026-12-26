use crate::app::{Message, State};
use crate::ui::theme;

use iced::widget::{Space, button, column, container, row, space, tooltip};
use iced::{Alignment, Element, Length, Theme};

/// Hauteur de la barre.
pub(crate) const BAR_HEIGHT: f32 = 28.0;

/// Le libellé lisible de la norme associée au document.
fn libelle_norme(fichier_present: bool, norme: &str) -> String {
    let propre = norme.trim();

    if !propre.is_empty() {
        return format!("Norme : {propre}");
    }

    if !fichier_present {
        return "Norme : Standard (non enregistrée)".to_string();
    }

    "Norme : personnalisée".to_string()
}

/// La barre d'état : l'essentiel, lisible d'un regard, sans surcharge.
pub fn view(state: &State) -> Element<'_, Message> {
    let palette = state.resolved.palette;

    let save = if state.verrou.is_none() {
        ("Lecture seule", palette.warning)
    } else if state.editor.is_modified() {
        ("Non enregistré", palette.warning)
    } else {
        ("Enregistré", palette.success)
    };

    let (render, render_color, render_pastille): (String, iced::Color, bool) =
        if state.render.pending {
            ("Compilation…".to_string(), palette.text_muted, false)
        } else if !state.render.errors.is_empty() {
            let suffixe = if state.render.apercu_perime() {
                " — aperçu ancien"
            } else {
                ""
            };
            (
                format!("{} erreur(s){suffixe}", state.render.errors.len()),
                palette.danger,
                true,
            )
        } else if state.render.source_modifiee
            || state.render.recompiler
            || state.render.changed_at.is_some()
        {
            ("Non à jour".to_string(), palette.warning, true)
        } else if !state.render.warnings.is_empty() {
            (
                format!("{} avertissement(s)", state.render.warnings.len()),
                palette.warning,
                true,
            )
        } else if state.render.done {
            if state.mode == crate::app::state::ModeVue::Rendu
                && (state.render.export_en_cours
                    || state.render.lecteur.is_none()
                    || state.render.lecteur_empreinte.as_deref()
                        != Some(state.render.content.as_str()))
            {
                ("Actualisation…".to_string(), palette.text_muted, false)
            } else {
                ("Document prêt".to_string(), palette.success, false)
            }
        } else {
            (String::new(), palette.text_muted, false)
        };

    let mut bar = row![].spacing(14).align_y(Alignment::Center);

    let doc_label = {
        let nom = state.editor.filename();
        if nom == "document.tw" || nom.is_empty() {
            let projet = state.project.name.trim();
            if projet.is_empty() {
                "Document principal".to_string()
            } else {
                projet.to_string()
            }
        } else {
            nom.to_string()
        }
    };

    bar = bar.push(
        row![
            theme::icon(
                lucide_icons::iced::icon_file_text::<Theme>(),
                12.0,
                palette.text_muted,
            ),
            palette
                .label(doc_label)
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        ]
        .spacing(5)
        .align_y(Alignment::Center),
    );

    let norme = libelle_norme(
        state
            .project
            .dir
            .join(crate::mise_en_page::REGLAGES)
            .is_file(),
        &state.norme_document,
    );
    bar = bar.push(
        button(
            row![
                theme::icon(
                    lucide_icons::iced::icon_file_cog::<Theme>(),
                    12.0,
                    palette.text_muted,
                ),
                palette
                    .label(norme)
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
        )
        .on_press(Message::MiseEnPageOuvrir)
        .padding([2, 6])
        .style(move |_, s| theme::bouton_discret(s, palette)),
    );

    if state.verrou.is_none() {
        bar = bar.push(theme::infobulle(
            palette,
            button(theme::pastille(palette, "Lecture seule", palette.warning))
                .on_press(Message::ReessayerVerrou)
                .padding(0)
                .style(move |_, s| theme::bouton_discret(s, palette)),
            "Cliquer pour réessayer de prendre le verrou",
            tooltip::Position::Top,
        ));
    }

    bar = bar.push(
        palette
            .label(state.atelier.nom())
            .size(theme::jetons::CHAPEAU)
            .color(palette.text_muted),
    );

    if state.mode == crate::app::state::ModeVue::Rendu || state.espace.grille.len() > 1 {
        let suivi = state.layout.follow_preview;
        bar = bar.push(theme::infobulle(
            palette,
            button(
                palette
                    .label(if suivi { "Suivi ON" } else { "Suivi OFF" })
                    .size(theme::jetons::CHAPEAU)
                    .color(if suivi {
                        palette.accent
                    } else {
                        palette.text_muted
                    }),
            )
            .on_press(Message::TogglePreviewSync)
            .padding([2, 6])
            .style(move |_, s| theme::bouton_discret(s, palette)),
            "Synchroniser le défilement avec l'aperçu (Ctrl+Maj+L)",
            iced::widget::tooltip::Position::Top,
        ));
    }

    if let Some(note) = state.note.as_ref() {
        let couleur = if note.erreur {
            palette.danger
        } else {
            palette.success
        };
        bar = bar.push(
            row![
                iced::widget::container(theme::pastille(palette, note.texte.clone(), couleur))
                    .max_width(420.0),
                theme::infobulle(
                    palette,
                    button(theme::icon(
                        lucide_icons::iced::icon_x::<Theme>(),
                        11.0,
                        palette.text_muted,
                    ))
                    .on_press(Message::NoteFermer)
                    .padding([1, 4])
                    .style(move |_, s| theme::bouton_discret(s, palette)),
                    "Fermer la notification",
                    iced::widget::tooltip::Position::Top,
                ),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        );
    }

    if state.note.is_none()
        && let Some(etat) = state.export_status.as_ref()
        && !etat.is_empty()
    {
        bar = bar.push(
            palette
                .label(etat.clone())
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    }

    bar = bar.push(space::horizontal().width(Length::Fill));

    if state.mode != crate::app::state::ModeVue::Rendu {
        let (ligne_curseur, col_curseur) = state.editor.editor.cursor_position();
        bar = bar.push(
            palette
                .label(format!(
                    "Ligne {} · Col {}",
                    ligne_curseur + 1,
                    col_curseur + 1
                ))
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    }

    let total = state.word_count();
    let selection = state.selection_word_count();
    let libelle = match selection {
        Some(n) => format!(
            "{} sélectionné{} · {}",
            crate::ui::compteur::libelle_mots(n),
            if n > 1 { "s" } else { "" },
            crate::ui::compteur::libelle_mots(total),
        ),
        None => crate::ui::compteur::libelle_mots(total),
    };
    let actif = state.compteur_ouvert || selection.is_some();
    let personnalise = state.comptage.est_personnalise();
    let couleur_texte = if actif {
        palette.accent
    } else {
        palette.text_muted
    };

    let mut contenu_compteur = row![].spacing(5).align_y(Alignment::Center);
    if personnalise {
        contenu_compteur = contenu_compteur.push(theme::icon(
            lucide_icons::iced::icon_sliders_horizontal::<Theme>(),
            11.0,
            couleur_texte,
        ));
    }
    contenu_compteur = contenu_compteur.push(
        palette
            .label(libelle)
            .size(theme::jetons::DETAIL)
            .color(couleur_texte),
    );
    contenu_compteur = contenu_compteur.push(theme::icon(
        if state.compteur_ouvert {
            lucide_icons::iced::icon_chevron_down::<Theme>()
        } else {
            lucide_icons::iced::icon_chevron_up::<Theme>()
        },
        10.0,
        couleur_texte,
    ));

    let bouton_compteur = theme::infobulle(
        palette,
        button(contenu_compteur)
            .on_press(Message::CompteurBasculer)
            .padding([2, 8])
            .style(move |_, s| theme::bouton_pilule(s, palette, actif)),
        "Cliquer pour personnaliser le compteur de mots",
        tooltip::Position::Top,
    );

    bar = bar.push(bouton_compteur);

    if !render.is_empty() {
        let indicateur: Element<'_, Message> = if render_pastille {
            theme::pastille(palette, render, render_color)
        } else {
            palette
                .label(render)
                .size(theme::jetons::DETAIL)
                .color(render_color)
                .into()
        };

        if !state.render.errors.is_empty() || !state.render.warnings.is_empty() {
            bar = bar.push(theme::infobulle(
                palette,
                button(indicateur)
                    .on_press(Message::TogglePreview)
                    .padding(0)
                    .style(move |_, s| theme::bouton_discret(s, palette)),
                "Ouvrir l'aperçu et afficher les diagnostics",
                tooltip::Position::Top,
            ));
        } else {
            bar = bar.push(indicateur);
        }
    }

    let temoin_enregistrement = row![
        container(Space::new().width(7.0).height(7.0)).style(move |_| container::Style {
            background: Some(save.1.into()),
            border: iced::Border {
                radius: theme::jetons::RAYON_PILULE.into(),
                ..Default::default()
            },
            ..Default::default()
        }),
        palette
            .label(save.0)
            .size(theme::jetons::DETAIL)
            .color(save.1),
    ]
    .spacing(5)
    .align_y(Alignment::Center);

    if state.editor.is_modified() {
        bar = bar.push(theme::infobulle(
            palette,
            button(temoin_enregistrement)
                .on_press(Message::SaveFile)
                .padding([2, 6])
                .style(move |_, s| theme::bouton_discret(s, palette)),
            "Enregistrer maintenant (Ctrl+S)",
            tooltip::Position::Top,
        ));
    } else {
        bar = bar.push(temoin_enregistrement);
    }

    column![
        theme::separateur_horizontal(palette),
        container(bar)
            .width(Length::Fill)
            .height(Length::Fixed(BAR_HEIGHT - 1.0))
            .padding([0, 14])
            .center_y(BAR_HEIGHT - 1.0)
            .style(move |_| container::Style {
                background: Some(palette.surface.into()),
                ..Default::default()
            }),
    ]
    .width(Length::Fill)
    .height(Length::Fixed(BAR_HEIGHT))
    .into()
}

#[cfg(test)]
mod tests {
    use super::libelle_norme;

    #[test]
    fn le_fichier_de_normes_est_nomme_meme_sans_norme_de_bibliotheque() {
        assert_eq!(libelle_norme(true, ""), "Norme : personnalisée");
        assert_eq!(libelle_norme(true, "Thèse"), "Norme : Thèse");
        assert_eq!(
            libelle_norme(false, ""),
            "Norme : Standard (non enregistrée)"
        );
    }
}
