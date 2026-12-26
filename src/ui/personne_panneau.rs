//! Le panneau d'insertion d'une personne citée.
//!
//! Une seule liste cherchable pour choisir la personne ; ses champs de
//! registre se remplissent ici ; la balise n'écrit que la clé, avec une
//! expression d'affichage facultative après `|`.

use crate::app::Message;
use crate::app::state::State;
use crate::plugins::personnes::PersonnePanneau;
use crate::ui::theme::{self, Palette};
use iced::widget::{Space, button, column, container, row, scrollable};
use iced::{Alignment, Element, Length};

/// La largeur du panneau.
const LARGEUR: f32 = 560.0;

/// La hauteur de la liste déroulante.
const HAUTEUR_LISTE: f32 = 240.0;

/// Les expressions proposées par la liste ; la valeur `None` est le nom
/// simple par défaut.
const EXPRESSIONS: [&str; 6] = [
    "Selon les normes (défaut)",
    "Nom simple",
    "Nom complet",
    "Alias",
    "Image",
    "Champs personnalisés",
];

/// La couche : le panneau quand il est ouvert, rien sinon.
pub fn view(state: &State) -> Element<'_, Message> {
    let Some(panneau) = state.plugins.personnes.panneau.as_ref() else {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    };

    fenetre(
        panneau,
        &state.plugins.personnes.portee_entrees,
        state.plugins.personnes.portee,
        &state.project.dir,
        &state.plugins.personnes.telechargements_en_cours,
        state.resolved.palette,
        state.window_size,
    )
}

fn fenetre<'a>(
    panneau: &'a PersonnePanneau,
    entrees: &'a [crate::project::personnes::EntreePersonne],
    portee: crate::plugins::personnes::Portee,
    projet: &std::path::Path,
    telechargements_en_cours: &std::collections::HashSet<(std::path::PathBuf, String)>,
    palette: Palette,
    fenetre: iced::Size,
) -> Element<'a, Message> {
    // L'étendue se choisit avant de chercher : le document, la liste livrée
    // avec l'application, ou tout ce que les projets ont déjà nommé.
    let choix_portee = theme::selecteur(
        palette,
        crate::plugins::personnes::Portee::TOUTES.to_vec(),
        Some(portee),
        Message::PersonnePanneauPortee,
    )
    .text_size(theme::jetons::DETAIL)
    .padding([4, 8]);

    let recherche = theme::champ(palette, "Chercher une personne…", &panneau.recherche)
        .id(id_recherche())
        .on_input(Message::PersonnePanneauRecherche)
        .on_submit(Message::PersonnePanneauValiderRecherche)
        .width(Length::Fill);

    let options = panneau.options(entrees);
    let mut resultats = column![].spacing(2);
    if options.total == 0 {
        resultats = resultats.push(
            palette
                .label("Aucune personne ne correspond.")
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    } else {
        for option in &options.choix {
            let selectionnee = panneau.selection.as_deref() == Some(option.cle.as_str());
            resultats = resultats.push(
                button(
                    palette
                        .label(option.libelle.clone())
                        .size(theme::jetons::DETAIL),
                )
                .on_press(Message::PersonnePanneauChoisir(option.cle.clone()))
                .padding([5, 8])
                .width(Length::Fill)
                .style(move |_, s| theme::bouton_liste(s, palette, selectionnee)),
            );
        }

        // Le catalogue est trop long pour se parcourir à l'œil : la liste dit
        // combien de fiches elle ne montre pas, et la recherche les atteint.
        if options.total > options.choix.len() {
            resultats = resultats.push(
                palette
                    .label(format!(
                        "… et {} autres : précisez la recherche.",
                        options.total - options.choix.len()
                    ))
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            );
        }
    }
    // La liste garde une hauteur courte quand le filtre ne laisse que
    // quelques entrées ; au-delà, elle défile.
    let hauteur_liste = ((options.choix.len() as f32 * 28.0) + 8.0).clamp(44.0, HAUTEUR_LISTE);
    let liste = container(scrollable(resultats).height(Length::Fixed(hauteur_liste)))
        .width(Length::Fill)
        .padding(4)
        .style(theme::surface_douce(palette));

    let selection = panneau
        .choix_courant(entrees)
        .map(|choix| format!("Sélection : {}", choix.libelle))
        .unwrap_or_else(|| "Aucune personne sélectionnée.".to_string());

    let gestes = row![
        button(
            palette
                .label("Nouvelle personne")
                .size(theme::jetons::DETAIL)
        )
        .on_press(Message::PersonnePanneauNouvelle)
        .padding(theme::jetons::PAD_BOUTON_COMPACT)
        .style(move |_, s| theme::bouton_secondaire(s, palette)),
        palette
            .label("La balise ne retient que la clé ; l'expression est facultative.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let mut formulaire = column![].spacing(6);

    // La clé n'est saisie qu'à la création : ensuite, elle est déjà citée
    // dans les textes et ne doit pas bouger.
    if panneau.edition.creation {
        formulaire = formulaire.push(champ("Clé", &panneau.edition.cle, "cle", palette));
    } else {
        formulaire = formulaire.push(
            palette
                .label(format!("Clé — citée : {{{{p {}}}}}", panneau.edition.cle))
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    }

    formulaire = formulaire.push(champ("Nom complet", &panneau.edition.nom, "nom", palette));
    formulaire = formulaire.push(champ(
        "Nom simple / nom court",
        &panneau.edition.nom_simple,
        "nom_simple",
        palette,
    ));
    formulaire = formulaire.push(champ(
        "Alias / nom de plume",
        &panneau.edition.alias,
        "alias",
        palette,
    ));
    formulaire = formulaire.push(champ(
        "Clé de classement",
        &panneau.edition.tri,
        "tri",
        palette,
    ));
    formulaire = formulaire.push(
        row![
            palette
                .label("Naissance / Mort")
                .size(theme::jetons::DETAIL)
                .width(Length::Fixed(150.0)),
            theme::champ(palette, "Naissance (ex. 354)", &panneau.edition.naissance)
                .on_input(|texte| Message::PersonnePanneauChamp("naissance".to_string(), texte))
                .on_submit(Message::PersonnePanneauEnregistrer)
                .width(Length::Fill),
            theme::champ(palette, "Mort (ex. 430)", &panneau.edition.mort)
                .on_input(|texte| Message::PersonnePanneauChamp("mort".to_string(), texte))
                .on_submit(Message::PersonnePanneauEnregistrer)
                .width(Length::Fill),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    );
    formulaire = formulaire.push(champ(
        "Dates libres (repli)",
        &panneau.edition.dates,
        "dates",
        palette,
    ));
    formulaire = formulaire.push(champ(
        "Qualité",
        &panneau.edition.qualite,
        "qualite",
        palette,
    ));
    formulaire = formulaire.push(champ(
        "Variantes cherchables",
        &panneau.edition.variantes,
        "variantes",
        palette,
    ));
    let en_telechargement = telechargements_en_cours
        .contains(&(projet.to_path_buf(), panneau.edition.cle.trim().to_string()));
    formulaire = formulaire.push(
        row![
            palette
                .label("Image")
                .size(theme::jetons::DETAIL)
                .width(Length::Fixed(150.0)),
            crate::ui::personnes::bloc_image(
                &panneau.edition.image,
                projet,
                en_telechargement,
                palette,
                |valeur| Message::PersonnePanneauChamp("image".to_string(), valeur),
                Message::PersonnePanneauEnregistrer,
                Message::PersonnePanneauChoisirImage,
                Message::PersonnePanneauChamp("image".to_string(), String::new()),
            ),
        ]
        .spacing(8)
        .align_y(Alignment::Start),
    );

    let expression = expression_libelle(&panneau.expression);
    let options_expression = EXPRESSIONS
        .iter()
        .map(|expression| expression.to_string())
        .collect::<Vec<_>>();
    let expression_actuelle = panneau.expression.clone();
    let choix_expression = theme::selecteur(
        palette,
        options_expression,
        Some(expression.to_string()),
        move |choix: String| {
            if choix == "Champs personnalisés" {
                Message::PersonnePanneauExpression(expression_actuelle.clone())
            } else {
                Message::PersonnePanneauExpression(expression_code(&choix).to_string())
            }
        },
    )
    .width(Length::Fixed(240.0));

    let expression_libre = theme::champ(
        palette,
        "Ex. : nom+dates, simple+naissance+mort…",
        &panneau.expression,
    )
    .on_input(Message::PersonnePanneauExpression)
    .width(Length::Fill);

    let apercu = panneau
        .texte()
        .unwrap_or_else(|erreur| format!("— {erreur}"));

    let modification = panneau.remplacement.is_some();
    let pied = row![
        theme::action_secondaire(
            palette,
            "Enregistrer la fiche",
            Message::PersonnePanneauEnregistrer,
        ),
        Space::new().width(Length::Fill),
        theme::action_secondaire(palette, "Annuler", Message::PersonnePanneauFermer),
        theme::action_principale(
            palette,
            if modification {
                "Enregistrer"
            } else {
                "Insérer"
            },
            Some(Message::PersonnePanneauInserer),
        ),
    ]
    .spacing(theme::jetons::PAS)
    .align_y(Alignment::Center);

    let entete = theme::entete_dialogue(
        palette,
        if modification {
            "Modifier la personne citée"
        } else {
            "Insérer une personne"
        },
        Some("Choisissez une fiche du registre ou créez-en une."),
    );

    let corps = column![
        row![
            palette
                .label("Chercher dans")
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
            choix_portee,
        ]
        .spacing(6)
        .align_y(Alignment::Center),
        recherche,
        liste,
        palette
            .label(selection)
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        gestes,
        formulaire,
        palette
            .label_gras("Affichage")
            .size(theme::jetons::SAILLANT),
        row![
            palette
                .label("Expression")
                .size(theme::jetons::DETAIL)
                .width(Length::Fill),
            choix_expression,
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        expression_libre,
        palette
            .label(
                "Formes : complet, simple, alias, image (ou image largeur=5cm). \
                 Champs : nom, naissance, mort, dates, qualite, séparés par +. \
                 auto applique les règles de première mention.",
            )
            .size(theme::jetons::CHAPEAU)
            .color(palette.text_muted),
        palette
            .label("Aperçu de la balise")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        container(palette.label(apercu).size(theme::jetons::DETAIL))
            .padding([6, 10])
            .width(Length::Fill)
            .style(theme::surface_douce(palette)),
    ]
    .spacing(10);

    let hauteur = (fenetre.height - 32.0).clamp(360.0, 680.0);

    let carte = container(
        column![
            entete,
            theme::separateur_horizontal(palette),
            scrollable(corps).height(Length::Fill),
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
        container(carte)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
}

fn champ<'a>(
    libelle: &'a str,
    valeur: &'a str,
    cle: &'static str,
    palette: Palette,
) -> Element<'a, Message> {
    let champ = theme::champ(palette, libelle, valeur)
        .on_input(move |texte| Message::PersonnePanneauChamp(cle.to_string(), texte))
        .on_submit(Message::PersonnePanneauEnregistrer)
        .width(Length::Fill);

    row![
        palette
            .label(libelle)
            .size(theme::jetons::DETAIL)
            .width(Length::Fixed(150.0)),
        champ,
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

fn expression_libelle(expression: &str) -> &'static str {
    match expression.trim() {
        "" | "auto" => "Selon les normes (défaut)",
        "simple" => "Nom simple",
        "complet" => "Nom complet",
        "alias" => "Alias",
        "image" => "Image",
        _ => "Champs personnalisés",
    }
}

fn expression_code(libelle: &str) -> &'static str {
    match libelle {
        "Nom simple" => "simple",
        "Nom complet" => "complet",
        "Alias" => "alias",
        "Image" => "image",
        "Champs personnalisés" => "",
        _ => "",
    }
}

/// L'identifiant du champ de recherche, pour lui donner le clavier à
/// l'ouverture du panneau.
pub fn id_recherche() -> iced::widget::Id {
    iced::widget::Id::new("personne-panneau-recherche")
}
