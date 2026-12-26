//! La fenêtre d'édition d'une référence.
//!
//! Elle montre la notice — type, auteur, titre, titre court, année, éditeur,
//! lieu — et permet de la corriger, ou de l'écrire pour la première fois. Une
//! seule règle : **seule une bibliothèque locale s'écrit**. Une notice Zotero
//! appartient à Zotero, qui la reprendrait à la prochaine synchronisation :
//! ici, elle se lit, jamais.
//!
//! Le formulaire se conduit au clavier : `Tabulation` circule dans les
//! champs, `Entrée` enregistre, `Échap` ferme.

use crate::app::Message;
use crate::plugins::bibliographie::EditionReference;
use crate::ui::theme::{self, Palette};
use iced::widget::{Space, column, container, row};
use iced::{Alignment, Element, Length};

/// La largeur de la fenêtre.
const LARGEUR: f32 = 380.0;

/// L'identifiant du premier champ à saisir : la fiche s'ouvre sur lui, et
/// le clavier a déjà un champ à qui parler.
pub fn id_premier_champ() -> iced::widget::Id {
    iced::widget::Id::new("reference-premier-champ")
}

/// Les types de document, du plus courant au plus rare.
const TYPES: &[(&str, &str)] = &[
    ("book", "Livre"),
    ("article", "Article"),
    ("incollection", "Chapitre d'ouvrage"),
    ("inproceedings", "Actes de colloque"),
    ("phdthesis", "Thèse de doctorat"),
    ("mastersthesis", "Mémoire"),
    ("techreport", "Rapport"),
    ("online", "En ligne"),
    ("misc", "Autre"),
];

fn libelle_type(code: &str) -> String {
    TYPES
        .iter()
        .find(|(c, _)| *c == code)
        .map(|(_, l)| (*l).to_string())
        .unwrap_or_else(|| code.to_string())
}

fn code_type(libelle: &str) -> String {
    TYPES
        .iter()
        .find(|(_, l)| *l == libelle)
        .map(|(c, _)| (*c).to_string())
        .unwrap_or_else(|| libelle.to_string())
}

/// La couche d'édition : la fenêtre quand elle est ouverte, rien sinon.
pub fn view(state: &crate::app::State) -> Element<'_, Message> {
    let Some(edition) = state.plugins.bibliographie.edition.as_ref() else {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    };

    fenetre(edition, state.resolved.palette)
}

/// La fenêtre d'édition, quand elle est ouverte.
fn fenetre<'a>(edition: &'a EditionReference, palette: Palette) -> Element<'a, Message> {
    let titre = if edition.creation {
        "Nouvelle référence"
    } else {
        "Modifier la référence"
    };

    let entete = row![
        palette.label_gras(titre).size(theme::jetons::TITRE),
        Space::new().width(Length::Fill),
        palette
            .label(if edition.creation {
                "bientôt citable".to_string()
            } else {
                format!("@{}", edition.cle)
            })
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(theme::jetons::PAS)
    .align_y(Alignment::Center);

    // Seule une bibliothèque locale s'écrit : une notice Zotero se lit,
    // et ses champs ne sont pas des champs de saisie.
    let lecture_seule = !edition.locale;

    let champ = move |invite: &str, valeur: &str, nom: &'static str| -> Element<'static, Message> {
        let saisie = theme::champ(palette, invite, valeur).width(Length::Fill);

        // Un champ sans `on_input` ne prend rien : c'est iced qui le dit,
        // et la notice Zotero reste lue telle qu'elle est.
        if lecture_seule {
            saisie.into()
        } else {
            saisie
                .on_input(move |texte| Message::EditionReferenceChamp(nom.to_string(), texte))
                // Un champ **capture** `Entrée` sans `on_submit` : la touche
                // n'arrivait au contrat qu'après un Tab, ce qui forçait à
                // tabuler avant d'enregistrer.
                .on_submit(Message::EditionReferenceEnregistrer)
                .into()
        }
    };

    let mut formulaire = column![].spacing(theme::jetons::PAS);

    // La clé : choisie une fois, puis citée — elle ne bouge plus.
    if edition.creation {
        formulaire = formulaire.push(
            row![
                {
                    // L'identifiant du premier champ : la fiche s'ouvre sur
                    // lui, et lui seul — un identifiant partagé viserait deux
                    // cibles à la fois.
                    let saisie = theme::champ(palette, "Clé", &edition.cle)
                        .width(Length::Fill)
                        .id(id_premier_champ());

                    let champ: Element<'static, Message> = if lecture_seule {
                        saisie.into()
                    } else {
                        saisie
                            .on_input(|texte| {
                                Message::EditionReferenceChamp("cle".to_string(), texte)
                            })
                            .on_submit(Message::EditionReferenceEnregistrer)
                            .into()
                    };

                    champ
                },
                theme::selecteur(
                    palette,
                    TYPES
                        .iter()
                        .map(|(_, libelle)| (*libelle).to_string())
                        .collect::<Vec<_>>(),
                    Some(libelle_type(&edition.kind)),
                    |choisi: String| Message::EditionReferenceChamp(
                        "kind".to_string(),
                        code_type(&choisi)
                    ),
                )
                .width(Length::Fixed(155.0)),
            ]
            .spacing(theme::jetons::PAS),
        );
    } else if lecture_seule {
        formulaire = formulaire.push(
            palette
                .label(format!("Type : {}", libelle_type(&edition.kind)))
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    } else {
        formulaire = formulaire.push(theme::selecteur(
            palette,
            TYPES
                .iter()
                .map(|(_, libelle)| (*libelle).to_string())
                .collect::<Vec<_>>(),
            Some(libelle_type(&edition.kind)),
            |choisi: String| Message::EditionReferenceChamp("kind".to_string(), code_type(&choisi)),
        ));
    }

    formulaire = formulaire.push(
        row![
            champ("Nom", &edition.nom, "nom"),
            champ("Prénom", &edition.prenom, "prenom"),
        ]
        .spacing(theme::jetons::PAS),
    );

    formulaire = formulaire.push(champ("Titre", &edition.titre, "titre"));
    formulaire = formulaire.push(champ("Titre court", &edition.titre_court, "titre_court"));
    formulaire = formulaire.push(
        row![
            champ("Année", &edition.annee, "annee"),
            champ("Éditeur", &edition.editeur, "editeur"),
        ]
        .spacing(theme::jetons::PAS),
    );
    formulaire = formulaire.push(champ("Lieu", &edition.lieu, "lieu"));

    let pied = if edition.locale {
        let mut p = row![]
            .spacing(theme::jetons::PAS)
            .align_y(Alignment::Center);
        if !edition.creation {
            p = p.push(theme::action_danger(
                palette,
                "Supprimer",
                Message::ReferenceSupprimer(edition.cle.clone()),
            ));
        }
        p.push(Space::new().width(Length::Fill))
            .push(theme::action_secondaire(
                palette,
                "Annuler",
                Message::EditionReferenceFermer,
            ))
            .push(theme::action_principale(
                palette,
                "Enregistrer",
                Some(Message::EditionReferenceEnregistrer),
            ))
    } else {
        // Zotero : la notice se lit, et c'est tout.
        row![
            palette
                .label("Bibliothèque Zotero — lecture seule")
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
            Space::new().width(Length::Fill),
            theme::action_secondaire(palette, "Fermer", Message::EditionReferenceFermer),
        ]
        .spacing(theme::jetons::PAS)
        .align_y(Alignment::Center)
    };

    let fenetre = container(
        column![
            entete,
            theme::separateur_horizontal(palette),
            formulaire,
            theme::separateur_horizontal(palette),
            pied,
        ]
        .spacing(theme::jetons::GRAND_PAS),
    )
    .width(Length::Fixed(LARGEUR))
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
