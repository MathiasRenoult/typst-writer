//! La fenêtre d'édition d'une personne citée.
//!
//! Le nom canonique, la clé de classement, les dates et la qualité vivent dans
//! `personnes.toml`. La clé ne bouge pas en édition : elle est déjà citée par
//! `{{p clé}}` dans les textes. Pour une autre clé, une fiche neuve.

use crate::app::Message;
use crate::plugins::personnes::EditionPersonne;
use crate::ui::theme::{self, Palette};
use iced::widget::{Space, button, column, container, image, row, scrollable};
use iced::{Alignment, Element, Length};

/// La largeur du panneau.
const LARGEUR: f32 = 480.0;

/// L'identifiant du premier champ : la fiche s'ouvre prête à écrire.
pub fn id_premier_champ() -> iced::widget::Id {
    iced::widget::Id::new("personnes-premier-champ")
}

/// La couche d'édition : la fenêtre quand elle est ouverte, rien sinon.
pub fn view(state: &crate::app::State) -> Element<'_, Message> {
    let Some(edition) = state.plugins.personnes.edition.as_ref() else {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    };

    fenetre(
        edition,
        &state.project.dir,
        &state.plugins.personnes.telechargements_en_cours,
        state.resolved.palette,
        state.window_size,
    )
}

fn fenetre<'a>(
    edition: &'a EditionPersonne,
    projet: &std::path::Path,
    telechargements_en_cours: &std::collections::HashSet<(std::path::PathBuf, String)>,
    palette: Palette,
    fenetre_taille: iced::Size,
) -> Element<'a, Message> {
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
    let en_telechargement =
        telechargements_en_cours.contains(&(projet.to_path_buf(), edition.cle.trim().to_string()));
    formulaire = formulaire.push(bloc_image(
        &edition.image,
        projet,
        en_telechargement,
        palette,
        |valeur| Message::EditionPersonneChamp("image".to_string(), valeur),
        Message::EditionPersonneEnregistrer,
        Message::EditionPersonneChoisirImage,
        Message::EditionPersonneChamp("image".to_string(), String::new()),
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

    let hauteur = (fenetre_taille.height - 32.0).clamp(360.0, 680.0);

    let fenetre = container(
        column![
            entete,
            theme::separateur_horizontal(palette),
            scrollable(formulaire).height(Length::Fill),
            theme::separateur_horizontal(palette),
            pied,
        ]
        .spacing(theme::jetons::GRAND_PAS),
    )
    .width(Length::Fixed(LARGEUR))
    .height(Length::Fixed(hauteur))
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

/// Champ image partagé entre la fiche du registre et le panneau d'insertion :
/// lien internet, sélection d'un fichier local (copié sous `images/personnes/`),
/// suppression et aperçu miniature lorsqu'un fichier raster est déjà dans le projet.
#[allow(clippy::too_many_arguments)]
pub(crate) fn bloc_image<'a>(
    valeur: &'a str,
    projet: &std::path::Path,
    en_telechargement: bool,
    palette: Palette,
    sur_champ: impl Fn(String) -> Message + 'a,
    sur_valider: Message,
    sur_choisir: Message,
    sur_effacer: Message,
) -> Element<'a, Message> {
    let mut gestes = row![
        theme::champ(
            palette,
            "Image — lien https://… ou chemin (images/…)",
            valeur,
        )
        .on_input(sur_champ)
        .on_submit(sur_valider)
        .width(Length::Fill),
        button(palette.label("Fichier…").size(theme::jetons::DETAIL))
            .on_press(sur_choisir)
            .padding(theme::jetons::PAD_BOUTON_COMPACT)
            .style(move |_, s| theme::bouton_secondaire(s, palette)),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    if !valeur.trim().is_empty() {
        gestes = gestes.push(
            button(palette.label("Effacer").size(theme::jetons::DETAIL))
                .on_press(sur_effacer)
                .padding(theme::jetons::PAD_BOUTON_COMPACT)
                .style(move |_, s| theme::bouton_discret(s, palette)),
        );
    }

    let mut bloc = column![gestes].spacing(4);

    let propre = valeur.trim();
    if en_telechargement {
        bloc = bloc.push(
            palette
                .label("Téléchargement de l'image en cours…")
                .size(theme::jetons::DETAIL)
                .color(palette.accent),
        );
    } else if crate::project::personnes::EntreePersonne::image_est_url(propre) {
        bloc = bloc.push(
            palette
                .label("Lien internet — téléchargée dans images/ lors d'un appel {{p …|image}}.")
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    } else if let Some(rel) = crate::langage::index_personnes::chemin_image_sur(propre) {
        let complet = projet.join(&rel);
        if complet.is_file() {
            let ext = complet
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase());
            let est_raster = matches!(
                ext.as_deref(),
                Some("png" | "jpg" | "jpeg" | "gif" | "webp")
            );
            if est_raster {
                bloc = bloc.push(
                    row![
                        container(
                            image(image::Handle::from_path(complet))
                                .width(Length::Fixed(44.0))
                                .height(Length::Fixed(44.0)),
                        )
                        .padding(2)
                        .style(theme::surface_douce(palette)),
                        palette
                            .label(format!("Prête dans le projet : {rel}"))
                            .size(theme::jetons::DETAIL)
                            .color(palette.text_muted),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                );
            } else {
                bloc = bloc.push(
                    palette
                        .label(format!("Prête dans le projet : {rel}"))
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                );
            }
        } else {
            bloc = bloc.push(
                palette
                    .label(format!("Image introuvable dans le projet : {rel}"))
                    .size(theme::jetons::DETAIL)
                    .color(palette.danger),
            );
        }
    }

    bloc.into()
}
