//! La barre de recherche et de remplacement.
//!
//! Outil discret et non modal, ancré en haut à droite au-dessus du document :
//! il n'intercepte jamais les clics extérieurs et laisse la lecture libre.
//! Le remplacement et la liste détaillée des occurrences se déplient à la
//! demande pour ne pas encombrer l'espace d'écriture.

use crate::app::Message;
use crate::ui::theme;
use iced::widget::{Space, button, column, container, row, scrollable, tooltip};
use iced::{Alignment, Element, Length, Theme};

/// Largeur compacte de la carte flottante.
const LARGEUR: f32 = 440.0;

/// L'identifiant du champ du motif : la recherche s'ouvre sur lui.
pub fn id_du_motif() -> iced::widget::Id {
    iced::widget::Id::new("recherche-motif")
}

/// La barre, quand la recherche est ouverte.
pub fn view(state: &crate::app::State) -> Element<'_, Message> {
    let Some(etat) = state.recherche.as_ref() else {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    };

    let palette = state.resolved.palette;
    let mode_regex = etat.mode_regex;
    let portee_projet = etat.portee_projet;
    let remplacer_ouvert = etat.remplacer_ouvert && !portee_projet;
    let liste_visible = portee_projet || (etat.liste_ouverte && !etat.liste_document.is_empty());

    let compte = if portee_projet {
        if etat.motif.is_empty() {
            String::new()
        } else {
            etat.resultats_projet.len().to_string()
        }
    } else if etat.occurrences.is_empty() {
        if etat.motif.is_empty() {
            String::new()
        } else {
            "0".to_string()
        }
    } else {
        format!("{}/{}", etat.courante + 1, etat.occurrences.len())
    };

    let motif = theme::champ(
        palette,
        if mode_regex {
            "Expression régulière…"
        } else if portee_projet {
            "Chercher dans le projet…"
        } else {
            "Rechercher…"
        },
        &etat.motif,
    )
    .id(id_du_motif())
    .on_input(Message::RechercheMotif)
    .on_submit(Message::RechercheSuivant)
    .padding([5, 8])
    .width(Length::Fill);

    let mut ligne = row![].spacing(3).align_y(Alignment::Center);

    if !portee_projet {
        ligne = ligne.push(theme::infobulle(
            palette,
            button(theme::icon(
                if remplacer_ouvert {
                    lucide_icons::iced::icon_chevron_down::<Theme>()
                } else {
                    lucide_icons::iced::icon_chevron_right::<Theme>()
                },
                13.0,
                if remplacer_ouvert {
                    palette.accent
                } else {
                    palette.text_muted
                },
            ))
            .on_press(Message::RechercheBasculerRemplacer)
            .padding([4, 5])
            .style(move |_, s| theme::bouton_discret(s, palette)),
            if remplacer_ouvert {
                "Masquer le remplacement"
            } else {
                "Remplacer"
            },
            tooltip::Position::Bottom,
        ));
    }

    ligne = ligne.push(motif);

    if !compte.is_empty() {
        let couleur_compte = if compte == "0" {
            palette.danger
        } else {
            palette.text_muted
        };
        ligne = ligne.push(
            container(
                palette
                    .label(compte)
                    .size(theme::jetons::DETAIL)
                    .color(couleur_compte),
            )
            .padding([0, 4]),
        );
    }

    if !portee_projet {
        ligne = ligne.push(theme::infobulle(
            palette,
            button(theme::icon(
                lucide_icons::iced::icon_arrow_up::<Theme>(),
                12.0,
                palette.text_muted,
            ))
            .on_press(Message::RecherchePrecedent)
            .padding([4, 5])
            .style(move |_, s| theme::bouton_discret(s, palette)),
            "Précédent (Maj+F3)",
            tooltip::Position::Bottom,
        ));
        ligne = ligne.push(theme::infobulle(
            palette,
            button(theme::icon(
                lucide_icons::iced::icon_arrow_down::<Theme>(),
                12.0,
                palette.text_muted,
            ))
            .on_press(Message::RechercheSuivant)
            .padding([4, 5])
            .style(move |_, s| theme::bouton_discret(s, palette)),
            "Suivant (Entrée / F3)",
            tooltip::Position::Bottom,
        ));
    }

    ligne = ligne.push(theme::infobulle(
        palette,
        button(palette.label("Aa").size(theme::jetons::DETAIL))
            .on_press(Message::RechercheBasculerCasse)
            .padding([3, 6])
            .style(move |_, s| theme::bouton_pilule(s, palette, etat.respecter_casse)),
        "Respecter la casse",
        tooltip::Position::Bottom,
    ));

    ligne = ligne.push(theme::infobulle(
        palette,
        button(palette.label("Mot").size(theme::jetons::DETAIL))
            .on_press(Message::RechercheBasculerMotEntier)
            .padding([3, 6])
            .style(move |_, s| theme::bouton_pilule(s, palette, etat.mot_entier)),
        "Mot entier uniquement",
        tooltip::Position::Bottom,
    ));

    ligne = ligne.push(theme::infobulle(
        palette,
        button(palette.label(".*").size(theme::jetons::DETAIL))
            .on_press(Message::RechercheBasculerMode)
            .padding([3, 6])
            .style(move |_, s| theme::bouton_pilule(s, palette, mode_regex)),
        if mode_regex {
            "Mode regex actif (cliquer pour texte littéral)"
        } else {
            "Expression régulière"
        },
        tooltip::Position::Bottom,
    ));

    ligne = ligne.push(theme::infobulle(
        palette,
        button(
            palette
                .label(if portee_projet { "Projet" } else { "Doc" })
                .size(theme::jetons::DETAIL),
        )
        .on_press(Message::RechercheBasculerPortee)
        .padding([3, 6])
        .style(move |_, s| theme::bouton_pilule(s, palette, portee_projet)),
        if portee_projet {
            "Mode projet actif (cliquer pour limiter au document)"
        } else {
            "Chercher dans tout le projet"
        },
        tooltip::Position::Bottom,
    ));

    if !portee_projet && !etat.liste_document.is_empty() {
        let ouverte = etat.liste_ouverte;
        ligne = ligne.push(theme::infobulle(
            palette,
            button(theme::icon(
                lucide_icons::iced::icon_list_ordered::<Theme>(),
                12.0,
                if ouverte {
                    palette.accent
                } else {
                    palette.text_muted
                },
            ))
            .on_press(Message::RechercheBasculerListe)
            .padding([4, 5])
            .style(move |_, s| theme::bouton_pilule(s, palette, ouverte)),
            if ouverte {
                "Masquer la liste des occurrences"
            } else {
                "Afficher la liste des occurrences"
            },
            tooltip::Position::Bottom,
        ));
    }

    ligne = ligne.push(theme::infobulle(
        palette,
        button(theme::icon(
            lucide_icons::iced::icon_x::<Theme>(),
            13.0,
            palette.text_muted,
        ))
        .on_press(Message::RechercheFermer)
        .padding([4, 5])
        .style(move |_, s| theme::bouton_discret(s, palette)),
        "Fermer (Échap)",
        tooltip::Position::Bottom,
    ));

    let mut corps = column![ligne].spacing(6);

    if remplacer_ouvert {
        let placeholder = if mode_regex {
            "Remplacer par ($1 = groupe)…"
        } else {
            "Remplacer par…"
        };
        let ligne_remplacer = row![
            theme::champ(palette, placeholder, &etat.remplacement)
                .on_input(Message::RechercheRemplacement)
                .on_submit(Message::RechercheRemplacer)
                .padding([5, 8])
                .width(Length::Fill),
            button(palette.label("Remplacer").size(theme::jetons::DETAIL))
                .on_press(Message::RechercheRemplacer)
                .padding(theme::jetons::PAD_BOUTON_COMPACT)
                .style(move |_, s| theme::bouton_secondaire(s, palette)),
            theme::infobulle(
                palette,
                button(palette.label("Tout").size(theme::jetons::DETAIL))
                    .on_press(Message::RechercheRemplacerTout)
                    .padding(theme::jetons::PAD_BOUTON_COMPACT)
                    .style(move |_, s| theme::bouton_secondaire(s, palette)),
                "Remplacer toutes les occurrences",
                tooltip::Position::Bottom,
            ),
        ]
        .spacing(4)
        .align_y(Alignment::Center);

        corps = corps.push(ligne_remplacer);

        if let Some((avant, apres)) = etat.apercu.get(etat.courante) {
            corps = corps.push(
                palette
                    .label(format!("« {avant} » → « {apres} »"))
                    .size(theme::jetons::CHAPEAU)
                    .color(palette.text_muted),
            );
        }
    }

    if let Some(erreur) = etat.erreur.as_ref() {
        corps = corps.push(
            palette
                .label(erreur)
                .size(theme::jetons::DETAIL)
                .color(palette.danger),
        );
    }

    if liste_visible {
        if portee_projet {
            if etat.resultats_projet.is_empty() {
                if !etat.motif.is_empty() {
                    corps = corps.push(theme::separateur_horizontal(palette));
                    corps = corps.push(
                        palette
                            .label("Aucune occurrence dans le projet.")
                            .size(theme::jetons::DETAIL)
                            .color(palette.text_muted),
                    );
                }
            } else {
                let mut liste = column![].spacing(2);
                for resultat in etat.resultats_projet.iter().take(200) {
                    liste = liste.push(
                        button(
                            column![
                                palette
                                    .label_gras(format!("{}:{}", resultat.chemin, resultat.ligne))
                                    .size(theme::jetons::CHAPEAU)
                                    .color(palette.accent),
                                palette
                                    .label(resultat.extrait.clone())
                                    .size(theme::jetons::DETAIL)
                                    .color(palette.text),
                            ]
                            .spacing(1),
                        )
                        .on_press(Message::RechercheProjetOuvrir(
                            resultat.chemin.clone(),
                            resultat.debut,
                            resultat.fin,
                        ))
                        .padding([4, 6])
                        .width(Length::Fill)
                        .style(move |_, s| theme::bouton_liste(s, palette, false)),
                    );
                }
                if etat.resultats_projet.len() > 200 {
                    liste = liste.push(
                        palette
                            .label(format!(
                                "… et {} autre(s) résultat(s)",
                                etat.resultats_projet.len() - 200
                            ))
                            .size(theme::jetons::CHAPEAU)
                            .color(palette.text_muted),
                    );
                }
                corps = corps.push(theme::separateur_horizontal(palette));
                corps = corps.push(
                    container(scrollable(liste))
                        .max_height((state.window_size.height - 200.0).clamp(100.0, 220.0))
                        .width(Length::Fill),
                );
            }
        } else {
            let mut liste = column![].spacing(2);
            for (rang, occurrence) in etat.liste_document.iter().take(40).enumerate() {
                let courant = rang == etat.courante;
                let couleur = if courant {
                    palette.accent
                } else {
                    palette.text_muted
                };
                liste = liste.push(
                    button(
                        palette
                            .label(format!(
                                "L{}:{} — {}",
                                occurrence.ligne, occurrence.colonne, occurrence.extrait
                            ))
                            .size(theme::jetons::DETAIL)
                            .color(couleur),
                    )
                    .on_press(Message::RechercheAller(rang))
                    .padding([3, 6])
                    .width(Length::Fill)
                    .style(move |_, s| theme::bouton_liste(s, palette, courant)),
                );
            }
            if etat.liste_document.len() > 40 {
                liste = liste.push(
                    palette
                        .label(format!(
                            "… et {} autre(s) occurrence(s)",
                            etat.liste_document.len() - 40
                        ))
                        .size(theme::jetons::CHAPEAU)
                        .color(palette.text_muted),
                );
            }
            corps = corps.push(theme::separateur_horizontal(palette));
            corps = corps.push(
                container(scrollable(liste))
                    .max_height((state.window_size.height - 200.0).clamp(90.0, 180.0))
                    .width(Length::Fill),
            );
        }
    }

    let largeur = LARGEUR.min((state.window_size.width - 32.0).max(260.0));
    let carte = container(corps)
        .padding([7, 9])
        .width(Length::Fixed(largeur))
        .style(theme::panneau(palette));

    // Ancrée en haut à droite sous la barre d'outils : jamais de voile,
    // laisse le panneau latéral et la zone de rédaction dégagés.
    container(carte)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced::alignment::Horizontal::Right)
        .align_y(iced::alignment::Vertical::Top)
        .padding(iced::Padding {
            top: 48.0,
            right: 16.0,
            bottom: 16.0,
            left: 16.0,
        })
        .into()
}
