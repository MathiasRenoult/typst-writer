//! La carte des raccourcis (`F1`).
//!
//! Le clavier de l'application tient en une fenêtre : ouverte par `F1`,
//! fermée par `Échap` comme toutes les autres. C'est elle qui rend le
//! système lisible — un raccourci qu'on ne trouve pas n'existe pas.

use crate::app::Message;
use crate::ui::theme;
use iced::widget::{Space, button, column, container, row};
use iced::{Element, Length};

/// La carte, quand elle est demandée.
pub fn view(state: &crate::app::State) -> Element<'_, Message> {
    if !state.aide {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    }

    let palette = state.resolved.palette;

    // Les gestes, du plus quotidien au plus rare — chacun à sa place.
    let groupes: [(&str, &[(&str, &str)]); 4] = [
        (
            "Écrire",
            &[
                ("Ctrl+K", "Palette de commandes"),
                ("Ctrl+S", "Enregistrer maintenant"),
                ("Ctrl+Z / Ctrl+Y", "Annuler / refaire"),
                ("Ctrl+F / Ctrl+H", "Chercher / Remplacer"),
                ("F3 / Maj+F3", "Occurrence suivante / précédente"),
                ("Ctrl+T / Ctrl+Maj+T", "Titre suivant / précédent"),
                ("Ctrl+Maj+Haut/Bas", "Le bloc monte ou descend"),
                ("Ctrl+Espace", "Accepter la complétion"),
            ],
        ),
        (
            "Mise en forme et document",
            &[
                ("Ctrl+B / Ctrl+I / Ctrl+U", "Gras / Italique / Souligné"),
                ("Ctrl+1 à Ctrl+6", "Titres de niveau 1 à 6"),
                ("Ctrl+N", "Nouveau document d'écriture"),
                ("Ctrl+O", "Ouvrir un document"),
                ("Ctrl+P", "Normes du document"),
            ],
        ),
        (
            "L'affichage",
            &[
                ("F11", "Le mode focus — le texte seul"),
                ("Ctrl+= / Ctrl+-", "Agrandir / réduire l'aperçu"),
                ("Ctrl+0", "Ajuster à la largeur"),
                ("Ctrl+Maj+L", "Suivre le défilement dans l'aperçu"),
            ],
        ),
        (
            "Les fenêtres",
            &[
                ("Tab / Maj+Tab", "Circuler dans les champs"),
                ("Entrée", "Valider — ou le champ suivant"),
                ("Échap", "Fermer la fenêtre du dessus"),
                ("F1", "Cette carte"),
            ],
        ),
    ];

    let mut colonnes = row![].spacing(theme::jetons::ESPACE_SECTION);

    for (titre, raccourcis) in groupes {
        let mut groupe = column![palette.label_gras(titre).size(theme::jetons::CORPS)].spacing(6);

        for &(touches, geste) in raccourcis.iter() {
            groupe = groupe.push(
                row![
                    theme::touche_clavier(palette, touches),
                    palette
                        .label(geste)
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                ]
                .spacing(8)
                .align_y(iced::Alignment::Center),
            );
        }

        colonnes = colonnes.push(
            container(groupe)
                .padding(12)
                .width(Length::FillPortion(1))
                .style(theme::surface_douce(palette)),
        );
    }

    // Le parcours de première utilisation : quatre gestes, du projet à
    // l'export — c'est toute la promesse du premier quart d'heure.
    let premiers_pas = column![
        palette
            .label_gras("Premiers pas")
            .size(theme::jetons::TITRE),
        palette
            .label("1. Créer un projet — les boutons du panneau Projets.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        palette
            .label("2. Écrire — le document s'enregistre sans y penser.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        palette
            .label("3. Ajouter une source — elle rejoint la bibliographie du projet.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        palette
            .label("4. Exporter — PDF, Markdown ou DOCX.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        palette
            .label("5. En cas d'accident, utilisez « Restaurer une version… » ci-dessous.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(6);

    // Où vivent les documents : visible, et ouvrable d'un geste.
    let donnees = column![
        palette.label_gras("Vos données").size(theme::jetons::TITRE),
        palette
            .label(crate::services::stockage::work_dir().display().to_string())
            .size(theme::jetons::DETAIL)
            .color(palette.accent),
        row![
            button(
                palette
                    .label("Ouvrir le dossier des données")
                    .size(theme::jetons::DETAIL)
            )
            .on_press(Message::OuvrirDossierDonnees)
            .padding([6, 12])
            .style(move |_, s| theme::bouton_secondaire(s, palette)),
        ],
    ]
    .spacing(6);

    // Le diagnostic : l'état du poste, dit avec ses remèdes.
    let diagnostic = column![
        palette.label_gras("Diagnostic").size(theme::jetons::TITRE),
        palette
            .label(diagnostic_resume(state))
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(6);

    // La récupération : ce qui a été retiré se retrouve, ce qui a été
    // remplacé se relit, et les temporaires perdus reviennent seuls.
    let recuperation = column![
        palette
            .label_gras("Récupération")
            .size(theme::jetons::TITRE),
        palette
            .label("Les temporaires perdus sont récupérés à l'ouverture du projet.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        row![
            button(
                palette
                    .label("Corbeille et suppressions…")
                    .size(theme::jetons::DETAIL)
            )
            .on_press(Message::CorbeilleOuvrir)
            .padding([6, 12])
            .style(move |_, s| theme::bouton_secondaire(s, palette)),
            button(
                palette
                    .label("Ouvrir les sauvegardes du projet")
                    .size(theme::jetons::DETAIL)
            )
            .on_press(Message::OuvrirSauvegardes)
            .padding([6, 12])
            .style(move |_, s| theme::bouton_secondaire(s, palette)),
            button(
                palette
                    .label("Restaurer une version…")
                    .size(theme::jetons::DETAIL)
            )
            .on_press(Message::RestaurationOuvrir)
            .padding([6, 12])
            .style(move |_, s| theme::bouton_secondaire(s, palette)),
        ]
        .spacing(8),
    ]
    .spacing(6);

    let mut ateliers = column![
        palette
            .label_gras("Ateliers, insertions et vues")
            .size(theme::jetons::CORPS),
        palette
            .label("Pour les modifier : Ctrl+K, puis « raccourcis » et Entrée.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(5);
    for geste in crate::app::atelier::gestes().filter(|g| g.actif(state)) {
        ateliers = ateliers.push(
            row![
                container(theme::touche_clavier(
                    palette,
                    state.raccourcis.touche(geste),
                ))
                .width(145),
                palette.label(geste.nom()).size(theme::jetons::DETAIL),
            ]
            .align_y(iced::Alignment::Center),
        );
    }
    if state.reglages.fonctionnalites.bibliographie {
        ateliers = ateliers.push(
            row![
                container(theme::touche_clavier(palette, "Ctrl+K puis @")).width(145),
                palette
                    .label("Vérifier une source du projet, puis Entrée pour la citer")
                    .size(theme::jetons::DETAIL),
            ]
            .align_y(iced::Alignment::Center),
        );
    }
    let entete = row![
        theme::entete_dialogue(
            palette,
            "Raccourcis et aide",
            Some("Repères essentiels, premiers pas, diagnostic et récupération."),
        ),
        Space::new().width(Length::Fill),
        theme::touche_clavier(palette, "Échap"),
        theme::action_secondaire(palette, "Fermer", Message::AideBasculer),
    ]
    .spacing(theme::jetons::PAS)
    .align_y(iced::Alignment::Center);

    let corps = column![
        colonnes,
        container(ateliers)
            .padding(12)
            .width(Length::Fill)
            .style(theme::surface_douce(palette)),
        container(premiers_pas)
            .padding(12)
            .width(Length::Fill)
            .style(theme::surface_douce(palette)),
        container(donnees)
            .padding(12)
            .width(Length::Fill)
            .style(theme::surface_douce(palette)),
        container(diagnostic)
            .padding(12)
            .width(Length::Fill)
            .style(theme::surface_douce(palette)),
        container(recuperation)
            .padding(12)
            .width(Length::Fill)
            .style(theme::surface_douce(palette)),
    ]
    .spacing(theme::jetons::GRAND_PAS);

    let fenetre = container(
        column![
            entete,
            theme::separateur_horizontal(palette),
            iced::widget::scrollable(corps).height(Length::Shrink),
        ]
        .spacing(theme::jetons::GRAND_PAS),
    )
    .max_height((state.window_size.height - 40.0).max(1.0))
    .max_width(960)
    .padding(theme::jetons::PAD_DIALOGUE)
    .style(theme::panneau(palette));

    crate::ui::voile(
        container(fenetre)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
}

/// L'état du poste en une ligne — la même pour la vue et les épreuves.
///
/// Chaque état dit son remède : un diagnostic qui n'explique pas quoi
/// faire n'est qu'une inquiétude de plus.
pub fn diagnostic_resume(state: &crate::app::State) -> String {
    let bibliotheque = match state.zotero.source {
        crate::zotero::Source::Locale => "locale",
        crate::zotero::Source::Zotero => "Zotero (lecture seule)",
    };
    format!(
        "Version {} — rendu : {} diagnostic(s) — l'écriture reste entière — bibliothèque : {bibliotheque}",
        env!("CARGO_PKG_VERSION"),
        state.render.errors.len()
    )
}
