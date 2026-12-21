//! La fenêtre du registre des personnes citées : la liste, le filtre, les
//! gestes d'insertion, de modification et de suppression.
//!
//! Elle est ouverte par la palette ou par la commande du plugin. Une personne
//! n'entre jamais dans un document par une devinette : elle est choisie ici,
//! puis la balise `{{p clé}}` est posée au curseur.

use crate::app::Message;
use crate::app::state::State;
use crate::ui::theme;
use iced::widget::{Space, button, column, container, row};
use iced::{Element, Length};

/// La largeur de la fenêtre.
const LARGEUR: f32 = 460.0;

/// L'identifiant du champ de filtre.
///
/// Le registre s'ouvre pour chercher : sans le clavier dans ce champ, la
/// frappe se perdait — ni le filtre ni l'éditeur ne la recevaient.
pub fn id_filtre() -> iced::widget::Id {
    iced::widget::Id::new("registre-personnes-filtre")
}

/// La couche : la fenêtre quand elle est ouverte, rien sinon.
pub fn view(state: &State) -> Element<'_, Message> {
    if !state.plugins.personnes.fenetre {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    }

    let palette = state.resolved.palette;
    let filtre = state.plugins.personnes.filtre.trim().to_lowercase();

    let mut liste = column![].spacing(4);

    let mut trouve = false;
    for entree in &state.plugins.personnes.entrees {
        let cherche = filtre.is_empty()
            || entree.cle.to_lowercase().contains(&filtre)
            || entree.nom.to_lowercase().contains(&filtre)
            || entree
                .nom_simple
                .as_deref()
                .is_some_and(|s| s.to_lowercase().contains(&filtre))
            || entree
                .alias
                .as_deref()
                .is_some_and(|a| a.to_lowercase().contains(&filtre))
            || entree
                .tri
                .as_deref()
                .is_some_and(|tri| tri.to_lowercase().contains(&filtre))
            || entree
                .qualite
                .as_deref()
                .is_some_and(|q| q.to_lowercase().contains(&filtre))
            || entree
                .variantes
                .iter()
                .any(|variante| variante.to_lowercase().contains(&filtre));

        if !cherche {
            continue;
        }
        trouve = true;

        let dates =
            entree.dates_pour(crate::mise_en_page::modele::FormeDatesPersonne::NaissanceMort);
        let details = [dates.as_deref(), entree.qualite.as_deref()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" — ");

        let rang = row![
            column![
                palette
                    .label_gras(entree.nom_affiche())
                    .size(theme::jetons::SAILLANT),
                palette
                    .label(if details.is_empty() {
                        entree.cle.clone()
                    } else {
                        details
                    })
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            ]
            .spacing(2),
            Space::new().width(Length::Fill),
            button(palette.label("Insérer").size(theme::jetons::DETAIL))
                .on_press(Message::PersonnesInserer(entree.cle.clone()))
                .padding([5, 10])
                .style(move |_, s| theme::bouton_secondaire(s, palette)),
            button(theme::icon(
                lucide_icons::iced::icon_pencil::<iced::Theme>(),
                12.0,
                palette.text_muted,
            ))
            .on_press(Message::PersonnesModifier(entree.cle.clone()))
            .padding(6)
            .style(move |_, s| theme::bouton_discret(s, palette)),
            button(theme::icon(
                lucide_icons::iced::icon_trash_2::<iced::Theme>(),
                12.0,
                palette.text_muted,
            ))
            .on_press(Message::PersonnesSupprimer(entree.cle.clone()))
            .padding(6)
            .style(move |_, s| theme::bouton_danger(s, palette)),
        ]
        .spacing(6)
        .align_y(iced::Alignment::Center)
        .width(Length::Fill);

        liste = liste.push(
            container(rang)
                .padding([6, 8])
                .style(theme::surface_douce(palette)),
        );
    }

    if !trouve {
        let message = if state.plugins.personnes.entrees.is_empty() {
            "Aucune personne encore : ajoutez la première, puis citez-la par {{p clé}}."
        } else {
            "Aucune personne ne correspond à cette recherche."
        };
        liste = liste.push(
            container(
                palette
                    .label(message)
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            )
            .padding(20)
            .width(Length::Fill)
            .center_x(Length::Fill),
        );
    }

    let gestes = row![
        theme::action_principale(
            palette,
            "Ajouter une personne",
            Some(Message::PersonnesCreer)
        ),
        theme::action_secondaire(palette, "Insérer l'index", Message::PersonnesIndexInserer),
        Space::new().width(Length::Fill),
        theme::action_secondaire(palette, "Fermer", Message::PersonnesFenetreFermer),
    ]
    .spacing(theme::jetons::PAS)
    .align_y(iced::Alignment::Center);

    let carte = column![
        theme::entete_dialogue(
            palette,
            "Personnes citées",
            Some("Le registre du projet — aucune mention n'est devinée dans le texte."),
        ),
        theme::champ(palette, "Chercher un nom…", &state.plugins.personnes.filtre)
            .id(id_filtre())
            .on_input(Message::PersonnesFiltrer),
        iced::widget::scrollable(liste).height(Length::Fixed(300.0)),
        theme::separateur_horizontal(palette),
        gestes,
    ]
    .spacing(theme::jetons::GRAND_PAS)
    .width(Length::Fixed(LARGEUR));

    crate::ui::voile(
        container(
            container(carte)
                .padding(theme::jetons::PAD_DIALOGUE)
                .style(theme::panneau(palette)),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill),
    )
}
