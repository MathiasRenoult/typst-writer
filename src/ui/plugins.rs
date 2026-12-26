//! Les paramètres des plugins, séparés des normes du document.
//!
//! Les normes **activent** un plugin ; ce panneau le **configure**. La
//! bibliographie y trouve son style, sa forme de citation et son placement,
//! le plugin biblique sa forme de livre et ses chiffres.

use iced::widget::{Space, button, column, container, row, scrollable, tooltip};
use iced::{Alignment, Element, Length};

use crate::app::message::Message;
use crate::app::state::State;
use crate::mise_en_page::modele::{FormeDatesPersonne, FormePersonne};
use crate::ui::theme::{self, Palette};

/// Les onglets des plugins.
const ONGLETS: [&str; 6] = [
    "Bibliographie",
    "Bible",
    "Glossaire",
    "Graphiques",
    "Encadrés",
    "Personnes",
];

const CLES_ONGLETS: [&str; 6] = [
    crate::base::valeurs::CLE_BIBLIOGRAPHIE,
    crate::base::valeurs::CLE_REFERENCES_BIBLIQUES,
    crate::base::valeurs::CLE_GLOSSAIRE,
    crate::base::valeurs::CLE_GRAPHIQUES,
    crate::base::valeurs::CLE_CALLOUTS,
    crate::base::valeurs::CLE_PERSONNES,
];

/// La fenêtre des paramètres d'un plugin.
///
/// Même fenêtre que les normes : même largeur, même hauteur, même rail,
/// même pied. Seul le contenu change — c'est la règle de l'harmonisation.
pub fn view(state: &State) -> Element<'_, Message> {
    let Some(dialogue) = state.mise_en_page.as_ref() else {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    };
    let palette = state.resolved.palette;
    let onglet = dialogue.panneau_plugins.min(ONGLETS.len() - 1);
    let requete = dialogue.recherche.trim();
    let en_recherche = !requete.is_empty();

    let onglets: Vec<(Element<'_, Message>, &str)> = ONGLETS
        .iter()
        .enumerate()
        .map(|(indice, nom)| {
            let pictogramme = theme::icon(
                match indice {
                    0 => lucide_icons::iced::icon_book_open::<iced::Theme>(),
                    1 => lucide_icons::iced::icon_book_marked::<iced::Theme>(),
                    2 => lucide_icons::iced::icon_book_a::<iced::Theme>(),
                    3 => lucide_icons::iced::icon_chart_line::<iced::Theme>(),
                    4 => lucide_icons::iced::icon_text_quote::<iced::Theme>(),
                    _ => lucide_icons::iced::icon_book::<iced::Theme>(),
                },
                15.0,
                if !en_recherche && indice == onglet {
                    palette.accent
                } else {
                    palette.text_muted
                },
            );
            (pictogramme.into(), *nom)
        })
        .collect();
    let etats_actifs: Vec<bool> = CLES_ONGLETS
        .iter()
        .map(|cle| dialogue.reglages.fonctionnalites.actif(cle))
        .collect();
    let compteurs: Vec<usize> = if en_recherche {
        (0..onglets.len())
            .map(|i| crate::ui::reglages::compter_resultats_onglet(requete, true, i))
            .collect()
    } else {
        vec![0; onglets.len()]
    };
    let rail = crate::ui::reglages::rail_onglets_avec_compteurs(
        palette,
        onglets,
        onglet,
        true,
        en_recherche,
        &compteurs,
        Some(&etats_actifs),
    );

    let corps: Element<'_, Message> = if en_recherche {
        crate::ui::reglages::corps_resultats_recherche(palette, requete)
    } else {
        let cle_active = CLES_ONGLETS[onglet];
        let desc = crate::base::valeurs::PLUGINS
            .iter()
            .find(|d| d.cle == cle_active);
        let actif = dialogue.reglages.fonctionnalites.actif(cle_active);
        let bandeau = container(
            row![
                column![
                    palette
                        .label_gras(ONGLETS[onglet])
                        .size(theme::jetons::SAILLANT),
                    palette
                        .label(desc.map(|d| d.aide).unwrap_or(""))
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                ]
                .spacing(2)
                .width(Length::Fill),
                theme::pastille(
                    palette,
                    if actif { "Actif" } else { "Inactif" },
                    if actif {
                        palette.success
                    } else {
                        palette.text_muted
                    },
                ),
                theme::case(palette, actif)
                    .label("Activer")
                    .on_toggle(move |v| {
                        Message::ReglagesFonctionnalite(cle_active.to_string(), v)
                    }),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .padding([10, 12])
        .width(Length::Fill)
        .style(theme::surface_douce(palette));

        let contenu: Element<'_, Message> = match onglet {
            0 => crate::ui::reglages::corps_bibliographie(palette, dialogue).into(),
            1 => corps_biblique(palette, dialogue).into(),
            2 => corps_glossaire(palette).into(),
            3 => corps_graphiques(palette).into(),
            4 => corps_callouts(palette, dialogue).into(),
            _ => corps_personnes(palette, dialogue).into(),
        };
        column![bandeau, contenu].spacing(14).into()
    };

    let actions_entete = crate::ui::reglages::actions_entete_reglages(palette, dialogue);
    let entete = crate::ui::reglages::barre_entete_reglages(palette, true, Some(actions_entete));
    let nb_resultats = if en_recherche {
        crate::ui::reglages::compter_resultats_total(requete)
    } else {
        0
    };
    let barre_recherche =
        crate::ui::reglages::barre_recherche_reglages(palette, &dialogue.recherche, nb_resultats);

    let pied = row![
        theme::action_secondaire(palette, "Annuler", Message::MiseEnPageFermer),
        Space::new().width(Length::Fill),
        theme::action_principale(palette, "Appliquer", Some(Message::MiseEnPageAppliquer)),
    ]
    .spacing(8)
    .align_y(iced::Alignment::Center);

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

    let fenetre = container(
        column![
            entete,
            barre_recherche,
            vu,
            theme::separateur_horizontal(palette),
            pied,
        ]
        .spacing(10),
    )
    .padding(theme::jetons::PAD_DIALOGUE)
    .style(theme::panneau(palette))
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

/// L'onglet biblique : la forme d'écriture et les chiffres.
fn corps_biblique<'a>(
    palette: Palette,
    dialogue: &'a crate::app::state::DialogueMiseEnPage,
) -> iced::widget::Column<'a, Message> {
    let reglages = &dialogue.reglages;
    let forme = match reglages.references.livre {
        crate::mise_en_page::modele::SystemeAbreviation::FrancaiseCourte => "Abréviation",
        crate::mise_en_page::modele::SystemeAbreviation::FrancaiseLongue => "Nom complet",
        crate::mise_en_page::modele::SystemeAbreviation::Osis => "OSIS",
        crate::mise_en_page::modele::SystemeAbreviation::SansPoint => "Sans point",
        crate::mise_en_page::modele::SystemeAbreviation::Tob => "TOB",
    };
    let chiffres = match reglages.references.chiffres {
        crate::mise_en_page::modele::Chiffres::Arabes => "Arabes",
        crate::mise_en_page::modele::Chiffres::Romains => "Romains",
    };
    let traductions = crate::langage::references::Traduction::toutes();
    let libelles: Vec<String> = traductions.iter().map(|t| t.libelle()).collect();
    let traduction = traductions
        .iter()
        .find(|t| t.code() == reglages.parametres_plugins.biblique.traduction)
        .map(|t| t.libelle())
        .unwrap_or_else(|| "Louis Segond 1910".to_string());
    let tri = match reglages.parametres_plugins.biblique.tri.as_str() {
        "canonique" => "Ordre canonique",
        _ => "Ordre d'apparition",
    };

    let mut corps = column![
        palette
            .label("Les références bibliques s'écrivent selon ces choix par défaut.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        row![
            palette
                .label("Traduction consultée")
                .size(theme::jetons::DETAIL)
                .width(Length::Fill),
            theme::selecteur(palette, libelles, Some(traduction), move |choisi: String| {
                let code = traductions
                    .iter()
                    .find(|traduction| traduction.libelle() == choisi)
                    .map(|traduction| traduction.code())
                    .unwrap_or_else(|| "lsg".to_string());
                Message::MiseEnPageChamp(
                    crate::mise_en_page::modele::Champ::BibliqueTraduction,
                    code,
                )
            })
            .width(Length::Fixed(220.0)),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        row![
            palette
                .label("Ordre de la liste")
                .size(theme::jetons::DETAIL)
                .width(Length::Fill),
            theme::selecteur(
                palette,
                vec!["Ordre d'apparition", "Ordre canonique"],
                Some(tri),
                |choisi| {
                    Message::MiseEnPageChamp(
                        crate::mise_en_page::modele::Champ::BibliqueTri,
                        if choisi == "Ordre canonique" {
                            "canonique"
                        } else {
                            "apparition"
                        }
                        .to_string(),
                    )
                },
            )
            .width(Length::Fixed(190.0)),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        palette
            .label("Ces paramètres voyagent dans le fichier de normes du document.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        theme::selecteur(
            palette,
            vec!["Abréviation", "Nom complet", "OSIS", "Sans point", "TOB"],
            Some(forme),
            |choisi| Message::MiseEnPageChamp(
                crate::mise_en_page::modele::Champ::ReferencesLivre,
                match choisi {
                    "Nom complet" => "longue",
                    "OSIS" => "osis",
                    "Sans point" => "sans_point",
                    "TOB" => "tob",
                    _ => "courte",
                }
                .to_string(),
            ),
        )
        .width(Length::Fixed(190.0)),
        palette
            .label("Une balise peut choisir sa forme : {{Jn 3.16|long}} ou {{1 S 1.1|tob}}.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        theme::selecteur(palette, vec!["Arabes", "Romains"], Some(chiffres), |choisi| {
            Message::MiseEnPageChamp(
                crate::mise_en_page::modele::Champ::ReferencesChiffres,
                if choisi == "Romains" {
                    "romains"
                } else {
                    "arabes"
                }
                .to_string(),
            )
        })
        .width(Length::Fixed(190.0)),
        theme::case(palette, reglages.references.ordre_canonique)
            .label("Ranger les références dans l'ordre canonique")
            .on_toggle(|actif| {
                Message::MiseEnPageChamp(
                    crate::mise_en_page::modele::Champ::ReferencesOrdreCanonique,
                    actif.to_string(),
                )
            }),
        palette
            .label("Le même livre n'est nommé qu'une fois : ses occurrences sont séparées par une virgule.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(10);

    corps = corps.push(
        palette
            .label("Séparateurs — les espaces comptent.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    );
    corps = corps.push(champ_separateur(
        palette,
        "Chapitre / verset",
        &reglages.references.separateur_chapitre_verset,
        crate::mise_en_page::modele::Champ::ReferencesSeparateurChapitreVerset,
    ));
    corps = corps.push(champ_separateur(
        palette,
        "Plage de versets",
        &reglages.references.separateur_plage,
        crate::mise_en_page::modele::Champ::ReferencesSeparateurPlage,
    ));
    corps = corps.push(champ_separateur(
        palette,
        "Entre deux livres",
        &reglages.references.separateur_livre,
        crate::mise_en_page::modele::Champ::ReferencesSeparateurLivre,
    ));
    corps = corps.push(champ_separateur(
        palette,
        "Entre deux occurrences",
        &reglages.references.separateur_occurrence,
        crate::mise_en_page::modele::Champ::ReferencesSeparateurOccurrence,
    ));
    corps = corps.push(champ_separateur(
        palette,
        "Entre deux chapitres entiers",
        &reglages.references.separateur_chapitres,
        crate::mise_en_page::modele::Champ::ReferencesSeparateurChapitres,
    ));
    corps = corps.push(
        palette
            .label("Gabarit d'une référence")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    );
    corps = corps.push(
        theme::champ(palette, "{livre} {nombres}", &reglages.references.gabarit)
            .on_input(|gabarit| {
                Message::MiseEnPageChamp(
                    crate::mise_en_page::modele::Champ::ReferencesGabarit,
                    gabarit,
                )
            })
            .width(Length::Fill),
    );
    corps = corps.push(
        palette
            .label("Survolez un jeton pour connaître ce qu'il produit :")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    );
    corps = corps.push(jetons_gabarit(palette));
    corps = corps.push(
        palette
            .label(
                "Une traduction se précise dans la citation : {{Jn 3.16|lsg}} ou \
                 {{Jn 3.16|darby}}, ou par le code d'une version ajoutée. Sans \
                 précision, aucune mention n'est ajoutée.",
            )
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    );

    corps = corps.push(
        palette
            .label_gras("Index des citations")
            .size(theme::jetons::SAILLANT),
    );
    corps = corps.push(
        theme::case(palette, reglages.index.afficher_pages)
            .label("Montrer les pages où chaque référence apparaît")
            .on_toggle(|actif| {
                Message::MiseEnPageChamp(
                    crate::mise_en_page::modele::Champ::IndexAfficherPages,
                    actif.to_string(),
                )
            }),
    );
    corps = corps.push(
        theme::case(palette, reglages.index.regrouper_par_livre)
            .label("Regrouper les références sous leur livre")
            .on_toggle(|actif| {
                Message::MiseEnPageChamp(
                    crate::mise_en_page::modele::Champ::IndexRegrouperParLivre,
                    actif.to_string(),
                )
            }),
    );
    corps = corps.push(
        row![
            palette
                .label("Canon de l'index")
                .size(theme::jetons::DETAIL)
                .width(Length::Fill),
            theme::selecteur(
                palette,
                vec![
                    "Protestant",
                    "Catholique",
                    "Orthodoxe",
                    "Téwahedo",
                    "Tout le corpus",
                ],
                Some(reglages.index.canon.libelle()),
                |choisi| {
                    Message::MiseEnPageChamp(
                        crate::mise_en_page::modele::Champ::IndexCanon,
                        match choisi {
                            "Protestant" => "protestant",
                            "Catholique" => "catholique",
                            "Orthodoxe" => "orthodoxe",
                            "Téwahedo" => "tewahedo",
                            _ => "tout",
                        }
                        .to_string(),
                    )
                },
            )
            .width(Length::Fixed(220.0)),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    );
    corps = corps.push(
        palette
            .label(
                "Les références hors du canon choisi sont rangées sous « Livres non \
                 canoniques ». « Tout le corpus » garde une seule liste.",
            )
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    );
    let forme_index = match reglages.index.forme {
        None => "Héritée des références",
        Some(crate::mise_en_page::modele::SystemeAbreviation::FrancaiseCourte) => "Abréviation",
        Some(crate::mise_en_page::modele::SystemeAbreviation::FrancaiseLongue) => "Longue",
        Some(crate::mise_en_page::modele::SystemeAbreviation::Osis) => "OSIS",
        Some(crate::mise_en_page::modele::SystemeAbreviation::SansPoint) => "Sans point",
        Some(crate::mise_en_page::modele::SystemeAbreviation::Tob) => "TOB",
    };
    corps = corps.push(
        row![
            palette
                .label("Forme de l'index")
                .size(theme::jetons::DETAIL)
                .width(Length::Fill),
            theme::selecteur(
                palette,
                vec![
                    "Héritée des références",
                    "Abréviation",
                    "Longue",
                    "OSIS",
                    "Sans point",
                    "TOB",
                ],
                Some(forme_index),
                |choisi| {
                    Message::MiseEnPageChamp(
                        crate::mise_en_page::modele::Champ::IndexForme,
                        match choisi {
                            "Abréviation" => "courte",
                            "Longue" => "longue",
                            "OSIS" => "osis",
                            "Sans point" => "sans_point",
                            "TOB" => "tob",
                            _ => "herite",
                        }
                        .to_string(),
                    )
                },
            )
            .width(Length::Fixed(220.0)),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    );
    let colonnes = match reglages.index.colonnes.clamp(1, 4) {
        4 => "4 colonnes",
        3 => "3 colonnes",
        2 => "2 colonnes",
        _ => "1 colonne",
    };
    corps = corps.push(
        row![
            palette
                .label("Colonnes de l'index")
                .size(theme::jetons::DETAIL)
                .width(Length::Fill),
            theme::selecteur(
                palette,
                vec!["1 colonne", "2 colonnes", "3 colonnes", "4 colonnes"],
                Some(colonnes),
                |choisi| {
                    let nombre = choisi.split_whitespace().next().unwrap_or("1");
                    Message::MiseEnPageChamp(
                        crate::mise_en_page::modele::Champ::IndexColonnes,
                        nombre.to_string(),
                    )
                },
            )
            .width(Length::Fixed(160.0)),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    );
    corps
}

/// Les neuf jetons du gabarit, chacun avec son explication au survol.
fn jetons_gabarit(palette: Palette) -> Element<'static, Message> {
    const JETONS: [(&str, &str); 9] = [
        (
            "{livre}",
            "Le nom du livre, dans la forme choisie plus haut.",
        ),
        (
            "{chapitres}",
            "Le chapitre, ou la suite de chapitres, sans le livre.",
        ),
        (
            "{versets}",
            "Le verset, ou la plage de versets, sans le chapitre.",
        ),
        (
            "{nombres}",
            "Le chapitre et les versets ensemble, avec les séparateurs.",
        ),
        ("{chapitre}", "Le premier numéro de chapitre."),
        ("{chapitre_fin}", "Le dernier chapitre d'une suite."),
        ("{verset}", "Le premier verset de la plage."),
        ("{verset_fin}", "Le dernier verset de la plage."),
        (
            "{reference}",
            "Le livre et les nombres, dans la forme standard.",
        ),
    ];

    let mut grille = column![].spacing(4);
    for ligne in JETONS.chunks(4) {
        let mut rang = row![].spacing(14);
        for (jeton, aide) in ligne {
            rang = rang.push(jeton_aide(palette, jeton, aide));
        }
        grille = grille.push(rang);
    }
    grille.into()
}

/// Un jeton du gabarit, avec son explication dans une bulle.
fn jeton_aide<'a>(palette: Palette, jeton: &'a str, aide: &'a str) -> Element<'a, Message> {
    theme::infobulle(
        palette,
        theme::touche_clavier(palette, jeton),
        aide,
        tooltip::Position::Top,
    )
    .into()
}

/// L'onglet du glossaire : rappel de ses commandes et balises.
fn corps_glossaire(palette: Palette) -> iced::widget::Column<'static, Message> {
    column![
        palette
            .label("Le glossaire se gère dans le panneau latéral ou la fenêtre dédiée (termes, formes, définitions et citations).")
            .size(theme::jetons::CORPS),
        palette
            .label("Balises : {{g cle}} insère le terme (avec variantes : majuscule, pluriel, forme courte ou longue), {{gs}} insère la section de glossaire.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(10)
}

/// L'onglet des graphiques : ce que le panneau d'insertion expose.
fn corps_graphiques(palette: Palette) -> iced::widget::Column<'static, Message> {
    column![
        palette
            .label("Le panneau d'insertion choisit le type et écrit la balise {{ch …}}.")
            .size(theme::jetons::CORPS),
        palette
            .label(
                "Types : secteurs, barres, lignes, aires, nuage de points, boîtes à \
                 moustaches et sucettes. Options : titre, sous-titre, axes, grille, \
                 graduations, points, aire remplie, courbe, anneau et barres horizontales."
            )
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        palette
            .label(
                "Les données restent dans le document, en CSV ; les options sont des \
                 propriétés explicites de la balise. Aucun aperçu n'est nécessaire : \
                 le document composé est la prévisualisation."
            )
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(10)
}

/// L'onglet des callouts : les préréglages vivent dans la norme, le panneau
/// d'insertion les choisit et peut en écarter ponctuellement le style.
fn corps_callouts<'a>(
    palette: Palette,
    dialogue: &'a crate::app::state::DialogueMiseEnPage,
) -> iced::widget::Column<'a, Message> {
    let presets = &dialogue.reglages.parametres_plugins.callouts.presets;
    if presets.is_empty() {
        return column![
            palette
                .label("Aucun callout prédéfini dans cette norme.")
                .size(theme::jetons::CORPS),
            button(
                palette
                    .label("Créer un préréglage")
                    .size(theme::jetons::CORPS)
            )
            .on_press(Message::CalloutPresetAjouter)
            .padding(theme::jetons::PAD_BOUTON)
            .style(move |_, s| theme::bouton_secondaire(s, palette)),
        ]
        .spacing(10);
    }

    let index = dialogue.callout_preset.min(presets.len() - 1);
    let preset = &presets[index];
    let libelles: Vec<String> = presets.iter().map(|p| p.nom.clone()).collect();
    let mut corps = column![
        palette
            .label_gras("Callouts prédéfinis")
            .size(theme::jetons::SAILLANT),
        palette
            .label(
                "La source nomme un préréglage : `{{callout attention \"Titre\"}}`. \
                 Le panneau d'insertion peut ensuite changer son apparence pour une \
                 occurrence ; ces écarts restent dans la source."
            )
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        row![
            theme::selecteur(
                palette,
                libelles,
                Some(preset.nom.clone()),
                move |choisi: String| {
                    Message::CalloutPresetChoisir(
                        presets.iter().position(|p| p.nom == choisi).unwrap_or(0),
                    )
                }
            )
            .width(Length::Fill),
            button(palette.label("Nouveau").size(theme::jetons::DETAIL))
                .on_press(Message::CalloutPresetAjouter)
                .padding(theme::jetons::PAD_BOUTON_COMPACT)
                .style(move |_, s| theme::bouton_secondaire(s, palette)),
            button(
                palette
                    .label("Supprimer")
                    .size(theme::jetons::DETAIL)
                    .color(palette.danger),
            )
            .on_press(Message::CalloutPresetSupprimer(index))
            .padding(theme::jetons::PAD_BOUTON_COMPACT)
            .style(move |_, s| theme::bouton_danger(s, palette)),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
        palette
            .label(format!("Clé dans la source : {}", preset.cle))
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        champ_preset(
            palette,
            "Nom affiché",
            index,
            crate::langage::callout::CalloutChamp::Nom,
            &preset.nom
        ),
        champ_preset(
            palette,
            "Titre proposé",
            index,
            crate::langage::callout::CalloutChamp::Titre,
            &preset.titre
        ),
        palette.label("Couleurs").size(theme::jetons::SAILLANT),
        couleur_preset(
            palette,
            "Bordure",
            index,
            crate::langage::callout::CalloutChamp::Bordure,
            &preset.bordure
        ),
        couleur_preset(
            palette,
            "Fond du corps",
            index,
            crate::langage::callout::CalloutChamp::Fond,
            &preset.fond
        ),
        couleur_preset(
            palette,
            "Fond du titre",
            index,
            crate::langage::callout::CalloutChamp::TitreFond,
            &preset.titre_fond
        ),
        couleur_preset(
            palette,
            "Texte du titre",
            index,
            crate::langage::callout::CalloutChamp::TitreTexte,
            &preset.titre_texte
        ),
        couleur_preset(
            palette,
            "Texte du corps",
            index,
            crate::langage::callout::CalloutChamp::CorpsTexte,
            &preset.corps_texte
        ),
        palette.label("Mesures").size(theme::jetons::SAILLANT),
        row![
            champ_preset(
                palette,
                "Épaisseur",
                index,
                crate::langage::callout::CalloutChamp::Epaisseur,
                &preset.epaisseur
            ),
            champ_preset(
                palette,
                "Rayon",
                index,
                crate::langage::callout::CalloutChamp::Rayon,
                &preset.rayon
            ),
        ]
        .spacing(8),
        row![
            champ_preset(
                palette,
                "Marge x",
                index,
                crate::langage::callout::CalloutChamp::MargeX,
                &preset.marge_x
            ),
            champ_preset(
                palette,
                "Marge y",
                index,
                crate::langage::callout::CalloutChamp::MargeY,
                &preset.marge_y
            ),
            champ_preset(
                palette,
                "Largeur",
                index,
                crate::langage::callout::CalloutChamp::Largeur,
                &preset.largeur
            ),
        ]
        .spacing(8),
        row![
            liste_preset(palette, "Bordure", preset, index),
            liste_alignement_preset(palette, preset, index),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        row![
            theme::case(palette, preset.gras)
                .label("Titre en gras")
                .on_toggle(move |actif| {
                    Message::CalloutPresetBascule(
                        index,
                        crate::langage::callout::CalloutChamp::Gras,
                        actif,
                    )
                }),
            theme::case(palette, preset.rupture)
                .label("Coupure entre pages")
                .on_toggle(move |actif| {
                    Message::CalloutPresetBascule(
                        index,
                        crate::langage::callout::CalloutChamp::Rupture,
                        actif,
                    )
                }),
        ]
        .spacing(16),
        palette
            .label("Ces réglages sont enregistrés avec la norme, pas dans l'application.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(10);

    corps = corps.push(
        palette
            .label("Le panneau d'insertion part de ce préréglage et n'écrit que les écarts.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    );
    corps
}

/// Un champ texte d'un préréglage.
fn champ_preset<'a>(
    palette: Palette,
    libelle: &'a str,
    index: usize,
    champ: crate::langage::callout::CalloutChamp,
    valeur: &'a str,
) -> Element<'a, Message> {
    row![
        palette
            .label(libelle)
            .size(theme::jetons::DETAIL)
            .width(Length::Fixed(110.0)),
        theme::champ(palette, "", valeur)
            .on_input(move |valeur| Message::CalloutPresetChamp(index, champ, valeur))
            .padding([5, 8])
            .width(Length::Fill),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

/// Une couleur d'un préréglage, avec le contrôle couleur unifié.
fn couleur_preset<'a>(
    palette: Palette,
    libelle: &'a str,
    index: usize,
    champ: crate::langage::callout::CalloutChamp,
    valeur: &'a str,
) -> Element<'a, Message> {
    let teinte = crate::ui::reglages::couleur_depuis(valeur);
    let invalide = !valeur.trim().is_empty() && teinte.is_none();
    row![
        palette
            .label(libelle)
            .size(theme::jetons::DETAIL)
            .width(Length::Fixed(110.0)),
        theme::champ_couleur(
            palette,
            teinte.unwrap_or(iced::Color::TRANSPARENT),
            valeur,
            Message::PickerCouleurPourCallout(crate::app::state::CibleCouleur::Preset(
                index, champ
            )),
            move |valeur| Message::CalloutPresetChamp(index, champ, valeur),
            None,
            invalide,
        ),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .into()
}

/// Le style de bordure d'un préréglage.
fn liste_preset<'a>(
    palette: Palette,
    libelle: &'a str,
    preset: &crate::langage::callout::CalloutPreset,
    index: usize,
) -> Element<'a, Message> {
    let courant = match preset.bordure_style.as_str() {
        "dashed" => "Tirets",
        "dotted" => "Pointillés",
        _ => "Trait plein",
    };
    row![
        palette.label(libelle).size(theme::jetons::DETAIL),
        theme::selecteur(
            palette,
            vec!["Trait plein", "Tirets", "Pointillés"],
            Some(courant),
            move |choisi: &'static str| Message::CalloutPresetChamp(
                index,
                crate::langage::callout::CalloutChamp::BordureStyle,
                match choisi {
                    "Tirets" => "dashed",
                    "Pointillés" => "dotted",
                    _ => "solid",
                }
                .to_string(),
            ),
        )
        .width(Length::Fixed(130.0)),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .into()
}

/// L'alignement du titre d'un préréglage.
fn liste_alignement_preset<'a>(
    palette: Palette,
    preset: &crate::langage::callout::CalloutPreset,
    index: usize,
) -> Element<'a, Message> {
    let courant = match preset.alignement.as_str() {
        "center" => "Centre",
        "right" => "Droite",
        _ => "Gauche",
    };
    row![
        palette.label("Alignement").size(theme::jetons::DETAIL),
        theme::selecteur(
            palette,
            vec!["Gauche", "Centre", "Droite"],
            Some(courant),
            move |choisi: &'static str| Message::CalloutPresetChamp(
                index,
                crate::langage::callout::CalloutChamp::Alignement,
                match choisi {
                    "Centre" => "center",
                    "Droite" => "right",
                    _ => "left",
                }
                .to_string(),
            ),
        )
        .width(Length::Fixed(130.0)),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .into()
}

/// Une ligne de séparateur : son nom à gauche, sa valeur modifiable à droite.
fn champ_separateur<'a>(
    palette: Palette,
    libelle: &'a str,
    valeur: &'a str,
    champ: crate::mise_en_page::modele::Champ,
) -> Element<'a, Message> {
    row![
        palette
            .label(libelle)
            .size(theme::jetons::DETAIL)
            .width(Length::Fill),
        theme::champ(palette, "", valeur)
            .on_input(move |valeur| Message::MiseEnPageChamp(champ, valeur))
            .padding([5, 8])
            .width(Length::Fixed(110.0)),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

/// Un onglet sans réglage : il le dit, plutôt que de rester muet.
/// Les réglages de l'index et des formes de personnes citées.
fn corps_personnes<'a>(
    palette: Palette,
    dialogue: &'a crate::app::state::DialogueMiseEnPage,
) -> iced::widget::Column<'a, Message> {
    let index = &dialogue.reglages.index_personnes;
    let mut corps = column![
        palette
            .label(
                "Les personnes citées s'écrivent {{p clé}}, {{p clé|complet}}, \
                 {{p clé|alias}} ou {{p clé|nom+dates}}.",
            )
            .size(theme::jetons::CORPS)
            .color(palette.text_muted),
        button(
            palette
                .label("Ouvrir le panneau d'insertion")
                .size(theme::jetons::DETAIL),
        )
        .on_press(Message::PersonnePanneauOuvrir)
        .padding(theme::jetons::PAD_BOUTON_COMPACT)
        .style(move |_, s| theme::bouton_secondaire(s, palette)),
        palette
            .label_gras("Formes des noms des balises sans expression (et auto)")
            .size(theme::jetons::SAILLANT),
        palette
            .label(
                "Sans expression, ces formes s'appliquent : nom simple par \
                 défaut, ou nom complet et dates à la première mention si \
                 vous le demandez. auto est la même règle, écrite explicitement.",
            )
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(8);

    corps = corps.push(ligne_forme(
        palette,
        "Sans expression / auto — première mention",
        index.forme_premiere,
        crate::mise_en_page::modele::Champ::IndexPersonnesFormePremiere,
    ));
    corps = corps.push(ligne_forme(
        palette,
        "Sans expression / auto — reprises",
        index.forme_suivantes,
        crate::mise_en_page::modele::Champ::IndexPersonnesFormeSuivantes,
    ));
    corps = corps.push(ligne_forme(
        palette,
        "Dans l'index",
        index.forme_index,
        crate::mise_en_page::modele::Champ::IndexPersonnesFormeIndex,
    ));

    corps = corps.push(palette.label_gras("Dates").size(theme::jetons::SAILLANT));
    corps = corps.push(ligne_dates(palette, "Forme des dates", index.dates_forme));
    corps = corps.push(
        theme::case(palette, index.dates_premiere_seulement)
            .label("N'afficher les dates qu'à la première mention (sans expression / auto)")
            .on_toggle(|actif| {
                Message::MiseEnPageChamp(
                    crate::mise_en_page::modele::Champ::IndexPersonnesDatesPremiereSeulement,
                    actif.to_string(),
                )
            }),
    );
    corps = corps.push(
        theme::case(palette, index.afficher_dates)
            .label("Afficher les dates dans le texte (sans expression / auto) et dans l'index")
            .on_toggle(|actif| {
                Message::MiseEnPageChamp(
                    crate::mise_en_page::modele::Champ::IndexPersonnesAfficherDates,
                    actif.to_string(),
                )
            }),
    );

    corps = corps.push(
        palette
            .label_gras("Index des personnes")
            .size(theme::jetons::SAILLANT),
    );
    corps = corps.push(
        theme::case(palette, index.afficher_pages)
            .label("Montrer les pages où chaque personne apparaît")
            .on_toggle(|actif| {
                Message::MiseEnPageChamp(
                    crate::mise_en_page::modele::Champ::IndexPersonnesAfficherPages,
                    actif.to_string(),
                )
            }),
    );
    corps = corps.push(
        theme::case(palette, index.grouper_par_initiale)
            .label("Regrouper les entrées sous leur initiale")
            .on_toggle(|actif| {
                Message::MiseEnPageChamp(
                    crate::mise_en_page::modele::Champ::IndexPersonnesGrouperParInitiale,
                    actif.to_string(),
                )
            }),
    );
    corps = corps.push(
        theme::case(palette, index.afficher_qualite)
            .label("Afficher la qualité ou la fonction")
            .on_toggle(|actif| {
                Message::MiseEnPageChamp(
                    crate::mise_en_page::modele::Champ::IndexPersonnesAfficherQualite,
                    actif.to_string(),
                )
            }),
    );

    let libelle_colonnes = |nombre: usize| {
        if nombre <= 1 {
            format!("{nombre} colonne")
        } else {
            format!("{nombre} colonnes")
        }
    };
    let colonnes: Vec<String> = (1..=4).map(libelle_colonnes).collect();
    corps = corps.push(
        row![
            palette
                .label("Colonnes de l'index")
                .size(theme::jetons::DETAIL)
                .width(Length::Fill),
            theme::selecteur(
                palette,
                colonnes.clone(),
                Some(libelle_colonnes(index.colonnes)),
                |choisi: String| {
                    let nombre = choisi.chars().next().unwrap_or('1').to_string();
                    Message::MiseEnPageChamp(
                        crate::mise_en_page::modele::Champ::IndexPersonnesColonnes,
                        nombre,
                    )
                },
            ),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    );

    corps = corps.push(
        button(
            palette
                .label("Ouvrir le registre des personnes")
                .size(theme::jetons::CORPS),
        )
        .on_press(Message::PersonnesFenetreOuvrir)
        .padding(theme::jetons::PAD_BOUTON)
        .style(move |_, s| theme::bouton_secondaire(s, palette)),
    );
    corps = corps.push(
        palette
            .label("Le registre est enregistré avec le projet.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    );

    corps
}

/// Une ligne de choix pour la forme d'un nom.
fn ligne_forme(
    palette: Palette,
    libelle: &'static str,
    forme: FormePersonne,
    champ: crate::mise_en_page::modele::Champ,
) -> Element<'static, Message> {
    let options = [
        FormePersonne::Complet,
        FormePersonne::Simple,
        FormePersonne::Alias,
    ]
    .iter()
    .map(|forme| forme.libelle().to_string())
    .collect::<Vec<_>>();

    row![
        palette
            .label(libelle)
            .size(theme::jetons::DETAIL)
            .width(Length::Fill),
        theme::selecteur(
            palette,
            options,
            Some(forme.libelle().to_string()),
            move |choisi: String| Message::MiseEnPageChamp(champ, code_forme(&choisi).to_string()),
        )
        .width(Length::Fixed(220.0)),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

/// Une ligne de choix pour la forme des dates.
fn ligne_dates(
    palette: Palette,
    libelle: &'static str,
    forme: FormeDatesPersonne,
) -> Element<'static, Message> {
    let options = [
        FormeDatesPersonne::NaissanceMort,
        FormeDatesPersonne::Naissance,
        FormeDatesPersonne::Mort,
        FormeDatesPersonne::Libelle,
    ]
    .iter()
    .map(|forme| forme.libelle().to_string())
    .collect::<Vec<_>>();

    row![
        palette
            .label(libelle)
            .size(theme::jetons::DETAIL)
            .width(Length::Fill),
        theme::selecteur(
            palette,
            options,
            Some(forme.libelle().to_string()),
            |choisi: String| Message::MiseEnPageChamp(
                crate::mise_en_page::modele::Champ::IndexPersonnesDatesForme,
                code_dates(&choisi).to_string(),
            ),
        )
        .width(Length::Fixed(250.0)),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

fn code_forme(libelle: &str) -> &'static str {
    match libelle {
        "Nom simple" => "simple",
        "Alias / nom de plume" => "alias",
        _ => "complet",
    }
}

fn code_dates(libelle: &str) -> &'static str {
    match libelle {
        "Naissance seulement (354)" => "naissance",
        "Mort seulement (430)" => "mort",
        "Texte libre du registre" => "libelle",
        _ => "naissance_mort",
    }
}
