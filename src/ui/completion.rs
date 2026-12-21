//! La fenêtre de suggestions de citation.
//!
//! La liste de complétion des commandes `#` reste une fenêtre **fixe, au
//! centre de l'écran**. Le **composeur de notes** de références, lui, est une
//! bulle posée près du curseur par `ui::editor` : il ne couvre ni ne bloque le
//! document, et un clic dans le texte le referme.
//!
//! Ses deux visages : choisir une référence, donner la page, ajouter une autre
//! référence à la même note ; ou la liste de complétion du serveur.

use iced::widget::{Space, button, column, container, row};
use iced::{Alignment, Element, Length};

use crate::app::composeur::{Composeur, Etape};
use crate::app::message::Message;
use crate::app::state::State;
use crate::ui::editor::{bubble_style, completion_popup};
use crate::ui::theme::{self, Palette};

/// Largeur de la fenêtre de suggestions.
const LARGEUR: f32 = 400.0;

/// La fenêtre, ou sa place vide.
///
/// Sa place est **toujours** dans la page, comme celle de la fenêtre de mise en
/// page : la forme de l'arbre de widgets ne change jamais quand elle s'ouvre.
pub fn view(state: &State) -> Element<'_, Message> {
    let palette = state.resolved.palette;

    if let Some(panneau) = state.plugins.bible.panneau.as_ref() {
        return crate::ui::bible::view(state, panneau);
    }

    if state.composeur.is_some() {
        // Le composeur est une bulle posée sur l'éditeur, pas une fenêtre
        // centrale : il vit dans `ui::editor`, près du curseur. Ici, sa place
        // reste vide.
        return container(Space::new()).into();
    }

    let Some(open) = state.completion.as_ref() else {
        return container(Space::new()).into();
    };

    let recherche: Element<'_, Message> = theme::champ(palette, "Chercher un livre", &open.typed)
        .id(iced::widget::Id::new("completion-champ"))
        .on_input(Message::CompletionChercher)
        .into();

    let entete = row![
        palette
            .label_gras("Choisir une référence")
            .size(theme::jetons::TITRE),
        Space::new().width(Length::Fill),
        palette
            .label("Échap pour fermer")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(theme::jetons::PAS)
    .align_y(Alignment::Center);

    let pied = palette
        .label("↑↓ · Tab/Entrée : insérer · Échap")
        .size(theme::jetons::DETAIL)
        .color(palette.text_muted);

    let fenetre = container(
        column![
            entete,
            recherche,
            completion_popup(open, palette, LARGEUR, false),
            pied,
        ]
        .spacing(10),
    )
    .width(Length::Fixed(LARGEUR + 32.0))
    .padding(16)
    .style(bubble_style(palette));

    // La fenêtre est centrée dans toute la page. Le voile intercepte les
    // clics : sortir de la fenêtre ne déplace plus le curseur derrière elle.
    // Une modale : le voile arrête les clics, et l'éditeur a rendu le focus
    // à l'ouverture. On ne travaille plus à travers la fenêtre.
    crate::ui::voile(
        container(fenetre)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
}

/// Le visage composeur : la note se choisit, se pagine, et s'écrit à la fin.
///
/// Le contenu seul est rendu : il est posé en bulle près du curseur par
/// `ui::editor`, sans voile. La fenêtre reste donc non invasive — le texte
/// demeure visible derrière elle.
pub(super) fn contenu_composeur<'a>(
    composeur: &'a Composeur,
    palette: Palette,
    intermediaire: bool,
) -> Element<'a, Message> {
    let apercu = composeur.apercu(intermediaire);
    let (titre, invite, raccourcis) = match composeur.etape {
        Etape::Reference => (
            if composeur.rang.is_some() {
                "Modifier la référence"
            } else if composeur.references.is_empty() {
                "Choisir une référence"
            } else {
                "Ajouter une référence"
            },
            "Auteur, titre, année ou clé…",
            if apercu.is_empty() {
                "Essayez moins de mots ou saisissez une clé complète."
            } else if composeur.ajout_en_attente() {
                "↑ Modifier la note  ·  Tab Ajouter  ·  Entrée Terminer"
            } else {
                "↑ ↓ Choisir  ·  Tab Page  ·  Entrée Insérer"
            },
        ),
        Etape::Page => (
            "Page (facultative)",
            "42 ou 42–45",
            "Maj+Tab Retour  ·  Tab Autre référence  ·  Entrée Insérer",
        ),
    };
    let mut entete = row![palette.label_gras(titre).size(theme::jetons::TITRE)]
        .spacing(theme::jetons::PAS)
        .align_y(Alignment::Center);
    if composeur.etape == Etape::Reference && !composeur.visibles().is_empty() {
        entete = entete.push(
            palette
                .label(format!(
                    "{} / {}",
                    composeur.selection + 1,
                    composeur.visibles().len()
                ))
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    }
    let entete = entete.push(Space::new().width(Length::Fill)).push(
        palette
            .label("Échap Annuler")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    );

    // Le champ reste au même rang dans l'arbre de widgets aux deux étapes.
    let champ = theme::champ(palette, invite, &composeur.saisie)
        .id(Composeur::champ_id())
        .on_input(Message::ComposeurSaisie)
        .width(Length::Fill);
    let mut contenu = column![entete, champ].spacing(theme::jetons::PAS);
    if !composeur.references.is_empty() {
        contenu = contenu.push(lignes_note(composeur, palette));
    }
    contenu = match composeur.etape {
        Etape::Reference => contenu.push(liste_references(composeur, palette)),
        Etape::Page => contenu.push(
            column![
                palette
                    .label("Saisissez le numéro seul. Le style de citation règle l’affichage.")
                    .size(theme::jetons::CORPS)
                    .color(palette.text_muted),
                row![
                    button(palette.label("Retour").size(theme::jetons::DETAIL))
                        .on_press(Message::ComposeurRevenir)
                        .padding(theme::jetons::PAD_BOUTON_COMPACT)
                        .style(move |_, s| theme::bouton_secondaire(s, palette)),
                    button(palette.label("Autre réf.").size(theme::jetons::DETAIL))
                        .on_press(Message::ComposeurAvancer)
                        .padding(theme::jetons::PAD_BOUTON_COMPACT)
                        .style(move |_, s| theme::bouton_secondaire(s, palette)),
                    Space::new().width(Length::Fill),
                    button(
                        palette
                            .label_gras("Insérer")
                            .size(theme::jetons::DETAIL)
                            .color(theme::lisible_sur(palette.accent))
                    )
                    .on_press(Message::ComposeurTerminer)
                    .padding(theme::jetons::PAD_BOUTON_COMPACT)
                    .style(move |_, s| theme::bouton_principal(s, palette)),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            ]
            .spacing(8),
        ),
    };
    if !apercu.is_empty() {
        contenu = contenu.push(
            row![
                palette
                    .label("Source")
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
                container(iced::widget::scrollable(
                    palette
                        .label(apercu)
                        .size(theme::jetons::CORPS)
                        .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
                        .color(palette.text)
                ))
                .max_height(48)
                .width(Length::Fill),
            ]
            .spacing(theme::jetons::PAS),
        );
    }
    contenu = contenu.push(
        palette
            .label(raccourcis)
            .size(theme::jetons::CORPS)
            .color(palette.text),
    );
    container(contenu)
        .width(Length::Fixed(LARGEUR + 32.0))
        .padding(16)
        .style(bubble_style(palette))
        .into()
}

/// La sélection clavier se distingue du simple survol, même sans pointeur.
fn style_ligne(palette: Palette, selection: bool, status: button::Status) -> button::Style {
    theme::bouton_liste(status, palette, selection)
}

/// Un titre ou une clé très longs ne doivent pas pousser le choix hors de la bulle.
fn ligne_courte(texte: iced::widget::Text<'_>) -> Element<'_, Message> {
    container(texte.wrapping(iced::widget::text::Wrapping::None))
        .width(Length::Fill)
        .clip(true)
        .into()
}

/// Les références déjà retenues se reprennent chacune à leur rang.
fn lignes_note(composeur: &Composeur, palette: Palette) -> Element<'_, Message> {
    let mut liste = column![].width(Length::Fill);
    for (index, reference) in composeur.references.iter().enumerate() {
        let tenue = composeur.rang == Some(index);
        let ligne = row![
            palette
                .label((index + 1).to_string())
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
            ligne_courte(palette.label(&reference.cle).size(theme::jetons::CORPS)),
            palette
                .label(reference.page.as_deref().unwrap_or_default())
                .size(theme::jetons::CORPS),
        ]
        .spacing(theme::jetons::PAS)
        .align_y(Alignment::Center);
        liste = liste.push(
            button(ligne)
                .width(Length::Fill)
                .padding([4, 8])
                .style(move |_, status| style_ligne(palette, tenue, status))
                .on_press(Message::ComposeurChoisir(index)),
        );
    }
    container(iced::widget::scrollable(liste))
        .max_height(96)
        .width(Length::Fill)
        .into()
}

/// La fenêtre suit la sélection. Les clics désignent toujours le rang absolu
/// dans les résultats filtrés, et non le rang dans les cinq lignes dessinées.
fn liste_references(composeur: &Composeur, palette: Palette) -> Element<'_, Message> {
    use iced::mouse::ScrollDelta;
    const LIGNES: usize = 5;
    let visibles = composeur.visibles();
    if visibles.is_empty() {
        let message = if crate::langage::citation::cle_valide(composeur.saisie.trim()) {
            "Clé absente de la bibliographie · insertion manuelle"
        } else if composeur.cles.is_empty() {
            "Bibliographie vide"
        } else {
            "Aucune référence ne contient tous ces mots."
        };
        return palette
            .label(message)
            .size(theme::jetons::CORPS)
            .color(palette.text_muted)
            .into();
    }
    let debut = composeur
        .selection
        .saturating_sub(LIGNES / 2)
        .min(visibles.len().saturating_sub(LIGNES));
    let mut liste = column![].width(Length::Fill);
    for (position, index) in visibles.iter().enumerate().skip(debut).take(LIGNES) {
        let (cle, genre, details) = &composeur.cles[*index];
        let selection = composeur.sur_palette() && position == composeur.selection;
        let entete = row![
            ligne_courte(palette.label(cle).size(theme::jetons::SAILLANT)),
            palette
                .label(genre)
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        ]
        .spacing(theme::jetons::PAS)
        .align_y(Alignment::Center);
        let mut ligne = column![entete].spacing(1);
        if !details.is_empty() {
            ligne = ligne.push(ligne_courte(
                palette
                    .label(details)
                    .size(theme::jetons::CORPS)
                    .color(palette.text_muted),
            ));
        }
        liste = liste.push(
            button(ligne)
                .width(Length::Fill)
                .padding([5, 8])
                .style(move |_, status| style_ligne(palette, selection, status))
                .on_press(Message::ComposeurPrendre(position)),
        );
    }
    iced::widget::mouse_area(liste)
        .on_scroll(move |delta| {
            let y = match delta {
                ScrollDelta::Lines { y, .. } | ScrollDelta::Pixels { y, .. } => y,
            };
            if y < 0.0 {
                Message::ComposeurDeplacer(1)
            } else if y > 0.0 && composeur.selection > 0 {
                Message::ComposeurDeplacer(-1)
            } else {
                Message::Rien
            }
        })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::advanced::widget::Tree;

    #[test]
    fn la_bulle_ne_construit_pas_un_widget_par_notice_du_projet() {
        fn taille(arbre: &Tree) -> usize {
            1 + arbre.children.iter().map(taille).sum::<usize>()
        }
        let mesurer = |nombre| {
            let mut note = Composeur::ouvert(
                (0..nombre)
                    .map(|i| {
                        (
                            format!("cle{i}"),
                            "book".into(),
                            "Dupont · 2023 · Théologie".into(),
                        )
                    })
                    .collect(),
                0,
            );
            note.deplacer(nombre / 2);
            let vue = contenu_composeur(&note, Palette::from_theme(&iced::Theme::Dark), true);
            taille(&Tree::new(&vue))
        };
        assert_eq!(mesurer(1000), mesurer(20));
    }
}
