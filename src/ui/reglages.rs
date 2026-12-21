//! La fenêtre de mise en page du document.
//!
//! Une fenêtre flottante, assez grande pour tout montrer d'un regard : le
//! papier, les marges, le texte, les titres, les numéros, les couleurs. Ce
//! qu'elle montre est une copie de travail — seul « Appliquer » touche le
//! projet, et les valeurs fautives sont dites, champ par champ, avant que
//! quoi que ce soit ne soit écrit.

use iced::widget::{Space, button, column, combo_box, container, row, scrollable, text};
use iced::{Element, Length};

use crate::app::message::Message;
use crate::app::state::State;
use crate::mise_en_page::modele::Champ;
use crate::ui::editor::bubble_style;
use crate::ui::theme::{self, Palette};

const FORMATS: &[&str] = &["a3", "a4", "a5", "a6", "b4", "b5", "letter", "legal"];
const ORIENTATIONS: &[&str] = &["portrait", "paysage"];
const CASSES: &[&str] = &["normale", "majuscules", "minuscules", "petites-majuscules"];
const LANGUES: &[&str] = &["fr", "en", "de", "es", "it", "pt", "nl", "la"];
const DEFAUTS: &[&str] = &["aucune", "française", "anglaise"];
const ESPACES: &[&str] = &["aucune", "normale", "insécable", "fine-insécable"];
const NUMEROTATIONS: &[&str] = &["1.1", "1.1.1", "I.i", "A.a", "1)", "(1)", "A.", "a."];

/// Les formes de numérotation des figures, et les styles de légende —
/// en liste, comme il se doit (demande du 2026-11-04).
/// Les préréglages de guillemets, par niveau (bug-report-8, T5.1) — les
/// systèmes typographiques européens. Un choix ne fait que remplir le
/// champ : la saisie manuelle reste souveraine.
/// La langue des dates (bug-report-8, T3.2) : le libellé choisi écrit le
/// code que le moteur de noms comprend.
const LANGUES_DATES: [(&str, &str); 4] = [
    ("français", "fr"),
    ("anglais", "en"),
    ("allemand", "de"),
    ("italien", "it"),
];

const GUILLEMETS_1: &[&str] = &["«»", "“”", "„“", "‹›", "\"\""];
const GUILLEMETS_2: &[&str] = &["“”", "‘’", "‚‘", "‹›", "\"\"", "''"];
const GUILLEMETS_3: &[&str] = &["‘’", "''", "“”", "\"\"", "«»"];

const NUMERATIONS_FIGURES: &[&str] = &["1", "A", "a", "I", "i", "1.1"];
const STYLES_LEGENDE: &[&str] = &["italique", "gras", "normal"];

/// Les interlignes proposés comme dans un traitement de texte.
///
/// Typst nomme `leading` l'espace **ajouté** entre deux lignes ; les valeurs
/// restent des longueurs Typst dans le fichier de normes. Le choix n'écrit
/// donc qu'une valeur connue, et le champ libre reste disponible à côté.
const INTERLIGNES: &[(&str, &str)] = &[
    ("Simple", "0.65em"),
    ("1,15", "0.9em"),
    ("1,5", "1.2em"),
    ("Double", "1.7em"),
    ("Personnalisé", ""),
];

/// La fenêtre, ou sa place vide.
///
/// Sa place est **toujours** dans la page : la forme de l'arbre de widgets ne
/// change jamais, et rien ne s'y déplace quand la fenêtre s'ouvre.
pub fn view(state: &State) -> Element<'_, Message> {
    let Some(dialogue) = state.mise_en_page.as_ref() else {
        return container(Space::new()).into();
    };

    if dialogue.plugins {
        return crate::ui::plugins::view(state);
    }

    let palette = state.resolved.palette;
    let reglages = &dialogue.reglages;
    let requete = dialogue.recherche.trim();
    let en_recherche = !requete.is_empty();

    // ---- L'en-tête harmonisé : titre, bascule Normes / Plugins et sélecteur de modèle compact ----
    let noms_normes = crate::project::noms_de_normes();
    let selection_norme = if !dialogue.norme.is_empty() {
        Some(dialogue.norme.clone())
    } else if !dialogue.norme_originale.is_empty() {
        Some(dialogue.norme_originale.clone())
    } else {
        noms_normes.first().cloned()
    };

    let mut actions_entete = row![
        theme::icon(
            lucide_icons::iced::icon_file_text::<iced::Theme>(),
            13.0,
            palette.text_muted,
        ),
        theme::selecteur(
            palette,
            noms_normes,
            selection_norme,
            Message::NormesAppliquer,
        )
        .text_size(theme::jetons::DETAIL)
        .width(Length::Fixed(165.0)),
    ]
    .spacing(6)
    .align_y(iced::Alignment::Center);

    if dialogue.modifie && !dialogue.norme_originale.is_empty() {
        actions_entete = actions_entete.push(theme::pastille(palette, "modifiée", palette.accent));
        actions_entete = actions_entete.push(theme::infobulle(
            palette,
            button(theme::icon(
                lucide_icons::iced::icon_save::<iced::Theme>(),
                13.0,
                palette.accent,
            ))
            .on_press(Message::NormesEcraser)
            .padding([5, 7])
            .style(move |_, s| theme::bouton_secondaire(s, palette)),
            format!("Écraser « {} »", dialogue.norme_originale),
            iced::widget::tooltip::Position::Bottom,
        ));
    }

    actions_entete = actions_entete.push(theme::infobulle(
        palette,
        button(theme::icon(
            lucide_icons::iced::icon_folder_open::<iced::Theme>(),
            13.0,
            palette.text_muted,
        ))
        .on_press(Message::MiseEnPagePanneau(11))
        .padding([5, 7])
        .style(move |_, s| theme::bouton_discret(s, palette)),
        "Gérer les modèles de normes (copier, importer, exporter, supprimer)",
        iced::widget::tooltip::Position::Bottom,
    ));

    let entete = barre_entete_reglages(palette, false, Some(actions_entete.into()));

    // ---- Barre de recherche dynamique (Normes + Plugins) ----
    let nb_resultats = if en_recherche {
        chercher_reglages(requete).len()
    } else {
        0
    };
    let barre_recherche = barre_recherche_reglages(palette, &dialogue.recherche, nb_resultats);

    // ---- Le rail des onglets : à gauche, une icône, son nom et les comptes ----
    macro_rules! picto {
        ($icone:ident) => {
            theme::icon(
                lucide_icons::iced::$icone::<iced::Theme>(),
                15.0,
                palette.text,
            )
        };
    }
    let onglets: Vec<(Element<'_, Message>, &str)> = [
        (picto!(icon_tag).into(), "Métadonnées"),
        (picto!(icon_file).into(), "Page"),
        (picto!(icon_type).into(), "Texte"),
        (picto!(icon_text_quote).into(), "Citations"),
        (picto!(icon_notebook_text).into(), "Notes"),
        (picto!(icon_heading).into(), "Titres"),
        (picto!(icon_calendar).into(), "Figures et dates"),
        (picto!(icon_layout).into(), "En-tête et pied"),
        (picto!(icon_paintbrush).into(), "Typographie"),
        (picto!(icon_palette).into(), "Couleurs et décor"),
        (picto!(icon_puzzle).into(), "Add-ons"),
        (picto!(icon_folder_open).into(), "Fichiers"),
    ]
    .into_iter()
    .collect();
    let compteurs: Vec<usize> = if en_recherche {
        (0..onglets.len())
            .map(|i| compter_resultats_onglet(requete, false, i))
            .collect()
    } else {
        vec![0; onglets.len()]
    };
    let rail = rail_onglets_avec_compteurs(
        palette,
        onglets,
        dialogue.panneau,
        false,
        en_recherche,
        &compteurs,
    );

    let corps: Element<'_, Message> = if en_recherche {
        corps_resultats_recherche(palette, requete)
    } else {
        match dialogue.panneau {
            1 => corps_page(palette, reglages).into(),
            2 => corps_texte(palette, reglages, &state.police_combo).into(),
            3 => corps_citations(palette, reglages, &state.police_combo).into(),
            4 => corps_notes(palette, reglages).into(),
            5 => corps_titres(palette, reglages).into(),
            6 => corps_figures_dates(palette, reglages).into(),
            7 => corps_entete_pied(palette, reglages, &dialogue.metadonnees).into(),
            8 => corps_typographie(palette, reglages).into(),
            9 => column![
                corps_couleurs(palette, reglages),
                corps_decor(palette, reglages)
            ]
            .spacing(20)
            .into(),
            10 => corps_addons(palette, dialogue).into(),
            11 => crate::ui::normes_fichiers::corps(palette, dialogue).into(),
            _ => column![corps_metadonnees(palette, dialogue)]
                .spacing(20)
                .into(),
        }
    };

    // ---- Le pied : ce qui ne va pas, et les gestes ----
    let mut pied = column![].spacing(8);

    let problemes = reglages.problemes();

    if !problemes.is_empty() {
        let mut liste = column![].spacing(3);

        for (champ, probleme) in &problemes {
            liste = liste.push(
                palette
                    .label(format!("{champ} : {probleme}"))
                    .size(theme::jetons::DETAIL)
                    .color(palette.danger),
            );
        }

        pied = pied.push(
            container(liste)
                .padding([6, 10])
                .width(Length::Fill)
                .style(theme::surface_douce(palette)),
        );
    }

    if dialogue.regles_main > 0 {
        pied = pied.push(
            palette
                .label(format!(
                    "main.typ porte déjà {} règles #set écrites à la main : elles priment sur cette fenêtre.",
                    dialogue.regles_main
                ))
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    }

    if dialogue.accroche_manquante {
        pied = pied.push(
            theme::case(palette, dialogue.accrocher)
                .label(
                    "Écrire dans main.typ le rappel des normes : le document se \
                     compose alors seul, hors de l'application, avec sa mise en page",
                )
                .text_size(theme::jetons::DETAIL)
                .on_toggle(Message::MiseEnPageAccrocher),
        );
    }

    let pied = pied.push(theme::separateur_horizontal(palette)).push(
        row![
            theme::action_secondaire(palette, "Annuler", Message::MiseEnPageFermer),
            Space::new().width(Length::Fill),
            theme::action_principale(palette, "Appliquer", Some(Message::MiseEnPageAppliquer)),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center),
    );

    let largeur = 940.0_f32.min(state.window_size.width - 32.0).max(340.0);
    let hauteur = 700.0_f32.min(state.window_size.height - 32.0).max(340.0);

    let vu = row![
        container(rail)
            .width(Length::Fixed(196.0))
            .height(Length::Fill)
            .padding([6, 4])
            .style(theme::surface_douce(palette)),
        container(
            scrollable(container(corps).padding([12, 16]).width(Length::Fill))
                .height(Length::Fill)
                .width(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::carte(palette)),
    ]
    .spacing(12)
    .height(Length::Fill);

    // Les fonctionnalités du projet : compactes dans une surface douce.
    let mut fonctionnalites = iced::widget::Row::new()
        .push(
            palette
                .label_gras("MODULES")
                .size(theme::jetons::CHAPEAU)
                .color(palette.text_muted),
        )
        .spacing(10)
        .align_y(iced::Alignment::Center);

    for desc in crate::base::valeurs::PLUGINS {
        let cle = desc.cle;
        fonctionnalites = fonctionnalites.push(
            theme::case(palette, reglages.fonctionnalites.actif(cle))
                .label(desc.nom)
                .text_size(theme::jetons::DETAIL)
                .on_toggle(move |v| Message::ReglagesFonctionnalite(cle.to_string(), v)),
        );
    }

    let bloc_fonctionnalites = container(fonctionnalites)
        .padding([6, 12])
        .width(Length::Fill)
        .style(theme::surface_douce(palette));

    let mut pile = column![entete, barre_recherche].spacing(10);
    if !en_recherche {
        pile = pile.push(bloc_fonctionnalites);
    }
    pile = pile.push(vu).push(pied);

    let fenetre = container(pile)
        .padding(18)
        .style(bubble_style(palette))
        .width(Length::Fixed(largeur))
        .height(Length::Fixed(hauteur));

    crate::ui::voile(
        container(fenetre)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
}

/// Une section de la fenêtre : son titre et ses réglages.
/// L'onglet Métadonnées : une paire clé → valeur par ligne.
///
/// La clé est le nom de la quick part — `{titre}`, `{auteur}` — et
/// l'utilisateur choisit lesquelles il y a (bug-report-7, point 9).
fn corps_metadonnees<'a>(
    palette: Palette,
    dialogue: &'a crate::app::state::DialogueMiseEnPage,
) -> Element<'a, Message> {
    let mut contenu = column![].spacing(theme::jetons::PAS);

    contenu = contenu.push(
        palette
            .label("Les métadonnées du document")
            .size(theme::jetons::SAILLANT),
    );
    contenu = contenu.push(
        palette
            .label("Ces informations alimentent la page de titre, les en-têtes et les champs personnalisés du document.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    );

    let titre_doc = dialogue
        .metadonnees
        .valeur("titre")
        .unwrap_or_default()
        .to_string();
    contenu = contenu.push(
        container(
            column![
                palette
                    .label_gras("Identité du document")
                    .size(theme::jetons::DETAIL),
                row![
                    palette
                        .label("Titre du document")
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted)
                        .width(Length::Fixed(150.0)),
                    champ_texte(
                        palette,
                        "Titre principal (page de titre et en-têtes)",
                        &titre_doc,
                        Length::Fill,
                        move |v| Message::MetaChamp("titre".to_string(), "titre".to_string(), v),
                    ),
                ]
                .spacing(8)
                .align_y(iced::Alignment::Center),
            ]
            .spacing(6),
        )
        .padding([10, 12])
        .width(Length::Fill)
        .style(theme::surface_douce(palette)),
    );

    contenu = contenu.push(
        palette
            .label("Champs personnalisés : insérés dans le document via {nom_du_champ}.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    );

    // ---- Les profils (bug-report-10, 4.1–4.3) : le profil actif donne
    // ses valeurs aux balises ; « Enregistrer » range les valeurs
    // courantes sous le nom tapé.
    let noms_profil: Vec<String> = dialogue
        .metadonnees
        .profils
        .iter()
        .map(|profil| profil.nom.clone())
        .collect();
    let actif = Some(dialogue.metadonnees.profil_actif.clone()).filter(|nom| !nom.is_empty());

    contenu = contenu.push(
        row![
            palette.label("Profil :").size(theme::jetons::DETAIL),
            theme::selecteur(palette, noms_profil, actif, Message::MetaProfilActiver)
                .width(Length::Fixed(160.0)),
            theme::champ(palette, "Nom du profil", &dialogue.profil_nom)
                .on_input(Message::MetaProfilNom)
                .width(Length::Fixed(140.0)),
            button(theme::icon(
                lucide_icons::iced::icon_save::<iced::Theme>(),
                12.0,
                palette.text_muted,
            ))
            .on_press(Message::MetaProfilEnregistrer(dialogue.profil_nom.clone()))
            .padding([5, 7])
            .style(move |_, s| theme::bouton_secondaire(s, palette)),
            button(theme::icon(
                lucide_icons::iced::icon_trash_2::<iced::Theme>(),
                12.0,
                palette.text_muted,
            ))
            .on_press(Message::MetaProfilSupprimer(
                dialogue.metadonnees.profil_actif.clone()
            ))
            .padding([5, 7])
            .style(move |_, s| theme::bouton_danger(s, palette)),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center),
    );

    // Le remplacement des balises par leurs valeurs (4.4).
    contenu = contenu.push(
        button(
            palette
                .label("Remplacer les balises du texte par leurs valeurs")
                .size(theme::jetons::DETAIL),
        )
        .on_press(Message::MetaRemplacer)
        .padding(theme::jetons::PAD_BOUTON_COMPACT)
        .style(move |_, s| theme::bouton_secondaire(s, palette)),
    );

    for (cle, valeur) in dialogue.metadonnees.visibles() {
        let ancienne = cle.clone();
        let pour_cle = ancienne.clone();
        let pour_valeur = ancienne.clone();
        contenu = contenu.push(
            row![
                champ_texte(palette, "clé", cle, Length::Fixed(150.0), move |v| {
                    Message::MetaChamp(pour_cle.clone(), v, valeur.clone())
                }),
                champ_texte(palette, "valeur", valeur, Length::Fill, move |v| {
                    Message::MetaChamp(pour_valeur.clone(), pour_valeur.clone(), v)
                }),
                button(theme::icon(
                    lucide_icons::iced::icon_x::<iced::Theme>(),
                    12.0,
                    palette.text_muted,
                ))
                .on_press(Message::MetaSupprimer(ancienne.clone()))
                .padding([5, 7])
                .style(move |_, s| theme::bouton_danger(s, palette)),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
        );
    }

    contenu = contenu.push(
        button(
            palette
                .label("Ajouter une ligne")
                .size(theme::jetons::DETAIL),
        )
        .on_press(Message::MetaAjouter)
        .padding(theme::jetons::PAD_BOUTON_COMPACT)
        .style(move |_, s| theme::bouton_secondaire(s, palette)),
    );

    contenu.into()
}

/// Le panneau de mise en page : la page, le texte, les titres, les couleurs.
/// Les formes de numérotation que Typst sait composer.
const FORMES_NUMEROTATION: &[&str] = &["1", "a", "A", "i", "I", "α", "Α", "א"];

/// L'en-tête et le pied de page : leurs trois places, et la forme du
/// numéro.
fn corps_entete_pied<'a>(
    palette: Palette,
    reglages: &crate::mise_en_page::modele::MiseEnPage,
    metadonnees: &crate::project::metadonnees::Metadonnees,
) -> iced::widget::Column<'a, Message> {
    let entete_pied = &reglages.entete_pied;

    // Les quick parts : les marqueurs du moteur, puis **les clés de
    // l'auteur** — ses métadonnées s'offrent d'elles-mêmes (demande du
    // 2026-11-04).
    let mut quick: Vec<(String, String)> = vec![
        ("Quick part…".to_string(), String::new()),
        ("Page : {page}".to_string(), "{page}".to_string()),
        ("Total : {pages}".to_string(), "{pages}".to_string()),
        ("Date : {date}".to_string(), "{date}".to_string()),
        ("Titre : {titre}".to_string(), "{titre}".to_string()),
        ("Projet : {projet}".to_string(), "{projet}".to_string()),
        (
            "Document : {document}".to_string(),
            "{document}".to_string(),
        ),
    ];
    for (cle, _) in metadonnees.visibles() {
        quick.push((format!("{{{cle}}}"), format!("{{{cle}}}")));
    }

    let mut corps = column![].spacing(20);

    corps = corps.push(section(
        palette,
        "Distance dans la marge",
        column![ligne(
            palette,
            "En-tête, pied",
            "La distance entre le texte et le bord de la zone de texte. \
                 Vide : 30 % de la marge, le défaut de Typst. Exemple : 1cm.",
            row![
                palette.label("En-tête").size(theme::jetons::DETAIL),
                saisie_numerique(
                    palette,
                    &entete_pied.espace_entete,
                    Champ::EnteteEspaceEntete,
                    "1cm"
                ),
                palette.label("Pied").size(theme::jetons::DETAIL),
                saisie_numerique(
                    palette,
                    &entete_pied.espace_pied,
                    Champ::EnteteEspacePied,
                    "1cm"
                ),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center)
        ),]
        .spacing(10),
    ));

    corps = corps.push(section(
        palette,
        "Images",
        column![ligne(
            palette,
            "Hauteur des images",
            "En pourcentage de la hauteur de l'en-tête ou du pied qui les \
             porte — les proportions se gardent, jamais de débordement \
             (bug-report-8, T4.4).",
            saisie_numerique(
                palette,
                &entete_pied.images_hauteur,
                Champ::ImagesHauteur,
                "80"
            )
        )]
        .spacing(10),
    ));

    // Un lieu — gauche, centre, droite — est une ligne de saisie, et son
    // titre dit la place.
    fn lieu<'a>(
        palette: Palette,
        titre: &'a str,
        valeur: &str,
        champ: Champ,
        quick: Vec<(String, String)>,
    ) -> Element<'a, Message> {
        // Les quick parts : le marqueur choisi s'ajoute à la fin du champ.
        let valeur = valeur.to_string();
        let valeur_pour = valeur.clone();
        let libelles: Vec<String> = quick.iter().map(|(libelle, _)| libelle.clone()).collect();
        let rapide = theme::selecteur(
            palette,
            libelles,
            Some("Quick part…".to_string()),
            move |choisi: String| {
                let marqueur = quick
                    .iter()
                    .find(|(libelle, _)| *libelle == choisi)
                    .map(|(_, marqueur)| marqueur.clone())
                    .unwrap_or_default();
                Message::MiseEnPageChamp(champ, format!("{valeur_pour}{marqueur}"))
            },
        )
        .padding([5, 8]);

        // L'ajout d'image : une icône, à côté des quick parts
        // (bug-report-8, T4.2-T4.3).
        let image = button(theme::icon(
            lucide_icons::iced::icon_image::<iced::Theme>(),
            14.0,
            palette.text_muted,
        ))
        .padding([5, 7])
        .style(move |_, s| theme::bouton_secondaire(s, palette))
        .on_press(Message::EntetePiedImage(champ));

        row![
            palette
                .label(titre)
                .size(theme::jetons::DETAIL)
                .width(Length::Fixed(60.0)),
            saisie(palette, &valeur, champ, "vide"),
            rapide,
            image,
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center)
        .into()
    }

    corps = corps.push(section(
        palette,
        "En-tête",
        column![
            lieu(
                palette,
                "Gauche",
                &entete_pied.entete.gauche,
                Champ::EnteteGauche,
                quick.clone()
            ),
            lieu(
                palette,
                "Centre",
                &entete_pied.entete.centre,
                Champ::EnteteCentre,
                quick.clone()
            ),
            lieu(
                palette,
                "Droite",
                &entete_pied.entete.droite,
                Champ::EnteteDroite,
                quick.clone()
            ),
        ]
        .spacing(8),
    ));

    corps = corps.push(section(
        palette,
        "Pied de page",
        column![
            lieu(palette, "Gauche", &entete_pied.pied.gauche, Champ::PiedGauche, quick.clone()),
            lieu(palette, "Centre", &entete_pied.pied.centre, Champ::PiedCentre, quick.clone()),
            lieu(palette, "Droite", &entete_pied.pied.droite, Champ::PiedDroite, quick.clone()),
            palette.label(
                "Le numéro s'écrit {page}, le total {pages} — « p. {page} », « page {page} sur {pages} », « {page}/{pages} »."
            ).size(theme::jetons::DETAIL),
        ]
        .spacing(8),
    ));

    corps = corps.push(section(
        palette,
        "La forme du numéro",
        column![
            row![
                choix(
                    palette,
                    FORMES_NUMEROTATION,
                    entete_pied.numerotation.as_str(),
                    Champ::EntetePiedNumerotation
                ),
                saisie(
                    palette,
                    &entete_pied.numerotation,
                    Champ::EntetePiedNumerotation,
                    "1.1"
                ),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
            palette
                .label("1, a, A, i, I, α, Α, א — ou votre propre format.")
                .size(theme::jetons::DETAIL),
            palette
                .label(format!(
                    "Aperçu : {}",
                    apercu_ou_defaut(&entete_pied.numerotation)
                ))
                .size(theme::jetons::DETAIL),
        ]
        .spacing(8),
    ));

    corps
}

fn corps_page<'a>(
    palette: Palette,
    reglages: &crate::mise_en_page::modele::MiseEnPage,
) -> iced::widget::Column<'a, Message> {
    let mut corps = column![].spacing(20);

    corps = corps.push(section(
        palette,
        "Page",
        column![
            ligne(
                palette,
                "Format",
                "Le papier de composition : a4, letter, a5…",
                choix(
                    palette,
                    FORMATS,
                    reglages.papier.format.as_str(),
                    Champ::PapierFormat
                )
            ),
            ligne(
                palette,
                "Orientation",
                "Portrait, ou paysage.",
                choix(
                    palette,
                    ORIENTATIONS,
                    reglages.papier.orientation.as_str(),
                    Champ::PapierOrientation
                )
            ),
            ligne(
                palette,
                "Marges (haut, bas)",
                "La marge verticale. Toute mesure Typst : 2cm, 1in, 24pt.",
                row![
                    saisie_numerique(palette, &reglages.marges.haut, Champ::MargeHaut, "2cm"),
                    saisie_numerique(palette, &reglages.marges.bas, Champ::MargeBas, "2cm"),
                ]
                .spacing(8)
            ),
            ligne(
                palette,
                "Marges (gauche, droite)",
                "La marge horizontale. Toute mesure Typst : 2cm, 1in, 24pt.",
                row![
                    saisie_numerique(palette, &reglages.marges.gauche, Champ::MargeGauche, "2cm"),
                    saisie_numerique(palette, &reglages.marges.droite, Champ::MargeDroite, "2cm"),
                ]
                .spacing(8)
            ),
        ]
        .spacing(10),
    ));

    // NORMS-04-03 : la gestion des modèles est en haut de la fenêtre.

    // ---- Le texte ----

    // ---- Les couleurs ----
    corps
}

fn corps_texte<'a>(
    palette: Palette,
    reglages: &crate::mise_en_page::modele::MiseEnPage,
    combo: &'a iced::widget::combo_box::State<String>,
) -> iced::widget::Column<'a, Message> {
    let mut corps = column![].spacing(20);

    corps = corps.push(section(
        palette,
        "Texte",
        column![
            ligne(
                palette,
                "Police",
                "La police de composition, par son nom système.",
                choix_police(palette, &reglages.texte.police, Champ::TextePolice, combo)
            ),
            ligne(
                palette,
                "Hébreu",
                "La police prioritaire du script hébreu — par exemple Ezra SIL SR. Vide : la police de base.",
                choix_police(
                    palette,
                    &reglages.texte.police_hebreu,
                    Champ::TextePoliceHebreu,
                    combo
                )
            ),
            ligne(
                palette,
                "Grec",
                "La police prioritaire du script grec — par exemple Galatia SIL. Vide : la police de base.",
                choix_police(
                    palette,
                    &reglages.texte.police_grecque,
                    Champ::TextePoliceGrecque,
                    combo
                )
            ),
            ligne(
                palette,
                "Corps, langue",
                "Le corps du texte (11pt) et la langue de césure (fr).",
                row![
                    saisie_numerique(palette, &reglages.texte.taille, Champ::TexteTaille, "11pt"),
                    choix(palette, LANGUES, reglages.texte.langue.as_str(), Champ::TexteLangue),
                ]
                .spacing(8)
            ),
            ligne(
                palette,
                "Interligne, espace",
                "L'interligne (Simple, 1,5, Double ou personnalisé) et l'espace entre les paragraphes (1.2em).",
                row![
                    choix_interligne(
                        palette,
                        &reglages.texte.interligne,
                        Champ::TexteInterligne
                    ),
                    saisie_numerique(
                        palette,
                        &reglages.texte.interligne,
                        Champ::TexteInterligne,
                        "0.65em"
                    ),
                    saisie_numerique(
                        palette,
                        &reglages.texte.espacement,
                        Champ::TexteEspacement,
                        "1.2em"
                    ),
                ]
                .spacing(8)
            ),
            ligne(
                palette,
                "Listes — interligne",
                "L'interligne des éléments à puces et numérotés. Vide : celui du texte courant.",
                row![
                    choix_interligne(
                        palette,
                        &reglages.texte.interligne_listes,
                        Champ::TexteInterligneListes
                    ),
                    saisie_numerique(
                        palette,
                        &reglages.texte.interligne_listes,
                        Champ::TexteInterligneListes,
                        "comme le texte"
                    ),
                ]
                .spacing(8)
            ),
            ligne(
                palette,
                "Listes — avant, après",
                "L'espace au-dessus et sous une liste. Vide : celui des paragraphes.",
                row![
                    saisie_numerique(
                        palette,
                        &reglages.texte.espacement_listes_avant,
                        Champ::TexteEspacementListesAvant,
                        "comme les paragraphes"
                    ),
                    saisie_numerique(
                        palette,
                        &reglages.texte.espacement_listes_apres,
                        Champ::TexteEspacementListesApres,
                        "comme les paragraphes"
                    ),
                ]
                .spacing(8)
            ),
            ligne(
                palette,
                "Paragraphes — avant, après",
                "L'espace au-dessus et sous chaque paragraphe. Dès qu'un des deux est rempli, il remplace l'espace historique ci-dessus.",
                row![
                    saisie_numerique(
                        palette,
                        &reglages.texte.espacement_avant,
                        Champ::TexteEspacementAvant,
                        "vide"
                    ),
                    saisie_numerique(
                        palette,
                        &reglages.texte.espacement_apres,
                        Champ::TexteEspacementApres,
                        "vide"
                    ),
                ]
                .spacing(8)
            ),
            ligne(
                palette,
                "Retrait de la 1re ligne",
                "Le retrait du premier paragraphe. 0cm pour aucun retrait.",
                saisie_numerique(palette, &reglages.texte.retrait, Champ::TexteRetrait, "0cm")
            ),
            row![case(
                palette,
                "Paragraphes justifiés",
                reglages.texte.justification,
                Champ::TexteJustification
            ),]
        ]
        .spacing(10),
    ));

    // ---- Les titres ----
    corps
}

/// Les normes propres aux citations (`>`), rassemblées dans leur onglet.
fn corps_citations<'a>(
    palette: Palette,
    reglages: &crate::mise_en_page::modele::MiseEnPage,
    combo: &'a iced::widget::combo_box::State<String>,
) -> iced::widget::Column<'a, Message> {
    let citations = &reglages.citations;

    column![section(
        palette,
        "Blocs de citation",
        column![
            ligne(
                palette,
                "Police",
                "La police des blocs de citation (`>`) — vide : celle du texte.",
                choix_police(palette, &citations.police, Champ::CitationsPolice, combo)
            ),
            ligne(
                palette,
                "Taille, décalage",
                "La taille et le retrait à gauche des citations ; vide : les défauts de Typst.",
                row![
                    saisie_numerique(palette, &citations.taille, Champ::CitationsTaille, "vide"),
                    saisie_numerique(
                        palette,
                        &citations.decalage,
                        Champ::CitationsDecalage,
                        "1em"
                    ),
                ]
                .spacing(8)
            ),
            ligne(
                palette,
                "Couleur",
                "La couleur des citations — vide : celle du texte.",
                controle_couleur(palette, &citations.couleur, Champ::CitationsCouleur, "vide")
            ),
            row![case(
                palette,
                "Citations en italique",
                citations.italique,
                Champ::CitationsItalique
            )],
            ligne(
                palette,
                "Avant, après",
                "L'espace au-dessus et sous un bloc de citation ; vide : le défaut de Typst.",
                row![
                    saisie_numerique(
                        palette,
                        &citations.espacement_avant,
                        Champ::CitationsEspacementAvant,
                        "vide"
                    ),
                    saisie_numerique(
                        palette,
                        &citations.espacement_apres,
                        Champ::CitationsEspacementApres,
                        "vide"
                    ),
                ]
                .spacing(8)
            ),
            ligne(
                palette,
                "Interligne",
                "Simple, 1,5, Double ou une valeur personnalisée ; vide : celui du texte courant.",
                row![
                    choix_interligne(palette, &citations.interligne, Champ::CitationsInterligne),
                    saisie_numerique(
                        palette,
                        &citations.interligne,
                        Champ::CitationsInterligne,
                        "0.65em"
                    ),
                ]
                .spacing(8)
            ),
        ]
        .spacing(10),
    )]
    .spacing(20)
}

/// L'onglet Notes : le repère, le texte et le filet des notes de bas de page.
fn corps_notes<'a>(
    palette: Palette,
    reglages: &crate::mise_en_page::modele::MiseEnPage,
) -> iced::widget::Column<'a, Message> {
    let notes = &reglages.notes;

    column![
        section(
            palette,
            "Le repère",
            column![
                ligne(
                    palette,
                    "Numérotation",
                    "Un motif Typst — 1, a, i, A, * ; vide : 1.",
                    saisie(
                        palette,
                        &notes.numerotation,
                        Champ::NotesNumerotation,
                        "1"
                    )
                ),
                row![case(
                    palette,
                    "Repartir à un sur chaque page",
                    notes.relance_par_page,
                    Champ::NotesRelanceParPage
                )],
            ]
            .spacing(10),
        ),
        section(
            palette,
            "Le texte et le filet",
            column![
                ligne(
                    palette,
                    "Taille, interligne",
                    "Vide : la taille et l'interligne du texte courant.",
                    row![
                        saisie_numerique(palette, &notes.taille, Champ::NotesTaille, "9pt"),
                        saisie_numerique(
                            palette,
                            &notes.interligne,
                            Champ::NotesInterligne,
                            "0.65em"
                        ),
                    ]
                    .spacing(8)
                ),
                ligne(
                    palette,
                    "Filet",
                    "Sa longueur — 30%, 5cm — ou « aucun » pour le retirer ; vide : le défaut.",
                    saisie(
                        palette,
                        &notes.separateur,
                        Champ::NotesSeparateur,
                        "30%"
                    )
                ),
                ligne(
                    palette,
                    "Espace avant, retrait",
                    "L'espace au-dessus de la première note, et le retrait de son texte ; vide : les défauts.",
                    row![
                        saisie_numerique(
                            palette,
                            &notes.espace_avant,
                            Champ::NotesEspaceAvant,
                            "1em"
                        ),
                        saisie_numerique(palette, &notes.retrait, Champ::NotesRetrait, "1em"),
                    ]
                    .spacing(8)
                ),
            ]
            .spacing(10),
        ),
    ]
    .spacing(20)
}

fn corps_titres<'a>(
    palette: Palette,
    reglages: &crate::mise_en_page::modele::MiseEnPage,
) -> iced::widget::Column<'a, Message> {
    let titres = &reglages.titres;

    // ---- La grille : six niveaux, six réglages — tout se voit d'un
    // coup d'œil, colonne par colonne.
    fn largeur(
        element: impl Into<Element<'static, Message>>,
        px: f32,
    ) -> Element<'static, Message> {
        container(element.into()).width(Length::Fixed(px)).into()
    }

    // Une case à bascule : elle montre l'état **réel** du niveau (le
    // réglage global fait défaut) et écrit l'opposé.
    fn bascule(
        palette: Palette,
        valeur: &str,
        defaut: bool,
        champ: Champ,
    ) -> Element<'static, Message> {
        let actif = if valeur.is_empty() {
            defaut
        } else {
            valeur == "true"
        };
        theme::case(palette, actif)
            .on_toggle(move |_v| Message::MiseEnPageChamp(champ, (!actif).to_string()))
            .into()
    }

    let mut grille = column![
        row![
            largeur(palette.label("Niveau").size(theme::jetons::DETAIL), 58.0),
            largeur(palette.label("Taille").size(theme::jetons::DETAIL), 66.0),
            largeur(palette.label("Gras").size(theme::jetons::DETAIL), 38.0),
            largeur(palette.label("Italique").size(theme::jetons::DETAIL), 44.0),
            largeur(palette.label("Souligné").size(theme::jetons::DETAIL), 52.0),
            largeur(palette.label("Casse").size(theme::jetons::DETAIL), 118.0),
            largeur(palette.label("Avant").size(theme::jetons::DETAIL), 64.0),
            largeur(palette.label("Après").size(theme::jetons::DETAIL), 64.0),
            largeur(palette.label("Couleur").size(theme::jetons::DETAIL), 34.0),
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center)
    ]
    .spacing(6);

    for (niveau, (taille, gras, italique, souligne, casse, avant, apres)) in [
        (
            1,
            (
                &titres.taille_1,
                &titres.gras_1,
                &titres.italique_1,
                &titres.souligne_1,
                &titres.casse_1,
                &titres.espacement_avant_1,
                &titres.espacement_apres_1,
            ),
        ),
        (
            2,
            (
                &titres.taille_2,
                &titres.gras_2,
                &titres.italique_2,
                &titres.souligne_2,
                &titres.casse_2,
                &titres.espacement_avant_2,
                &titres.espacement_apres_2,
            ),
        ),
        (
            3,
            (
                &titres.taille_3,
                &titres.gras_3,
                &titres.italique_3,
                &titres.souligne_3,
                &titres.casse_3,
                &titres.espacement_avant_3,
                &titres.espacement_apres_3,
            ),
        ),
        (
            4,
            (
                &titres.taille_4,
                &titres.gras_4,
                &titres.italique_4,
                &titres.souligne_4,
                &titres.casse_4,
                &titres.espacement_avant_4,
                &titres.espacement_apres_4,
            ),
        ),
        (
            5,
            (
                &titres.taille_5,
                &titres.gras_5,
                &titres.italique_5,
                &titres.souligne_5,
                &titres.casse_5,
                &titres.espacement_avant_5,
                &titres.espacement_apres_5,
            ),
        ),
        (
            6,
            (
                &titres.taille_6,
                &titres.gras_6,
                &titres.italique_6,
                &titres.souligne_6,
                &titres.casse_6,
                &titres.espacement_avant_6,
                &titres.espacement_apres_6,
            ),
        ),
    ]
    .into_iter()
    {
        let casse_affichee = if casse.as_deref().unwrap_or("").is_empty() {
            titres.casse.as_str()
        } else {
            casse.as_deref().unwrap_or("")
        };
        grille = grille.push(
            row![
                largeur(
                    palette
                        .label(format!("Niveau {niveau}"))
                        .size(theme::jetons::DETAIL),
                    58.0
                ),
                largeur(
                    saisie_numerique(
                        palette,
                        taille,
                        match niveau {
                            1 => Champ::TitresTaille1,
                            2 => Champ::TitresTaille2,
                            3 => Champ::TitresTaille3,
                            4 => Champ::TitresTaille4,
                            5 => Champ::TitresTaille5,
                            _ => Champ::TitresTaille6,
                        },
                        "12pt"
                    ),
                    66.0
                ),
                largeur(
                    bascule(
                        palette,
                        gras.map(|v| v.to_string()).unwrap_or_default().as_str(),
                        titres.gras,
                        match niveau {
                            1 => Champ::TitresGras1,
                            2 => Champ::TitresGras2,
                            3 => Champ::TitresGras3,
                            4 => Champ::TitresGras4,
                            5 => Champ::TitresGras5,
                            _ => Champ::TitresGras6,
                        }
                    ),
                    38.0
                ),
                largeur(
                    bascule(
                        palette,
                        italique.map(|v| v.to_string()).unwrap_or_default().as_str(),
                        false,
                        match niveau {
                            1 => Champ::TitresItalique1,
                            2 => Champ::TitresItalique2,
                            3 => Champ::TitresItalique3,
                            4 => Champ::TitresItalique4,
                            5 => Champ::TitresItalique5,
                            _ => Champ::TitresItalique6,
                        }
                    ),
                    44.0
                ),
                largeur(
                    bascule(
                        palette,
                        souligne.map(|v| v.to_string()).unwrap_or_default().as_str(),
                        false,
                        match niveau {
                            1 => Champ::TitresSouligne1,
                            2 => Champ::TitresSouligne2,
                            3 => Champ::TitresSouligne3,
                            4 => Champ::TitresSouligne4,
                            5 => Champ::TitresSouligne5,
                            _ => Champ::TitresSouligne6,
                        }
                    ),
                    52.0
                ),
                largeur(
                    choix(
                        palette,
                        CASSES,
                        casse_affichee,
                        match niveau {
                            1 => Champ::TitresCasse1,
                            2 => Champ::TitresCasse2,
                            3 => Champ::TitresCasse3,
                            4 => Champ::TitresCasse4,
                            5 => Champ::TitresCasse5,
                            _ => Champ::TitresCasse6,
                        }
                    ),
                    118.0
                ),
                largeur(
                    saisie_numerique(
                        palette,
                        avant.as_deref().unwrap_or(""),
                        match niveau {
                            1 => Champ::TitresEspacementAvant1,
                            2 => Champ::TitresEspacementAvant2,
                            3 => Champ::TitresEspacementAvant3,
                            4 => Champ::TitresEspacementAvant4,
                            5 => Champ::TitresEspacementAvant5,
                            _ => Champ::TitresEspacementAvant6,
                        },
                        "0.6em"
                    ),
                    64.0
                ),
                largeur(
                    saisie_numerique(
                        palette,
                        apres.as_deref().unwrap_or(""),
                        match niveau {
                            1 => Champ::TitresEspacementApres1,
                            2 => Champ::TitresEspacementApres2,
                            3 => Champ::TitresEspacementApres3,
                            4 => Champ::TitresEspacementApres4,
                            5 => Champ::TitresEspacementApres5,
                            _ => Champ::TitresEspacementApres6,
                        },
                        "0.6em"
                    ),
                    64.0
                ),
                largeur(
                    pastille(
                        palette,
                        match niveau {
                            1 => titres.couleur_1.as_deref().unwrap_or(""),
                            2 => titres.couleur_2.as_deref().unwrap_or(""),
                            3 => titres.couleur_3.as_deref().unwrap_or(""),
                            4 => titres.couleur_4.as_deref().unwrap_or(""),
                            5 => titres.couleur_5.as_deref().unwrap_or(""),
                            _ => titres.couleur_6.as_deref().unwrap_or(""),
                        },
                        match niveau {
                            1 => Champ::TitresCouleur1,
                            2 => Champ::TitresCouleur2,
                            3 => Champ::TitresCouleur3,
                            4 => Champ::TitresCouleur4,
                            5 => Champ::TitresCouleur5,
                            _ => Champ::TitresCouleur6,
                        }
                    ),
                    34.0
                ),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
        );
    }

    let mut corps = column![].spacing(20);

    corps = corps.push(section(
        palette,
        "Numérotation et styles",
        column![
            ligne(
                palette,
                "Numérotation des titres",
                "1 = chiffre, a/A = lettre, i/I = romain ; le reste s'écrit \
                 tel quel — « 1.1 », « A.a », « 1) ». Un modèle ou votre \
                 propre format.",
                row![
                    choix(
                        palette,
                        NUMEROTATIONS,
                        titres.numerotation.as_str(),
                        Champ::TitresNumerotation
                    ),
                    saisie(
                        palette,
                        &titres.numerotation,
                        Champ::TitresNumerotation,
                        "1.1"
                    ),
                ]
                .spacing(8)
                .align_y(iced::Alignment::Center)
            ),
            palette
                .label(format!(
                    "Aperçu : {}",
                    crate::mise_en_page::modele::apercu_numerotation(&titres.numerotation)
                ))
                .size(theme::jetons::DETAIL),
            ligne(
                palette,
                "Titres — avant, après",
                "L'espace au-dessus et sous les titres, tous niveaux confondus. \
                 Le modifier efface les surcharges par niveau qui le masqueraient ; \
                 les champs par niveau restent ensuite prioritaires.",
                row![
                    saisie_numerique(
                        palette,
                        &titres.espacement_avant,
                        Champ::TitresEspacementAvant,
                        "vide"
                    ),
                    saisie_numerique(
                        palette,
                        &titres.espacement_apres,
                        Champ::TitresEspacementApres,
                        "vide"
                    ),
                ]
                .spacing(8)
            ),
            grille,
            palette
                .label("Vide : l'ancien espacement unique du niveau sert encore de repli ; un champ nouveau global ou par niveau le remplace.")
                .size(theme::jetons::DETAIL),
        ]
        .spacing(12),
    ));

    corps
}

fn corps_figures_dates<'a>(
    palette: Palette,
    reglages: &crate::mise_en_page::modele::MiseEnPage,
) -> iced::widget::Column<'a, Message> {
    let mut corps = column![].spacing(20);

    corps = corps.push(section(
        palette,
        "Légendes de figures",
        column![
            ligne(
                palette,
                "Numérotation des figures",
                "1, A, a, I, i, 1.1 — ou votre propre format, vide pour le défaut.",
                row![
                    choix_defaut_vide(
                        palette,
                        NUMERATIONS_FIGURES,
                        &reglages.numerotation_figures,
                        Champ::NumerotationFigures
                    ),
                    saisie(
                        palette,
                        &reglages.numerotation_figures,
                        Champ::NumerotationFigures,
                        "1.1"
                    ),
                ]
                .spacing(8)
                .align_y(iced::Alignment::Center)
            ),
            palette
                .label(format!(
                    "Aperçu : {}",
                    apercu_ou_defaut(&reglages.numerotation_figures)
                ))
                .size(theme::jetons::DETAIL),
            ligne(
                palette,
                "Libellé de la légende",
                "« fig. », « Figure », ou autre chose — vide pour le défaut.",
                saisie(
                    palette,
                    &reglages.legende_prefixe,
                    Champ::LegendePrefixe,
                    "fig."
                )
            ),
            ligne(
                palette,
                "Style de la légende",
                "italique, gras, normal — ou le défaut.",
                choix_defaut_vide(
                    palette,
                    STYLES_LEGENDE,
                    &reglages.legende_style,
                    Champ::LegendeStyle
                )
            ),
        ]
        .spacing(10),
    ));

    corps = corps.push(section(
        palette,
        "Dates — la balise {{d ...}}",
        column![
            ligne(
                palette,
                "Langue des dates",
                "La langue des noms de mois et de jours — indépendante de \
             celle de l'interface.",
                choix_langue(palette, &reglages.dates.langue, Champ::DatesLangue)
            ),
            ligne(
                palette,
                "Mot du siècle",
                "Le mot du siècle : « siècle », « s. »…",
                saisie(
                    palette,
                    &reglages.dates.siecle,
                    Champ::DatesSiecle,
                    "siècle"
                )
            ),
            ligne(
                palette,
                "Mot du millénaire",
                "Le mot du millénaire.",
                saisie(
                    palette,
                    &reglages.dates.millenaire,
                    Champ::DatesMillenaire,
                    "millénaire"
                )
            ),
            ligne(
                palette,
                "Époque après",
                "La forme longue après : « ap. J.-C. », « EC »…",
                saisie(
                    palette,
                    &reglages.dates.epoque_apres,
                    Champ::DatesEpoqueApres,
                    "ap. J.-C."
                )
            ),
            ligne(
                palette,
                "Époque avant",
                "La forme longue avant : « av. J.-C. », « AEC »…",
                saisie(
                    palette,
                    &reglages.dates.epoque_avant,
                    Champ::DatesEpoqueAvant,
                    "av. J.-C."
                )
            ),
            ligne(
                palette,
                "Format des dates pleines",
                "Les jetons se composent librement — voir la table juste dessous.",
                saisie(
                    palette,
                    &reglages.dates.format,
                    Champ::DatesFormat,
                    "dd/MM/yyyy"
                )
            ),
            palette
                .label(
                    "yyyy an sur 4 · yy an sur 2 · MMMM mois en lettres · MMM mois abrégé · \
                     MM mois 2 chiffres · M mois · dddd jour de la semaine · ddd abrégé · \
                     dd jour 2 chiffres · d jour",
                )
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
            palette
                .label(
                    "Exemples : « dd/MM/yyyy » → 03/11/2026 · « dddd d MMMM yyyy » → \
                     mardi 3 novembre 2026 · « MMMM yyyy » → novembre 2026. Tout le reste \
                     s'écrit tel quel : barres, points, lettres de votre choix.",
                )
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        ]
        .spacing(10),
    ));

    corps
}

fn corps_couleurs<'a>(
    palette: Palette,
    reglages: &crate::mise_en_page::modele::MiseEnPage,
) -> iced::widget::Column<'a, Message> {
    let mut corps = column![].spacing(20);

    corps = corps.push(section(
        palette,
        "Couleurs",
        column![
            ligne(
                palette,
                "Texte",
                "La couleur du texte composé, en hexadécimal.",
                controle_couleur(
                    palette,
                    &reglages.couleurs.texte,
                    Champ::CouleurTexte,
                    "#000000"
                )
            ),
            ligne(
                palette,
                "Gras",
                "La couleur du texte en gras — vide : celle du texte.",
                controle_couleur(palette, &reglages.couleurs.gras, Champ::CouleurGras, "vide")
            ),
            ligne(
                palette,
                "Italique",
                "La couleur du texte en italique — vide : celle du texte.",
                controle_couleur(
                    palette,
                    &reglages.couleurs.italique,
                    Champ::CouleurItalique,
                    "vide"
                )
            ),
            ligne(
                palette,
                "Titres",
                "La couleur des titres, en hexadécimal.",
                controle_couleur(
                    palette,
                    &reglages.couleurs.titres,
                    Champ::CouleurTitres,
                    "#000000"
                )
            ),
            ligne(
                palette,
                "Liens",
                "La couleur des liens et citations, en hexadécimal.",
                controle_couleur(
                    palette,
                    &reglages.couleurs.liens,
                    Champ::CouleurLiens,
                    "#0000ff"
                )
            ),
            ligne(
                palette,
                "Papier",
                "La couleur du papier, en hexadécimal.",
                controle_couleur(
                    palette,
                    &reglages.couleurs.fond,
                    Champ::CouleurFond,
                    "#ffffff"
                )
            ),
        ]
        .spacing(10),
    ));

    corps
}

/// Le panneau de typographie : un défaut de langue, et ses règles.
///
/// Le défaut charge les règles de la langue choisie ; chaque règle se
/// reprend ensuite. Les guillemets se composent par niveau d'imbrication :
/// deux caractères par paire, ouvrant puis fermant.
/// Le décor du document : les mesures que la source ne porte jamais.
///
/// Un callout trouve ici sa couleur de bordure,
/// son épaisseur, son rayon, sa marge et son remplissage. Changer les
/// normes change le document entier ; la source reste du markdown.
fn corps_decor(
    palette: Palette,
    reglages: &crate::mise_en_page::modele::MiseEnPage,
) -> iced::widget::Column<'static, Message> {
    let decor = &reglages.decor;

    column![section(
        palette,
        "Les défauts du décor",
        column![
            ligne(
                palette,
                "Couleur de bordure",
                "Une valeur Typst : `gray`, `#555`, `luma(160)`.",
                controle_couleur(palette, &decor.couleur, Champ::DecorCouleur, "gray")
            ),
            ligne(
                palette,
                "Épaisseur",
                "La graisse du trait : `1pt`, `0.5pt`.",
                saisie_numerique(palette, &decor.epaisseur, Champ::DecorEpaisseur, "1pt")
            ),
            ligne(
                palette,
                "Rayon des coins",
                "L'arrondi : `4pt`, `0pt` pour un angle droit.",
                saisie_numerique(palette, &decor.rayon, Champ::DecorRayon, "4pt")
            ),
            ligne(
                palette,
                "Marge intérieure",
                "L'air entre la bordure et le contenu : `8pt`.",
                saisie_numerique(palette, &decor.marge, Champ::DecorMarge, "8pt")
            ),
            ligne(
                palette,
                "Remplissage",
                "La teinte de fond : `aucun`, une couleur — ou un dégradé, écrit en valeur Typst (gradient.linear(#a, #b)).",
                controle_couleur(
                    palette,
                    &decor.remplissage,
                    Champ::DecorRemplissage,
                    "aucun, ou une couleur — un dégradé s'écrit en valeur"
                )
            ),
        ]
        .spacing(theme::jetons::PAS),
    )]
    .spacing(theme::jetons::PAS)
}

fn corps_typographie(
    palette: Palette,
    reglages: &crate::mise_en_page::modele::MiseEnPage,
) -> iced::widget::Column<'static, Message> {
    let typo = &reglages.typographie;

    column![
        section(
            palette,
            "Défaut",
            column![
                ligne(
                    palette,
                    "Langue",
                    "Charge les règles de la langue choisie — qu'on reprend ensuite.",
                    choix_defaut(palette, typo.base.as_str())
                ),
                row![
                    button(
                        palette
                            .label("Réinitialiser aux valeurs de la langue")
                            .size(theme::jetons::DETAIL)
                    )
                    .on_press(Message::MiseEnPageTypographieDefaut(typo.base.clone()))
                    .padding(theme::jetons::PAD_BOUTON_COMPACT)
                    .style(move |_, s| theme::bouton_secondaire(s, palette)),
                    Space::new().width(Length::Fill),
                ],
            ]
            .spacing(theme::jetons::PAS),
        ),
        section(
            palette,
            "Espacements",
            column![
                ligne(
                    palette,
                    "Devant ; : ! ?",
                    "En français, une espace insécable — `~` en Typst.",
                    choix(
                        palette,
                        ESPACES,
                        typo.avant_signes.as_str(),
                        Champ::TypoAvantSignes
                    )
                ),
                ligne(
                    palette,
                    "Après ; : ! ?",
                    "Une espace normale en français ; la ponctuation colle en anglais.",
                    choix(
                        palette,
                        ESPACES,
                        typo.apres_signes.as_str(),
                        Champ::TypoApresSignes
                    )
                ),
                ligne(
                    palette,
                    "Après , .",
                    "Hors nombres : `3.14` et `1,2` ne sont jamais touchés.",
                    choix(
                        palette,
                        ESPACES,
                        typo.apres_virgule_point.as_str(),
                        Champ::TypoApresVirgulePoint
                    )
                ),
                ligne(
                    palette,
                    "Après les points de suspension",
                    "À la fin d'une phrase, `…` prend cette espace ; elle est supprimée devant `)`, `]` ou `}`.",
                    choix(
                        palette,
                        ESPACES,
                        typo.apres_points_suspension.as_str(),
                        Champ::TypoApresPointsSuspension
                    )
                ),
                ligne(
                    palette,
                    "Dans les guillemets",
                    "L'espace entre le guillemet et le texte qu'il cite.",
                    choix(
                        palette,
                        ESPACES,
                        typo.espace_guillemets.as_str(),
                        Champ::TypoEspaceGuillemets
                    )
                ),
            ]
            .spacing(theme::jetons::PAS),
        ),
        section(
            palette,
            "Guillemets",
            column![
                ligne(
                    palette,
                    "Niveau 1",
                    "Deux caractères : l'ouvrant puis le fermant — « » en français.",
                    row![
                        choix(
                            palette,
                            GUILLEMETS_1,
                            &paire_lue(&typo.guillemets, 0),
                            Champ::TypoGuillemets1
                        ),
                        saisie(
                            palette,
                            &paire_lue(&typo.guillemets, 0),
                            Champ::TypoGuillemets1,
                            "«»"
                        )
                    ]
                    .spacing(8)
                    .align_y(iced::Alignment::Center)
                ),
                ligne(
                    palette,
                    "Niveau 2",
                    "Ce que la citation de niveau 1 contient — “ ” en français.",
                    row![
                        choix(
                            palette,
                            GUILLEMETS_2,
                            &paire_lue(&typo.guillemets, 1),
                            Champ::TypoGuillemets2
                        ),
                        saisie(
                            palette,
                            &paire_lue(&typo.guillemets, 1),
                            Champ::TypoGuillemets2,
                            "“”"
                        )
                    ]
                    .spacing(8)
                    .align_y(iced::Alignment::Center)
                ),
                ligne(
                    palette,
                    "Niveau 3",
                    "Et le suivant — ‘ ’ en français.",
                    row![
                        choix(
                            palette,
                            GUILLEMETS_3,
                            &paire_lue(&typo.guillemets, 2),
                            Champ::TypoGuillemets3
                        ),
                        saisie(
                            palette,
                            &paire_lue(&typo.guillemets, 2),
                            Champ::TypoGuillemets3,
                            "‘’"
                        )
                    ]
                    .spacing(8)
                    .align_y(iced::Alignment::Center)
                ),
                ligne(
                    palette,
                    "Déclencheurs ouvrants",
                    "Ce que la frappe reconnaît comme une ouverture ; la paire produite reste celle des niveaux.",
                    saisie(
                        palette,
                        &typo.guillemets_ouvrants,
                        Champ::TypoGuillemetsOuvrants,
                        "«"
                    )
                ),
                ligne(
                    palette,
                    "Déclencheurs fermants",
                    "Ce que la frappe reconnaît comme une fermeture. Un même caractère des deux côtés devient contextuel.",
                    saisie(
                        palette,
                        &typo.guillemets_fermants,
                        Champ::TypoGuillemetsFermants,
                        "»"
                    )
                ),
                // L'aperçu de l'imbrication réelle des trois niveaux.
                palette
                    .label(format!(
                        "Aperçu : {}",
                        crate::mise_en_page::modele::apercu_guillemets(&typo.guillemets)
                    ))
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            ]
            .spacing(theme::jetons::PAS),
        ),
    ]
    .spacing(20)
}

/// La paire de guillemets d'un niveau, pour le champ.
fn paire_lue(paires: &[String], niveau: usize) -> String {
    paires.get(niveau).cloned().unwrap_or_default()
}

/// La liste des défauts de langue : le choix charge leurs règles.
fn choix_defaut(palette: Palette, valeur: &str) -> Element<'static, Message> {
    let options: Vec<String> = DEFAUTS.iter().map(|option| option.to_string()).collect();
    let valeur = valeur.to_string();

    theme::selecteur(palette, options, Some(valeur), |choisi: String| {
        Message::MiseEnPageTypographieDefaut(choisi)
    })
    .width(Length::Fixed(170.0))
    .into()
}

/// L'onglet Add-ons : les fonctionnalités que l'on active ou désactive à
/// souhait — comme les plugins natifs.
fn corps_addons(
    palette: Palette,
    dialogue: &crate::app::state::DialogueMiseEnPage,
) -> iced::widget::Column<'static, Message> {
    let f = &dialogue.reglages.fonctionnalites;

    let mut contenu = column![palette.label_gras("Add-ons").size(theme::jetons::TITRE)]
        .spacing(10)
        .padding(16);
    for desc in crate::base::valeurs::PLUGINS {
        let actif = f.actif(desc.cle);
        let cle = desc.cle;
        let nom = desc.nom;
        let aide = desc.aide;
        contenu = contenu.push(
            row![
                theme::case(palette, actif).label("").on_toggle(move |_| {
                    Message::ReglagesFonctionnalite(cle.to_string(), !actif)
                }),
                column![
                    palette.label(nom).size(theme::jetons::CORPS),
                    palette
                        .label(aide)
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                ]
                .spacing(2),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
        );
    }
    contenu
}

/// Le rail des onglets, toujours défilant.
///
/// Les panneaux de normes et de plugins partagent cette forme : un onglet
/// ajouté ne peut plus être rogné par le bas quand la fenêtre est courte.
/// Entrée d'index de recherche couvrant à la fois les normes et les plugins.
struct EntreeRecherche {
    plugins: bool,
    panneau: usize,
    onglet: &'static str,
    titre: &'static str,
    description: &'static str,
    mots_cles: &'static str,
}

const INDEX_RECHERCHE: &[EntreeRecherche] = &[
    EntreeRecherche {
        plugins: false,
        panneau: 0,
        onglet: "Métadonnées",
        titre: "Profils et métadonnées du document",
        description: "Titre, auteur, université, directeur et balises {clé}",
        mots_cles: "meta metadonnees quick parts profil titre auteur date",
    },
    EntreeRecherche {
        plugins: false,
        panneau: 1,
        onglet: "Page",
        titre: "Format de papier et orientation",
        description: "A3, A4, A5, B5, Letter, portrait ou paysage",
        mots_cles: "page papier format a4 a5 a3 letter legal portrait paysage",
    },
    EntreeRecherche {
        plugins: false,
        panneau: 1,
        onglet: "Page",
        titre: "Marges du document",
        description: "Haut, bas, gauche, droite, reliure et colonnes",
        mots_cles: "marges haut bas gauche droite reliure colonnes gouttiere",
    },
    EntreeRecherche {
        plugins: false,
        panneau: 2,
        onglet: "Texte",
        titre: "Police et corps de texte",
        description: "Famille de police, taille, graisse, couleur du texte",
        mots_cles: "police font taille corps texte couleur",
    },
    EntreeRecherche {
        plugins: false,
        panneau: 2,
        onglet: "Texte",
        titre: "Paragraphe et interligne",
        description: "Interligne, retrait de première ligne, espacement et justification",
        mots_cles: "interligne retrait alinea justification espacement paragraphe leading",
    },
    EntreeRecherche {
        plugins: false,
        panneau: 3,
        onglet: "Citations",
        titre: "Citations en bloc et guillemets",
        description: "Retrait, taille, police, guillemets de niveau 1, 2 et 3",
        mots_cles: "citation bloc guillemets retrait niveau francais anglais",
    },
    EntreeRecherche {
        plugins: false,
        panneau: 4,
        onglet: "Notes",
        titre: "Notes de bas de page",
        description: "Numérotation, filet séparateur, taille et espacement des notes",
        mots_cles: "notes bas de page footnote filet numerotation",
    },
    EntreeRecherche {
        plugins: false,
        panneau: 5,
        onglet: "Titres",
        titre: "Style et numérotation des titres",
        description: "Niveaux 1 à 6, schéma 1.1 / I.i, casse, police et espacement",
        mots_cles: "titre heading numerotation casse majuscules niveau sommaire",
    },
    EntreeRecherche {
        plugins: false,
        panneau: 6,
        onglet: "Figures et dates",
        titre: "Figures, tableaux et légendes",
        description: "Numérotation des figures, style et position des légendes",
        mots_cles: "figure image tableau legende numerotation",
    },
    EntreeRecherche {
        plugins: false,
        panneau: 6,
        onglet: "Figures et dates",
        titre: "Langue et format des dates",
        description: "Formatage automatique des dates en français, anglais, allemand, italien",
        mots_cles: "date langue format fr en de it",
    },
    EntreeRecherche {
        plugins: false,
        panneau: 7,
        onglet: "En-tête et pied",
        titre: "En-têtes et pieds de page",
        description: "Zones gauche/centre/droite, pagination, logos et images",
        mots_cles: "entete en-tete pied de page header footer pagination numero logo image",
    },
    EntreeRecherche {
        plugins: false,
        panneau: 8,
        onglet: "Typographie",
        titre: "Règles typographiques et espaces fines",
        description: "Espaces insécables, guillemets, tirets, ligatures et micro-typographie",
        mots_cles: "typographie espace insecable fine ponctuation tiret ligature",
    },
    EntreeRecherche {
        plugins: false,
        panneau: 9,
        onglet: "Couleurs et décor",
        titre: "Palette de couleurs du document",
        description: "Couleurs d'accent, liens, fonds et bordures par défaut",
        mots_cles: "couleur palette accent lien fond bordure theme",
    },
    EntreeRecherche {
        plugins: false,
        panneau: 9,
        onglet: "Couleurs et décor",
        titre: "Décor des blocs et encadrés",
        description: "Épaisseur de bordure, rayon des coins, marge interne et remplissage",
        mots_cles: "decor bloc encadre bordure rayon marge remplissage fond",
    },
    EntreeRecherche {
        plugins: false,
        panneau: 10,
        onglet: "Add-ons",
        titre: "Extensions et add-ons Typst",
        description: "Activation et configuration des modules complémentaires du projet",
        mots_cles: "addon add-on extension module plugin",
    },
    EntreeRecherche {
        plugins: false,
        panneau: 11,
        onglet: "Fichiers",
        titre: "Fichiers de normes et modèles",
        description: "Import, export, gestion et suppression des fichiers de normes",
        mots_cles: "fichier norme modele importer exporter gestion",
    },
    EntreeRecherche {
        plugins: true,
        panneau: 0,
        onglet: "Bibliographie",
        titre: "Style CSL et citations bibliographiques",
        description: "Chicago, MLA, APA, Zotero, forme des citations et liste finale",
        mots_cles: "bibliographie biblio csl zotero chicago mla apa reference citation",
    },
    EntreeRecherche {
        plugins: true,
        panneau: 1,
        onglet: "Biblique",
        titre: "Traduction et format des références bibliques",
        description: "LSG, TOB, OSIS, abréviations, chiffres arabes ou romains, tri",
        mots_cles: "bible biblique verset traduction lsg tob osis abreviation chiffres",
    },
    EntreeRecherche {
        plugins: true,
        panneau: 2,
        onglet: "Glossaire",
        titre: "Plugin glossaire",
        description: "Gestion des termes, formes abrégées et index du glossaire",
        mots_cles: "glossaire terme definition index",
    },
    EntreeRecherche {
        plugins: true,
        panneau: 3,
        onglet: "Graphiques",
        titre: "Plugin graphiques et diagrammes",
        description: "Rendu des graphiques et visualisation de données intégrés",
        mots_cles: "graphique chart diagramme courbe barre",
    },
    EntreeRecherche {
        plugins: true,
        panneau: 4,
        onglet: "Callouts",
        titre: "Préréglages et styles de callouts",
        description: "Encadrés note, attention, citation, couleurs, titres et icônes",
        mots_cles: "callout encadre showybox note attention astuce preset",
    },
    EntreeRecherche {
        plugins: true,
        panneau: 5,
        onglet: "Personnes",
        titre: "Format d'affichage des personnes",
        description: "Forme des noms, dates de naissance/mort et index onomastique",
        mots_cles: "personne nom biographie dates naissance mort index onomastique",
    },
];

fn normaliser_recherche(texte: &str) -> String {
    texte
        .to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            autre => autre,
        })
        .collect()
}

fn chercher_reglages(requete: &str) -> Vec<&'static EntreeRecherche> {
    let q = normaliser_recherche(requete.trim());
    if q.is_empty() {
        return Vec::new();
    }
    let termes: Vec<&str> = q.split_whitespace().collect();
    INDEX_RECHERCHE
        .iter()
        .filter(|e| {
            let foin = normaliser_recherche(&format!(
                "{} {} {} {}",
                e.onglet, e.titre, e.description, e.mots_cles
            ));
            termes.iter().all(|t| foin.contains(t))
        })
        .collect()
}

pub(crate) fn compter_resultats_onglet(requete: &str, plugins: bool, panneau: usize) -> usize {
    chercher_reglages(requete)
        .into_iter()
        .filter(|e| e.plugins == plugins && e.panneau == panneau)
        .count()
}

pub(crate) fn compter_resultats_total(requete: &str) -> usize {
    chercher_reglages(requete).len()
}

pub(crate) fn barre_entete_reglages<'a>(
    palette: Palette,
    plugins: bool,
    actions: Option<Element<'a, Message>>,
) -> Element<'a, Message> {
    let bascule = container(
        row![
            button(
                row![
                    theme::icon(
                        lucide_icons::iced::icon_sliders_horizontal::<iced::Theme>(),
                        13.0,
                        if !plugins {
                            palette.accent
                        } else {
                            palette.text_muted
                        },
                    ),
                    palette.label("Normes").size(theme::jetons::DETAIL),
                ]
                .spacing(5)
                .align_y(iced::Alignment::Center)
            )
            .on_press(Message::ReglagesBasculerPlugins(false))
            .padding([5, 11])
            .style(move |_, s| theme::bouton_pilule(s, palette, !plugins)),
            button(
                row![
                    theme::icon(
                        lucide_icons::iced::icon_puzzle::<iced::Theme>(),
                        13.0,
                        if plugins {
                            palette.accent
                        } else {
                            palette.text_muted
                        },
                    ),
                    palette.label("Plugins").size(theme::jetons::DETAIL),
                ]
                .spacing(5)
                .align_y(iced::Alignment::Center)
            )
            .on_press(Message::ReglagesBasculerPlugins(true))
            .padding([5, 11])
            .style(move |_, s| theme::bouton_pilule(s, palette, plugins)),
        ]
        .spacing(2)
        .align_y(iced::Alignment::Center),
    )
    .padding(3)
    .style(theme::surface_douce(palette));

    let titre = if plugins {
        "Paramètres des plugins"
    } else {
        "Normes du document"
    };
    let sous_titre = if plugins {
        "Configuration des modules actifs et de leurs styles"
    } else {
        "Mise en page, typographie, titres et modèles"
    };

    let mut ligne = row![
        theme::entete_dialogue_icone(
            palette,
            if plugins {
                lucide_icons::iced::icon_puzzle::<iced::Theme>()
            } else {
                lucide_icons::iced::icon_sliders_horizontal::<iced::Theme>()
            },
            titre,
            Some(sous_titre),
        ),
        Space::new().width(Length::Fill),
        bascule,
    ]
    .spacing(10)
    .align_y(iced::Alignment::Center);

    if let Some(a) = actions {
        ligne = ligne.push(a);
    }

    ligne.into()
}

pub(crate) fn barre_recherche_reglages<'a>(
    palette: Palette,
    valeur: &'a str,
    nb_resultats: usize,
) -> Element<'a, Message> {
    let mut barre = row![
        theme::icon(
            lucide_icons::iced::icon_search::<iced::Theme>(),
            14.0,
            palette.text_muted,
        ),
        theme::champ(
            palette,
            "Rechercher un réglage, un onglet ou un plugin (ex. marges, bible, police)…",
            valeur,
        )
        .on_input(Message::MiseEnPageRecherche)
        .size(theme::jetons::CORPS)
        .width(Length::Fill),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center);

    if !valeur.trim().is_empty() {
        let etiquette = if nb_resultats == 0 {
            "Aucun résultat".to_string()
        } else if nb_resultats == 1 {
            "1 résultat".to_string()
        } else {
            format!("{nb_resultats} résultats")
        };
        barre = barre
            .push(theme::pastille(
                palette,
                etiquette,
                if nb_resultats > 0 {
                    palette.accent
                } else {
                    palette.text_muted
                },
            ))
            .push(
                button(theme::icon(
                    lucide_icons::iced::icon_x::<iced::Theme>(),
                    13.0,
                    palette.text_muted,
                ))
                .on_press(Message::MiseEnPageRecherche(String::new()))
                .padding([5, 7])
                .style(move |_, s| theme::bouton_discret(s, palette)),
            );
    }

    container(barre)
        .padding([7, 12])
        .width(Length::Fill)
        .style(theme::surface_douce(palette))
        .into()
}

pub(crate) fn corps_resultats_recherche<'a>(
    palette: Palette,
    requete: &str,
) -> Element<'a, Message> {
    let resultats = chercher_reglages(requete);
    let mut contenu = column![].spacing(10);

    if resultats.is_empty() {
        return container(
            column![
                theme::icon(
                    lucide_icons::iced::icon_search::<iced::Theme>(),
                    28.0,
                    palette.text_muted,
                ),
                palette
                    .label_gras(format!("Aucun réglage trouvé pour « {requete} »"))
                    .size(theme::jetons::SAILLANT),
                palette
                    .label("Essayez un autre mot-clé : marges, police, notes, titre, bible, zotero, callout…")
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
                button(palette.label("Effacer la recherche").size(theme::jetons::DETAIL))
                    .on_press(Message::MiseEnPageRecherche(String::new()))
                    .padding(theme::jetons::PAD_BOUTON_COMPACT)
                    .style(move |_, s| theme::bouton_secondaire(s, palette)),
            ]
            .spacing(8)
            .align_x(iced::Alignment::Center),
        )
        .width(Length::Fill)
        .padding([36, 16])
        .center_x(Length::Fill)
        .into();
    }

    contenu = contenu.push(
        palette
            .label_gras(format!(
                "RÉSULTATS POUR « {} » ({})",
                requete.to_uppercase(),
                resultats.len()
            ))
            .size(theme::jetons::CHAPEAU)
            .color(palette.text_muted),
    );

    for entree in resultats {
        let cible_plugins = entree.plugins;
        let cible_panneau = entree.panneau;
        let badge = if cible_plugins { "Plugin" } else { "Normes" };
        let couleur_badge = if cible_plugins {
            palette.accent
        } else {
            palette.text_muted
        };

        let carte = button(
            row![
                column![
                    row![
                        palette.label_gras(entree.titre).size(theme::jetons::CORPS),
                        theme::pastille(palette, badge, couleur_badge),
                        palette
                            .label(format!("· {}", entree.onglet))
                            .size(theme::jetons::DETAIL)
                            .color(palette.text_muted),
                    ]
                    .spacing(6)
                    .align_y(iced::Alignment::Center),
                    palette
                        .label(entree.description)
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                ]
                .spacing(3)
                .width(Length::Fill),
                theme::icon(
                    lucide_icons::iced::icon_arrow_right::<iced::Theme>(),
                    15.0,
                    palette.accent,
                ),
            ]
            .spacing(10)
            .align_y(iced::Alignment::Center),
        )
        .on_press(Message::MiseEnPageAller {
            plugins: cible_plugins,
            panneau: cible_panneau,
        })
        .padding([10, 14])
        .width(Length::Fill)
        .style(move |_, s| theme::bouton_liste(s, palette, false));

        contenu = contenu.push(carte);
    }

    contenu.into()
}

pub(crate) fn rail_onglets_avec_compteurs<'a>(
    palette: Palette,
    onglets: Vec<(Element<'a, Message>, &'a str)>,
    courant: usize,
    plugins: bool,
    en_recherche: bool,
    compteurs: &[usize],
) -> Element<'a, Message> {
    let mut rail = column![].spacing(2);
    for (indice, (picto, nom)) in onglets.into_iter().enumerate() {
        let count = compteurs.get(indice).copied().unwrap_or(0);
        if en_recherche && count == 0 {
            continue;
        }
        rail = rail.push(onglet_vertical_avec_compteur(
            palette,
            picto,
            nom,
            indice,
            courant,
            plugins,
            if en_recherche { Some(count) } else { None },
        ));
    }

    scrollable(container(rail).padding([2, 4]))
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
}

/// Un onglet vertical : son pictogramme, son nom — et l'élu, marqué.
fn onglet_vertical_avec_compteur<'a>(
    palette: Palette,
    pictogramme: impl Into<Element<'a, Message>>,
    nom: &'a str,
    index: usize,
    courant: usize,
    plugins: bool,
    compteur: Option<usize>,
) -> Element<'a, Message> {
    let actif = index == courant && compteur.is_none();

    let mut ligne = row![
        pictogramme.into(),
        palette
            .label(nom)
            .size(theme::jetons::CORPS)
            .width(Length::Fill)
            .wrapping(iced::widget::text::Wrapping::Word)
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center);

    if let Some(n) = compteur {
        ligne = ligne.push(theme::pastille(palette, n.to_string(), palette.accent));
    }

    button(ligne)
        .on_press(if plugins {
            Message::MiseEnPagePanneauPlugins(index)
        } else {
            Message::MiseEnPagePanneau(index)
        })
        .padding([7, 10])
        .width(Length::Fill)
        .style(move |_, s| theme::bouton_pilule(s, palette, actif))
        .into()
}

/// L'onglet Bibliographie : le style des citations et de la liste finale.
///
/// Le choix se fait parmi les styles que le moteur embarqué connaît — la
/// vitrine est validée par lui, jamais tenue à la main — et « le document
/// décide » laisse la directive du fichier faire autorité.
pub(crate) fn corps_bibliographie(
    palette: Palette,
    dialogue: &crate::app::state::DialogueMiseEnPage,
) -> iced::widget::Column<'static, Message> {
    use crate::mise_en_page::modele::Champ;

    let reglages = &dialogue.reglages;

    /// Le choix qui laisse le document décider par sa propre directive.
    const DOCUMENT: &str = "Le document décide (sa directive)";

    let courant = reglages.valeur(Champ::BibliographieStyle);
    let courant = if courant.is_empty() {
        DOCUMENT.to_string()
    } else {
        courant
    };

    let styles = crate::typst::styles::styles_integres();
    let mut options = vec![DOCUMENT.to_string()];
    options.extend(styles.iter().map(|(nom, _, _)| nom.clone()));

    let type_style = styles
        .iter()
        .find(|(nom, _, _)| *nom == courant)
        .map(|(_, type_style, _)| match type_style {
            crate::typst::styles::TypeStyle::Notes => "en notes de bas de page",
            crate::typst::styles::TypeStyle::AuteurDate => "en auteur-date dans le texte",
            crate::typst::styles::TypeStyle::Numerique => "numéroté dans le texte",
        })
        .unwrap_or("fixé par le document");

    let mut corps = column![].spacing(20);

    corps = corps.push(
        palette
            .label("Comment les citations se composent, et à quoi ressemble la liste finale.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    );

    // ---- Le style ----
    corps = corps.push(section(
        palette,
        "Le style",
        column![
            ligne(
                palette,
                "Style des citations",
                "Le style des renvois et de la bibliographie finale.",
                theme::selecteur(palette, options, Some(courant.clone()), |choisi: String| {
                    let valeur = if choisi == DOCUMENT {
                        String::new()
                    } else {
                        choisi
                    };

                    Message::MiseEnPageChamp(Champ::BibliographieStyle, valeur)
                })
                .width(Length::Fixed(170.0))
            ),
            row![
                button(
                    palette
                        .label("Importer un fichier .csl…")
                        .size(theme::jetons::DETAIL)
                )
                .on_press(Message::StyleCslImporter)
                .padding(theme::jetons::PAD_BOUTON_COMPACT)
                .style(move |_, s| theme::bouton_secondaire(s, palette)),
                palette
                    .label(format!("Rendu des références : {type_style}."))
                    .size(theme::jetons::DETAIL),
            ]
            .spacing(10)
            .align_y(iced::Alignment::Center),
        ]
        .spacing(10),
    ));

    // ---- L'aperçu : juste sous le style, pour voir ce que le choix
    // donne — rendu par le moteur même (R4) ----
    let apercu = dialogue
        .apercu_style
        .clone()
        .unwrap_or_else(|| "Le moteur refuse ce style : rien à prévisualiser.".to_string());

    corps = corps.push(section(
        palette,
        "Ce que cela donne",
        column![
            palette
                .label(format!(
                    "Rendu par le moteur du projet — style « {courant} »."
                ))
                .size(theme::jetons::DETAIL),
            palette.label(apercu).size(theme::jetons::CORPS),
        ]
        .spacing(8),
    ));

    // bug-report-10 : la bibliographie comme on la veut — saut de page
    // avant, et titre de niveau 1.
    corps = corps.push(section(
        palette,
        "Placement de la bibliographie",
        column![
            case(
                palette,
                "Un saut de page avant la bibliographie",
                reglages.bibliographie.saut_de_page,
                Champ::BiblioSautDePage
            ),
            case(
                palette,
                "La bibliographie en titre de niveau 1",
                reglages.bibliographie.titre_un,
                Champ::BiblioTitreUn
            ),
        ]
        .spacing(8),
    ));

    // ---- Zotero : ses styles installés, choisis et copiés dans le
    // projet — Zotero n'est jamais modifié. Absents, ils le disent ----
    // (La liste, elle, vient avant : c'est elle qu'on règle.)
    corps = corps.push(section(
        palette,
        "La liste",
        column![
            ligne(
                palette,
                "Titre",
                "Le titre imprimé — vide : « Bibliographie ».",
                saisie(
                    palette,
                    &reglages.bibliographie.titre,
                    Champ::BiblioTitre,
                    "Bibliographie"
                )
            ),
            ligne(
                palette,
                "Écart entre les notices",
                "L'espace vertical entre deux notices ; 0.6em sépare sans disperser.",
                saisie_numerique(
                    palette,
                    &reglages.bibliographie.espacement_entrees,
                    Champ::BiblioEspacementEntrees,
                    "0.6em"
                )
            ),
            ligne(
                palette,
                "Interligne, taille",
                "L'interligne et la taille des notices ; vide : ceux du texte courant.",
                row![
                    saisie_numerique(
                        palette,
                        &reglages.bibliographie.interligne_entrees,
                        Champ::BiblioInterligneEntrees,
                        "0.65em"
                    ),
                    saisie_numerique(
                        palette,
                        &reglages.bibliographie.taille_entrees,
                        Champ::BiblioTailleEntrees,
                        "10pt"
                    ),
                ]
                .spacing(8)
            ),
            row![case(
                palette,
                "Notices justifiées",
                reglages.bibliographie.justifie_entrees,
                Champ::BiblioJustifieEntrees
            )],
            row![case(
                palette,
                "Toutes les notices, même non citées",
                reglages.bibliographie.toutes_les_notices,
                Champ::BiblioToutesLesNotices
            )],
        ]
        .spacing(10),
    ));

    if dialogue.styles_zotero.is_empty() {
        corps = corps.push(section(
            palette,
            "Depuis Zotero",
            column![
                palette
                    .label("Aucun style installé (ou Zotero absent de cette machine).")
                    .size(theme::jetons::DETAIL)
            ]
            .spacing(8),
        ));
    } else {
        let mut titres: Vec<String> = dialogue
            .styles_zotero
            .iter()
            .map(|style| style.title.clone())
            .collect();
        titres.sort();

        let styles = dialogue.styles_zotero.clone();
        corps = corps.push(section(
            palette,
            "Depuis Zotero",
            column![
                palette
                    .label("Un style installé dans Zotero se copie dans le projet.")
                    .size(theme::jetons::DETAIL),
                theme::selecteur(palette, titres, None::<String>, move |titre: String| {
                    let id = styles
                        .iter()
                        .find(|style| style.title == titre)
                        .map(|style| style.id.clone())
                        .unwrap_or_default();

                    Message::StyleZoteroChoisi(id)
                })
                .width(Length::Fill)
            ]
            .spacing(8),
        ));
    }

    corps
}

fn section<'a>(
    palette: Palette,
    titre: &'a str,
    corps: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    column![
        palette
            .label_gras(titre.to_uppercase())
            .size(theme::jetons::CHAPEAU)
            .color(palette.text_muted),
        corps.into(),
    ]
    .spacing(8)
    .into()
}

/// Une saisie de couleur, avec son carré de prévisualisation.
///
/// Le nom d'abord — les couleurs de la liste — puis la valeur libre,
/// hexadécimale ou expression Typst. Le carré dit ce qu'elle donne ; un
/// dégradé n'a pas de carré, mais il compose.
/// Une ligne : son libellé, son infobulle, et son contrôle.
///
/// L'infobulle vient au survol : la fenêtre reste dépouillée, mais rien
/// n'est muet — laisser la souris sur un paramètre dit ce qu'il règle et
/// sous quelle forme l'écrire.
fn ligne<'a>(
    palette: Palette,
    libelle: &'a str,
    note: &'a str,
    controle: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    use iced::widget::tooltip;

    let etiquette = theme::infobulle(
        palette,
        palette.label(libelle).size(theme::jetons::CORPS),
        note,
        tooltip::Position::Top,
    );

    // Deux colonnes de portions : l'étiquette à gauche, le contrôle qui
    // démarre toujours au même x (l'alignement du point 21) et se
    // resserre avec la fenêtre (le dépassement du point 20).
    row![
        container(etiquette).width(Length::FillPortion(2)),
        container(controle.into()).width(Length::FillPortion(3)),
    ]
    .spacing(10)
    .align_y(iced::Alignment::Center)
    .into()
}

/// Une case à cocher.
fn case<'a>(
    palette: Palette,
    libelle: &'a str,
    valeur: bool,
    champ: Champ,
) -> Element<'a, Message> {
    theme::case(palette, valeur)
        .label(libelle)
        .on_toggle(move |_| Message::MiseEnPageBascule(champ))
        .into()
}

/// Une saisie de texte.
/// Un champ de saisie. `numerique` ajoute les flèches d'incrémentation —
/// NORMS-04-01 : les flèches ne concernent que les valeurs numériques.
/// L'aperçu d'un schéma de numérotation — le défaut s'y montre comme
/// « 1 ».
fn apercu_ou_defaut(valeur: &str) -> String {
    if valeur.trim().is_empty() {
        "1".to_string()
    } else {
        crate::mise_en_page::modele::apercu_numerotation(valeur)
    }
}

fn saisie(
    palette: Palette,
    valeur: &str,
    champ: Champ,
    exemple: &str,
) -> Element<'static, Message> {
    saisie_interne(palette, valeur, champ, exemple, false)
}

/// Un champ numérique : flèches d'incrémentation et molette.
fn saisie_numerique(
    palette: Palette,
    valeur: &str,
    champ: Champ,
    exemple: &str,
) -> Element<'static, Message> {
    saisie_interne(palette, valeur, champ, exemple, true)
}

/// Le champ de texte **canonique** (bug-report-8, T8.2) : même coque —
/// même police, même marge — partout où une valeur se tape.
fn champ_texte<'a, F>(
    palette: Palette,
    exemple: &str,
    valeur: &str,
    largeur: Length,
    sur_saisie: F,
) -> Element<'a, Message>
where
    F: Fn(String) -> Message + 'a,
{
    theme::champ(palette, exemple, valeur)
        .on_input(sur_saisie)
        .width(largeur)
        .into()
}

fn saisie_interne(
    palette: Palette,
    valeur: &str,
    champ: Champ,
    exemple: &str,
    numerique: bool,
) -> Element<'static, Message> {
    let champ_molette = champ;
    let champ_haut = champ;
    let champ_bas = champ;
    let fleches: Element<'static, Message> = if numerique {
        iced::widget::column![
            button(palette.label("▲").size(8).color(palette.text_muted))
                .on_press(Message::MiseEnPageMolette(champ_haut, 1))
                .padding([1, 3])
                .style(move |_, s| theme::bouton_discret(s, palette)),
            button(palette.label("▼").size(8).color(palette.text_muted))
                .on_press(Message::MiseEnPageMolette(champ_bas, -1))
                .padding([1, 3])
                .style(move |_, s| theme::bouton_discret(s, palette)),
        ]
        .spacing(0)
        .into()
    } else {
        iced::widget::Space::new().width(0.0).into()
    };
    let champ = champ_texte(
        palette,
        exemple,
        valeur,
        Length::Fixed(140.0),
        move |texte| Message::MiseEnPageChamp(champ, texte),
    );
    let contenu: Element<'static, Message> = if numerique {
        iced::widget::mouse_area(
            row![champ, fleches]
                .spacing(2)
                .align_y(iced::Alignment::Center),
        )
        .on_scroll(move |delta| {
            let pas = match delta {
                iced::mouse::ScrollDelta::Lines { y, .. }
                | iced::mouse::ScrollDelta::Pixels { y, .. } => y,
            };
            if pas > 0.0 {
                Message::MiseEnPageMolette(champ_molette, 1)
            } else {
                Message::MiseEnPageMolette(champ_molette, -1)
            }
        })
        .into()
    } else {
        row![champ].align_y(iced::Alignment::Center).into()
    };
    contenu
}

/// Une liste déroulante des interlignes familiers, avec une entrée libre.
///
/// Le champ numérique reste à côté : le choix pose une longueur Typst connue,
/// la saisie permet une valeur exacte hors des quatre propositions.
fn choix_interligne(palette: Palette, valeur: &str, champ: Champ) -> Element<'static, Message> {
    let options: Vec<String> = INTERLIGNES
        .iter()
        .map(|(libelle, _)| (*libelle).to_string())
        .collect();
    let courante = INTERLIGNES
        .iter()
        .find(|(_, longueur)| !longueur.is_empty() && *longueur == valeur)
        .map(|(libelle, _)| (*libelle).to_string())
        .unwrap_or_else(|| "Personnalisé".to_string());
    let actuelle = valeur.to_string();

    theme::selecteur(palette, options, Some(courante), move |choisi: String| {
        let nouvelle = INTERLIGNES
            .iter()
            .find(|(libelle, _)| *libelle == choisi)
            .map(|(_, longueur)| (*longueur).to_string())
            .unwrap_or_default();
        Message::MiseEnPageChamp(
            champ,
            if nouvelle.is_empty() {
                actuelle.clone()
            } else {
                nouvelle
            },
        )
    })
    .width(Length::Fixed(130.0))
    .into()
}

/// Une liste déroulante.
fn choix(
    palette: Palette,
    options: &[&'static str],
    valeur: &str,
    champ: Champ,
) -> Element<'static, Message> {
    let options: Vec<String> = options.iter().map(|option| option.to_string()).collect();
    let valeur = valeur.to_string();

    theme::selecteur(palette, options, Some(valeur), move |choisi: String| {
        Message::MiseEnPageChamp(champ, choisi)
    })
    .width(Length::Fixed(170.0))
    .into()
}

/// Le choix de la langue des dates : le libellé écrit le code.
fn choix_langue(palette: Palette, valeur: &str, champ: Champ) -> Element<'static, Message> {
    let libelles: Vec<String> = LANGUES_DATES
        .iter()
        .map(|(libelle, _)| libelle.to_string())
        .collect();
    let courant = LANGUES_DATES
        .iter()
        .find(|(_, code)| *code == valeur)
        .map(|(libelle, _)| libelle.to_string())
        .unwrap_or_else(|| "français".to_string());

    theme::selecteur(palette, libelles, Some(courant), move |choisi: String| {
        let code = LANGUES_DATES
            .iter()
            .find(|(libelle, _)| *libelle == choisi)
            .map(|(_, code)| code.to_string())
            .unwrap_or_else(|| "fr".to_string());
        Message::MiseEnPageChamp(champ, code)
    })
    .width(Length::Fixed(170.0))
    .into()
}

/// Un choix avec une entrée « défaut » : elle mappe sur la valeur vide,
/// qui laisse les défauts du moteur parler.
fn choix_defaut_vide(
    palette: Palette,
    options: &[&'static str],
    valeur: &str,
    champ: Champ,
) -> Element<'static, Message> {
    let mut choix: Vec<String> = vec!["défaut".to_string()];
    choix.extend(options.iter().map(|option| option.to_string()));
    let affiche = if valeur.trim().is_empty() {
        "défaut".to_string()
    } else {
        valeur.to_string()
    };

    theme::selecteur(palette, choix, Some(affiche), move |choisi: String| {
        let valeur = if choisi == "défaut" {
            String::new()
        } else {
            choisi
        };
        Message::MiseEnPageChamp(champ, valeur)
    })
    .width(Length::Fixed(170.0))
    .into()
}

/// Le choix d'une police : un vrai menu déroulant, rechercheable — la
/// liste complète se parcourt et la recherche la filtre (bug-report-9,
/// T1.3). L'aperçu montre la police choisie, composée telle quelle.
///
/// La liste vient du système et du livre de polices que Typst interroge
/// lui-même — ce sont les noms qu'il composerait. Taper filtre et
/// inscrit au passage la valeur tapée (« une saisie valide se garde telle
/// quelle ») ; choisir dans le menu pose le nom exact.
fn choix_police<'a>(
    palette: Palette,
    valeur: &str,
    champ: Champ,
    combo: &'a iced::widget::combo_box::State<String>,
) -> Element<'a, Message> {
    let selection = valeur.to_string();
    let pour_apercu = valeur.to_string();

    let menu = combo_box(
        combo,
        "Nom de la police",
        Some(&selection),
        move |famille: String| Message::MiseEnPageChamp(champ, famille),
    )
    .on_input(move |texte| Message::MiseEnPageChamp(champ, texte))
    .font(palette.interface)
    .size(theme::jetons::CORPS)
    .padding(theme::jetons::PAD_CHAMP)
    .input_style(move |_, s| theme::champ_style(s, palette))
    .menu_style(move |_| theme::menu_selecteur_style(palette))
    .width(Length::Fixed(220.0));

    let apercu = if pour_apercu.is_empty() {
        palette
            .label("Aa Bb Cc — le texte se compose ainsi")
            .size(theme::jetons::SOUS_TITRE)
    } else {
        text("Aa Bb Cc — le texte se compose ainsi")
            .size(theme::jetons::SOUS_TITRE)
            .font(iced::Font {
                family: iced::font::Family::Name(crate::theming::intern_family(&pour_apercu)),
                ..Default::default()
            })
    };

    row![menu, apercu]
        .spacing(10)
        .align_y(iced::Alignment::Center)
        .into()
}

/// La pastille d'une couleur, cliquable : elle ouvre la roue pour ce
/// champ-là (bug-report-8, T6.1).
///
/// Elle ne se teinte que d'une couleur **valide** : une case vide est une
/// case vide, pas un carré noir qui mentirait sur ce qui sera composé.
fn pastille(palette: Palette, valeur: &str, champ: Champ) -> Element<'static, Message> {
    let couleur = couleur_depuis(valeur).unwrap_or(iced::Color::TRANSPARENT);

    button(
        container(Space::new())
            .width(Length::Fixed(18.0))
            .height(Length::Fixed(18.0))
            .style(move |_: &iced::Theme| container::Style {
                background: Some(couleur.into()),
                border: iced::Border {
                    color: palette.border,
                    width: 1.0,
                    radius: theme::jetons::RAYON_PETIT.into(),
                },
                ..Default::default()
            }),
    )
    .padding(0)
    .on_press(Message::PickerCouleurPourReglage(champ))
    .style(move |_, s| theme::bouton_discret(s, palette))
    .into()
}

/// Le contrôle de couleur, **partout le même** : une pastille cliquable
/// et un champ texte hexadécimal — la valeur se tape, se colle, ou se
/// choisit à la roue, et les deux se suivent des deux côtés
/// (bug-report-8, T6.2).
fn controle_couleur(
    palette: Palette,
    valeur: &str,
    champ: Champ,
    exemple: &str,
) -> Element<'static, Message> {
    row![
        pastille(palette, valeur, champ),
        saisie(palette, valeur, champ, exemple),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center)
    .into()
}

/// Une couleur `#rrggbb` ou `#rgb`, en couleur d'écran.
/// Une couleur, par son nom ou son hexadécimal — le nuancier la suit.
pub(crate) fn couleur_depuis(valeur: &str) -> Option<iced::Color> {
    let nom = valeur.trim().to_lowercase();

    let connue = match nom.as_str() {
        "black" | "noir" => Some(iced::Color::BLACK),
        "white" | "blanc" => Some(iced::Color::WHITE),
        "gray" | "gris" => Some(iced::Color::from_rgb8(128, 128, 128)),
        "red" | "rouge" => Some(iced::Color::from_rgb8(200, 60, 60)),
        "green" | "vert" => Some(iced::Color::from_rgb8(70, 140, 80)),
        "blue" | "bleu" => Some(iced::Color::from_rgb8(60, 90, 180)),
        "orange" => Some(iced::Color::from_rgb8(220, 140, 50)),
        "purple" | "violet" => Some(iced::Color::from_rgb8(130, 80, 160)),
        _ => None,
    };

    connue.or_else(|| couleur_depuis_hexa(valeur))
}

fn couleur_depuis_hexa(valeur: &str) -> Option<iced::Color> {
    let hexa = valeur.trim().strip_prefix('#')?;

    let double = |c: char| -> Option<u8> { u8::from_str_radix(&format!("{c}{c}"), 16).ok() };
    let paire =
        |a: char, b: char| -> Option<u8> { u8::from_str_radix(&format!("{a}{b}"), 16).ok() };

    match hexa.chars().collect::<Vec<_>>().as_slice() {
        [r, v, b] => Some(iced::Color::from_rgb8(
            double(*r)?,
            double(*v)?,
            double(*b)?,
        )),
        [r1, r2, v1, v2, b1, b2] => Some(iced::Color::from_rgb8(
            paire(*r1, *r2)?,
            paire(*v1, *v2)?,
            paire(*b1, *b2)?,
        )),
        _ => None,
    }
}
