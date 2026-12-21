//! La fenêtre d'édition d'une personne citée.
//!
//! Le nom canonique, la clé de classement, les dates et la qualité vivent dans
//! `personnes.toml`. La clé ne bouge pas en édition : elle est déjà citée par
//! `{{p clé}}` dans les textes. Pour une autre clé, une fiche neuve.

use crate::app::Message;
use crate::plugins::personnes::EditionPersonne;
use crate::ui::theme::{self, Palette};
use iced::widget::{Space, column, container, row};
use iced::{Alignment, Element, Length};

/// La largeur de la fenêtre.
const LARGEUR: f32 = 400.0;

/// L'identifiant du premier champ : la fiche s'ouvre prête à écrire.
pub fn id_premier_champ() -> iced::widget::Id {
    iced::widget::Id::new("personnes-premier-champ")
}

/// La couche d'édition : la fenêtre quand elle est ouverte, rien sinon.
pub fn view(state: &crate::app::State) -> Element<'_, Message> {
    let Some(edition) = state.plugins.personnes.edition.as_ref() else {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    };

    fenetre(edition, state.resolved.palette)
}

fn fenetre<'a>(edition: &'a EditionPersonne, palette: Palette) -> Element<'a, Message> {
    let titre = if edition.creation {
        "Nouvelle personne"
    } else {
        "Modifier la personne"
    };

    let entete = row![
        palette.label_gras(titre).size(theme::jetons::TITRE),
        Space::new().width(Length::Fill),
        palette
            .label(if edition.creation {
                "bientôt citable".to_string()
            } else {
                format!("{{{{p {}}}}}", edition.cle)
            })
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(theme::jetons::PAS)
    .align_y(Alignment::Center);

    let champ = move |invite: &str,
                      valeur: &'a str,
                      nom: &'static str,
                      premier: bool|
          -> Element<'a, Message> {
        let sur_saisie = move |texte| Message::EditionPersonneChamp(nom.to_string(), texte);

        if premier {
            theme::champ(palette, invite, valeur)
                .width(Length::Fill)
                .id(id_premier_champ())
                .on_input(sur_saisie)
                .on_submit(Message::EditionPersonneEnregistrer)
                .into()
        } else {
            theme::champ(palette, invite, valeur)
                .width(Length::Fill)
                .on_input(sur_saisie)
                .on_submit(Message::EditionPersonneEnregistrer)
                .into()
        }
    };

    let mut formulaire = column![].spacing(theme::jetons::PAS);

    if edition.creation {
        formulaire = formulaire.push(champ("Clé", &edition.cle, "cle", true));
    } else {
        formulaire = formulaire.push(
            palette
                .label(format!("Clé — citée : {{{{p {}}}}}", edition.cle))
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    }

    formulaire = formulaire.push(champ("Nom complet", &edition.nom, "nom", !edition.creation));
    formulaire = formulaire.push(
        palette
            .label("Ex. Augustin d'Hippone")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    );
    formulaire = formulaire.push(champ(
        "Nom simple / nom court (facultatif)",
        &edition.nom_simple,
        "nom_simple",
        false,
    ));
    formulaire = formulaire.push(
        palette
            .label("Ex. Augustin — utilisé aux mentions suivantes selon les normes.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    );
    formulaire = formulaire.push(champ(
        "Alias / nom de plume (facultatif)",
        &edition.alias,
        "alias",
        false,
    ));
    formulaire = formulaire.push(
        palette
            .label("Ex. Saint Augustin — forme de reprise possible.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    );
    formulaire = formulaire.push(champ(
        "Clé de classement (facultatif)",
        &edition.tri,
        "tri",
        false,
    ));
    formulaire = formulaire.push(
        palette
            .label("Ex. Aquin, pour classer Thomas d'Aquin à la lettre A.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    );
    formulaire = formulaire.push(
        row![
            champ(
                "Naissance (ex. 354)",
                &edition.naissance,
                "naissance",
                false
            ),
            champ("Mort (ex. 430)", &edition.mort, "mort", false),
        ]
        .spacing(theme::jetons::PAS),
    );
    formulaire = formulaire.push(champ(
        "Dates libres (repli si période/siècle)",
        &edition.dates,
        "dates",
        false,
    ));
    formulaire = formulaire.push(
        palette
            .label("Le texte libre sert de repli quand naissance et mort manquent.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    );
    formulaire = formulaire.push(champ(
        "Qualité (facultatif)",
        &edition.qualite,
        "qualite",
        false,
    ));
    formulaire = formulaire.push(champ(
        "Variantes cherchables, séparées par des virgules",
        &edition.variantes,
        "variantes",
        false,
    ));

    let mut pied = row![]
        .spacing(theme::jetons::PAS)
        .align_y(Alignment::Center);

    if !edition.creation {
        pied = pied.push(theme::action_danger(
            palette,
            "Supprimer",
            Message::PersonnesSupprimer(edition.cle.clone()),
        ));
    }

    pied = pied.push(Space::new().width(Length::Fill));
    pied = pied.push(theme::action_secondaire(
        palette,
        "Annuler",
        Message::EditionPersonneFermer,
    ));
    pied = pied.push(theme::action_principale(
        palette,
        "Enregistrer",
        Some(Message::EditionPersonneEnregistrer),
    ));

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
