//! Le panneau de construction d'une citation biblique.
//!
//! Un livre, un chapitre, des versets : la référence s'ajoute à la liste,
//! puis les références accumulées s'insèrent ensemble dans **une seule**
//! balise `{{…}}`. La forme choisie ici ne touche pas aux normes du projet.

use crate::app::Message;
use crate::app::state::State;
use crate::plugins::bible::{
    BiblePanneau, FormeLivre, LivreChoix, Traduction, afficher, afficher_groupe_forme,
};
use crate::ui::theme;
use iced::widget::{Space, button, column, combo_box, container, row, scrollable};
use iced::{Alignment, Element, Length};

pub fn id_directe() -> iced::widget::Id {
    iced::widget::Id::new("reference-biblique-directe")
}

/// La fenêtre du panneau d'insertion.
pub fn view<'a>(state: &'a State, panneau: &'a BiblePanneau) -> Element<'a, Message> {
    let palette = state.resolved.palette;

    let modification = panneau.remplacement.is_some() || panneau.edition_entree.is_some();
    let edition_entree = panneau.edition_entree.is_some();
    let entete = row![
        palette
            .label_gras(if modification {
                "Modifier la référence"
            } else {
                "Insérer une référence biblique"
            })
            .size(theme::jetons::TITRE),
        Space::new().width(Length::Fill),
        theme::touche_clavier(palette, "Échap"),
    ]
    .spacing(theme::jetons::PAS)
    .align_y(Alignment::Center);

    let directe: Element<'_, Message> = if panneau.accepte_directe() {
        let effacer: Element<'_, Message> = if panneau.directe.is_empty() {
            Space::new().width(Length::Fixed(0.0)).into()
        } else {
            button(palette.label("Effacer").size(theme::jetons::DETAIL))
                .on_press(Message::BiblePanneauDirect(String::new()))
                .padding(theme::jetons::PAD_BOUTON_COMPACT)
                .style(move |_, s| theme::bouton_secondaire(s, palette))
                .into()
        };
        let ligne = row![
            theme::champ(
                palette,
                "Saisie directe : Jn 3.16 ; Rm 8,28 puis Entrée",
                &panneau.directe,
            )
            .id(id_directe())
            .on_input(Message::BiblePanneauDirect)
            .on_submit(Message::BiblePanneauInserer)
            .width(Length::Fill),
            effacer,
        ]
        .spacing(6)
        .align_y(Alignment::Center);
        let apercu_direct: Element<'_, Message> = if panneau.directe.is_empty() {
            Space::new().height(Length::Fixed(0.0)).into()
        } else {
            let (texte, couleur) = match panneau.apercu_direct.as_deref() {
                Some(ok) => (ok, palette.accent),
                None => (
                    "Référence incomplète ou inconnue. Exemple : Jn 3.16 ; Rm 8,28",
                    palette.text_muted,
                ),
            };
            container(
                palette
                    .label(texte)
                    .size(theme::jetons::DETAIL)
                    .color(couleur),
            )
            .padding([4, 8])
            .width(Length::Fill)
            .style(theme::surface_douce(palette))
            .into()
        };
        column![ligne, apercu_direct].spacing(4).into()
    } else {
        Space::new().height(0).into()
    };

    let tous_les_livres = crate::plugins::bible::livres(state.plugins.bible.traduction);
    let choix_courant = panneau.livre.and_then(|index| {
        tous_les_livres
            .get(index)
            .map(|livre| LivreChoix::depuis(index, livre, panneau.forme))
    });
    let mut traductions = Traduction::toutes();
    traductions.sort_by_key(|t| match t.groupe() {
        "Français" => 0,
        "FR · Deutéro. / Apoc." => 1,
        "Anglais" => 2,
        "EN · Apocryphes" => 3,
        "Langues sources" => 4,
        _ => 5,
    });
    let libelles: Vec<String> = traductions.iter().map(Traduction::libelle).collect();
    let version = row![
        palette
            .label("Version")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        Space::new().width(Length::Fill),
        theme::selecteur(
            palette,
            libelles,
            Some(state.plugins.bible.traduction.libelle()),
            move |choix: String| {
                let traduction = traductions
                    .iter()
                    .copied()
                    .find(|traduction| traduction.libelle() == choix)
                    .unwrap_or_default();
                Message::BibleTraduction(traduction)
            },
        )
        .width(Length::Fixed(260.0)),
    ]
    .align_y(Alignment::Center);

    let choix_livre = combo_box(
        &panneau.choix,
        "Chercher un livre",
        choix_courant.as_ref(),
        |choix| Message::BiblePanneauLivre(choix.rang),
    )
    .on_input(Message::BiblePanneauRecherche)
    .font(palette.interface)
    .size(theme::jetons::CORPS)
    .padding(theme::jetons::PAD_CHAMP)
    .input_style(move |_, s| theme::champ_style(s, palette))
    .menu_style(move |_| theme::menu_selecteur_style(palette))
    .width(Length::Fill)
    .menu_height(Length::Fixed(260.0));

    let hors_canon = panneau
        .livre
        .and_then(|index| tous_les_livres.get(index))
        .is_some_and(|livre| crate::langage::references::est_hors_canon(&livre.osis));
    let note_hors_canon: Element<'_, Message> = if hors_canon {
        palette
            .label(
                "Ce livre est hors du canon protestant : sa référence est citée ; \
                 vérifiez que la version consultée en fournit le texte.",
            )
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted)
            .into()
    } else {
        Space::new().height(Length::Fixed(0.0)).into()
    };

    let champs = row![
        theme::champ(palette, "Chapitre (1-11)", &panneau.chapitre)
            .on_input(Message::BiblePanneauChapitre)
            .on_submit(Message::BiblePanneauAjouter)
            .width(Length::Fixed(120.0)),
        theme::champ(palette, "Versets : 16, 17-18", &panneau.versets)
            .on_input(Message::BiblePanneauVersets)
            .on_submit(Message::BiblePanneauAjouter)
            .width(Length::Fill),
        button(palette.label("Ajouter").size(theme::jetons::CORPS))
            .on_press(Message::BiblePanneauAjouter)
            .padding(theme::jetons::PAD_BOUTON)
            .style(move |_, s| theme::bouton_secondaire(s, palette)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let mut references = column![
        palette
            .label("Références de cette citation")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted)
    ]
    .spacing(4);

    if panneau.references.is_empty() {
        references = references.push(
            palette
                .label("Aucune référence ajoutée.")
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    } else {
        for (index, reference) in panneau.references.iter().enumerate() {
            references = references.push(
                row![
                    palette
                        .label(afficher(reference, &state.reglages.references))
                        .size(theme::jetons::CORPS)
                        .width(Length::Fill),
                    button(palette.label("Retirer").size(theme::jetons::DETAIL),)
                        .on_press(Message::BiblePanneauRetirer(index))
                        .padding(theme::jetons::PAD_BOUTON_COMPACT)
                        .style(move |_, s| theme::bouton_danger(s, palette)),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            );
        }
    }

    let references = scrollable(container(references).padding(iced::Padding {
        right: 12.0,
        ..Default::default()
    }))
    .height(Length::Fixed(140.0));
    let texte_libre = theme::champ(
        palette,
        "Texte libre (les guillemets sont ajoutés)",
        &panneau.texte_libre,
    )
    .on_input(Message::BiblePanneauTexte);

    let options_forme = [
        "Hérité du document",
        "Long",
        "Abrégé avec points",
        "Abrégé sans points",
        "OSIS",
        "TOB",
    ];
    let forme_courante = match panneau.forme {
        None => "Hérité du document",
        Some(FormeLivre::FrancaiseLongue) => "Long",
        Some(FormeLivre::FrancaiseCourte) => "Abrégé avec points",
        Some(FormeLivre::SansPoint) => "Abrégé sans points",
        Some(FormeLivre::Osis) => "OSIS",
        Some(FormeLivre::Tob) => "TOB",
    };
    let forme = theme::selecteur(palette, options_forme, Some(forme_courante), |choix| {
        Message::BiblePanneauForme(match choix {
            "Long" => Some(FormeLivre::FrancaiseLongue),
            "Abrégé avec points" => Some(FormeLivre::FrancaiseCourte),
            "Abrégé sans points" => Some(FormeLivre::SansPoint),
            "OSIS" => Some(FormeLivre::Osis),
            "TOB" => Some(FormeLivre::Tob),
            _ => None,
        })
    })
    .width(Length::Fixed(190.0));

    let apercu = if panneau.references.is_empty() {
        String::new()
    } else {
        let corps = match panneau.forme {
            Some(forme) => {
                afficher_groupe_forme(&panneau.references, &state.reglages.references, Some(forme))
            }
            None => crate::plugins::bible::afficher_groupe(
                &panneau.references,
                &state.reglages.references,
            ),
        };
        let mut corps = corps;
        if !panneau.texte_libre.trim().is_empty() {
            if !corps.is_empty() {
                corps.push_str(&state.reglages.references.separateur_livre);
            }
            corps.push_str(&crate::langage::references::texte_libre_source(
                &panneau.texte_libre,
            ));
        }
        if let Some(forme) = panneau.forme {
            corps.push_str(match forme {
                FormeLivre::FrancaiseLongue => "|long",
                FormeLivre::FrancaiseCourte => "|court",
                FormeLivre::Osis => "|osis",
                FormeLivre::SansPoint => "|sanspoint",
                FormeLivre::Tob => "|tob",
            });
        }
        format!("{{{{{corps}}}}}")
    };

    let peut_inserer = panneau.apercu_direct.is_some()
        || !panneau.references.is_empty()
        || panneau.saisie_modifiee;
    let pied = row![
        palette
            .label(if edition_entree {
                "Entrée pour enregistrer · Échap"
            } else {
                "Tab · Entrée pour ajouter · Échap"
            })
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        Space::new().width(Length::Fill),
        theme::action_secondaire(palette, "Annuler", Message::BiblePanneauFermer),
        theme::action_principale(
            palette,
            if modification {
                "Enregistrer"
            } else {
                "Insérer la citation"
            },
            peut_inserer.then_some(Message::BiblePanneauInserer),
        ),
    ]
    .spacing(theme::jetons::PAS)
    .align_y(Alignment::Center);

    let apercu_widget: Element<'_, Message> = if apercu.is_empty() {
        column![].into()
    } else {
        container(palette.label(apercu).size(theme::jetons::DETAIL))
            .padding([6, 10])
            .style(theme::surface_douce(palette))
            .into()
    };

    let corps = if edition_entree {
        column![directe, version, choix_livre, champs, note_hors_canon].spacing(10)
    } else {
        column![
            directe,
            version,
            choix_livre,
            champs,
            note_hors_canon,
            references,
            texte_libre,
            row![
                palette
                    .label("Forme d'affichage")
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
                Space::new().width(Length::Fill),
                forme,
            ]
            .align_y(Alignment::Center),
            apercu_widget,
        ]
        .spacing(10)
    };

    fenetre_bible(
        state,
        column![
            entete,
            theme::separateur_horizontal(palette),
            scrollable(container(corps).padding(iced::Padding {
                right: 12.0,
                ..Default::default()
            }))
            .height(Length::Shrink),
            theme::separateur_horizontal(palette),
            pied,
        ]
        .spacing(theme::jetons::GRAND_PAS)
        .into(),
    )
}

fn fenetre_bible<'a>(state: &State, contenu: Element<'a, Message>) -> Element<'a, Message> {
    let palette = state.resolved.palette;
    let fenetre_interne = container(contenu)
        .max_height((state.window_size.height - 32.0).max(1.0))
        .width(Length::Fixed(
            560.0_f32.min((state.window_size.width - 32.0).max(1.0)),
        ))
        .padding(theme::jetons::PAD_DIALOGUE)
        .style(theme::panneau(palette));

    crate::ui::voile(
        container(fenetre_interne)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
}
