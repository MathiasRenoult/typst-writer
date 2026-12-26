//! La bibliothèque : une page éditoriale complète pour parcourir, organiser,
//! chercher et exporter ses projets, rangés sur leurs étagères.

use crate::app::Message;
use crate::app::State;
use crate::app::message::FormatExport;
use crate::app::state::{AffichageBibliotheque, TriBibliotheque};
use crate::project::Project;
use crate::ui::theme::{self, Palette};
use iced::widget::{
    Space, button, column, container, image, mouse_area, row, scrollable, stack, text_input,
    tooltip,
};
use iced::{Alignment, Element, Length, Padding, Theme};
use std::collections::HashMap;

// Les poignées d'image restent stables entre deux vues. Recréer une poignée
// à chaque image oblige le moteur graphique à réimporter la couverture.
thread_local! {
    static COUVERTURES: std::cell::RefCell<HashMap<String, (u64, image::Handle)>> =
        std::cell::RefCell::new(HashMap::new());
}

fn couverture(state: &State, nom: &str) -> Option<image::Handle> {
    let (_, pixels, largeur, hauteur) = state.vignettes.iter().find(|(cle, ..)| cle == nom)?;
    let empreinte = *state.vignettes_empreintes.get(nom)?;

    COUVERTURES.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache.retain(|cle, _| state.projects.iter().any(|projet| projet.name == *cle));
        let entree = cache.entry(nom.to_string()).or_insert_with(|| {
            (
                empreinte,
                image::Handle::from_rgba(*largeur, *hauteur, pixels.clone()),
            )
        });
        if entree.0 != empreinte {
            *entree = (
                empreinte,
                image::Handle::from_rgba(*largeur, *hauteur, pixels.clone()),
            );
        }
        Some(entree.1.clone())
    })
}

/// Largeur du rail de navigation latéral sur fenêtre confortable.
const LARGEUR_RAIL: f32 = 240.0;
/// Seuil sous lequel le rail cède la place à une barre de filtres horizontale.
const SEUIL_RAIL: f32 = 840.0;

// Proportions A4 exactes (210 / 297 ≈ 140 / 198).
const LARGEUR_APERCU: f32 = 140.0;
const HAUTEUR_APERCU: f32 = 198.0;
const LARGEUR_CARTE: f32 = 212.0;
const PAS_GRILLE: f32 = 18.0;

/// Nombre de cartes par rangée dans une largeur disponible donnée.
fn nombre_de_colonnes(largeur: f32) -> usize {
    (((largeur - 64.0) / (LARGEUR_CARTE + PAS_GRILLE)).floor() as usize).max(1)
}

/// Formate un nombre avec des espaces fines insécables pour les milliers.
fn formater_nombre(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push('\u{202f}');
        }
        out.push(ch);
    }
    out
}

/// Libellé de volume concis pour une carte de projet.
fn libelle_mots(mots: usize) -> String {
    match mots {
        0 => "Vide".to_string(),
        1 => "1 mot".to_string(),
        n => format!("{} mots", formater_nombre(n)),
    }
}

/// Date de dernière modification lisible en français, sans lourdeur.
fn formater_date(epoch: u64, maintenant: i64) -> String {
    if epoch == 0 {
        return "—".to_string();
    }
    let Ok(date) = time::OffsetDateTime::from_unix_timestamp(epoch as i64) else {
        return "—".to_string();
    };
    let Ok(actuel) = time::OffsetDateTime::from_unix_timestamp(maintenant) else {
        return "—".to_string();
    };
    let jours = (actuel.date() - date.date()).whole_days();
    match jours {
        d if d <= 0 => "Aujourd'hui".to_string(),
        1 => "Hier".to_string(),
        2..=6 => format!("Il y a {jours} j"),
        _ => {
            let mois = match date.month() {
                time::Month::January => "janv.",
                time::Month::February => "févr.",
                time::Month::March => "mars",
                time::Month::April => "avr.",
                time::Month::May => "mai",
                time::Month::June => "juin",
                time::Month::July => "juil.",
                time::Month::August => "août",
                time::Month::September => "sept.",
                time::Month::October => "oct.",
                time::Month::November => "nov.",
                time::Month::December => "déc.",
            };
            if date.year() == actuel.year() {
                format!("{} {mois}", date.day())
            } else {
                format!("{} {mois} {}", date.day(), date.year())
            }
        }
    }
}

/// Coupe proprement un nom trop long pour garder les cartes alignées.
fn abreger_nom(nom: &str, max: usize) -> String {
    if nom.chars().count() <= max {
        return nom.to_string();
    }
    let coupe: String = nom.chars().take(max.saturating_sub(1)).collect();
    format!("{}…", coupe.trim_end())
}

/// Indique si un projet correspond à la requête de recherche (nom ou étagère).
fn correspond_recherche(projet: &Project, etagere: &str, requete: &str) -> bool {
    let q = requete.trim().to_lowercase();
    if q.is_empty() {
        return true;
    }
    projet.name.to_lowercase().contains(&q) || etagere.to_lowercase().contains(&q)
}

/// Trie une tranche de projets selon le critère actif.
fn trier_projets(projets: &mut [&Project], tri: TriBibliotheque) {
    match tri {
        TriBibliotheque::Recents => {
            projets.sort_by(|a, b| {
                b.modified
                    .cmp(&a.modified)
                    .then_with(|| a.name.cmp(&b.name))
            });
        }
        TriBibliotheque::Nom => {
            projets.sort_by_key(|a| a.name.to_lowercase());
        }
        TriBibliotheque::Mots => {
            projets.sort_by(|a, b| b.words().cmp(&a.words()).then_with(|| a.name.cmp(&b.name)));
        }
    }
}

/// Petit bouton d'icône avec infobulle harmonisée.
fn icone_action<'a>(
    palette: Palette,
    icone: iced::widget::Text<'a, Theme>,
    aide: &'a str,
    message: Option<Message>,
    danger: bool,
) -> Element<'a, Message> {
    let couleur = if message.is_none() {
        iced::Color {
            a: 0.35,
            ..palette.text_muted
        }
    } else {
        palette.text_muted
    };
    let mut btn = button(theme::icon(icone, 14.0, couleur)).padding([5, 6]);
    if let Some(msg) = message {
        btn = btn.on_press(msg);
    }
    let btn = btn.style(move |_, statut| {
        if danger {
            theme::bouton_danger(statut, palette)
        } else {
            theme::bouton_discret(statut, palette)
        }
    });
    theme::infobulle(palette, btn, aide, tooltip::Position::Bottom).into()
}

/// Couverture stylisée lorsqu'aucune miniature PDF/image n'est encore prête.
fn couverture_papier<'a>(palette: Palette, projet: &'a Project) -> Element<'a, Message> {
    let papier = theme::melange(palette.surface, palette.background, 0.35);
    let ligne = |largeur: f32, opacite: f32| {
        container(Space::new().height(3.0))
            .width(Length::Fixed(largeur))
            .style(move |_| container::Style {
                background: Some(
                    iced::Color {
                        a: opacite,
                        ..palette.text_muted
                    }
                    .into(),
                ),
                border: iced::Border {
                    radius: 2.0.into(),
                    ..Default::default()
                },
                ..Default::default()
            })
    };

    let barre_accent = container(Space::new().height(3.0))
        .width(Length::Fixed(32.0))
        .style(move |_| container::Style {
            background: Some(palette.accent.into()),
            border: iced::Border {
                radius: 2.0.into(),
                ..Default::default()
            },
            ..Default::default()
        });

    let corps = column![
        barre_accent,
        Space::new().height(8),
        palette
            .label_gras(abreger_nom(&projet.name, 16))
            .size(theme::jetons::DETAIL)
            .color(palette.text),
        Space::new().height(10),
        ligne(96.0, 0.28),
        ligne(84.0, 0.22),
        ligne(90.0, 0.22),
        ligne(64.0, 0.18),
        Space::new().height(Length::Fill),
        row![
            theme::icon(
                lucide_icons::iced::icon_file_text::<Theme>(),
                12.0,
                iced::Color {
                    a: 0.55,
                    ..palette.text_muted
                },
            ),
            palette
                .label(libelle_mots(projet.words()))
                .size(theme::jetons::CHAPEAU)
                .color(palette.text_muted),
        ]
        .spacing(5)
        .align_y(Alignment::Center),
    ]
    .spacing(5)
    .padding(14)
    .width(Length::Fixed(LARGEUR_APERCU))
    .height(Length::Fixed(HAUTEUR_APERCU));

    container(corps)
        .width(Length::Fixed(LARGEUR_APERCU))
        .height(Length::Fixed(HAUTEUR_APERCU))
        .style(move |_| container::Style {
            background: Some(papier.into()),
            border: iced::Border {
                color: palette.border,
                width: 1.0,
                radius: 4.0.into(),
            },
            shadow: theme::ombre_feuille(),
            ..Default::default()
        })
        .into()
}

/// Carte de projet en vue Grille.
fn carte_projet<'a>(
    state: &'a State,
    projet: &'a Project,
    etagere: &str,
    afficher_etagere: bool,
    maintenant: i64,
) -> Element<'a, Message> {
    let palette = state.resolved.palette;
    let selectionne = state.selection_projets.contains(&projet.dir);
    let est_ouvert = projet.dir == state.project.dir;
    let en_glisse = state.drag_projet_en_cours() == Some(projet.name.as_str());
    let survole = state.bibliotheque_survol_carte.as_deref() == Some(projet.dir.as_path());
    let mode_selection = !state.selection_projets.is_empty();

    let feuille: Element<'a, Message> = match couverture(state, &projet.name) {
        Some(poignee) => container(
            image(poignee)
                .width(Length::Fixed(LARGEUR_APERCU))
                .height(Length::Fixed(HAUTEUR_APERCU)),
        )
        .style(move |_| container::Style {
            border: iced::Border {
                color: iced::Color {
                    a: 0.5,
                    ..palette.border
                },
                width: 1.0,
                radius: 4.0.into(),
            },
            shadow: theme::ombre_feuille(),
            ..Default::default()
        })
        .into(),
        None => couverture_papier(palette, projet),
    };

    // Cadre de présentation de la couverture (légèrement creusé).
    let cadre_couverture = container(feuille)
        .center_x(Length::Fill)
        .center_y(Length::Fixed(HAUTEUR_APERCU + 24.0))
        .style(move |_| container::Style {
            background: Some(
                if selectionne {
                    theme::teinte(palette.surface, palette.accent, 0.12)
                } else {
                    theme::melange(palette.background, palette.surface, 0.45)
                }
                .into(),
            ),
            border: iced::Border {
                radius: iced::border::Radius {
                    top_left: theme::jetons::RAYON - 1.0,
                    top_right: theme::jetons::RAYON - 1.0,
                    bottom_right: 0.0,
                    bottom_left: 0.0,
                },
                ..Default::default()
            },
            ..Default::default()
        });

    // Zone cliquable principale : couverture + titre + métadonnées.
    let mut infos_meta = row![
        palette
            .label(libelle_mots(projet.words()))
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        palette
            .label("·")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        palette
            .label(formater_date(projet.modified, maintenant))
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(5)
    .align_y(Alignment::Center);

    if projet.bibliography_entries > 0 {
        infos_meta = infos_meta
            .push(
                palette
                    .label("·")
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            )
            .push(
                palette
                    .label(format!("{} réf.", projet.bibliography_entries))
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            );
    }

    let mut corps_texte = column![
        palette
            .label_gras(abreger_nom(&projet.name, 22))
            .size(theme::jetons::SAILLANT)
            .color(if est_ouvert {
                palette.accent
            } else {
                palette.text
            }),
        infos_meta,
    ]
    .spacing(4)
    .padding(Padding {
        top: 10.0,
        right: 12.0,
        bottom: 6.0,
        left: 12.0,
    });

    if afficher_etagere && !etagere.is_empty() {
        corps_texte = corps_texte.push(theme::pastille(
            palette,
            abreger_nom(etagere, 18),
            palette.text_muted,
        ));
    }

    let contenu_carte =
        container(column![cadre_couverture, corps_texte].spacing(0)).width(Length::Fill);

    // Superposition des repères en coin de couverture (case de sélection + badge « Ouvert »).
    let case_selection: Element<'a, Message> = if selectionne || survole || mode_selection {
        let coche: Element<'a, Message> = if selectionne {
            theme::icon(
                lucide_icons::iced::icon_check::<Theme>(),
                12.0,
                theme::lisible_sur(palette.accent),
            )
            .into()
        } else {
            Space::new().width(12.0).height(12.0).into()
        };
        button(container(coche).center_x(22.0).center_y(22.0))
            .on_press(Message::BibliothequeSelectionBasculer(projet.dir.clone()))
            .width(Length::Fixed(22.0))
            .height(Length::Fixed(22.0))
            .padding(0)
            .style(move |_, statut| {
                let fond = if selectionne {
                    palette.accent
                } else if matches!(statut, button::Status::Hovered) {
                    palette.surface_hover
                } else {
                    iced::Color {
                        a: 0.85,
                        ..palette.surface
                    }
                };
                button::Style {
                    background: Some(fond.into()),
                    border: iced::Border {
                        color: if selectionne || matches!(statut, button::Status::Hovered) {
                            palette.accent
                        } else {
                            palette.border
                        },
                        width: 1.5,
                        radius: theme::jetons::RAYON_PETIT.into(),
                    },
                    ..Default::default()
                }
            })
            .into()
    } else {
        Space::new().width(0.0).height(0.0).into()
    };

    let badge_ouvert: Element<'a, Message> = if est_ouvert {
        container(
            palette
                .label_gras("Ouvert")
                .size(theme::jetons::CHAPEAU)
                .color(theme::lisible_sur(palette.accent)),
        )
        .padding([3, 8])
        .style(move |_| container::Style {
            background: Some(palette.accent.into()),
            border: iced::Border {
                radius: theme::jetons::RAYON_PILULE.into(),
                ..Default::default()
            },
            shadow: theme::ombre_carte(),
            ..Default::default()
        })
        .into()
    } else {
        Space::new().width(0.0).height(0.0).into()
    };

    let surcouche_coins = container(
        row![
            case_selection,
            Space::new().width(Length::Fill),
            badge_ouvert
        ]
        .align_y(Alignment::Center),
    )
    .padding(8)
    .width(Length::Fill);

    let interaction = if state.drag_projet_en_cours().is_some() {
        iced::mouse::Interaction::Grabbing
    } else {
        iced::mouse::Interaction::Pointer
    };
    let corps_interactif = stack![
        mouse_area(contenu_carte)
            .on_press(Message::DragCommencer(projet.name.clone()))
            .interaction(interaction),
        surcouche_coins,
    ];

    // Pied d'actions discret : miniature, renommer, corbeille.
    let pied = container(
        row![
            icone_action(
                palette,
                lucide_icons::iced::icon_image::<Theme>(),
                "Changer la miniature",
                Some(Message::MiniatureChoisir(projet.dir.clone())),
                false,
            ),
            icone_action(
                palette,
                lucide_icons::iced::icon_copy::<Theme>(),
                "Dupliquer le projet",
                Some(Message::ProjetDupliquer(projet.dir.clone())),
                false,
            ),
            icone_action(
                palette,
                lucide_icons::iced::icon_pencil::<Theme>(),
                "Renommer le projet",
                Some(Message::ProjetRenommer(projet.dir.clone())),
                false,
            ),
            Space::new().width(Length::Fill),
            icone_action(
                palette,
                lucide_icons::iced::icon_trash_2::<Theme>(),
                "Mettre à la corbeille",
                Some(Message::ProjetSupprimer(projet.dir.clone())),
                true,
            ),
        ]
        .spacing(2)
        .align_y(Alignment::Center),
    )
    .padding([4, 8]);

    let carte = container(
        column![
            corps_interactif,
            theme::separateur_horizontal(palette),
            pied,
        ]
        .spacing(0),
    )
    .width(Length::Fixed(LARGEUR_CARTE))
    .style(move |_| container::Style {
        background: Some(
            if selectionne {
                theme::teinte(palette.surface, palette.accent, 0.08)
            } else if survole {
                palette.surface_hover
            } else {
                palette.surface
            }
            .into(),
        ),
        border: iced::Border {
            color: if selectionne || en_glisse {
                palette.accent
            } else if est_ouvert || survole {
                theme::melange(palette.border, palette.accent, 0.55)
            } else {
                palette.border
            },
            width: if selectionne || en_glisse { 2.0 } else { 1.0 },
            radius: theme::jetons::RAYON.into(),
        },
        shadow: theme::ombre_carte(),
        ..Default::default()
    });

    mouse_area(carte)
        .on_enter(Message::SurvolCarteBibliotheque(Some(projet.dir.clone())))
        .on_exit(Message::SurvolCarteBibliotheque(None))
        .into()
}

/// Carte de création rapide en bout de rangée (vue Grille).
fn carte_creation<'a>(palette: Palette, etagere: String) -> Element<'a, Message> {
    let sous_titre = if etagere.is_empty() {
        "Document vierge".to_string()
    } else {
        format!("dans « {} »", abreger_nom(&etagere, 16))
    };

    let pastille_plus = container(theme::icon(
        lucide_icons::iced::icon_plus::<Theme>(),
        22.0,
        palette.accent,
    ))
    .center_x(Length::Fixed(46.0))
    .center_y(Length::Fixed(46.0))
    .style(move |_| container::Style {
        background: Some(theme::teinte(palette.surface, palette.accent, 0.16).into()),
        border: iced::Border {
            color: iced::Color {
                a: 0.35,
                ..palette.accent
            },
            width: 1.0,
            radius: theme::jetons::RAYON_PILULE.into(),
        },
        ..Default::default()
    });

    button(
        container(
            column![
                pastille_plus,
                Space::new().height(4),
                palette
                    .label_gras("Nouveau projet")
                    .size(theme::jetons::CORPS)
                    .color(palette.text),
                palette
                    .label(sous_titre)
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            ]
            .spacing(4)
            .align_x(Alignment::Center),
        )
        .center_x(Length::Fixed(LARGEUR_CARTE))
        .center_y(Length::Fixed(HAUTEUR_APERCU + 106.0)),
    )
    .on_press(Message::ProjetDepuisEtagere(etagere))
    .padding(0)
    .style(move |_, statut| {
        let survole = matches!(statut, button::Status::Hovered | button::Status::Pressed);
        button::Style {
            background: Some(
                if survole {
                    theme::teinte(palette.surface, palette.accent, 0.08)
                } else {
                    theme::melange(palette.background, palette.surface, 0.5)
                }
                .into(),
            ),
            text_color: palette.text,
            border: iced::Border {
                color: if survole {
                    palette.accent
                } else {
                    palette.border
                },
                width: 1.0,
                radius: theme::jetons::RAYON.into(),
            },
            ..Default::default()
        }
    })
    .into()
}

/// Rangée compacte de projet en vue Liste.
fn ligne_projet<'a>(
    state: &'a State,
    projet: &'a Project,
    etagere: &str,
    afficher_etagere: bool,
    maintenant: i64,
) -> Element<'a, Message> {
    let palette = state.resolved.palette;
    let selectionne = state.selection_projets.contains(&projet.dir);
    let est_ouvert = projet.dir == state.project.dir;
    let en_glisse = state.drag_projet_en_cours() == Some(projet.name.as_str());

    let coche: Element<'a, Message> = if selectionne {
        theme::icon(
            lucide_icons::iced::icon_check::<Theme>(),
            12.0,
            theme::lisible_sur(palette.accent),
        )
        .into()
    } else {
        Space::new().width(12.0).height(12.0).into()
    };

    let case = button(container(coche).center_x(20.0).center_y(20.0))
        .on_press(Message::BibliothequeSelectionBasculer(projet.dir.clone()))
        .width(Length::Fixed(20.0))
        .height(Length::Fixed(20.0))
        .padding(0)
        .style(move |_, statut| button::Style {
            background: Some(
                if selectionne {
                    palette.accent
                } else if matches!(statut, button::Status::Hovered) {
                    palette.surface_hover
                } else {
                    palette.background
                }
                .into(),
            ),
            border: iced::Border {
                color: if selectionne || matches!(statut, button::Status::Hovered) {
                    palette.accent
                } else {
                    palette.border
                },
                width: 1.5,
                radius: theme::jetons::RAYON_PETIT.into(),
            },
            ..Default::default()
        });

    let miniature: Element<'a, Message> = match couverture(state, &projet.name) {
        Some(poignee) => container(
            image(poignee)
                .width(Length::Fixed(28.0))
                .height(Length::Fixed(40.0)),
        )
        .style(move |_| container::Style {
            border: iced::Border {
                color: palette.border,
                width: 1.0,
                radius: 3.0.into(),
            },
            ..Default::default()
        })
        .into(),
        None => container(theme::icon(
            lucide_icons::iced::icon_file_text::<Theme>(),
            15.0,
            palette.text_muted,
        ))
        .center_x(Length::Fixed(28.0))
        .center_y(Length::Fixed(40.0))
        .style(move |_| container::Style {
            background: Some(theme::melange(palette.background, palette.surface, 0.5).into()),
            border: iced::Border {
                color: palette.border,
                width: 1.0,
                radius: 3.0.into(),
            },
            ..Default::default()
        })
        .into(),
    };

    let mut titre_ligne = row![
        palette
            .label_gras(projet.name.clone())
            .size(theme::jetons::SAILLANT)
            .color(if est_ouvert {
                palette.accent
            } else {
                palette.text
            }),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    if est_ouvert {
        titre_ligne = titre_ligne.push(theme::pastille(palette, "Ouvert", palette.accent));
    }
    if afficher_etagere && !etagere.is_empty() {
        titre_ligne = titre_ligne.push(theme::pastille(
            palette,
            etagere.to_string(),
            palette.text_muted,
        ));
    }

    let mut details = row![
        palette
            .label(libelle_mots(projet.words()))
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    if projet.bibliography_entries > 0 {
        details = details.push(
            palette
                .label(format!("{} réf.", projet.bibliography_entries))
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    }

    details = details.push(
        palette
            .label(formater_date(projet.modified, maintenant))
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    );

    let interaction = if state.drag_projet_en_cours().is_some() {
        iced::mouse::Interaction::Grabbing
    } else {
        iced::mouse::Interaction::Pointer
    };
    let zone_ouverture = mouse_area(
        container(
            row![
                miniature,
                column![titre_ligne, details].spacing(3).width(Length::Fill),
            ]
            .spacing(12)
            .align_y(Alignment::Center)
            .width(Length::Fill),
        )
        .padding([6, 4])
        .width(Length::Fill),
    )
    .on_press(Message::DragCommencer(projet.name.clone()))
    .interaction(interaction);

    let actions = row![
        icone_action(
            palette,
            lucide_icons::iced::icon_image::<Theme>(),
            "Changer la miniature",
            Some(Message::MiniatureChoisir(projet.dir.clone())),
            false,
        ),
        icone_action(
            palette,
            lucide_icons::iced::icon_copy::<Theme>(),
            "Dupliquer le projet",
            Some(Message::ProjetDupliquer(projet.dir.clone())),
            false,
        ),
        icone_action(
            palette,
            lucide_icons::iced::icon_pencil::<Theme>(),
            "Renommer le projet",
            Some(Message::ProjetRenommer(projet.dir.clone())),
            false,
        ),
        icone_action(
            palette,
            lucide_icons::iced::icon_trash_2::<Theme>(),
            "Mettre à la corbeille",
            Some(Message::ProjetSupprimer(projet.dir.clone())),
            true,
        ),
    ]
    .spacing(2)
    .align_y(Alignment::Center);

    container(
        row![case, zone_ouverture, actions]
            .spacing(10)
            .align_y(Alignment::Center)
            .width(Length::Fill),
    )
    .padding([6, 12])
    .width(Length::Fill)
    .style(move |_| container::Style {
        background: Some(
            if selectionne {
                theme::teinte(palette.surface, palette.accent, 0.10)
            } else {
                palette.surface
            }
            .into(),
        ),
        border: iced::Border {
            color: if selectionne || en_glisse {
                palette.accent
            } else if est_ouvert {
                theme::melange(palette.border, palette.accent, 0.45)
            } else {
                palette.border
            },
            width: if selectionne || en_glisse { 1.5 } else { 1.0 },
            radius: theme::jetons::RAYON_CONTROLE.into(),
        },
        ..Default::default()
    })
    .into()
}

/// Rail de navigation latéral : étagères, création d'étagère et raccourcis d'import.
fn rail_lateral<'a>(
    state: &'a State,
    palette: Palette,
    noms_etageres: &[String],
    comptes: &HashMap<String, usize>,
    nb_sans_etagere: usize,
    total_mots: usize,
) -> Element<'a, Message> {
    let total_projets = state.projects.len();

    // En-tête de marque du rail.
    let embleme = container(theme::icon(
        lucide_icons::iced::icon_library::<Theme>(),
        18.0,
        palette.accent,
    ))
    .center_x(Length::Fixed(34.0))
    .center_y(Length::Fixed(34.0))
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

    let entete_rail = row![
        embleme,
        column![
            palette
                .label_gras("Bibliothèque")
                .size(theme::jetons::TITRE),
            palette
                .label(format!(
                    "{total_projets} projet{} · {}",
                    if total_projets > 1 { "s" } else { "" },
                    libelle_mots(total_mots)
                ))
                .size(theme::jetons::CHAPEAU)
                .color(palette.text_muted),
        ]
        .spacing(2),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    // Bouton d'action principal : crée sur l'étagère filtrée si elle est nommée.
    let msg_creer = match state.bibliotheque_filtre.as_deref() {
        Some(nom) if !nom.is_empty() => Message::ProjetDepuisEtagere(nom.to_string()),
        _ => Message::ProjetCreer,
    };
    let bouton_nouveau = button(
        row![
            theme::icon(
                lucide_icons::iced::icon_plus::<Theme>(),
                15.0,
                theme::lisible_sur(palette.accent),
            ),
            palette
                .label_gras("Nouveau projet")
                .size(theme::jetons::CORPS)
                .color(theme::lisible_sur(palette.accent)),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .on_press(msg_creer)
    .padding([9, 12])
    .width(Length::Fill)
    .style(move |_, statut| theme::bouton_principal(statut, palette));

    // Élément de navigation « Toutes les étagères ».
    let toutes_active = state.bibliotheque_filtre.is_none();
    let item_toutes = entree_rail(
        palette,
        lucide_icons::iced::icon_book_open::<Theme>(),
        "Toutes les étagères".to_string(),
        total_projets,
        toutes_active,
        false,
        Message::BibliothequeFiltre(None),
    );

    // Liste des étagères (chacune sert aussi de cible de glisser-déposer !).
    let en_glisse_actif = state.drag_projet_en_cours().is_some();
    let mut liste_etageres = column![].spacing(3);
    for nom in noms_etageres {
        let actif = state.bibliotheque_filtre.as_deref() == Some(nom.as_str());
        let survolee = en_glisse_actif && state.drag_etagere.as_deref() == Some(nom.as_str());
        let nb = comptes.get(nom).copied().unwrap_or(0);
        let icone = if actif {
            lucide_icons::iced::icon_folder_open::<Theme>()
        } else {
            lucide_icons::iced::icon_folder::<Theme>()
        };
        let entree = entree_rail(
            palette,
            icone,
            nom.clone(),
            nb,
            actif,
            survolee,
            Message::BibliothequeFiltre(Some(nom.clone())),
        );
        liste_etageres = liste_etageres.push(
            mouse_area(entree)
                .on_enter(Message::DragSurvol(nom.clone()))
                .on_exit(Message::DragSortir(nom.clone()))
                .on_release(Message::DragPoser(nom.clone())),
        );
    }

    if nb_sans_etagere > 0 || en_glisse_actif {
        let actif = state.bibliotheque_filtre.as_deref() == Some("");
        let survolee = en_glisse_actif && state.drag_etagere.as_deref() == Some("");
        let entree = entree_rail(
            palette,
            lucide_icons::iced::icon_file_text::<Theme>(),
            "Sans étagère".to_string(),
            nb_sans_etagere,
            actif,
            survolee,
            Message::BibliothequeFiltre(Some(String::new())),
        );
        liste_etageres = liste_etageres.push(
            mouse_area(entree)
                .on_enter(Message::DragSurvol(String::new()))
                .on_exit(Message::DragSortir(String::new()))
                .on_release(Message::DragPoser(String::new())),
        );
    }

    // Création d'une nouvelle étagère, discrète et directe.
    let creation_ouverte =
        state.bibliotheque_creation_etagere || !state.etagere_brouillon.is_empty();
    let entete_etageres = row![
        palette
            .label_gras("ÉTAGÈRES")
            .size(theme::jetons::CHAPEAU)
            .color(palette.text_muted),
        Space::new().width(Length::Fill),
        icone_action(
            palette,
            lucide_icons::iced::icon_plus::<Theme>(),
            "Nouvelle étagère",
            Some(Message::BibliothequeEtagereCreationOuvrir(
                !creation_ouverte
            )),
            false,
        ),
    ]
    .align_y(Alignment::Center);

    let bloc_nouvelle: Element<'a, Message> = if creation_ouverte {
        let valide = !state.etagere_brouillon.trim().is_empty();
        column![
            theme::champ(palette, "Ex. : Thèse, articles…", &state.etagere_brouillon)
                .on_input(Message::EtagereBrouillon)
                .on_submit(Message::EtagereCreer)
                .size(theme::jetons::DETAIL)
                .padding([7, 9])
                .width(Length::Fill),
            row![
                button(
                    palette
                        .label_gras("Créer")
                        .size(theme::jetons::DETAIL)
                        .color(theme::lisible_sur(palette.accent)),
                )
                .on_press_maybe(valide.then_some(Message::EtagereCreer))
                .padding([5, 10])
                .style(move |_, s| theme::bouton_principal(s, palette)),
                button(palette.label("Annuler").size(theme::jetons::DETAIL))
                    .on_press(Message::BibliothequeEtagereCreationOuvrir(false))
                    .padding([5, 8])
                    .style(move |_, s| theme::bouton_discret(s, palette)),
            ]
            .spacing(6),
        ]
        .spacing(6)
        .into()
    } else {
        button(
            row![
                theme::icon(
                    lucide_icons::iced::icon_plus::<Theme>(),
                    13.0,
                    palette.text_muted
                ),
                palette
                    .label("Nouvelle étagère")
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            ]
            .spacing(7)
            .align_y(Alignment::Center),
        )
        .on_press(Message::BibliothequeEtagereCreationOuvrir(true))
        .padding([6, 8])
        .width(Length::Fill)
        .style(move |_, s| theme::bouton_discret(s, palette))
        .into()
    };

    // Raccourcis utilitaires en pied de rail.
    let lien_pied = |icone: iced::widget::Text<'a, Theme>, libelle: &'a str, msg: Message| {
        button(
            row![
                theme::icon(icone, 14.0, palette.text_muted),
                palette
                    .label(libelle)
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
            .width(Length::Fill),
        )
        .on_press(msg)
        .padding([7, 8])
        .width(Length::Fill)
        .style(move |_, s| theme::bouton_discret(s, palette))
    };

    let utilitaires = column![
        lien_pied(
            lucide_icons::iced::icon_import::<Theme>(),
            "Importer un .tw…",
            Message::ProjetImportTw,
        ),
        lien_pied(
            lucide_icons::iced::icon_download::<Theme>(),
            "Importer une sauvegarde…",
            Message::ProjetImportSauvegarde,
        ),
        lien_pied(
            lucide_icons::iced::icon_trash_2::<Theme>(),
            "Corbeille…",
            Message::CorbeilleOuvrir,
        ),
    ]
    .spacing(2);

    let contenu = column![
        entete_rail,
        Space::new().height(4),
        bouton_nouveau,
        Space::new().height(4),
        item_toutes,
        Space::new().height(8),
        entete_etageres,
        scrollable(column![liste_etageres, Space::new().height(6), bloc_nouvelle].spacing(4))
            .width(Length::Fill)
            .height(Length::Fill),
        theme::separateur_horizontal(palette),
        utilitaires,
    ]
    .spacing(8)
    .padding(16)
    .width(Length::Fixed(LARGEUR_RAIL))
    .height(Length::Fill);

    container(contenu)
        .width(Length::Fixed(LARGEUR_RAIL))
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(palette.surface.into()),
            ..Default::default()
        })
        .into()
}

/// Une entrée cliquable du rail latéral (avec compteur et halo de dépôt).
fn entree_rail<'a>(
    palette: Palette,
    icone: iced::widget::Text<'a, Theme>,
    libelle: String,
    compte: usize,
    actif: bool,
    cible_glisse: bool,
    message: Message,
) -> Element<'a, Message> {
    let couleur_texte = if actif || cible_glisse {
        palette.accent
    } else {
        palette.text
    };
    let couleur_icone = if actif || cible_glisse {
        palette.accent
    } else {
        palette.text_muted
    };

    let compteur = container(
        palette
            .label(compte.to_string())
            .size(theme::jetons::CHAPEAU)
            .color(if actif {
                palette.accent
            } else {
                palette.text_muted
            }),
    )
    .padding([1, 6])
    .style(move |_| container::Style {
        background: Some(
            if actif {
                theme::teinte(palette.surface, palette.accent, 0.20)
            } else {
                palette.background
            }
            .into(),
        ),
        border: iced::Border {
            radius: theme::jetons::RAYON_PILULE.into(),
            ..Default::default()
        },
        ..Default::default()
    });

    button(
        row![
            theme::icon(icone, 14.0, couleur_icone),
            palette
                .label(abreger_nom(&libelle, 20))
                .size(theme::jetons::CORPS)
                .color(couleur_texte)
                .width(Length::Fill),
            compteur,
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .on_press(message)
    .padding([7, 10])
    .width(Length::Fill)
    .style(move |_, statut| {
        if cible_glisse {
            return button::Style {
                background: Some(theme::teinte(palette.surface, palette.accent, 0.22).into()),
                text_color: palette.accent,
                border: iced::Border {
                    color: palette.accent,
                    width: 1.5,
                    radius: theme::jetons::RAYON_CONTROLE.into(),
                },
                ..Default::default()
            };
        }
        theme::bouton_pilule(statut, palette, actif)
    })
    .into()
}

/// Barre compacte d'étagères en mode étroit (quand le rail latéral est masqué).
fn barre_etageres_compacte<'a>(
    state: &'a State,
    palette: Palette,
    noms_etageres: &[String],
    nb_sans_etagere: usize,
) -> Element<'a, Message> {
    let mut puces = row![
        button(palette.label("Toutes").size(theme::jetons::DETAIL))
            .on_press(Message::BibliothequeFiltre(None))
            .padding([5, 10])
            .style(move |_, s| {
                theme::bouton_pilule(s, palette, state.bibliotheque_filtre.is_none())
            }),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let en_glisse_actif = state.drag_projet_en_cours().is_some();
    for nom in noms_etageres {
        let actif = state.bibliotheque_filtre.as_deref() == Some(nom.as_str());
        let survolee = en_glisse_actif && state.drag_etagere.as_deref() == Some(nom.as_str());
        puces = puces.push(
            mouse_area(
                button(palette.label(nom.clone()).size(theme::jetons::DETAIL))
                    .on_press(Message::BibliothequeFiltre(Some(nom.clone())))
                    .padding([5, 10])
                    .style(move |_, s| theme::bouton_pilule(s, palette, actif || survolee)),
            )
            .on_enter(Message::DragSurvol(nom.clone()))
            .on_exit(Message::DragSortir(nom.clone()))
            .on_release(Message::DragPoser(nom.clone())),
        );
    }

    if nb_sans_etagere > 0 || en_glisse_actif {
        let actif = state.bibliotheque_filtre.as_deref() == Some("");
        let survolee = en_glisse_actif && state.drag_etagere.as_deref() == Some("");
        puces = puces.push(
            mouse_area(
                button(palette.label("Sans étagère").size(theme::jetons::DETAIL))
                    .on_press(Message::BibliothequeFiltre(Some(String::new())))
                    .padding([5, 10])
                    .style(move |_, s| theme::bouton_pilule(s, palette, actif || survolee)),
            )
            .on_enter(Message::DragSurvol(String::new()))
            .on_exit(Message::DragSortir(String::new()))
            .on_release(Message::DragPoser(String::new())),
        );
    }

    scrollable(puces)
        .direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::new().width(4).scroller_width(4),
        ))
        .width(Length::Fill)
        .into()
}

/// Barre d'actions en lot lorsque un ou plusieurs documents sont sélectionnés.
fn barre_selection<'a>(
    state: &'a State,
    palette: Palette,
    noms_etageres: &[String],
) -> Element<'a, Message> {
    let nombre = state.selection_projets.len();

    let mut destinations: Vec<String> = noms_etageres.to_vec();
    destinations.push("Sans étagère".to_string());

    let ligne_haut = row![
        theme::pastille(
            palette,
            format!(
                "{nombre} document{} sélectionné{}",
                if nombre > 1 { "s" } else { "" },
                if nombre > 1 { "s" } else { "" }
            ),
            palette.accent,
        ),
        button(
            palette
                .label("Tout sélectionner")
                .size(theme::jetons::DETAIL)
        )
        .on_press(Message::BibliothequeToutSelectionner)
        .padding([5, 9])
        .style(move |_, s| theme::bouton_discret(s, palette)),
        button(
            palette
                .label("Tout désélectionner")
                .size(theme::jetons::DETAIL)
        )
        .on_press(Message::SelectionVider)
        .padding([5, 9])
        .style(move |_, s| theme::bouton_discret(s, palette)),
        Space::new().width(Length::Fill),
        theme::selecteur(
            palette,
            destinations,
            None::<String>,
            Message::SelectionEtagere
        )
        .placeholder("Ranger dans une étagère…")
        .text_size(theme::jetons::DETAIL)
        .padding([5, 10])
        .width(Length::Fixed(190.0)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let export_btn = |libelle: &'static str, format: FormatExport| {
        button(palette.label(libelle).size(theme::jetons::DETAIL))
            .on_press(Message::SelectionExporter(format))
            .padding([6, 11])
            .style(move |_, s| theme::bouton_secondaire(s, palette))
    };

    let ligne_actions = row![
        button(
            row![
                theme::icon(
                    lucide_icons::iced::icon_file_cog::<Theme>(),
                    13.0,
                    theme::lisible_sur(palette.accent),
                ),
                palette
                    .label_gras("Normes")
                    .size(theme::jetons::DETAIL)
                    .color(theme::lisible_sur(palette.accent)),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .on_press(Message::SelectionNormes)
        .padding([6, 12])
        .style(move |_, s| theme::bouton_principal(s, palette)),
        container(Space::new().width(1.0).height(18.0)).style(move |_| container::Style {
            background: Some(palette.border.into()),
            ..Default::default()
        }),
        palette
            .label("Exporter :")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        export_btn("PDF", FormatExport::Pdf),
        export_btn(".tw", FormatExport::Tw),
        export_btn("Markdown", FormatExport::Markdown),
        export_btn("MD standard", FormatExport::MarkdownStandard),
        export_btn("DOCX", FormatExport::Docx),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    container(column![ligne_haut, ligne_actions].spacing(10))
        .padding([12, 14])
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(theme::teinte(palette.surface, palette.accent, 0.08).into()),
            border: iced::Border {
                color: palette.accent,
                width: 1.5,
                radius: theme::jetons::RAYON.into(),
            },
            shadow: theme::ombre_carte(),
            ..Default::default()
        })
        .into()
}

/// La bibliothèque occupe toute la fenêtre. Les dialogues de création,
/// renommage, normes en lot et confirmation sont composés au-dessus par le shell.
pub fn view(state: &State) -> Element<'_, Message> {
    if !state.projets_vue {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    }
    let palette = state.resolved.palette;
    let maintenant = time::OffsetDateTime::now_utc().unix_timestamp();

    // L'ordre des étagères, y compris les étagères vides et tout ancien classement.
    let mut noms = state.etageres_ordre.clone();
    for etagere in state.etageres.values() {
        let etagere = etagere.trim();
        if !etagere.is_empty() && !noms.iter().any(|nom| nom == etagere) {
            noms.push(etagere.to_string());
        }
    }
    noms.retain(|nom| !nom.trim().is_empty());

    // Comptage par étagère (avant filtrage de recherche) pour le rail latéral.
    let mut comptes: HashMap<String, usize> = HashMap::new();
    let mut nb_sans_etagere = 0usize;
    let mut total_mots = 0usize;
    for projet in &state.projects {
        total_mots += projet.words();
        let etagere = state
            .etageres
            .get(&projet.name)
            .map(|s| s.trim())
            .unwrap_or("");
        if etagere.is_empty() {
            nb_sans_etagere += 1;
        } else {
            *comptes.entry(etagere.to_string()).or_insert(0) += 1;
        }
    }

    // Construction des groupes filtrés et triés.
    let recherche = state.bibliotheque_recherche.trim();
    let en_recherche = !recherche.is_empty();

    let mut groupes: Vec<(String, Vec<&Project>)> =
        noms.iter().map(|nom| (nom.clone(), Vec::new())).collect();
    let mut sans_etagere = Vec::new();
    for projet in &state.projects {
        let etagere = state
            .etageres
            .get(&projet.name)
            .map(|nom| nom.trim())
            .unwrap_or("");
        if !correspond_recherche(projet, etagere, recherche) {
            continue;
        }
        if etagere.is_empty() {
            sans_etagere.push(projet);
        } else if let Some((_, projets)) =
            groupes.iter_mut().find(|(nom, _)| nom.as_str() == etagere)
        {
            projets.push(projet);
        } else {
            groupes.push((etagere.to_string(), vec![projet]));
        }
    }
    if !sans_etagere.is_empty()
        || groupes.is_empty()
        || state.bibliotheque_filtre.as_deref() == Some("")
    {
        groupes.push((String::new(), sans_etagere));
    }

    // Application du filtre d'étagère du rail.
    if let Some(filtre) = state.bibliotheque_filtre.as_deref() {
        groupes.retain(|(nom, _)| nom.as_str() == filtre);
    }

    // Lors d'une recherche active, masquer les étagères sans résultat.
    if en_recherche {
        groupes.retain(|(_, projets)| !projets.is_empty());
    }

    let mut nb_visibles = 0usize;
    let mut mots_visibles = 0usize;
    for (_, projets) in &mut groupes {
        trier_projets(projets, state.bibliotheque_tri);
        nb_visibles += projets.len();
        mots_visibles += projets.iter().map(|p| p.words()).sum::<usize>();
    }

    let afficher_rail = state.window_size.width >= SEUIL_RAIL;
    let largeur_contenu = if afficher_rail {
        (state.window_size.width - LARGEUR_RAIL - 16.0).max(320.0)
    } else {
        state.window_size.width.max(320.0)
    };
    let colonnes = nombre_de_colonnes(largeur_contenu);

    // En-tête de la zone principale.
    let titre_page = match state.bibliotheque_filtre.as_deref() {
        None => "Toutes les étagères",
        Some("") => "Sans étagère",
        Some(nom) => nom,
    };
    let sous_titre_page = if en_recherche {
        format!(
            "{nb_visibles} résultat{} pour « {recherche} »",
            if nb_visibles > 1 { "s" } else { "" }
        )
    } else {
        format!(
            "{nb_visibles} projet{} · {}",
            if nb_visibles > 1 { "s" } else { "" },
            libelle_mots(mots_visibles)
        )
    };

    let mut entete = row![
        column![
            palette.label_gras(titre_page).size(theme::jetons::HERO),
            palette
                .label(sous_titre_page)
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        ]
        .spacing(3),
        Space::new().width(Length::Fill),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    if !afficher_rail {
        let msg_creer = match state.bibliotheque_filtre.as_deref() {
            Some(nom) if !nom.is_empty() => Message::ProjetDepuisEtagere(nom.to_string()),
            _ => Message::ProjetCreer,
        };
        entete = entete.push(
            button(
                row![
                    theme::icon(
                        lucide_icons::iced::icon_plus::<Theme>(),
                        14.0,
                        theme::lisible_sur(palette.accent),
                    ),
                    palette
                        .label_gras("Nouveau projet")
                        .size(theme::jetons::DETAIL)
                        .color(theme::lisible_sur(palette.accent)),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .on_press(msg_creer)
            .padding([8, 12])
            .style(move |_, s| theme::bouton_principal(s, palette)),
        );
    }

    entete = entete.push(
        button(
            row![
                theme::icon(
                    lucide_icons::iced::icon_arrow_left::<Theme>(),
                    14.0,
                    palette.text_muted,
                ),
                palette
                    .label("Retour à l'écriture")
                    .size(theme::jetons::DETAIL),
            ]
            .spacing(7)
            .align_y(Alignment::Center),
        )
        .on_press(Message::ProjetsVue)
        .padding([8, 13])
        .style(move |_, s| theme::bouton_secondaire(s, palette)),
    );

    // Barre d'outils de la galerie : recherche, tri et bascule Grille/Liste.
    let mut bloc_recherche = row![
        theme::icon(
            lucide_icons::iced::icon_search::<Theme>(),
            14.0,
            palette.text_muted,
        ),
        text_input(
            "Chercher un projet ou une étagère…",
            &state.bibliotheque_recherche
        )
        .on_input(Message::BibliothequeRecherche)
        .font(palette.interface)
        .size(theme::jetons::CORPS)
        .padding([6, 4])
        .width(Length::Fill)
        .style(move |_, _| text_input::Style {
            background: iced::Color::TRANSPARENT.into(),
            border: iced::Border::default(),
            icon: palette.text_muted,
            placeholder: palette.text_muted,
            value: palette.text,
            selection: iced::Color {
                a: 0.32,
                ..palette.accent
            },
        }),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    if en_recherche {
        bloc_recherche = bloc_recherche.push(
            button(theme::icon(
                lucide_icons::iced::icon_x::<Theme>(),
                13.0,
                palette.text_muted,
            ))
            .on_press(Message::BibliothequeRecherche(String::new()))
            .padding([3, 5])
            .style(move |_, s| theme::bouton_discret(s, palette)),
        );
    }

    let champ_recherche = container(bloc_recherche)
        .padding([2, 10])
        .width(Length::Fill)
        .max_width(340.0)
        .style(move |_| container::Style {
            background: Some(palette.surface.into()),
            border: iced::Border {
                color: if en_recherche {
                    palette.accent
                } else {
                    palette.border
                },
                width: 1.0,
                radius: theme::jetons::RAYON_CONTROLE.into(),
            },
            ..Default::default()
        });

    // Contrôle segmenté de tri.
    let mut boutons_tri = row![].spacing(2).align_y(Alignment::Center);
    for tri in TriBibliotheque::TOUS {
        let actif = state.bibliotheque_tri == tri;
        boutons_tri = boutons_tri.push(
            button(palette.label(tri.libelle()).size(theme::jetons::DETAIL))
                .on_press(Message::BibliothequeTri(tri))
                .padding([5, 10])
                .style(move |_, s| theme::bouton_pilule(s, palette, actif)),
        );
    }
    let segment_tri = container(boutons_tri)
        .padding(3)
        .style(move |_| container::Style {
            background: Some(palette.surface.into()),
            border: iced::Border {
                color: palette.border,
                width: 1.0,
                radius: theme::jetons::RAYON_CONTROLE.into(),
            },
            ..Default::default()
        });

    // Bascule Grille / Liste.
    let est_grille = state.bibliotheque_affichage == AffichageBibliotheque::Grille;
    let segment_vue = container(
        row![
            theme::infobulle(
                palette,
                button(theme::icon(
                    lucide_icons::iced::icon_layout::<Theme>(),
                    14.0,
                    if est_grille {
                        palette.accent
                    } else {
                        palette.text_muted
                    },
                ))
                .on_press(Message::BibliothequeAffichage(
                    AffichageBibliotheque::Grille
                ))
                .padding([5, 8])
                .style(move |_, s| theme::bouton_pilule(s, palette, est_grille)),
                "Vue en grille",
                tooltip::Position::Bottom,
            ),
            theme::infobulle(
                palette,
                button(theme::icon(
                    lucide_icons::iced::icon_list_ordered::<Theme>(),
                    14.0,
                    if !est_grille {
                        palette.accent
                    } else {
                        palette.text_muted
                    },
                ))
                .on_press(Message::BibliothequeAffichage(AffichageBibliotheque::Liste))
                .padding([5, 8])
                .style(move |_, s| theme::bouton_pilule(s, palette, !est_grille)),
                "Vue en liste",
                tooltip::Position::Bottom,
            ),
        ]
        .spacing(2)
        .align_y(Alignment::Center),
    )
    .padding(3)
    .style(move |_| container::Style {
        background: Some(palette.surface.into()),
        border: iced::Border {
            color: palette.border,
            width: 1.0,
            radius: theme::jetons::RAYON_CONTROLE.into(),
        },
        ..Default::default()
    });

    let barre_outils = row![
        champ_recherche,
        Space::new().width(Length::Fill),
        segment_tri,
        segment_vue,
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    // Corps : les rayons d'étagères.
    let mut rayons = column![].spacing(28).width(Length::Fill);
    let en_glisse_global = state.drag_projet_en_cours().is_some();

    if groupes.is_empty() && en_recherche {
        rayons = rayons.push(
            container(
                column![
                    theme::icon(
                        lucide_icons::iced::icon_search::<Theme>(),
                        28.0,
                        palette.text_muted,
                    ),
                    palette
                        .label_gras(format!("Aucun projet pour « {recherche} »"))
                        .size(theme::jetons::TITRE),
                    palette
                        .label("Essayez un autre mot-clé ou effacez le filtre de recherche.")
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                    Space::new().height(4),
                    button(
                        palette
                            .label("Effacer la recherche")
                            .size(theme::jetons::DETAIL)
                    )
                    .on_press(Message::BibliothequeRecherche(String::new()))
                    .padding([7, 14])
                    .style(move |_, s| theme::bouton_secondaire(s, palette)),
                ]
                .spacing(8)
                .align_x(Alignment::Center),
            )
            .padding(36)
            .width(Length::Fill)
            .center_x(Length::Fill)
            .style(theme::carte(palette)),
        );
    }

    for (etagere, projets) in groupes {
        let titre = if etagere.is_empty() {
            "Sans étagère"
        } else {
            etagere.as_str()
        };
        let compte = projets.len();
        let position = noms.iter().position(|nom| nom == &etagere);
        let peut_monter = position.is_some_and(|p| p > 0);
        let peut_descendre = position.is_some_and(|p| p + 1 < noms.len());
        let survolee = en_glisse_global && state.drag_etagere.as_deref() == Some(etagere.as_str());

        // En-tête de l'étagère (ou champ de renommage en place).
        let en_renommage = state
            .bibliotheque_renommage_etagere
            .as_ref()
            .filter(|(ancien, _)| ancien == &etagere);

        let bandeau: Element<'_, Message> = if let Some((_, brouillon)) = en_renommage {
            row![
                theme::icon(
                    lucide_icons::iced::icon_folder_open::<Theme>(),
                    16.0,
                    palette.accent,
                ),
                theme::champ(palette, "Nom de l'étagère", brouillon)
                    .on_input(Message::EtagereRenommerChamp)
                    .on_submit(Message::EtagereRenommerValider)
                    .width(Length::Fixed(240.0)),
                button(
                    palette
                        .label_gras("Renommer")
                        .size(theme::jetons::DETAIL)
                        .color(theme::lisible_sur(palette.accent)),
                )
                .on_press(Message::EtagereRenommerValider)
                .padding([6, 12])
                .style(move |_, s| theme::bouton_principal(s, palette)),
                button(palette.label("Annuler").size(theme::jetons::DETAIL))
                    .on_press(Message::EtagereRenommerAnnuler)
                    .padding([6, 10])
                    .style(move |_, s| theme::bouton_discret(s, palette)),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
            .into()
        } else {
            let icone_rayon = if etagere.is_empty() {
                theme::icon(
                    lucide_icons::iced::icon_file_text::<Theme>(),
                    15.0,
                    palette.text_muted,
                )
            } else {
                theme::icon(
                    lucide_icons::iced::icon_folder::<Theme>(),
                    15.0,
                    palette.accent,
                )
            };

            let mut ligne = row![
                icone_rayon,
                palette
                    .label_gras(titre.to_string())
                    .size(theme::jetons::TITRE),
                theme::pastille(palette, format!("{compte}"), palette.text_muted),
            ]
            .spacing(8)
            .align_y(Alignment::Center);

            if survolee {
                ligne = ligne.push(theme::pastille(palette, "Déposer ici", palette.accent));
            }

            ligne = ligne.push(Space::new().width(Length::Fill));

            if !etagere.is_empty() {
                ligne = ligne
                    .push(icone_action(
                        palette,
                        lucide_icons::iced::icon_plus::<Theme>(),
                        "Nouveau projet sur cette étagère",
                        Some(Message::ProjetDepuisEtagere(etagere.clone())),
                        false,
                    ))
                    .push(icone_action(
                        palette,
                        lucide_icons::iced::icon_pencil::<Theme>(),
                        "Renommer l'étagère",
                        Some(Message::EtagereRenommerDebut(etagere.clone())),
                        false,
                    ))
                    .push(icone_action(
                        palette,
                        lucide_icons::iced::icon_chevron_up::<Theme>(),
                        "Monter l'étagère",
                        peut_monter.then(|| Message::EtagereMonter(etagere.clone())),
                        false,
                    ))
                    .push(icone_action(
                        palette,
                        lucide_icons::iced::icon_chevron_down::<Theme>(),
                        "Descendre l'étagère",
                        peut_descendre.then(|| Message::EtagereDescendre(etagere.clone())),
                        false,
                    ))
                    .push(icone_action(
                        palette,
                        lucide_icons::iced::icon_trash_2::<Theme>(),
                        "Retirer l'étagère",
                        Some(Message::EtagereSupprimer(etagere.clone())),
                        true,
                    ));
            }
            ligne.into()
        };

        let mut rayon = column![bandeau, theme::separateur_horizontal(palette)].spacing(12);

        if projets.is_empty() {
            rayon = rayon.push(
                palette
                    .label("Cette étagère est prête à accueillir son premier document.")
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            );
        }

        let afficher_badge_etagere = false;

        match state.bibliotheque_affichage {
            AffichageBibliotheque::Grille => {
                let mut derniere_rangee_creee = false;
                let total_rangees = projets.chunks(colonnes).count();
                for (i, rangee) in projets.chunks(colonnes).enumerate() {
                    let mut cartes = row![].spacing(PAS_GRILLE);
                    for projet in rangee {
                        cartes = cartes.push(carte_projet(
                            state,
                            projet,
                            &etagere,
                            afficher_badge_etagere,
                            maintenant,
                        ));
                    }
                    if !en_recherche && i + 1 == total_rangees && rangee.len() < colonnes {
                        cartes = cartes.push(carte_creation(palette, etagere.clone()));
                        derniere_rangee_creee = true;
                    }
                    rayon = rayon.push(cartes);
                }
                if !en_recherche && !derniere_rangee_creee {
                    rayon = rayon
                        .push(row![carte_creation(palette, etagere.clone())].spacing(PAS_GRILLE));
                }
            }
            AffichageBibliotheque::Liste => {
                let mut liste = column![].spacing(6);
                for projet in &projets {
                    liste = liste.push(ligne_projet(
                        state,
                        projet,
                        &etagere,
                        afficher_badge_etagere,
                        maintenant,
                    ));
                }
                if !en_recherche {
                    let etiquette_creer = if etagere.is_empty() {
                        "Nouveau projet".to_string()
                    } else {
                        format!("Nouveau projet dans « {etagere} »")
                    };
                    liste = liste.push(
                        button(
                            row![
                                theme::icon(
                                    lucide_icons::iced::icon_plus::<Theme>(),
                                    14.0,
                                    palette.accent,
                                ),
                                palette
                                    .label(etiquette_creer)
                                    .size(theme::jetons::DETAIL)
                                    .color(palette.text_muted),
                            ]
                            .spacing(8)
                            .align_y(Alignment::Center),
                        )
                        .on_press(Message::ProjetDepuisEtagere(etagere.clone()))
                        .padding([9, 12])
                        .width(Length::Fill)
                        .style(move |_, s| theme::bouton_discret(s, palette)),
                    );
                }
                rayon = rayon.push(liste);
            }
        }

        // Zone de dépôt sobre au repos, lumineuse dès qu'un déplacement est en cours.
        let contenu_rayon = container(rayon)
            .padding(if en_glisse_global { 14 } else { 4 })
            .width(Length::Fill)
            .style(move |_| {
                if survolee {
                    container::Style {
                        background: Some(
                            theme::teinte(palette.background, palette.accent, 0.09).into(),
                        ),
                        border: iced::Border {
                            color: palette.accent,
                            width: 1.5,
                            radius: theme::jetons::RAYON.into(),
                        },
                        ..Default::default()
                    }
                } else if en_glisse_global {
                    container::Style {
                        background: Some(
                            theme::melange(palette.background, palette.surface, 0.35).into(),
                        ),
                        border: iced::Border {
                            color: palette.border,
                            width: 1.0,
                            radius: theme::jetons::RAYON.into(),
                        },
                        ..Default::default()
                    }
                } else {
                    container::Style::default()
                }
            });

        rayons = rayons.push(
            mouse_area(contenu_rayon)
                .on_enter(Message::DragSurvol(etagere.clone()))
                .on_exit(Message::DragSortir(etagere.clone()))
                .on_release(Message::DragPoser(etagere)),
        );
    }

    // Construction de la colonne principale.
    let mut colonne_principale = column![entete, barre_outils]
        .spacing(16)
        .width(Length::Fill)
        .height(Length::Fill);

    if !afficher_rail {
        colonne_principale = colonne_principale.push(barre_etageres_compacte(
            state,
            palette,
            &noms,
            nb_sans_etagere,
        ));
    }

    if let Some(projet_glisse) = state.drag_projet_en_cours() {
        colonne_principale = colonne_principale.push(
            container(
                row![
                    palette
                        .label(format!(
                            "Déplacement de « {projet_glisse} » — relâchez sur une étagère pour le ranger."
                        ))
                        .size(theme::jetons::DETAIL)
                        .color(palette.accent),
                    Space::new().width(Length::Fill),
                    button(palette.label("Annuler").size(theme::jetons::DETAIL))
                        .on_press(Message::BibliothequeDragAnnuler)
                        .padding([4, 10])
                        .style(move |_, s| theme::bouton_secondaire(s, palette)),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .padding([9, 14])
            .width(Length::Fill)
            .style(move |_| container::Style {
                background: Some(theme::teinte(palette.surface, palette.accent, 0.14).into()),
                border: iced::Border {
                    color: palette.accent,
                    width: 1.0,
                    radius: theme::jetons::RAYON_CONTROLE.into(),
                },
                ..Default::default()
            }),
        );
    }

    if !state.selection_projets.is_empty() {
        colonne_principale = colonne_principale.push(barre_selection(state, palette, &noms));
    }

    // Astuce discrète en pied de page (jamais envahissante).
    let pied_discret = row![
        theme::touche_clavier(palette, "Ctrl+clic"),
        palette
            .label("sélectionner")
            .size(theme::jetons::CHAPEAU)
            .color(palette.text_muted),
        theme::touche_clavier(palette, "Maj+clic"),
        palette
            .label("plage")
            .size(theme::jetons::CHAPEAU)
            .color(palette.text_muted),
        palette
            .label("· Glisser une couverture vers une étagère pour la ranger")
            .size(theme::jetons::CHAPEAU)
            .color(palette.text_muted),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    colonne_principale = colonne_principale.push(
        scrollable(
            column![rayons, Space::new().height(16), pied_discret]
                .spacing(8)
                .width(Length::Fill)
                .padding(Padding {
                    top: 2.0,
                    right: 12.0,
                    bottom: 24.0,
                    left: 0.0,
                }),
        )
        .width(Length::Fill)
        .height(Length::Fill),
    );

    let zone_principale = container(colonne_principale)
        .padding(Padding {
            top: 22.0,
            right: 24.0,
            bottom: 0.0,
            left: 28.0,
        })
        .width(Length::Fill)
        .height(Length::Fill);

    let page: Element<'_, Message> = if afficher_rail {
        row![
            rail_lateral(state, palette, &noms, &comptes, nb_sans_etagere, total_mots),
            theme::separateur_vertical(palette),
            zone_principale,
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    } else {
        zone_principale.into()
    };

    container(page)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(palette.background.into()),
            ..Default::default()
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn projet_test(nom: &str, mots: usize, modified: u64) -> Project {
        Project {
            dir: PathBuf::from(format!("/bib/{nom}")),
            problemes: Vec::new(),
            name: nom.to_string(),
            main: PathBuf::from(format!("/bib/{nom}/main.typ")),
            document: Some(PathBuf::from(format!("/bib/{nom}/document.tw"))),
            document_words: mots,
            modified,
            chapters: Vec::new(),
            bibliography: None,
            bibliography_entries: 0,
            zotero: None,
        }
    }

    #[test]
    fn les_cartes_se_repartissent_sans_deborder_aux_largeurs_utiles() {
        for largeur in [820.0, 1180.0, 1600.0, 2400.0] {
            let colonnes = nombre_de_colonnes(largeur);
            assert!(colonnes >= 1);
            assert!(colonnes as f32 * (LARGEUR_CARTE + PAS_GRILLE) <= largeur - 64.0);
        }
    }

    #[test]
    fn la_recherche_filtre_par_nom_et_par_etagere() {
        let these = projet_test("these-doctorat", 12_000, 100);
        let note = projet_test("notes-cours", 450, 200);

        assert!(correspond_recherche(&these, "Doctorat", "these"));
        assert!(correspond_recherche(&these, "Doctorat", "DOCT"));
        assert!(!correspond_recherche(&note, "Enseignement", "these"));
        assert!(correspond_recherche(&note, "Enseignement", "enseign"));
        assert!(correspond_recherche(&note, "", ""));
    }

    #[test]
    fn le_tri_ordonne_recents_alphabetique_et_volume() {
        let a = projet_test("zeta", 500, 300);
        let b = projet_test("alpha", 5_000, 100);
        let c = projet_test("beta", 1_200, 200);

        let mut liste = vec![&a, &b, &c];
        trier_projets(&mut liste, TriBibliotheque::Recents);
        assert_eq!(
            liste.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
            vec!["zeta", "beta", "alpha"]
        );

        trier_projets(&mut liste, TriBibliotheque::Nom);
        assert_eq!(
            liste.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
            vec!["alpha", "beta", "zeta"]
        );

        trier_projets(&mut liste, TriBibliotheque::Mots);
        assert_eq!(
            liste.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
            vec!["alpha", "beta", "zeta"]
        );
    }

    #[test]
    fn les_dates_et_volumes_se_lisent_naturellement() {
        assert_eq!(libelle_mots(0), "Vide");
        assert_eq!(libelle_mots(1), "1 mot");
        assert_eq!(libelle_mots(12_345), "12\u{202f}345 mots");

        // 2026-12-18 12:00:00 UTC
        let maintenant = 1_797_595_200i64;
        assert_eq!(formater_date(0, maintenant), "—");
        assert_eq!(
            formater_date(maintenant as u64 - 600, maintenant),
            "Aujourd'hui"
        );
        assert_eq!(
            formater_date(maintenant as u64 - 86_400, maintenant),
            "Hier"
        );
        assert_eq!(
            formater_date(maintenant as u64 - 86_400 * 3, maintenant),
            "Il y a 3 j"
        );
    }
}
