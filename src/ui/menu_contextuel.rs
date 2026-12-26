//! Le menu du clic droit dans l'éditeur : actions de texte ordinaires ou
//! boîte à outils complète lorsqu'on clique sur un tableau Markdown.
//!
//! Le panneau est posé **au point du clic**, dans la vue de rédaction, et
//! s'adapte immédiatement au contexte (cellule, ligne, colonne, alignement).

use crate::app::Message;
use crate::app::message::{ActionTableau, FormatAction, MenuContextuelAction};
use crate::app::state::State;
use crate::langage::tableau::{Alignement, InfoTableau};
use crate::ui::theme::{self, Palette};
use iced::widget::{Space, button, column, container, row, scrollable};
use iced::{Alignment, Element, Length, Theme};

const LARGEUR_TEXTE: f32 = 236.0;
const LARGEUR_TABLEAU: f32 = 296.0;
const LIGNE: f32 = 32.0;

/// La carte du menu, quand il est ouvert.
///
/// Elle est placée par le recouvrement de l'éditeur, qui connaît le point
/// exact du clic dans la vue de rédaction.
pub fn carte<'a>(state: &'a State) -> Option<Element<'a, Message>> {
    let menu = state.menu_contextuel.as_ref()?;
    let palette = state.resolved.palette;
    let hauteur_max = (state.window_size.height - 96.0).max(200.0);

    if let Some(offset) = menu.cible_tableau {
        let contenu = state.editor.content();
        if let Some(info) = crate::langage::tableau::info_tableau(&contenu, offset) {
            return Some(carte_tableau(palette, offset, info, hauteur_max));
        }
    }

    let anomalie = menu
        .cible_orthographe
        .and_then(|offset| state.correcteur.anomalie_a(offset));

    let mot_inspecte = menu
        .mot_sous_curseur
        .as_deref()
        .or_else(|| anomalie.map(|a| a.mot.as_str()));

    Some(carte_texte(
        palette,
        state.editor.is_intermediate(),
        anomalie,
        mot_inspecte,
        state.raccourcis.touche(crate::app::atelier::Geste::Note),
        hauteur_max,
    ))
}

fn carte_texte<'a>(
    palette: Palette,
    est_tw: bool,
    anomalie: Option<&'a crate::editor::orthographe::AnomalieOrthographe>,
    mot_inspecte: Option<&'a str>,
    raccourci_note: &'static str,
    hauteur_max: f32,
) -> Element<'a, Message> {
    let mut actions = column![].spacing(2);

    if let Some(a) = anomalie {
        let couleur = a.type_erreur.couleur(&palette);
        actions = actions.push(
            container(
                row![
                    container(Space::new().width(8).height(8)).style(move |_| container::Style {
                        background: Some(couleur.into()),
                        border: iced::Border {
                            radius: 4.0.into(),
                            ..Default::default()
                        },
                        ..Default::default()
                    }),
                    palette
                        .label_gras(format!("{} · « {} »", a.type_erreur.libelle(), a.mot))
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([4, 8]),
        );

        if a.suggestions.is_empty() {
            actions = actions.push(
                container(
                    palette
                        .label("Aucune suggestion")
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                )
                .padding([4, 10]),
            );
        } else {
            for s in &a.suggestions {
                let libelle = if s.is_empty() {
                    "Supprimer la répétition".to_string()
                } else {
                    s.clone()
                };
                actions = actions.push(ligne_texte(
                    lucide_icons::iced::icon_check::<Theme>(),
                    libelle,
                    "",
                    MenuContextuelAction::OrthographeCorriger {
                        debut: a.debut_octet,
                        fin: a.fin_octet,
                        remplacement: s.clone(),
                    },
                    palette,
                ));
            }
        }

        if let Some(premiere) = a.suggestions.first().filter(|s| {
            !s.is_empty()
                && a.type_erreur == crate::editor::orthographe::TypeErreurOrthographe::Orthographe
        }) {
            actions = actions.push(ligne_texte(
                lucide_icons::iced::icon_replace_all::<Theme>(),
                format!("Remplacer partout par « {premiere} »"),
                "",
                MenuContextuelAction::OrthographeRemplacerTout {
                    mot: a.mot.clone(),
                    remplacement: premiere.clone(),
                },
                palette,
            ));
        }

        actions = actions
            .push(theme::separateur_horizontal(palette))
            .push(ligne_texte(
                lucide_icons::iced::icon_eye_off::<Theme>(),
                "Ignorer dans ce document",
                "",
                MenuContextuelAction::OrthographeIgnorerSession(a.mot.clone()),
                palette,
            ))
            .push(ligne_texte(
                lucide_icons::iced::icon_book_plus::<Theme>(),
                "Ajouter au dictionnaire",
                "",
                MenuContextuelAction::OrthographeAjouterDictionnaire(a.mot.clone()),
                palette,
            ))
            .push(theme::separateur_horizontal(palette));
    }

    if let Some(mot) = mot_inspecte.filter(|m| !m.trim().is_empty()) {
        actions = actions
            .push(ligne_texte(
                lucide_icons::iced::icon_book_open::<Theme>(),
                format!("Définition de « {mot} »"),
                "",
                MenuContextuelAction::WiktionnaireApercu(mot.to_string()),
                palette,
            ))
            .push(ligne_texte(
                lucide_icons::iced::icon_external_link::<Theme>(),
                "Ouvrir sur le Wiktionnaire",
                "",
                MenuContextuelAction::OrthographeWiktionnaire(mot.to_string()),
                palette,
            ))
            .push(theme::separateur_horizontal(palette));
    }

    actions = actions
        .push(ligne_texte(
            lucide_icons::iced::icon_scissors::<Theme>(),
            "Couper",
            "Ctrl+X",
            MenuContextuelAction::Couper,
            palette,
        ))
        .push(ligne_texte(
            lucide_icons::iced::icon_copy::<Theme>(),
            "Copier",
            "Ctrl+C",
            MenuContextuelAction::Copier,
            palette,
        ))
        .push(ligne_texte(
            lucide_icons::iced::icon_clipboard_paste::<Theme>(),
            "Coller",
            "Ctrl+V",
            MenuContextuelAction::Coller,
            palette,
        ));

    if est_tw {
        actions = actions
            .push(theme::separateur_horizontal(palette))
            .push(ligne_texte(
                lucide_icons::iced::icon_bold::<Theme>(),
                "Gras",
                "Ctrl+B",
                MenuContextuelAction::Format(FormatAction::Gras),
                palette,
            ))
            .push(ligne_texte(
                lucide_icons::iced::icon_italic::<Theme>(),
                "Italique",
                "Ctrl+I",
                MenuContextuelAction::Format(FormatAction::Italique),
                palette,
            ))
            .push(ligne_texte(
                lucide_icons::iced::icon_underline::<Theme>(),
                "Souligné",
                "Ctrl+U",
                MenuContextuelAction::Format(FormatAction::Souligne),
                palette,
            ))
            .push(ligne_texte(
                lucide_icons::iced::icon_message_square_plus::<Theme>(),
                "Note de bas de page",
                raccourci_note,
                MenuContextuelAction::NoteInserer,
                palette,
            ));
    }

    actions = actions
        .push(theme::separateur_horizontal(palette))
        .push(ligne_texte(
            lucide_icons::iced::icon_search::<Theme>(),
            "Rechercher…",
            "Ctrl+F",
            MenuContextuelAction::Rechercher,
            palette,
        ))
        .push(theme::separateur_horizontal(palette))
        .push(ligne_texte(
            lucide_icons::iced::icon_text_select::<Theme>(),
            "Tout sélectionner",
            "Ctrl+A",
            MenuContextuelAction::ToutSelectionner,
            palette,
        ))
        .push(theme::separateur_horizontal(palette))
        .push(ligne_texte(
            lucide_icons::iced::icon_undo::<Theme>(),
            "Annuler",
            "Ctrl+Z",
            MenuContextuelAction::Annuler,
            palette,
        ))
        .push(ligne_texte(
            lucide_icons::iced::icon_redo::<Theme>(),
            "Rétablir",
            "Ctrl+Y",
            MenuContextuelAction::Retablir,
            palette,
        ));

    container(scrollable(actions).height(Length::Shrink))
        .padding(6)
        .width(Length::Fixed(LARGEUR_TEXTE))
        .max_height(hauteur_max)
        .style(theme::panneau(palette))
        .into()
}

fn carte_tableau<'a>(
    palette: Palette,
    offset: usize,
    info: InfoTableau,
    hauteur_max: f32,
) -> Element<'a, Message> {
    let repere = if info.rangee == 0 {
        format!("En-tête · C{}", info.colonne + 1)
    } else if info.rangee == 1 {
        format!("Séparateur · C{}", info.colonne + 1)
    } else {
        format!("L{} · C{}", info.rangee - 1, info.colonne + 1)
    };

    let msg = move |action: ActionTableau| Message::TableauAction {
        offset: Some(offset),
        action,
    };

    // En-tête de repérage.
    let entete = row![
        theme::icon(
            lucide_icons::iced::icon_table::<Theme>(),
            14.0,
            palette.accent,
        ),
        palette.label_gras("Tableau").size(theme::jetons::CORPS),
        Space::new().width(Length::Fill),
        theme::pastille(palette, repere, palette.accent),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .padding([2, 4]);

    // Alignement de la colonne en un seul geste (3 pilules).
    let alignement_bar = container(
        row![
            pilule_alignement(palette, "Gauche", Alignement::Gauche, info.alignement, msg),
            pilule_alignement(palette, "Centré", Alignement::Centre, info.alignement, msg),
            pilule_alignement(palette, "Droite", Alignement::Droite, info.alignement, msg),
        ]
        .spacing(3)
        .width(Length::Fill),
    )
    .padding(3)
    .width(Length::Fill)
    .style(theme::surface_douce(palette));

    let section_titre = |nom: &'static str| {
        container(
            palette
                .label_gras(nom)
                .size(theme::jetons::CHAPEAU)
                .color(palette.text_muted),
        )
        .padding([2, 4])
    };

    // Actions de lignes (paires symétriques compactes).
    let lignes = column![
        section_titre("LIGNES"),
        row![
            bouton_compact(
                palette,
                "+ Au-dessus",
                Some(msg(ActionTableau::InsererLigneDessus)),
                false,
            ),
            bouton_compact(
                palette,
                "+ En dessous",
                Some(msg(ActionTableau::InsererLigneDessous)),
                false,
            ),
        ]
        .spacing(4),
        row![
            bouton_compact(
                palette,
                "Dupliquer",
                info.peut_supprimer_ligne
                    .then(|| msg(ActionTableau::DupliquerLigne)),
                false,
            ),
            bouton_compact(
                palette,
                "Vider la ligne",
                info.peut_supprimer_ligne
                    .then(|| msg(ActionTableau::ViderLigne)),
                false,
            ),
        ]
        .spacing(4),
        row![
            bouton_compact(
                palette,
                "↑ Monter",
                info.peut_monter_ligne
                    .then(|| msg(ActionTableau::DeplacerLigneHaut)),
                false,
            ),
            bouton_compact(
                palette,
                "↓ Descendre",
                info.peut_descendre_ligne
                    .then(|| msg(ActionTableau::DeplacerLigneBas)),
                false,
            ),
        ]
        .spacing(4),
        ligne_tableau_action(
            palette,
            lucide_icons::iced::icon_trash_2::<Theme>(),
            "Supprimer la ligne",
            "",
            info.peut_supprimer_ligne
                .then(|| msg(ActionTableau::SupprimerLigne)),
            true,
        ),
    ]
    .spacing(3);

    // Actions de colonnes.
    let colonnes = column![
        section_titre("COLONNES"),
        row![
            bouton_compact(
                palette,
                "+ À gauche",
                Some(msg(ActionTableau::InsererColonneGauche)),
                false,
            ),
            bouton_compact(
                palette,
                "+ À droite",
                Some(msg(ActionTableau::InsererColonneDroite)),
                false,
            ),
        ]
        .spacing(4),
        row![
            bouton_compact(
                palette,
                "Dupliquer",
                Some(msg(ActionTableau::DupliquerColonne)),
                false,
            ),
            bouton_compact(
                palette,
                "← Gauche",
                info.peut_gauche_colonne
                    .then(|| msg(ActionTableau::DeplacerColonneGauche)),
                false,
            ),
            bouton_compact(
                palette,
                "Droite →",
                info.peut_droite_colonne
                    .then(|| msg(ActionTableau::DeplacerColonneDroite)),
                false,
            ),
        ]
        .spacing(4),
        ligne_tableau_action(
            palette,
            lucide_icons::iced::icon_trash_2::<Theme>(),
            "Supprimer la colonne",
            "",
            info.peut_supprimer_colonne
                .then(|| msg(ActionTableau::SupprimerColonne)),
            true,
        ),
    ]
    .spacing(3);

    // Actions globales sur le tableau et la cellule.
    let outils = column![
        section_titre("TABLEAU & CELLULE"),
        row![
            bouton_compact(
                palette,
                "Trier A → Z",
                info.peut_trier
                    .then(|| msg(ActionTableau::TrierColonneCroissant)),
                false,
            ),
            bouton_compact(
                palette,
                "Trier Z → A",
                info.peut_trier
                    .then(|| msg(ActionTableau::TrierColonneDecroissant)),
                false,
            ),
        ]
        .spacing(4),
        row![
            bouton_compact(
                palette,
                "Aligner la grille",
                Some(msg(ActionTableau::FormaterTableau)),
                false,
            ),
            bouton_compact(
                palette,
                "Vider la cellule",
                (info.rangee != 1).then(|| msg(ActionTableau::ViderCellule)),
                false,
            ),
        ]
        .spacing(4),
        row![
            bouton_compact(
                palette,
                "Sortir dessous",
                Some(msg(ActionTableau::SortirTableau)),
                false,
            ),
            bouton_compact(
                palette,
                "Supprimer tableau",
                Some(msg(ActionTableau::SupprimerTableau)),
                true,
            ),
        ]
        .spacing(4),
    ]
    .spacing(3);

    // Presse-papiers toujours accessible en pied de menu.
    let edition = row![
        bouton_presse_papiers(palette, "Couper", MenuContextuelAction::Couper),
        bouton_presse_papiers(palette, "Copier", MenuContextuelAction::Copier),
        bouton_presse_papiers(palette, "Coller", MenuContextuelAction::Coller),
    ]
    .spacing(4)
    .width(Length::Fill);

    let corps = column![
        entete,
        alignement_bar,
        theme::separateur_horizontal(palette),
        lignes,
        theme::separateur_horizontal(palette),
        colonnes,
        theme::separateur_horizontal(palette),
        outils,
        theme::separateur_horizontal(palette),
        edition,
    ]
    .spacing(6);

    container(scrollable(corps).height(Length::Shrink))
        .padding(8)
        .width(Length::Fixed(LARGEUR_TABLEAU))
        .max_height(hauteur_max)
        .style(theme::panneau(palette))
        .into()
}

fn pilule_alignement<'a>(
    palette: Palette,
    libelle: &'static str,
    cible: Alignement,
    courant: Alignement,
    creer_msg: impl Fn(ActionTableau) -> Message,
) -> Element<'a, Message> {
    let actif = cible == courant;
    button(container(palette.label(libelle).size(theme::jetons::DETAIL)).center_x(Length::Fill))
        .on_press(creer_msg(ActionTableau::AlignerColonne(cible)))
        .padding([4, 6])
        .width(Length::Fill)
        .style(move |_, s| theme::bouton_pilule(s, palette, actif))
        .into()
}

fn bouton_compact<'a>(
    palette: Palette,
    libelle: &'static str,
    message: Option<Message>,
    danger: bool,
) -> Element<'a, Message> {
    let couleur = if message.is_none() {
        iced::Color {
            a: 0.4,
            ..palette.text_muted
        }
    } else if danger {
        palette.danger
    } else {
        palette.text
    };
    let mut btn = button(
        container(
            palette
                .label(libelle)
                .size(theme::jetons::DETAIL)
                .color(couleur),
        )
        .center_x(Length::Fill),
    )
    .padding([5, 6])
    .width(Length::Fill);
    if let Some(msg) = message {
        btn = btn.on_press(msg);
    }
    btn.style(move |_, s| {
        if danger {
            theme::bouton_danger(s, palette)
        } else {
            theme::bouton_secondaire(s, palette)
        }
    })
    .into()
}

fn ligne_tableau_action<'a>(
    palette: Palette,
    glyphe: iced::widget::Text<'a, Theme>,
    libelle: &'static str,
    raccourci: &'static str,
    message: Option<Message>,
    danger: bool,
) -> Element<'a, Message> {
    let actif = message.is_some();
    let couleur = if !actif {
        iced::Color {
            a: 0.4,
            ..palette.text_muted
        }
    } else if danger {
        palette.danger
    } else {
        palette.text
    };
    let contenu = row![
        theme::icon(glyphe, 13.0, couleur),
        palette
            .label(libelle)
            .size(theme::jetons::DETAIL)
            .color(couleur),
        Space::new().width(Length::Fill),
        theme::touche_clavier(palette, raccourci),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let mut btn = button(contenu).padding([5, 8]).width(Length::Fill);
    if let Some(msg) = message {
        btn = btn.on_press(msg);
    }
    btn.style(move |_, s| {
        if danger {
            theme::bouton_danger(s, palette)
        } else {
            theme::bouton_discret(s, palette)
        }
    })
    .into()
}

fn bouton_presse_papiers<'a>(
    palette: Palette,
    libelle: &'static str,
    action: MenuContextuelAction,
) -> Element<'a, Message> {
    button(
        container(
            palette
                .label(libelle)
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        )
        .center_x(Length::Fill),
    )
    .on_press(Message::MenuContextuelExecuter(action))
    .padding([4, 6])
    .width(Length::Fill)
    .style(move |_, s| theme::bouton_discret(s, palette))
    .into()
}

/// Une ligne d'action du menu texte : icône, libellé, raccourci.
fn ligne_texte<'a>(
    glyphe: iced::widget::Text<'a, Theme>,
    libelle: impl iced::widget::text::IntoFragment<'a>,
    raccourci: &'static str,
    action: MenuContextuelAction,
    palette: Palette,
) -> Element<'a, Message> {
    let contenu = row![
        theme::icon(glyphe, 15.0, palette.text_muted),
        palette
            .label(libelle)
            .size(theme::jetons::CORPS)
            .color(palette.text),
        Space::new().width(Length::Fill),
        theme::touche_clavier(palette, raccourci),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    button(contenu)
        .on_press(Message::MenuContextuelExecuter(action))
        .padding([6, 9])
        .width(Length::Fill)
        .height(Length::Fixed(LIGNE))
        .style(move |_, statut| theme::bouton_discret(statut, palette))
        .into()
}
