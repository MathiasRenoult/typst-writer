//! Panneau flottant de personnalisation rapide du compteur de mots.
//!
//! Ouvert en un clic sur le compteur de la barre d'état (ou du panneau latéral),
//! il montre la ventilation exacte du document et de la sélection courante, et
//! laisse ajuster en direct ce qui entre dans le total et comment les mots sont
//! découpés.

use crate::app::message::{OptionComptage, PrereglageComptage};
use crate::app::{Message, State};
use crate::langage::volume::{ModeComptage, OptionsComptage};
use crate::ui::theme::{self, Palette};
use iced::widget::{Space, button, column, container, mouse_area, row, scrollable};
use iced::{Alignment, Element, Length, Padding, Theme};

const LARGEUR: f32 = 376.0;

/// Formate un entier avec espaces fines insécables par milliers.
pub(crate) fn formater_entier(n: usize) -> String {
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

/// Libellé grammaticalement juste pour un compte de mots.
pub(crate) fn libelle_mots(n: usize) -> String {
    match n {
        0 => "0 mot".to_string(),
        1 => "1 mot".to_string(),
        n => format!("{} mots", formater_entier(n)),
    }
}

/// Le panneau flottant, ancré au-dessus de la barre d'état quand il est ouvert.
pub fn view(state: &State) -> Element<'_, Message> {
    if !state.compteur_ouvert {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    }

    let palette = state.resolved.palette;
    let options = state.comptage;
    let volume = state.volume();
    let total = state.word_count();
    let minutes = volume.minutes_lecture(&options);

    // En-tête compact.
    let entete = row![
        theme::icon(
            lucide_icons::iced::icon_sliders_horizontal::<Theme>(),
            15.0,
            palette.accent,
        ),
        palette
            .label_gras("Compteur de mots")
            .size(theme::jetons::SAILLANT),
        Space::new().width(Length::Fill),
        theme::infobulle(
            palette,
            button(theme::icon(
                lucide_icons::iced::icon_x::<Theme>(),
                14.0,
                palette.text_muted,
            ))
            .on_press(Message::CompteurFermer)
            .padding([4, 6])
            .style(move |_, s| theme::bouton_discret(s, palette)),
            "Fermer le compteur (Échap)",
            iced::widget::tooltip::Position::Top,
        ),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    // Résumé principal : total actif, caractères et temps de lecture.
    let lecture = if minutes == 0 {
        "Moins d'1 min".to_string()
    } else {
        format!("~{minutes} min de lecture")
    };
    let resume = container(
        column![
            row![
                palette
                    .label_gras(libelle_mots(total))
                    .size(theme::jetons::HERO)
                    .color(palette.accent),
                Space::new().width(Length::Fill),
                theme::pastille(palette, lecture, palette.text_muted),
            ]
            .align_y(Alignment::Center),
            palette
                .label(format!(
                    "{} caractères · {} sans espaces",
                    formater_entier(volume.caracteres),
                    formater_entier(volume.caracteres_sans_espaces),
                ))
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        ]
        .spacing(4),
    )
    .padding(12)
    .width(Length::Fill)
    .style(theme::surface_douce(palette));

    // Encart dédié à la sélection lorsqu'un passage est surligné.
    let bloc_selection: Option<Element<'_, Message>> = state.selection_volume().map(|sel| {
        let mots_sel = sel.total(&options);
        let tous_sel = sel.tous_les_mots();
        let part = if total > 0 {
            format!(" · {:.0} %", (mots_sel as f32 / total as f32) * 100.0)
        } else {
            String::new()
        };
        let mut details = column![
            row![
                theme::icon(
                    lucide_icons::iced::icon_text_select::<Theme>(),
                    14.0,
                    palette.accent,
                ),
                palette
                    .label_gras(format!("Sélection : {}", libelle_mots(mots_sel)))
                    .size(theme::jetons::CORPS)
                    .color(palette.accent),
                Space::new().width(Length::Fill),
                palette
                    .label(format!("{} car.{part}", formater_entier(sel.caracteres)))
                    .size(theme::jetons::CHAPEAU)
                    .color(palette.text_muted),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        ]
        .spacing(3);

        if tous_sel > mots_sel {
            let exclus = tous_sel - mots_sel;
            details = details.push(
                palette
                    .label(format!(
                        "Dont {} exclu{} par les filtres actifs",
                        libelle_mots(exclus),
                        if exclus > 1 { "s" } else { "" }
                    ))
                    .size(theme::jetons::CHAPEAU)
                    .color(palette.text_muted),
            );
        }

        container(details)
            .padding([9, 12])
            .width(Length::Fill)
            .style(move |_| container::Style {
                background: Some(theme::teinte(palette.surface, palette.accent, 0.13).into()),
                border: iced::Border {
                    color: iced::Color {
                        a: 0.55,
                        ..palette.accent
                    },
                    width: 1.0,
                    radius: theme::jetons::RAYON_CONTROLE.into(),
                },
                ..Default::default()
            })
            .into()
    });

    // Préréglages en un clic.
    let est_defaut = options
        == OptionsComptage {
            mode: options.mode,
            ..OptionsComptage::default()
        };
    let est_prose = options == OptionsComptage::prose_auteur(options.mode);
    let est_tout = options == OptionsComptage::tout(options.mode);

    let prereglages = row![
        bouton_preset(
            palette,
            "Par défaut",
            est_defaut,
            PrereglageComptage::Defaut,
        ),
        bouton_preset(
            palette,
            "Prose seule",
            est_prose,
            PrereglageComptage::ProseAuteur,
        ),
        bouton_preset(palette, "Tout compter", est_tout, PrereglageComptage::Tout),
    ]
    .spacing(6)
    .width(Length::Fill);

    // Ventilation par catégorie avec cases à cocher en direct.
    let ligne_base = row![
        palette
            .label("Texte courant")
            .size(theme::jetons::DETAIL)
            .color(palette.text)
            .width(Length::Fill),
        palette
            .label_gras(formater_entier(volume.mots_prose))
            .size(theme::jetons::DETAIL)
            .color(palette.text),
    ]
    .padding([2, 2])
    .align_y(Alignment::Center);

    let categories = column![
        palette
            .label_gras("ÉLÉMENTS INCLUS")
            .size(theme::jetons::CHAPEAU)
            .color(palette.text_muted),
        ligne_base,
        ligne_option(
            palette,
            "Citations en bloc (>)",
            options.inclure_citations_bloc,
            volume.mots_citations,
            OptionComptage::CitationsBloc,
        ),
        ligne_option(
            palette,
            "Citations entre guillemets (« »)",
            options.inclure_citations_guillemets,
            volume.mots_citations_guillemets,
            OptionComptage::CitationsGuillemets,
        ),
        ligne_option(
            palette,
            "Notes de bas de page",
            options.inclure_notes,
            volume.mots_notes,
            OptionComptage::Notes,
        ),
        ligne_option(
            palette,
            "Titres",
            options.inclure_titres,
            volume.mots_titres,
            OptionComptage::Titres,
        ),
        ligne_option(
            palette,
            "Tableaux et légendes",
            options.inclure_tableaux_legendes,
            volume.mots_tableaux_legendes,
            OptionComptage::TableauxLegendes,
        ),
    ]
    .spacing(6);

    // Sélecteur de méthode de comptage des mots.
    let mut boutons_mode = row![].spacing(4).width(Length::Fill);
    for mode in ModeComptage::TOUS {
        let actif = options.mode == mode;
        boutons_mode = boutons_mode.push(
            button(
                container(palette.label(mode.libelle()).size(theme::jetons::DETAIL))
                    .center_x(Length::Fill),
            )
            .on_press(Message::CompteurMode(mode))
            .padding([6, 6])
            .width(Length::Fill)
            .style(move |_, s| theme::bouton_pilule(s, palette, actif)),
        );
    }

    let methode = column![
        palette
            .label_gras("MÉTHODE DE COMPTAGE")
            .size(theme::jetons::CHAPEAU)
            .color(palette.text_muted),
        container(boutons_mode)
            .padding(3)
            .width(Length::Fill)
            .style(theme::surface_douce(palette)),
        palette
            .label(options.mode.exemple())
            .size(theme::jetons::CHAPEAU)
            .color(palette.text_muted),
    ]
    .spacing(6);

    let mut contenu = column![entete, resume].spacing(12);
    if let Some(sel) = bloc_selection {
        contenu = contenu.push(sel);
    }
    contenu = contenu
        .push(prereglages)
        .push(theme::separateur_horizontal(palette))
        .push(categories)
        .push(theme::separateur_horizontal(palette))
        .push(methode);

    let hauteur_max =
        (state.window_size.height - crate::ui::status_bar::BAR_HEIGHT - 36.0).max(200.0);

    // Le clic dans la carte est absorbé pour ne pas fermer le panneau.
    let carte = mouse_area(
        container(scrollable(contenu).height(Length::Shrink))
            .width(Length::Fixed(LARGEUR))
            .max_height(hauteur_max)
            .padding(16)
            .style(theme::panneau(palette)),
    )
    .on_press(Message::Rien);

    // Fond transparent : un clic hors du panneau le referme aussitôt sans
    // masquer le texte que l'auteur est en train de relire.
    let place = container(carte)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(iced::alignment::Horizontal::Right)
        .align_y(iced::alignment::Vertical::Bottom)
        .padding(Padding {
            top: 16.0,
            right: 16.0,
            bottom: crate::ui::status_bar::BAR_HEIGHT + 8.0,
            left: 16.0,
        });

    mouse_area(place)
        .on_press(Message::CompteurFermer)
        .on_right_press(Message::CompteurFermer)
        .into()
}

fn bouton_preset<'a>(
    palette: Palette,
    libelle: &'static str,
    actif: bool,
    prereglage: PrereglageComptage,
) -> Element<'a, Message> {
    button(container(palette.label(libelle).size(theme::jetons::DETAIL)).center_x(Length::Fill))
        .on_press(Message::CompteurPrereglage(prereglage))
        .padding([5, 8])
        .width(Length::Fill)
        .style(move |_, s| theme::bouton_pilule(s, palette, actif))
        .into()
}

fn ligne_option<'a>(
    palette: Palette,
    libelle: &'static str,
    actif: bool,
    compte: usize,
    option: OptionComptage,
) -> Element<'a, Message> {
    let couleur_compte = if actif {
        palette.text
    } else {
        iced::Color {
            a: 0.45,
            ..palette.text_muted
        }
    };
    row![
        theme::case(palette, actif)
            .label(libelle)
            .text_size(theme::jetons::DETAIL)
            .on_toggle(move |_| Message::CompteurOption(option)),
        Space::new().width(Length::Fill),
        palette
            .label(formater_entier(compte))
            .size(theme::jetons::DETAIL)
            .color(couleur_compte),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}
