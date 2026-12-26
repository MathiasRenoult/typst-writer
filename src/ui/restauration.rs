//! L'écran de restauration d'une version antérieure.
//!
//! Les copies viennent de `sauvegardes/`; chacune dit sa date, sa taille, son
//! empreinte et le début de son texte. Rien ne s'écrit avant le mot de
//! confirmation, et le texte remplacé est lui-même sauvegardé.

use crate::app::Message;
use crate::app::restauration::{Comparaison, Genre};
use crate::ui::theme;
use iced::widget::{Space, button, column, container, row, scrollable};
use iced::{Alignment, Element, Length};

pub fn view(state: &crate::app::State) -> Element<'_, Message> {
    let Some(restauration) = state.restauration.as_ref() else {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    };
    let palette = state.resolved.palette;

    let mut liste = column![].spacing(2);
    for (index, version) in restauration.versions.iter().enumerate() {
        let choisi = restauration.choisie == Some(index);
        let libelle = format!(
            "{} — {} — {} o — {}",
            version.date, version.nom, version.taille, version.empreinte
        );
        let bouton = button(
            palette
                .label(libelle)
                .size(theme::jetons::DETAIL)
                .color(if choisi { palette.accent } else { palette.text }),
        )
        .on_press(Message::RestaurationChoisir(index))
        .padding([6, 10])
        .width(Length::Fill)
        .style(move |_, s| theme::bouton_liste(s, palette, choisi));
        liste = liste.push(bouton);
    }
    if restauration.versions.is_empty() {
        liste = liste.push(
            palette
                .label("Aucune copie antérieure pour ce document.")
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    }
    if restauration.illisibles > 0 {
        liste = liste.push(
            palette
                .label(format!(
                    "{} copie(s) n'ont pas pu être lues.",
                    restauration.illisibles
                ))
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    }

    let apercu = restauration
        .choisie
        .and_then(|index| restauration.versions.get(index))
        .map(|version| {
            column![
                palette
                    .label_gras(format!("Aperçu de {}", version.nom))
                    .size(theme::jetons::CORPS),
                palette
                    .label(if version.apercu.is_empty() {
                        "(texte vide)".to_string()
                    } else {
                        version.apercu.clone()
                    })
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            ]
            .spacing(6)
        });

    let mut contenu = column![
        container(scrollable(liste).height(Length::Fixed(190.0)))
            .padding(8)
            .width(Length::Fill)
            .style(theme::surface_douce(palette)),
    ]
    .spacing(10);

    if let Some(apercu) = apercu {
        contenu = contenu.push(apercu);
    }

    if let Some(comparaison) = restauration.comparaison.as_ref()
        && restauration.choisie.is_some()
    {
        contenu = contenu.push(comparaison_view(palette, comparaison));
    }

    let restaurer = theme::action_principale(
        palette,
        "Restaurer cette version",
        restauration
            .choisie
            .is_some()
            .then_some(Message::RestaurationRestaurer),
    );

    let largeur = 760.0_f32.min(state.window_size.width - 32.0).max(340.0);
    let hauteur_max = (state.window_size.height - 48.0).max(280.0);

    let pied = row![
        theme::touche_clavier(palette, "Échap"),
        Space::new().width(Length::Fill),
        theme::action_secondaire(palette, "Fermer", Message::RestaurationFermer),
        restaurer,
    ]
    .spacing(theme::jetons::PAS)
    .align_y(Alignment::Center);

    let corps = column![
        theme::entete_dialogue(
            palette,
            "Restaurer une version",
            Some(format!("Document : {}", restauration.cible.display())),
        ),
        theme::separateur_horizontal(palette),
        scrollable(contenu).height(Length::Shrink),
        theme::separateur_horizontal(palette),
        pied,
    ]
    .spacing(10);

    let fenetre = container(corps)
        .width(Length::Fixed(largeur))
        .max_height(hauteur_max)
        .padding(theme::jetons::PAD_DIALOGUE)
        .style(theme::panneau(palette));

    crate::ui::voile(
        container(fenetre)
            .padding(20)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
}

/// Ce que la restauration changerait au texte actuel : les lignes retirées,
/// les lignes ajoutées, et le compte des blocs qui ne sont pas montrés.
fn comparaison_view(
    palette: theme::Palette,
    comparaison: &Comparaison,
) -> Element<'static, Message> {
    let mut colonne = column![
        palette
            .label_gras("Différences avec le texte actuel")
            .size(theme::jetons::CORPS)
    ]
    .spacing(4);

    let muted = |texte: String| {
        palette
            .label(texte)
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted)
    };

    if comparaison.identique() {
        return colonne
            .push(muted(
                "Aucune différence : la copie est identique au texte actuel.".to_string(),
            ))
            .into();
    }

    colonne = colonne.push(muted(format!(
        "La restauration retirerait {} ligne(s) et en ajouterait {}.",
        comparaison.supprimees, comparaison.ajoutees
    )));

    let mut lignes = column![].spacing(1);

    for changement in &comparaison.changements {
        let (marque, couleur) = match changement.genre {
            Genre::Retire => ("− ", palette.text_muted),
            Genre::Ajoute => ("+ ", palette.text),
        };

        for ligne in &changement.lignes {
            lignes = lignes.push(
                palette
                    .label(format!("{marque}{ligne}"))
                    .size(theme::jetons::DETAIL)
                    .color(couleur),
            );
        }

        if changement.tronque {
            lignes = lignes.push(
                palette
                    .label("…")
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            );
        }
    }

    if comparaison.autres > 0 {
        lignes = lignes.push(
            palette
                .label(format!(
                    "… et {} autre(s) changement(s).",
                    comparaison.autres
                ))
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    }

    colonne = colonne.push(scrollable(lignes).height(Length::Fixed(120.0)));

    if comparaison.partielle {
        colonne = colonne.push(muted(
            "Document très différent : la comparaison est résumée.".to_string(),
        ));
    }

    colonne.into()
}
