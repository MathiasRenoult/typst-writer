use crate::app::{Message, State};
use crate::project::BibliographyEntry;
use crate::ui::theme::{self, Palette};
use iced::widget::canvas;
use iced::widget::{
    Space, button, column, container, mouse_area, pick_list, row, scrollable, text_input, tooltip,
};
use iced::{Alignment, Element, Fill, Length, Theme};

/// Hauteur d'une ligne.
const ENTRY_HEIGHT: f32 = 32.0;

/// Le pas d'un niveau de sommaire : une colonne de seize pixels par
/// profondeur. Il est volontairement plus large qu'un simple retrait de
/// texte : c'est l'écart qui rend la branche lisible, comme la colonne
/// d'un fil de commentaires.
const PAS_HIERARCHIE: f32 = 16.0;

/// L'identifiant du champ de recherche biblique : le panneau lui donne le
/// clavier dès qu'il s'ouvre, au lieu de laisser la frappe à l'éditeur.
pub(crate) fn id_recherche_biblique() -> iced::widget::Id {
    iced::widget::Id::new("statistiques-bibliques-recherche")
}

/// Le panneau de travail : où en est le projet.
///
/// Il répond à une seule question — « où j'en suis ? » — et l'ordonne du plus
/// général au plus précis : le projet et son volume, son sommaire, sa
/// bibliographie, les autres projets.
pub fn view(state: &State) -> Element<'_, Message> {
    let palette = state.resolved.palette;

    let project = &state.project;
    let volume = state.volume();

    let mut content = column![].spacing(2).padding([14, 12]);

    // Les repères sont en tête : le nom du document, son volume, et ce
    // qu'il mobilise. Le reste du panneau (sommaire, notices, projets) vient
    // après — on doit savoir où l'on est avant de chercher une section.
    content = content.push(
        container(
            column![
                palette.label(&project.name).size(theme::jetons::SAILLANT),
                row![
                    palette
                        .label(format!("{} mots", format_count(state.word_count())))
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                    Space::new().width(Length::Fill),
                    palette
                        .label(format!(
                            "{} références bibliques",
                            state.plugins.bible.stats.par_reference.len()
                        ))
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                ]
                .align_y(Alignment::Center),
                row![
                    palette
                        .label(format!("{} notices", project.bibliography_entries))
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                    Space::new().width(Length::Fill),
                    palette
                        .label(format!("{} termes", state.plugins.glossaire.entrees.len()))
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                ]
                .align_y(Alignment::Center),
                row![
                    palette
                        .label("Citations de bloc (>)")
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                    Space::new().width(Length::Fill),
                    palette
                        .label(
                            format!(
                                "{} mots · {:.1} %",
                                format_count(volume.mots_citations),
                                volume.part_des_citations() * 100.0
                            )
                            .replace('.', ","),
                        )
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                ]
                .align_y(Alignment::Center),
                row![
                    palette
                        .label("Notes (hors compte)")
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                    Space::new().width(Length::Fill),
                    palette
                        .label(format!("{} mots", format_count(volume.mots_notes)))
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                ]
                .align_y(Alignment::Center),
            ]
            .spacing(3),
        )
        .padding(8)
        .style(move |_| iced::widget::container::Style {
            background: Some(palette.surface_hover.into()),
            border: iced::Border {
                color: palette.border,
                width: 1.0,
                radius: crate::ui::theme::jetons::RAYON.into(),
            },
            ..Default::default()
        }),
    );
    content = content.push(Space::new().height(10));

    // TOPBAR-06-01 : le bouton de fermeture est dans la top bar,
    // pas dans le panneau. Le sommaire commence directement.
    content = content.push(Space::new().height(2));

    // SIDEBAR-06-02 : le sommaire est le premier élément du panneau.
    // Chaque module se construit à part ; l'ordre décide de la suite.
    let mut sections: Vec<(&'static str, Element<'_, Message>)> = Vec::new();

    {
        let mut content = column![].spacing(2);
        content = content.push(section_header(
            "sommaire",
            "Sommaire",
            state.sommaire_replie,
            Message::SommaireReplier,
            survole(state, "sommaire"),
            state.panneau_glisse.is_some(),
            palette,
        ));

        let sommaire_panneau = sommaire_du_panneau(state);
        let outline = &sommaire_panneau.titres;

        if outline.is_empty() {
            // Le sommaire est le premier repère du panneau : il reste à sa
            // place même avant la première composition, et dit pourquoi il
            // est vide plutôt que de disparaître.
            content = content.push(
                palette
                    .label("Aucun titre pour l'instant.")
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            );
        } else if state.sommaire_replie {
            // Replié : le titre seul reste, et la section suivante reprend
            // sa place sans laisser un grand vide.
        } else {
            let mut sommaire = column![].spacing(0);

            let niveaux: Vec<usize> = outline
                .iter()
                .map(|entree| entree.level.saturating_sub(1))
                .collect();

            // La clé d'un titre : son niveau, son texte, son rang parmi ses
            // homonymes. Ni sa ligne ni son rang absolu — ils bougent dès
            // qu'on écrit au-dessus, et la branche repliée se rouvrirait.
            let cles = cles_du_sommaire(outline);

            // Un titre replié cache ses descendants jusqu'au prochain titre de
            // même niveau ou d'un niveau supérieur.
            let caches = titres_caches(&niveaux, &cles, &state.sommaire_replies);

            for (rang, entry) in outline.iter().enumerate() {
                if caches[rang] {
                    continue;
                }

                let level = niveaux[rang];
                // La coude ne descend jusqu'au bas de la rangée que si
                // l'entrée suivante est **son enfant**. Une feuille suivie
                // d'une sœur n'a personne à rejoindre : son trait s'arrête au
                // milieu, sinon il laisse un moignon au bord de la rangée et
                // la ligne paraît coupée.
                let est_dernier = !a_un_enfant(&niveaux, rang);

                // Les guides des ancêtres : un trait vertical là où la branche
                // continue en dessous, rien là où elle s'achève. Les **traits**,
                // pas les glyphes de boîte — dans une police proportionnelle
                // ils dérivent, et la liste partait en diagonale
                // (bug-report-7, point 13).
                let guides = guides_du_sommaire(&niveaux, rang);

                // Du **texte cliquable**, pas un bouton : les boutons
                // s'espacent entre eux et la hiérarchie part en escalier. Les
                // traits sont dessinés, le texte est nu — et sous la main, il
                // se teinte, le curseur pointe (bug-report 2026-11-03).
                // Un titre de niveau 1 est la tête du fil : plus grand, plus
                // dense. Les réponses s'allègent à mesure qu'elles
                // s'enfoncent, sans jamais perdre leur lisibilité. C'est la
                // même lecture qu'un fil de commentaires : la branche se
                // reconnaît à sa colonne avant de se reconnaître à sa taille.
                let (taille, couleur, police) = if level == 0 {
                    (
                        theme::jetons::SAILLANT,
                        palette.text,
                        iced::Font {
                            weight: iced::font::Weight::Semibold,
                            ..palette.interface
                        },
                    )
                } else if level == 1 {
                    (theme::jetons::CORPS, palette.text, palette.interface)
                } else {
                    (theme::jetons::DETAIL, palette.text_muted, palette.interface)
                };

                // La flèche ne paraît que sur un titre qui a des enfants : elle
                // replie la branche, le texte mène au titre. Deux gestes, deux
                // cibles — sans la flèche, un titre parent n'aurait pas de
                // moyen de se fermer, et replier la branche au clic rendrait la
                // navigation impossible sur les chapitres.
                let a_des_enfants = a_un_enfant(&niveaux, rang);
                let plie = a_des_enfants && state.sommaire_replies.contains(&cles[rang]);
                let fleche: Element<'_, Message> = if a_des_enfants {
                    button(theme::icon(
                        if plie {
                            lucide_icons::iced::icon_chevron_right::<Theme>()
                        } else {
                            lucide_icons::iced::icon_chevron_down::<Theme>()
                        },
                        12.0,
                        palette.text_muted,
                    ))
                    .on_press(Message::SommairePlier(cles[rang].clone()))
                    .padding(0)
                    .width(Length::Fixed(18.0))
                    .height(Length::Fixed(ENTRY_HEIGHT))
                    .style(button::text)
                    .into()
                } else {
                    Space::new().width(18.0).into()
                };

                // La page quand la composition la connaît — jamais inventée :
                // sans aperçu compilé, le titre n'a pas de page. Le moteur
                // compte à partir de zéro ; le lecteur à partir de un.
                let page = sommaire_panneau.pagine.then_some(entry.page);
                let texte = abrege(
                    entry.text.trim(),
                    place_du_titre(state.layout.sidebar_width, level, taille, page.is_some()),
                );

                let mut titre = row![
                    barres_hiérarchiques(&guides, est_dernier, level, palette),
                    palette
                        .label(texte)
                        .size(taille)
                        .font(police)
                        .color(couleur),
                ]
                .spacing(8)
                .align_y(Alignment::Center);

                if let Some(page) = page {
                    titre = titre.push(Space::new().width(Length::Fill));
                    titre = titre.push(
                        palette
                            .label(numero_de_page(page))
                            .size(theme::jetons::CHAPEAU)
                            .color(palette.text_muted),
                    );
                }

                // Deux boutons, deux rectangles nets : la flèche replie, le
                // titre mène au titre. Un `mouse_area` par rangée donnait une
                // zone de clic plus courte que la rangée visible et un survol
                // qui sautait d'une entrée à l'autre ; un bouton a exactement
                // la taille de ce qu'il montre.
                let cible = button(titre.width(Length::Fill))
                    .padding([0, 4])
                    .width(Length::Fill)
                    .height(Length::Fixed(ENTRY_HEIGHT))
                    .style(move |_theme, status| {
                        let fond = match status {
                            iced::widget::button::Status::Hovered
                            | iced::widget::button::Status::Pressed => {
                                Some(palette.surface_hover.into())
                            }
                            _ => None,
                        };

                        iced::widget::button::Style {
                            background: fond,
                            border: iced::Border {
                                radius: crate::ui::theme::jetons::RAYON.into(),
                                ..Default::default()
                            },
                            ..Default::default()
                        }
                    })
                    .on_press(Message::SommaireAller {
                        ligne: entry.line,
                        page,
                    });

                sommaire = sommaire.push(
                    row![fleche, cible]
                        .spacing(2)
                        .align_y(Alignment::Center)
                        .height(Length::Fixed(ENTRY_HEIGHT)),
                );
            }

            content = content.push(sommaire);
            content = content.push(Space::new().height(12));
        }
        sections.push(("sommaire", content.into()));
    }

    // Un titre renommé déplace son ancre : les liens internes qui la visaient
    // ne doivent pas mourir en silence. Le diagnostic est calculé sur l'AST
    // déjà tenu par l'éditeur ; un gros document en cours de frappe le
    // rafraîchira à sa prochaine lecture, sans relancer un parse par image.
    if let Some(document) = state.editor.document.as_ref() {
        let absents = crate::langage::liens::cibles_absentes(document);
        if !absents.is_empty() {
            content = content.push(separation(palette));
            content = content.push(Space::new().height(8));
            content = content.push(
                palette
                    .label(format!("{} lien(s) interne(s) à vérifier", absents.len()))
                    .size(theme::jetons::CORPS)
                    .color(palette.warning),
            );
            for lien in absents.iter().take(6) {
                let texte = lien.texte.trim();
                let libelle = if texte.is_empty() {
                    format!("[[{}]]", lien.reference)
                } else {
                    format!("[[{}]] — {texte}", lien.reference)
                };
                content = content.push(
                    button(
                        palette
                            .label(libelle)
                            .size(theme::jetons::DETAIL)
                            .color(palette.text_muted),
                    )
                    .on_press(Message::LienInterneAller(lien.reference.clone()))
                    .padding([1, 0])
                    .width(Length::Fill)
                    .style(button::text),
                );
            }
            if absents.len() > 6 {
                content = content.push(
                    palette
                        .label(format!("… et {} autre(s)", absents.len() - 6))
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                );
            }
            content = content.push(Space::new().height(8));
        }
    }

    // Les erreurs de compilation sont visibles même quand l'aperçu est fermé.
    // Un clic les ouvre à leur position dans la source.
    if !state.render.errors.is_empty() {
        content = content.push(separation(palette));
        content = content.push(Space::new().height(8));
        content = content.push(
            palette
                .label(format!(
                    "{} erreur(s) de compilation",
                    state.render.errors.len()
                ))
                .size(theme::jetons::CORPS)
                .color(palette.danger),
        );
        for erreur in state.render.errors.iter().take(4) {
            let ici = erreur.concerne(state.editor.path.as_deref());
            let position = erreur.line.zip(erreur.column);
            let libelle = match &erreur.file {
                Some(fichier) if !ici => format!(
                    "{} — {}",
                    crate::ui::preview::file_name(fichier),
                    erreur.message.trim()
                ),
                _ => erreur.message.trim().to_string(),
            };
            let bouton = button(
                palette
                    .label(libelle)
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            )
            .padding([1, 0])
            .width(Length::Fill)
            .style(button::text);
            let bouton = if ici {
                match position {
                    Some((ligne, colonne)) => bouton.on_press(Message::GotoError(ligne, colonne)),
                    None => bouton,
                }
            } else {
                bouton
            };
            content = content.push(bouton);
        }
        if state.render.errors.len() > 4 {
            content = content.push(
                palette
                    .label(format!("… et {} autre(s)", state.render.errors.len() - 4))
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            );
        }
        content = content.push(Space::new().height(8));
    }

    if let Some(cliquee) = &state.plugins.bible.reference_cliquee {
        let mut content = column![].spacing(2);
        content = content.push(reference_cliquee_section(state, cliquee, palette));
        sections.push(("reference", content.into()));
    }

    if state
        .reglages
        .fonctionnalites
        .actif(crate::base::valeurs::CLE_REFERENCES_BIBLIQUES)
    {
        let mut content = column![].spacing(2);
        // ---- Les statistiques des versets cités (l'add-on biblique) ----
        let replie = state.plugins.bible.repliees;
        content = content.push(section_header(
            "bible",
            "Statistiques bibliques",
            replie,
            Message::StatsReplier,
            survole(state, "bible"),
            state.panneau_glisse.is_some(),
            palette,
        ));
        if !replie {
            let mut gestes = row![].spacing(2).align_y(Alignment::Center);
            gestes = gestes.push(stat_icon(
                lucide_icons::iced::icon_search::<Theme>(),
                "Chercher une référence",
                Message::BibleRechercheBascule,
                palette,
                state.plugins.bible.recherche_active,
            ));
            gestes = gestes.push(stat_icon(
                lucide_icons::iced::icon_list_ordered::<Theme>(),
                "Trier dans l'ordre du document",
                Message::BibleTri(crate::plugins::bible::TriReferences::Apparition),
                palette,
                state.plugins.bible.tri == crate::plugins::bible::TriReferences::Apparition,
            ));
            gestes = gestes.push(stat_icon(
                lucide_icons::iced::icon_book_open::<Theme>(),
                "Trier dans l'ordre canonique des livres",
                Message::BibleTri(crate::plugins::bible::TriReferences::Canonique),
                palette,
                state.plugins.bible.tri == crate::plugins::bible::TriReferences::Canonique,
            ));
            gestes = gestes.push(stat_icon(
                lucide_icons::iced::icon_plus::<Theme>(),
                "Ajouter une version biblique…",
                Message::BibleVersionImporter,
                palette,
                false,
            ));
            gestes = gestes.push(stat_icon(
                lucide_icons::iced::icon_file_plus::<Theme>(),
                "Enregistrer un modèle JSON",
                Message::BibleVersionModele,
                palette,
                false,
            ));
            content = content.push(gestes);
            content = content.push(
                palette
                    .label("N'ajoutez qu'une version dont vous détenez les droits.")
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            );

            let versions: Vec<_> = crate::plugins::bible::Traduction::toutes()
                .into_iter()
                .filter_map(|traduction| match traduction {
                    crate::plugins::bible::Traduction::Externe(index) => Some((traduction, index)),
                    _ => None,
                })
                .collect();
            if !versions.is_empty() {
                content = content.push(Space::new().height(8));
                content = content.push(
                    row![
                        palette
                            .label("Versions ajoutées")
                            .size(theme::jetons::DETAIL)
                            .color(palette.text_muted),
                        Space::new().width(Length::Fill),
                        button(
                            palette
                                .label("Dossier")
                                .size(theme::jetons::CHAPEAU)
                                .color(palette.accent),
                        )
                        .on_press(Message::BibleVersionDossier)
                        .padding([2, 4])
                        .style(button::text),
                    ]
                    .align_y(Alignment::Center),
                );
                for (traduction, index) in versions {
                    let Some(resume) = crate::langage::versions::resume(index) else {
                        continue;
                    };
                    let source = resume.source;
                    let mut ligne = column![].spacing(1);
                    ligne = ligne.push(
                        row![
                            button(
                                palette
                                    .label(traduction.libelle())
                                    .size(theme::jetons::DETAIL),
                            )
                            .on_press(Message::BibleTraduction(traduction))
                            .padding([2, 0])
                            .width(Length::Fill)
                            .style(button::text),
                            palette
                                .label(format!(
                                    "{} livres · {} ch.",
                                    resume.livres, resume.chapitres
                                ))
                                .size(theme::jetons::CHAPEAU)
                                .color(palette.text_muted),
                            icon_action(
                                lucide_icons::iced::icon_trash_2::<Theme>(),
                                "Supprimer cette version",
                                Message::BibleVersionSupprimer(traduction.code()),
                                palette,
                            ),
                            icon_action(
                                lucide_icons::iced::icon_download::<Theme>(),
                                "Exporter le fichier JSON",
                                Message::BibleVersionExporter(traduction.code()),
                                palette,
                            ),
                        ]
                        .spacing(4)
                        .align_y(Alignment::Center),
                    );
                    if !source.trim().is_empty() {
                        ligne = ligne.push(
                            palette
                                .label(format!("Source : {}", source.trim()))
                                .size(theme::jetons::CHAPEAU)
                                .color(palette.text_muted),
                        );
                    }
                    content = content.push(ligne);
                }
            }
            if state.plugins.bible.recherche_active {
                content = content.push(
                    text_input("Chercher une référence", &state.plugins.bible.recherche)
                        .id(id_recherche_biblique())
                        .on_input(Message::BibleFiltrer)
                        .padding([4, 6]),
                );
            }
            content = content.push(Space::new().height(6));
            content = content.push(crate::ui::statistiques::view(state));
        }
        sections.push(("bible", content.into()));
    }

    if state
        .reglages
        .fonctionnalites
        .actif(crate::base::valeurs::CLE_BIBLIOGRAPHIE)
    {
        let mut content = column![].spacing(2);
        // ---- La bibliographie ----

        // Le titre replie la liste, et le filtre la cherche : une thèse a
        // des centaines de notices, et une liste qui ne se cherche pas est un
        // mur.
        content = content.push(section_header(
            "bibliographie",
            "Bibliographie",
            state.plugins.bibliographie.repliees,
            Message::ReferencesReplier,
            survole(state, "bibliographie"),
            state.panneau_glisse.is_some(),
            palette,
        ));

        // Repliée, la section ne garde que son titre : les gestes, le lien
        // Zotero, la recherche et la liste appartiennent au corps. Un repli
        // qui laisse des boutons est un demi-repli.
        if !state.plugins.bibliographie.repliees {
            // Les gestes de la bibliographie, **en icônes** (bug-report
            // 2026-11-03) : création, import, recherche. Le lien Zotero a sa
            // propre ligne, nommée, pour être visible sans survol.
            let mut gestes = row![].spacing(2).align_y(Alignment::Center);
            if state.project.bibliography.is_none() {
                gestes = gestes.push(tooltip(
                    button(theme::icon(
                        lucide_icons::iced::icon_file_plus::<Theme>(),
                        13.0,
                        palette.text,
                    ))
                    .on_press(Message::BibliographieCreer)
                    .padding([4, 6])
                    .style(move |t, status| entry_style(t, status, palette, false)),
                    palette
                        .label("Créer la bibliographie locale")
                        .size(theme::jetons::DETAIL),
                    tooltip::Position::Bottom,
                ));
            }
            gestes = gestes.push(tooltip(
                button(theme::icon(
                    lucide_icons::iced::icon_upload::<Theme>(),
                    13.0,
                    palette.text,
                ))
                .on_press(Message::BibliographieImporter)
                .padding([4, 6])
                .style(move |t, status| entry_style(t, status, palette, false)),
                palette
                    .label("Importer un fichier .bib…")
                    .size(theme::jetons::DETAIL),
                tooltip::Position::Bottom,
            ));
            gestes = gestes.push(tooltip(
                button(theme::icon(
                    lucide_icons::iced::icon_search::<Theme>(),
                    13.0,
                    palette.text,
                ))
                .on_press(Message::ReferencesRechercheBascule)
                .padding([4, 6])
                .style(move |t, status| entry_style(t, status, palette, false)),
                palette
                    .label("Chercher une référence")
                    .size(theme::jetons::DETAIL),
                tooltip::Position::Bottom,
            ));
            content = content.push(gestes);
            if state.zotero.source == crate::zotero::Source::Locale {
                // Le lien ne se cache plus derrière une icône : « ajouter une
                // collection » doit se voir, même quand la bibliographie locale
                // est déjà ouverte.
                content = content.push(Space::new().height(6));
                content = content.push(
                    button(
                        row![
                            theme::icon(
                                lucide_icons::iced::icon_link::<Theme>(),
                                11.0,
                                palette.text_muted,
                            ),
                            palette
                                .label("Lier une collection Zotero…")
                                .size(theme::jetons::CORPS),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                    )
                    .on_press(Message::ZoteroLierOuvrir)
                    .padding([4, 8])
                    .width(Fill)
                    .style(move |t, status| entry_style(t, status, palette, false)),
                );
            }

            // La dernière notice supprimée se ravise d'un geste : sa copie est à
            // la corbeille, et c'est elle qu'on remet.
            if let Some(copie) = state.derniere_notice_supprimee.clone() {
                content = content.push(
                    button(
                        palette
                            .label("Restaurer la dernière notice supprimée")
                            .size(theme::jetons::DETAIL),
                    )
                    .on_press(Message::ReferenceRestaurer(copie))
                    .padding([5, 10])
                    .width(Fill),
                );
            }

            // La recherche ne se montre que sur son icône (bug-report 2026-11-03).
            if !state.plugins.bibliographie.repliees
                && (state.plugins.bibliographie.recherche_visible
                    || !state.plugins.bibliographie.filtre.is_empty())
            {
                content = content.push(
                    text_input(
                        "chercher une référence",
                        &state.plugins.bibliographie.filtre,
                    )
                    .on_input(Message::ReferencesFiltrer)
                    .padding(5)
                    .size(theme::jetons::DETAIL)
                    .width(Fill),
                );
            }

            let missing = project.bibliography.is_none();

            content = content.push(info_row(
                theme::icon(
                    lucide_icons::iced::icon_book::<Theme>(),
                    14.0,
                    palette.text_muted,
                ),
                "Entrées bibliographiques".to_string(),
                if missing {
                    "absent".to_string()
                } else {
                    format!("{} entrée(s)", project.bibliography_entries)
                },
                missing,
                palette,
            ));

            // Un projet lié vit de sa collection : on le voit, et on peut s'en
            // dédire ou en choisir une autre. Les deux gestes sont sur leur propre
            // rangée pour rester lisibles dans un panneau étroit.
            if let Some(lien) = state.project.zotero.as_ref() {
                content = content.push(Space::new().height(6));
                content = content.push(
                    column![
                        row![
                            theme::icon(
                                lucide_icons::iced::icon_book::<Theme>(),
                                11.0,
                                palette.success,
                            ),
                            palette
                                .label(format!("Zotero · {}", lien.nom))
                                .size(theme::jetons::CORPS),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                        row![
                            button(
                                palette
                                    .label("Synchroniser")
                                    .size(theme::jetons::DETAIL)
                                    .color(palette.text_muted)
                            )
                            .on_press(Message::ZoteroSynchroniser)
                            .padding([4, 8]),
                            button(
                                palette
                                    .label("Changer…")
                                    .size(theme::jetons::DETAIL)
                                    .color(palette.text_muted)
                            )
                            .on_press(Message::ZoteroLierOuvrir)
                            .padding([4, 8]),
                            button(
                                palette
                                    .label("Délier")
                                    .size(theme::jetons::DETAIL)
                                    .color(palette.text_muted)
                            )
                            .on_press(Message::ZoteroDelier)
                            .padding([4, 8]),
                        ]
                        .spacing(4)
                        .align_y(Alignment::Center),
                    ]
                    .spacing(4),
                );
            }
            // Le lien Zotero s'est joint à la rangée de gestes (bug-report
            // 2026-11-03) — l'icône, comme les autres.

            // Une notice s'ajoute quand la bibliothèque est la sienne : seule une
            // bibliothèque locale s'écrit.
            let locale = state.zotero.source == crate::zotero::Source::Locale;

            if locale && !missing {
                content = content.push(Space::new().height(6));

                let mut gestes_locaux = row![
                    button(
                        row![
                            theme::icon(
                                lucide_icons::iced::icon_plus::<Theme>(),
                                11.0,
                                palette.text_muted,
                            ),
                            palette
                                .label("Nouvelle référence")
                                .size(theme::jetons::CORPS),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                    )
                    .on_press(Message::EditionReferenceNouveau)
                    .padding([4, 8])
                    .width(Fill)
                    .style(move |t, status| entry_style(t, status, palette, false))
                ]
                .spacing(4)
                .align_y(Alignment::Center);

                // Le geste destructeur est nommé, pas caché dans une icône : la
                // confirmation et la copie de la corbeille restent la sécurité.
                if !state.bibliography.is_empty() {
                    gestes_locaux = gestes_locaux.push(
                        button(
                            row![
                                theme::icon(
                                    lucide_icons::iced::icon_list_x::<Theme>(),
                                    11.0,
                                    palette.danger,
                                ),
                                palette
                                    .label("Tout supprimer")
                                    .size(theme::jetons::CORPS)
                                    .color(palette.danger),
                            ]
                            .spacing(6)
                            .align_y(Alignment::Center),
                        )
                        .on_press(Message::ReferencesSupprimerTout)
                        .padding([4, 8])
                        .style(move |t, status| entry_style(t, status, palette, false)),
                    );
                }

                content = content.push(gestes_locaux);
            }

            // Les clés citables, quand la bibliographie en contient : un clic insère
            // `@clé` au curseur. Le filtre cherche l'auteur, le titre ou la clé.
            let filtre = state.plugins.bibliographie.filtre.trim().to_lowercase();

            let visibles = state.bibliography.iter().filter(|entry| {
                filtre.is_empty()
                    || entry.key.to_lowercase().contains(&filtre)
                    || entry.titre.to_lowercase().contains(&filtre)
                    || entry
                        .annee
                        .as_deref()
                        .map(|a| a.to_lowercase().contains(&filtre))
                        .unwrap_or(false)
                    || entry.auteurs.iter().any(|(nom, prenom)| {
                        format!("{nom} {prenom}").to_lowercase().contains(&filtre)
                    })
            });

            // La recherche trouve ses résultats même la section repliée
            // (bug-report-10, 2.2).
            if !state.plugins.bibliographie.repliees || !filtre.is_empty() {
                for (rang, entry) in visibles.enumerate() {
                    if rang > 0 {
                        content = content.push(separation(palette));
                    }

                    let survolee =
                        state.plugins.bibliographie.survol.as_deref() == Some(entry.key.as_str());
                    content = content.push(citation_row(entry, palette, survolee));
                }
            }
        }

        sections.push(("bibliographie", content.into()));
    }

    if state
        .reglages
        .fonctionnalites
        .actif(crate::base::valeurs::CLE_GLOSSAIRE)
    {
        let mut content = column![].spacing(2);
        // ---- Le glossaire ----

        // Le titre replie la liste, et le filtre la cherche.
        content = content.push(section_header(
            "glossaire",
            "Glossaire",
            state.plugins.glossaire.replie,
            Message::GlossaireReplier,
            survole(state, "glossaire"),
            state.panneau_glisse.is_some(),
            palette,
        ));

        // Même règle : replié, le module ne garde que son titre.
        if !state.plugins.glossaire.replie {
            // Les gestes : un terme s'ajoute, la liste se cherche — en icônes,
            // comme la bibliographie.
            let mut gestes = row![].spacing(2).align_y(Alignment::Center);
            gestes = gestes.push(tooltip(
                button(theme::icon(
                    lucide_icons::iced::icon_plus::<Theme>(),
                    13.0,
                    palette.text,
                ))
                .on_press(Message::GlossaireCreer)
                .padding([4, 6])
                .style(move |t, status| entry_style(t, status, palette, false)),
                palette.label("Nouveau terme").size(theme::jetons::DETAIL),
                tooltip::Position::Bottom,
            ));
            gestes = gestes.push(tooltip(
                button(theme::icon(
                    lucide_icons::iced::icon_search::<Theme>(),
                    13.0,
                    palette.text,
                ))
                .on_press(Message::GlossaireRechercheBascule)
                .padding([4, 6])
                .style(move |t, status| entry_style(t, status, palette, false)),
                palette
                    .label("Chercher un terme")
                    .size(theme::jetons::DETAIL),
                tooltip::Position::Bottom,
            ));
            content = content.push(gestes);

            // La recherche ne se montre que sur son icône (bug-report 2026-11-03).
            if !state.plugins.glossaire.replie
                && (state.plugins.glossaire.recherche_visible
                    || !state.plugins.glossaire.filtre.is_empty())
            {
                content = content.push(
                    text_input("chercher un terme", &state.plugins.glossaire.filtre)
                        .on_input(Message::GlossaireFiltrer)
                        .padding(5)
                        .size(theme::jetons::DETAIL)
                        .width(Fill),
                );
            }

            // L'état : combien de termes — et le vide dit quoi faire.
            content = content.push(info_row(
                theme::icon(
                    lucide_icons::iced::icon_book::<Theme>(),
                    14.0,
                    palette.text_muted,
                ),
                "Termes du glossaire".to_string(),
                if state.plugins.glossaire.entrees.is_empty() {
                    "aucun".to_string()
                } else {
                    format!("{} terme(s)", state.plugins.glossaire.entrees.len())
                },
                state.plugins.glossaire.entrees.is_empty(),
                palette,
            ));

            if state.plugins.glossaire.entrees.is_empty() {
                content = content.push(
                    palette
                        .label(
                            "Le glossaire se gère ici : un terme porte sa clé, ses formes et sa \
                     définition. Un clic sur un terme de la liste l'insère au curseur.",
                        )
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                );
            }

            // Les termes citables : un clic insère `{{g clé}}` (ou `#gls("clé")`,
            // selon le dialecte du tampon). Le filtre cherche la clé, les formes
            // ou la définition.
            let filtre = state.plugins.glossaire.filtre.trim().to_lowercase();

            let visibles = state.plugins.glossaire.entrees.iter().filter(|entree| {
                filtre.is_empty()
                    || entree.key.to_lowercase().contains(&filtre)
                    || entree
                        .short
                        .as_deref()
                        .map(|forme| forme.to_lowercase().contains(&filtre))
                        .unwrap_or(false)
                    || entree
                        .long
                        .as_deref()
                        .map(|forme| forme.to_lowercase().contains(&filtre))
                        .unwrap_or(false)
                    || entree
                        .description
                        .as_deref()
                        .map(|forme| forme.to_lowercase().contains(&filtre))
                        .unwrap_or(false)
            });

            if !state.plugins.glossaire.replie {
                for (rang, entree) in visibles.enumerate() {
                    if rang > 0 {
                        content = content.push(separation(palette));
                    }

                    let survolee =
                        state.plugins.glossaire.survol.as_deref() == Some(entree.key.as_str());
                    content = content.push(glossaire_row(entree, palette, survolee));
                }
            }
        }

        sections.push(("glossaire", content.into()));
    }

    // ---- Les personnes citées ----
    //
    // Le registre vit dans un fichier du projet ; le panneau en montre le
    // compte et ouvre la fenêtre qui le gère. Aucun nom n'est reconnu dans
    // la prose : la mention reste explicite.
    if state
        .reglages
        .fonctionnalites
        .actif(crate::base::valeurs::CLE_PERSONNES)
    {
        let mut content = column![].spacing(2);
        content = content.push(zone_de_module(
            "personnes",
            row![
                // Le titre replie la section, comme les autres modules.
                button(
                    row![
                        theme::icon(
                            if state.personnes_section_replie {
                                lucide_icons::iced::icon_chevron_right::<Theme>()
                            } else {
                                lucide_icons::iced::icon_chevron_down::<Theme>()
                            },
                            12.0,
                            palette.text_muted,
                        ),
                        palette
                            .label("Personnes citées")
                            .size(theme::jetons::SAILLANT),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .on_press(Message::PersonnesSectionReplier)
                .padding([2, 0])
                .style(move |t, status| entry_style(t, status, palette, false)),
                Space::new().width(Length::Fill),
                button(
                    palette
                        .label(format!("{}", state.plugins.personnes.entrees.len()))
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted)
                )
                .on_press(Message::PersonnesFenetreOuvrir)
                .padding([2, 5])
                .style(move |t, status| entry_style(t, status, palette, false)),
                poignee("personnes", palette),
            ]
            .spacing(4)
            .align_y(Alignment::Center)
            .into(),
            survole(state, "personnes"),
            state.panneau_glisse.is_some(),
            palette,
        ));

        // Repliée, la section ne garde que son titre.
        if !state.personnes_section_replie {
            content = content.push(
                palette
                    .label("Registre et index nominum")
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            );
            content = content.push(
                row![
                    button(
                        palette
                            .label("Insérer une personne")
                            .size(theme::jetons::DETAIL),
                    )
                    .on_press(Message::PersonnePanneauOuvrir)
                    .padding([4, 8])
                    .style(move |t, status| entry_style(t, status, palette, false)),
                    button(palette.label("Registre").size(theme::jetons::DETAIL),)
                        .on_press(Message::PersonnesFenetreOuvrir)
                        .padding([4, 8])
                        .style(move |t, status| entry_style(t, status, palette, false)),
                ]
                .spacing(6),
            );
        }

        sections.push(("personnes", content.into()));
    }

    // ---- Les projets ----
    {
        let mut content = column![].spacing(2);

        content = content.push(section_header(
            "projets",
            "Projets",
            state.projets_section_replie,
            Message::ProjetsSectionReplier,
            survole(state, "projets"),
            state.panneau_glisse.is_some(),
            palette,
        ));

        if !state.projets_section_replie {
            // La liste des projets : l'étagère se choisit **au menu** (pas une
            // bascule), et la recherche ne se montre que sur son icône
            // (bug-report 2026-11-03).
            let etageres = &state.etageres;
            let mut choix_etages = vec!["Mon étagère".to_string(), "Tous".to_string()];
            let mut noms: Vec<String> = state.etageres_ordre.clone();
            noms.extend(
                etageres
                    .values()
                    .filter(|etagere| !etagere.trim().is_empty())
                    .cloned(),
            );
            let mut vus = std::collections::HashSet::new();
            noms.retain(|nom| !nom.trim().is_empty() && vus.insert(nom.trim().to_string()));
            choix_etages.extend(noms);

            content = content.push(
                row![
                    button(theme::icon(
                        lucide_icons::iced::icon_search::<Theme>(),
                        13.0,
                        palette.text,
                    ))
                    .on_press(Message::ProjetsRechercheBascule)
                    .padding([4, 6])
                    .style(move |t, status| entry_style(t, status, palette, false)),
                    // La bibliothèque, vue étagères — l’accès depuis la
                    // section Projets (bug-report-10, 2.3).
                    tooltip(
                        button(theme::icon(
                            lucide_icons::iced::icon_library::<Theme>(),
                            13.0,
                            if state.projets_vue {
                                palette.accent
                            } else {
                                palette.text
                            },
                        ))
                        .on_press(Message::ProjetsVue)
                        .padding([4, 6])
                        .style(move |t, status| {
                            entry_style(t, status, palette, state.projets_vue)
                        }),
                        container(palette.label("La bibliothèque, vue étagères").size(12))
                            .padding([4, 8]),
                        tooltip::Position::Bottom,
                    ),
                    pick_list(
                        choix_etages,
                        Some(state.projets_etage.clone()),
                        Message::ProjetsEtageChoisie
                    )
                    .text_size(theme::jetons::DETAIL)
                    .padding([3, 6])
                    .width(Fill),
                ]
                .spacing(6),
            );
            if state.projets_recherche_visible || !state.projets_recherche.is_empty() {
                content = content.push(
                    text_input("chercher un projet…", &state.projets_recherche)
                        .on_input(Message::ProjetsRecherche)
                        .padding([3, 8])
                        .size(theme::jetons::DETAIL)
                        .width(Fill),
                );
            }

            let visibles = projets_visibles(
                &state.projects,
                project,
                etageres,
                &state.projets_etage,
                &state.projets_recherche,
            );

            // Le projet courant en tête : la liste sert à en changer, pas à se repérer.
            for (rang, other) in visibles.iter().enumerate() {
                if rang > 0 {
                    content = content.push(separation(palette));
                }

                let is_current = other.dir == project.dir;
                let survole = state.survol_projet.as_deref() == Some(other.dir.as_path());

                let mut ligne = row![
                    button(
                        row![palette.label(other.name.clone()).size(theme::jetons::CORPS)]
                            .align_y(Alignment::Center)
                            .height(Length::Fill),
                    )
                    .on_press(Message::OpenProject(other.dir.clone()))
                    .width(Fill)
                    .height(Length::Fixed(ENTRY_HEIGHT))
                    .padding([4, 8])
                    .style(move |t, status| entry_style(t, status, palette, is_current)),
                ]
                .spacing(2);

                if survole {
                    ligne = ligne.push(
                        button(theme::icon(
                            lucide_icons::iced::icon_pencil::<Theme>(),
                            12.0,
                            palette.text_muted,
                        ))
                        .on_press(Message::ProjetRenommer(other.dir.clone()))
                        .padding([4, 6])
                        .style(move |t, status| entry_style(t, status, palette, false)),
                    );
                    ligne = ligne.push(
                        button(theme::icon(
                            lucide_icons::iced::icon_trash_2::<Theme>(),
                            12.0,
                            palette.text_muted,
                        ))
                        .on_press(Message::ProjetSupprimer(other.dir.clone()))
                        .padding([4, 6])
                        .style(move |t, status| delete_style(t, status, palette)),
                    );
                }

                let dir_clone = other.dir.clone();
                content = content.push(
                    iced::widget::mouse_area(ligne)
                        .on_enter(Message::SurvolProjet(Some(dir_clone.clone())))
                        .on_exit(Message::SurvolProjet(None)),
                );
            }

            // Un seul bouton : la création ouvre sa fenêtre, plutôt que de tenir
            // champs et boutons en permanence dans le panneau.
            content = content.push(
                button(
                    row![
                        theme::icon(
                            lucide_icons::iced::icon_plus::<Theme>(),
                            13.0,
                            palette.text_muted
                        ),
                        palette.label("Nouveau projet").size(theme::jetons::CORPS),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center)
                    .height(Length::Fill),
                )
                .on_press(Message::ProjetCreer)
                .width(Fill)
                .height(Length::Fixed(ENTRY_HEIGHT))
                .padding([4, 8])
                .style(move |t, status| entry_style(t, status, palette, false)),
            );
        }

        sections.push(("projets", content.into()));
    }

    // Les modules se composent dans l'ordre retenu, et seulement ceux qui ont
    // quelque chose à montrer. La référence cliquée reste collée à la
    // statistique biblique : c'est un détail de ce module, pas un module.
    let mut ordre_modules: Vec<(&'static str, Element<'_, Message>)> = Vec::new();

    for identifiant in crate::app::state::ordre_du_panneau(&state.panneau_ordre) {
        if let Some(position) = sections.iter().position(|(id, _)| *id == identifiant) {
            ordre_modules.push((identifiant, sections.remove(position).1));
        }

        if identifiant == "bible"
            && let Some(position) = sections.iter().position(|(id, _)| *id == "reference")
        {
            ordre_modules.push(("reference", sections.remove(position).1));
        }
    }

    for (posees, (identifiant, module)) in ordre_modules.into_iter().enumerate() {
        if posees > 0 {
            content = content.push(separation(palette));
            content = content.push(Space::new().height(12));
        }

        // La barre d'insertion : un trait d'accent juste au-dessus du module
        // survolé, là où le module saisi va se poser.
        if state
            .panneau_glisse
            .is_some_and(|saisi| saisi != identifiant)
            && state.panneau_survol == Some(identifiant)
        {
            content = content.push(barre_d_insertion(palette));
        }

        content = content.push(module);
    }

    let sortie: Element<'_, Message> = container(scrollable(content).width(Fill).height(Fill))
        .width(Length::Fill)
        .height(Fill)
        .style(move |_| container::Style {
            background: Some(palette.surface.into()),
            ..Default::default()
        })
        .into();
    sortie
}

/// Une commande de statistiques réduite à une icône : recherche ou tri.
fn stat_icon<'a>(
    glyph: iced::widget::Text<'a, Theme>,
    tooltip_text: &'static str,
    message: Message,
    palette: Palette,
    active: bool,
) -> Element<'a, Message> {
    tooltip(
        button(theme::icon(
            glyph,
            13.0,
            if active {
                palette.accent
            } else {
                palette.text_muted
            },
        ))
        .on_press(message)
        .width(Length::Fixed(24.0))
        .height(Length::Fixed(24.0))
        .padding([3, 3])
        .style(move |_, status| button::Style {
            background: match status {
                button::Status::Hovered | button::Status::Pressed => {
                    Some(palette.surface_hover.into())
                }
                _ => None,
            },
            border: iced::Border {
                radius: 5.0.into(),
                ..Default::default()
            },
            ..Default::default()
        }),
        container(
            palette
                .label(tooltip_text)
                .size(theme::jetons::DETAIL)
                .color(palette.text),
        )
        .padding([4, 8])
        .style(move |_| tooltip_style(palette)),
        tooltip::Position::Bottom,
    )
    .gap(6)
    .into()
}

/// La référence cliquée : ses citations séparées, leur livre, leur chapitre,
/// l'édition de l'une d'elles et la traduction de l'extrait.
fn reference_cliquee_section<'a>(
    state: &'a State,
    cliquee: &'a crate::plugins::bible::ReferenceCliquee,
    palette: Palette,
) -> Element<'a, Message> {
    let mut liste = column![].spacing(2);
    for (index, element) in cliquee.elements.iter().enumerate() {
        match element {
            crate::plugins::bible::ElementCitation::Reference(reference) => {
                let livre = crate::langage::references::nom_du_livre_dans(
                    &reference.livre,
                    crate::langage::references::FormeLivre::FrancaiseLongue,
                    reference.traduction,
                );
                let nombres = crate::langage::references::afficher_nombres(
                    reference,
                    &state.reglages.references,
                );
                let mention = crate::langage::references::mention_traduction(reference);
                let extrait = crate::plugins::bible::extrait(
                    std::slice::from_ref(reference),
                    state.plugins.bible.traduction,
                );
                let mut entete = row![
                    palette.label(livre).size(theme::jetons::CORPS),
                    palette
                        .label(nombres)
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                ]
                .spacing(4)
                .align_y(Alignment::Center);
                if !mention.is_empty() {
                    entete = entete.push(
                        palette
                            .label(mention)
                            .size(theme::jetons::DETAIL)
                            .color(palette.text_muted),
                    );
                }
                entete = entete
                    .push(Space::new().width(Length::Fill))
                    .push(icon_action(
                        lucide_icons::iced::icon_pencil::<Theme>(),
                        "Modifier cette référence",
                        Message::BibleReferenceModifier(index),
                        palette,
                    ));
                liste = liste.push(
                    column![
                        entete.width(Length::Fill),
                        palette
                            .label(extrait)
                            .size(theme::jetons::DETAIL)
                            .color(palette.text_muted),
                    ]
                    .spacing(4),
                );
            }
            crate::plugins::bible::ElementCitation::Texte(texte) => {
                liste = liste.push(
                    palette
                        .label(format!("\"{texte}\""))
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted),
                );
            }
        }
    }

    let traductions = crate::plugins::bible::Traduction::toutes();
    let libelles: Vec<String> = traductions
        .iter()
        .map(crate::plugins::bible::Traduction::libelle)
        .collect();
    let traduction_courante = state.plugins.bible.traduction.libelle();
    let corps = column![
        palette.label("La référence cliquée").size(13),
        liste,
        pick_list(libelles, Some(traduction_courante), move |choix: String| {
            let traduction = traductions
                .iter()
                .copied()
                .find(|traduction| traduction.libelle() == choix)
                .unwrap_or_default();
            Message::BibleTraduction(traduction)
        })
        .width(Length::Fill),
    ]
    .spacing(6);
    corps.into()
}

/// Une action discrète, réduite à une icône.
fn icon_action<'a>(
    glyph: iced::widget::Text<'a, Theme>,
    tooltip_text: &'static str,
    message: Message,
    palette: Palette,
) -> Element<'a, Message> {
    tooltip(
        button(theme::icon(glyph, 13.0, palette.text_muted))
            .on_press(message)
            .width(Length::Fixed(24.0))
            .height(Length::Fixed(ENTRY_HEIGHT))
            .padding([4, 4])
            .style(move |t, status| delete_style(t, status, palette)),
        container(
            palette
                .label(tooltip_text)
                .size(theme::jetons::DETAIL)
                .color(palette.text),
        )
        .padding([4, 8])
        .style(move |_| tooltip_style(palette)),
        tooltip::Position::Right,
    )
    .gap(6)
    .into()
}

/// Une ligne d'information : une icône, un nom, un détail à droite.
fn info_row<'a>(
    glyph: iced::widget::Text<'a, Theme>,
    name: String,
    detail: String,
    missing: bool,
    palette: Palette,
) -> Element<'a, Message> {
    let color = if missing {
        palette.warning
    } else {
        palette.text
    };

    row![
        container(glyph).padding([0, 4]).center_y(ENTRY_HEIGHT),
        palette
            .label(name)
            .size(theme::jetons::SAILLANT)
            .color(color),
        Space::new().width(Length::Fill),
        palette
            .label(detail)
            .size(theme::jetons::DETAIL)
            .color(if missing {
                palette.warning
            } else {
                palette.text_muted
            }),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .height(Length::Fixed(ENTRY_HEIGHT))
    .into()
}

/// Un terme du glossaire : un clic insère sa référence au curseur,
/// l'icône l'ouvre pour le corriger.
fn glossaire_row<'a>(
    entree: &'a crate::plugins::glossaire::EntreeGlossaire,
    palette: Palette,
    survolee: bool,
) -> Element<'a, Message> {
    let info = format!("{{g {}}} · glossaire", entree.key);

    let forme_courte = entree
        .short
        .as_deref()
        .map(str::trim)
        .filter(|forme| !forme.is_empty());
    let forme_longue = entree
        .long
        .as_deref()
        .map(str::trim)
        .filter(|forme| !forme.is_empty());

    // Deux registres : la forme courte (ou la clé) d'abord, la forme
    // longue ensuite en retrait — l'œil suit.
    let tete = forme_courte.unwrap_or(&entree.key);

    let mut registres = column![palette.label(tete).size(theme::jetons::CORPS)].spacing(1);

    if forme_courte.is_some()
        && let Some(longue) = forme_longue
    {
        registres = registres.push(
            palette
                .label(tronquer(longue, 48))
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    } else if forme_courte.is_some()
        && let Some(description) = entree
            .description
            .as_deref()
            .map(str::trim)
            .filter(|texte| !texte.is_empty())
    {
        registres = registres.push(
            palette
                .label(tronquer(description, 48))
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    }

    // Les gestes — éditer, supprimer — ne paraissent qu'au survol : une
    // liste de termes est un texte à lire, pas une barre d'outils.
    let mut ligne = row![
        button(registres)
            .on_press(Message::GlossaireInserer(entree.key.clone()))
            .width(Fill)
            .padding([7, 8])
            .style(move |t, status| entry_style(t, status, palette, false)),
    ]
    .spacing(2)
    .align_y(Alignment::Center);

    if survolee {
        ligne = ligne.push(
            button(theme::icon(
                lucide_icons::iced::icon_pencil::<Theme>(),
                12.0,
                palette.text_muted,
            ))
            .on_press(Message::GlossaireModifier(entree.key.clone()))
            .padding(6)
            .style(move |t, status| entry_style(t, status, palette, false)),
        );

        ligne = ligne.push(
            button(theme::icon(
                lucide_icons::iced::icon_trash_2::<Theme>(),
                12.0,
                palette.danger,
            ))
            .on_press(Message::GlossaireSupprimer(entree.key.clone()))
            .padding(6)
            .style(move |t, status| entry_style(t, status, palette, false)),
        );
    }

    let ligne = mouse_area(ligne)
        .on_enter(Message::SurvolGlossaire(Some(entree.key.clone())))
        .on_exit(Message::SurvolGlossaire(None));

    tooltip(
        ligne,
        palette.label(info).size(theme::jetons::DETAIL),
        tooltip::Position::Right,
    )
    .gap(6)
    .into()
}

/// Une référence citable : un clic insère `@clé`, l'icône l'ouvre pour la
/// modifier — dans une bibliothèque locale seulement.
fn citation_row<'a>(
    entry: &'a BibliographyEntry,
    palette: Palette,
    survolee: bool,
) -> Element<'a, Message> {
    // Deux registres plutôt qu'une ligne coupée : l'auteur au premier,
    // l'ouvrage au second en retrait — l'œil suit, au lieu de deviner ce
    // que les trois points ont emporté. La clé reste dans l'infobulle,
    // avec son type — une machine, pas un nom.
    let info = format!("@{} · {}", entry.key, entry.kind);

    let auteurs = entry
        .auteurs
        .iter()
        .map(|(nom, prenom)| {
            if prenom.trim().is_empty() {
                nom.clone()
            } else {
                format!("{nom}, {prenom}")
            }
        })
        .collect::<Vec<_>>()
        .join(" ; ");

    let tete = if auteurs.trim().is_empty() {
        entry.key.clone()
    } else {
        auteurs
    };

    let mut registres = column![palette.label(tete).size(theme::jetons::CORPS)].spacing(1);

    // Le titre paraît toujours : le repli est celui de la section
    // entière, pas celui de chaque entrée (bug-report-10).
    if !entry.titre.trim().is_empty() {
        let titre = if let Some(annee) = entry.annee.as_deref().filter(|a| !a.trim().is_empty()) {
            format!("{} ({})", tronquer(&entry.titre, 48), annee.trim())
        } else {
            tronquer(&entry.titre, 48)
        };
        registres = registres.push(
            palette
                .label(titre)
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    }

    // Les gestes ne paraissent qu'au survol, mais leur place est réservée
    // même au repos : sans cette largeur fixe, la rangée se réordonnerait
    // sous le pointeur et le survol serait perdu avant le clic. Deux cases
    // de 24 px, la largeur exacte des boutons d'action.
    let actions: Element<'a, Message> = if survolee {
        row![
            button(theme::icon(
                lucide_icons::iced::icon_pencil::<Theme>(),
                12.0,
                palette.text,
            ))
            .on_press(Message::ModifierReference(entry.key.clone()))
            .padding(6)
            .style(move |t, status| entry_style(t, status, palette, false)),
            button(theme::icon(
                lucide_icons::iced::icon_trash_2::<Theme>(),
                12.0,
                palette.danger,
            ))
            .on_press(Message::ReferenceSupprimer(entry.key.clone()))
            .padding(6)
            .style(move |t, status| entry_style(t, status, palette, false)),
        ]
        .spacing(2)
        .into()
    } else {
        row![
            Space::new().width(24.0).height(ENTRY_HEIGHT),
            Space::new().width(24.0).height(ENTRY_HEIGHT),
        ]
        .spacing(2)
        .into()
    };

    let ligne = row![
        button(registres)
            .on_press(Message::InsertCitation(entry.key.clone()))
            .width(Fill)
            .padding([7, 8])
            .style(move |t, status| entry_style(t, status, palette, false)),
        actions,
    ]
    .spacing(2)
    .align_y(Alignment::Center);

    let ligne = mouse_area(ligne)
        .on_enter(Message::SurvolReference(Some(entry.key.clone())))
        .on_exit(Message::SurvolReference(None));

    tooltip(
        ligne,
        palette.label(info).size(theme::jetons::DETAIL),
        tooltip::Position::Right,
    )
    .gap(6)
    .into()
}

/// Raccourcit un libellé trop long : « … » marque la coupure.
fn tronquer(texte: &str, largeur: usize) -> String {
    if texte.chars().count() <= largeur {
        return texte.to_string();
    }

    let coupe: String = texte.chars().take(largeur.saturating_sub(1)).collect();

    format!("{coupe}…")
}

/// Le titre d'une section, avec son chevron et son geste de repli.
///
/// Sommaire, Bibliographie, Glossaire et Projets partagent
/// exactement la même typographie, le même espacement et le même indicateur
/// d'état : c'est ce qui fait du panneau un ensemble, pas cinq interfaces.
fn section_header<'a>(
    identifiant: &'static str,
    title: &'a str,
    replie: bool,
    action: Message,
    en_survol: bool,
    en_glisse: bool,
    palette: Palette,
) -> Element<'a, Message> {
    let entete = button(
        row![
            theme::icon(
                if replie {
                    lucide_icons::iced::icon_chevron_right::<Theme>()
                } else {
                    lucide_icons::iced::icon_chevron_down::<Theme>()
                },
                12.0,
                palette.text_muted,
            ),
            palette.label(title).size(theme::jetons::SAILLANT),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .on_press(action)
    .padding([2, 4])
    .width(Length::Fill)
    .style(move |t, status| entry_style(t, status, palette, false));

    // La poignée est **hors** du bouton : presser le titre replie, presser la
    // poignée saisit. Un `mouse_area` qui saisirait le titre avalerait le
    // clic, et la section ne se replierait plus.
    let ligne = row![entete.width(Length::Fill), poignee(identifiant, palette),]
        .spacing(4)
        .align_y(Alignment::Center);

    zone_de_module(identifiant, ligne.into(), en_survol, en_glisse, palette)
}

/// La poignée d'un module : on la presse, on glisse, on pose.
fn poignee<'a>(identifiant: &'static str, palette: Palette) -> Element<'a, Message> {
    mouse_area(theme::icon(
        lucide_icons::iced::icon_grip_vertical::<Theme>(),
        12.0,
        palette.text_muted,
    ))
    .on_press(Message::PanneauSaisir(identifiant))
    .interaction(iced::mouse::Interaction::Grab)
    .into()
}

/// La zone d'un module : on la saisit, on la survole, on la pose.
///
/// Presser le titre arme un déplacement ; relâcher sur un autre titre échange
/// leurs places. Un clic sans mouvement garde son sens : replier.
fn zone_de_module<'a>(
    identifiant: &'static str,
    entete: Element<'a, Message>,
    en_survol: bool,
    en_glisse: bool,
    palette: Palette,
) -> Element<'a, Message> {
    let boite =
        container(entete)
            .width(Length::Fill)
            .style(move |_| iced::widget::container::Style {
                background: en_survol.then(|| palette.surface_hover.into()),
                ..Default::default()
            });

    // Les écouteurs ne servent que pendant un déplacement. Les poser toujours
    // ferait publier un message au moindre survol — et, pire, armerait un
    // déplacement à chaque clic sur un titre : la pose suivante déplacerait le
    // module, et l'ordre s'écrirait sur le disque à chaque relâchement.
    if !en_glisse {
        return boite.into();
    }

    mouse_area(boite)
        .on_enter(Message::PanneauSurvol(identifiant))
        .on_release(Message::PanneauPoser)
        .into()
}

/// Ce module est-il survolé pendant un déplacement ?
fn survole(state: &State, identifiant: &'static str) -> bool {
    state.panneau_glisse.is_some() && state.panneau_survol == Some(identifiant)
}

/// Nombre de mots, groupé par milliers pour rester lisible.
fn format_count(words: usize) -> String {
    let digits = words.to_string();

    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);

    for (count, character) in digits.chars().rev().enumerate() {
        if count > 0 && count % 3 == 0 {
            // Une espace fine insécable : le groupe ne doit pas se couper en fin
            // de ligne.
            grouped.push('\u{202f}');
        }

        grouped.push(character);
    }

    grouped.chars().rev().collect()
}

/// Le sommaire du panneau.
///
/// La composition est la meilleure source — elle seule connaît les pages. Mais
/// elle n'existe que si un aperçu a été compilé : le panneau ne doit pas
/// attendre cela pour lister les titres. À défaut, ils viennent du document
/// lui-même, sans page.
pub(crate) fn sommaire_du_panneau(state: &State) -> Sommaire {
    if !state.render.outline.is_empty() {
        // La composition peut nommer des titres venus d'un autre fichier — la
        // page de garde, par exemple. Ils n'ont pas de ligne dans le document
        // ouvert : les garder ferait sauter au mauvais endroit. On ne garde
        // donc que les titres du document, sauf si le filtre ne laisse rien —
        // mieux vaut une liste imparfaite qu'une liste vide.
        //
        // Le nom seul, jamais `same_file` : celui-ci canonise ses chemins, et
        // un appel au système de fichiers par entrée et par message est
        // exactement ce qui fait ramer une vue.
        let ouvert = state
            .editor
            .path
            .as_deref()
            .and_then(std::path::Path::file_name);

        let du_document: Vec<_> = state
            .render
            .outline
            .iter()
            .filter(|entree| {
                match (
                    entree.file.as_deref().and_then(std::path::Path::file_name),
                    ouvert,
                ) {
                    (Some(nom), Some(ouvert)) => nom == ouvert,
                    (None, _) => true,
                    (Some(_), None) => false,
                }
            })
            .cloned()
            .collect();

        let titres = if du_document.is_empty() {
            state.render.outline.clone()
        } else {
            du_document
        };

        return Sommaire {
            titres,
            pagine: true,
        };
    }

    let contenu = state.editor.content();

    Sommaire {
        titres: crate::langage::parse::titres_du_texte(&contenu)
            .into_iter()
            .map(|titre| crate::typst::render::OutlineEntry {
                level: titre.level as usize,
                text: titre.text,
                file: state.editor.path.clone(),
                line: titre.line,
                page: 0,
            })
            .collect(),
        pagine: false,
    }
}

/// Le sommaire du panneau, et ce qu'on sait de ses pages.
pub(crate) struct Sommaire {
    pub titres: Vec<crate::typst::render::OutlineEntry>,
    /// La composition a-t-elle donné les pages ? Sans elle, `page` vaut zéro
    /// par défaut et ne veut rien dire — l'afficher inventerait une page 1.
    pub pagine: bool,
}

/// Le trait d'accent qui montre où le module saisi va se poser.
fn barre_d_insertion(palette: Palette) -> Element<'static, Message> {
    iced::widget::container(iced::widget::Space::new())
        .width(Fill)
        .height(Length::Fixed(2.0))
        .style(move |_| iced::widget::container::Style {
            background: Some(palette.accent.into()),
            ..Default::default()
        })
        .into()
}

/// Un filet entre deux entrées : les listes se lisent ligne à ligne.
///
/// Sans lui, une bibliothèque de notices est un mur de texte ; avec lui,
/// chaque entrée a sa place, et l'œil ne se perd pas entre deux clés.
fn separation(palette: Palette) -> Element<'static, Message> {
    iced::widget::container(iced::widget::Space::new())
        .width(Fill)
        .height(Length::Fixed(1.0))
        .style(move |_| iced::widget::container::Style {
            background: Some(palette.border.into()),
            ..Default::default()
        })
        .into()
}

/// Les projets visibles dans la liste : l'étagère du projet courant par
/// défaut, tous sur demande, et la recherche filtre par nom.
///
/// Fonction pure — c'est la règle du point 18, éprouvée telle quelle.
pub fn projets_visibles<'a>(
    projects: &'a [crate::project::Project],
    projet_courant: &crate::project::Project,
    etageres: &std::collections::BTreeMap<String, String>,
    choix: &str,
    recherche: &str,
) -> Vec<&'a crate::project::Project> {
    let etagere_courante = etageres
        .get(&projet_courant.name)
        .cloned()
        .unwrap_or_default();
    let recherche = recherche.trim().to_lowercase();
    projects
        .iter()
        .filter(|p| {
            let etagere = etageres.get(&p.name).cloned().unwrap_or_default();
            // Le menu d'étagère : « Tous », « Mon étagère », ou une
            // étagère nommée (bug-report 2026-11-03).
            let ok_etage = match choix {
                "Tous" => true,
                "Mon étagère" => etagere == etagere_courante,
                nom => etagere == nom,
            };
            ok_etage && (recherche.is_empty() || p.name.to_lowercase().contains(&recherche))
        })
        .collect()
}

/// La géométrie des barres hiérarchiques — **pure** : un niveau = une
/// colonne de `PAS_HIERARCHIE` pixels, toujours au même x, quoi que fasse la
/// police. Chaque segment est `(x1, y1, x2, y2)` dans le canevas.
///
/// C'est la réponse au bug-report du 2026-11-03 : les lignes étaient
/// « pas alignées et difformes » — dessinées dans la marge des widgets,
/// elles dérivaient. Ici, la position ne dépend que des nombres.
///
/// Les entrées de niveau 1 n'ont pas de branche : leur pastille est dessinée
/// par [`Barres`]. Cette fonction ne décrit donc que les réponses.
fn segments(guides: &[bool], est_dernier: bool, hauteur: f32) -> Vec<(f32, f32, f32, f32)> {
    let mut segments = Vec::new();

    // Les guides des ancêtres : pleins là où la branche continue.
    for (k, guide) in guides.iter().enumerate() {
        if *guide {
            let x = k as f32 * PAS_HIERARCHIE + PAS_HIERARCHIE / 2.0;
            segments.push((x, 0.0, x, hauteur));
        }
    }

    // La coude de l'entrée : le vertical — demi pour la dernière
    // branche — et la barre qui va jusqu'au bord de la colonne, là où
    // commence le texte après l'espacement de la rangée.
    let x = guides.len() as f32 * PAS_HIERARCHIE + PAS_HIERARCHIE / 2.0;
    let fin = if est_dernier { hauteur / 2.0 } else { hauteur };
    segments.push((x, 0.0, x, fin));
    segments.push((
        x,
        hauteur / 2.0,
        x + PAS_HIERARCHIE / 2.0 + 8.0,
        hauteur / 2.0,
    ));
    segments
}

/// Les guides d'une entrée de sommaire, à partir des niveaux (0 = niveau 1).
///
/// Un guide d'ancêtre continue tant que l'entrée suivante reste dans le
/// sous-arbre ; dès qu'on remonte au niveau de l'ancêtre ou au-dessus, il
/// s'arrête. C'est cette règle, et non « toutes les entrées suivantes », qui
/// raccorde les branches entre deux enfants d'un même parent.
fn guides_du_sommaire(niveaux: &[usize], index: usize) -> Vec<bool> {
    let level = niveaux.get(index).copied().unwrap_or(0);

    (0..level)
        .map(|ancetre| {
            niveaux[index + 1..]
                .iter()
                .take_while(|suivant| **suivant > ancetre)
                .next()
                .is_some()
        })
        .collect()
}

/// L'entrée a-t-elle une entrée enfant juste après elle ?
///
/// C'est la seule chose qui doit prolonger son trait vertical jusqu'à la
/// rangée suivante : une feuille suivie d'une sœur n'a personne à rejoindre.
fn a_un_enfant(niveaux: &[usize], index: usize) -> bool {
    let level = niveaux.get(index).copied().unwrap_or(0);

    niveaux
        .get(index + 1)
        .is_some_and(|suivant| *suivant > level)
}

/// La clé d'un titre du sommaire.
///
/// Le niveau, le texte et le rang parmi les homonymes : deux « Mise en
/// situation » restent distinctes, et écrire un paragraphe au-dessus d'un
/// chapitre ne rouvre pas sa branche.
fn cles_du_sommaire(outline: &[crate::typst::render::OutlineEntry]) -> Vec<String> {
    let mut rangs: std::collections::HashMap<String, usize> = std::collections::HashMap::new();

    outline
        .iter()
        .map(|entree| {
            let socle = format!("{}|{}", entree.level, entree.text.trim());
            let rang = rangs.entry(socle.clone()).or_insert(0);
            let cle = format!("{socle}|{rang}");
            *rang += 1;
            cle
        })
        .collect()
}

/// Les titres qu'une branche repliée cache.
///
/// Un titre est caché quand un de ses ancêtres est replié ; la branche se
/// referme au premier titre de niveau égal ou supérieur.
fn titres_caches(
    niveaux: &[usize],
    cles: &[String],
    replies: &std::collections::HashSet<String>,
) -> Vec<bool> {
    let mut caches = vec![false; niveaux.len()];
    let mut ancetres: Vec<(usize, bool)> = Vec::new();

    for (rang, level) in niveaux.iter().enumerate() {
        while ancetres.last().is_some_and(|(niveau, _)| niveau >= level) {
            ancetres.pop();
        }

        if ancetres.iter().any(|(_, replie)| *replie) {
            caches[rang] = true;
        }

        ancetres.push((*level, replies.contains(&cles[rang])));
    }

    caches
}

/// Coupe un titre trop long, avec des points de suspension.
fn abrege(texte: &str, place: usize) -> String {
    if texte.chars().count() <= place {
        return texte.to_string();
    }

    let garde: String = texte.chars().take(place.saturating_sub(1)).collect();
    format!("{}…", garde.trim_end())
}

/// Le numéro de page tel qu'un lecteur le lit.
///
/// Le moteur compte à partir de zéro, le lecteur à partir de un : sans ce
/// passage, tout le sommaire aurait une page de retard.
fn numero_de_page(page: usize) -> String {
    (page + 1).to_string()
}

/// La place d'un titre dans sa rangée, en caractères.
///
/// Elle se mesure : la largeur du panneau, moins ses marges, la flèche, les
/// guides de hiérarchie et le numéro de page. Un budget fixe de caractères se
/// trompait des deux côtés — trop court sur un panneau large, débordant sur un
/// panneau étroit.
fn place_du_titre(largeur_du_panneau: f32, level: usize, taille: f32, avec_page: bool) -> usize {
    let marge = 24.0;
    let fleche = 16.0;
    let guides = (level as f32 + 1.0) * PAS_HIERARCHIE;
    let page = if avec_page { 30.0 } else { 0.0 };

    // Largeur moyenne d'un caractère de l'interface, à ce corps.
    let par_caractere = (taille * 0.52).max(1.0);

    let place = largeur_du_panneau - marge - fleche - guides - page;

    ((place / par_caractere).floor() as usize).clamp(8, 120)
}

/// La largeur de la zone de barres, pour un nombre de guides.
fn largeur_barres(guides: usize) -> f32 {
    guides as f32 * PAS_HIERARCHIE + PAS_HIERARCHIE + 8.0
}

/// Le canevas des barres : la géométrie, rien d'autre. Il **possède**
/// ses guides — le widget ne se loue pas à une pile qui meurt.
struct Barres {
    guides: Vec<bool>,
    est_dernier: bool,
    niveau: usize,
    palette: Palette,
}

impl canvas::Program<Message> for Barres {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &Theme,
        bounds: iced::Rectangle,
        _cursor: iced::mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, iced::Size::new(bounds.width, bounds.height));

        // Un titre de niveau 1 est la **tête du fil** : une pastille au lieu
        // d'une coude. Sans elle, la racine ressemblait à une réponse sortie
        // d'un parent invisible ; la hiérarchie commençait par un trait qui
        // ne menait nulle part.
        if self.niveau == 0 {
            let centre = iced::Point::new(PAS_HIERARCHIE / 2.0, bounds.height / 2.0);
            frame.fill(
                &canvas::Path::circle(centre, 3.5),
                canvas::Fill::from(self.palette.accent),
            );

            // Quand une branche descend, le fil part de la pastille et
            // rejoint la rangée suivante : c'est ce qui fait tenir le fil
            // d'un commentaire à ses réponses.
            if !self.est_dernier {
                frame.fill(
                    &canvas::Path::rectangle(
                        iced::Point::new(centre.x.floor(), centre.y),
                        iced::Size::new(1.0, bounds.height - centre.y),
                    ),
                    canvas::Fill::from(self.palette.border),
                );
            }

            return vec![frame.into_geometry()];
        }

        // Des **rectangles pleins** au pixel, pas des traits tracés : un
        // trait de 1 px à la demi-pixel s'antialiasse et reste flou —
        // c'est le « pas propre » que l'on voyait.
        let pinceau = canvas::Fill::from(self.palette.border);
        for (x1, y1, x2, y2) in segments(&self.guides, self.est_dernier, bounds.height) {
            let rectangle = if (x1 - x2).abs() < 0.5 {
                // Vertical : un pixel de large, à l'entier près.
                canvas::Path::rectangle(
                    iced::Point::new(x1.floor(), y1.min(y2)),
                    iced::Size::new(1.0, (y2 - y1).abs()),
                )
            } else {
                // Horizontal : un pixel de haut.
                canvas::Path::rectangle(
                    iced::Point::new(x1.min(x2), y1.floor()),
                    iced::Size::new((x2 - x1).abs(), 1.0),
                )
            };
            frame.fill(&rectangle, pinceau);
        }
        vec![frame.into_geometry()]
    }
}

/// La barre hiérarchique d'une entrée de sommaire — dessinée, jamais
/// composée de glyphes ni de marge de widgets.
fn barres_hiérarchiques(
    guides: &[bool],
    est_dernier: bool,
    niveau: usize,
    palette: Palette,
) -> Element<'static, Message> {
    canvas::Canvas::new(Barres {
        guides: guides.to_vec(),
        est_dernier,
        niveau,
        palette,
    })
    .width(Length::Fixed(largeur_barres(guides.len())))
    .height(Length::Fill)
    .into()
}

/// Entrée de liste : rien au repos, une brume au survol, et la sélection
/// **par la bordure** — le bloc de couleur ne se teinte pas.
fn entry_style(
    _t: &Theme,
    status: button::Status,
    palette: Palette,
    active: bool,
) -> button::Style {
    let background = if active {
        None
    } else {
        match status {
            button::Status::Active => None,
            button::Status::Hovered => Some(palette.surface_hover),
            button::Status::Pressed => Some(palette.surface_active),
            button::Status::Disabled => None,
        }
    };

    button::Style {
        background: background.map(Into::into),
        text_color: if active { palette.accent } else { palette.text },
        border: iced::Border {
            color: if active {
                palette.accent
            } else {
                iced::Color::TRANSPARENT
            },
            width: if active { 1.5 } else { 1.0 },
            radius: crate::ui::theme::jetons::RAYON.into(),
        },
        ..Default::default()
    }
}

/// Corbeille : discrète jusqu'au survol, où sa bordure se teinte de danger.
fn delete_style(_t: &Theme, status: button::Status, palette: Palette) -> button::Style {
    let (lisiere, text_color) = match status {
        button::Status::Active => (None, palette.text_muted),
        button::Status::Hovered | button::Status::Pressed => (Some(palette.danger), palette.danger),
        button::Status::Disabled => (None, palette.text_muted),
    };

    button::Style {
        background: None,
        text_color,
        border: iced::Border {
            color: lisiere.unwrap_or(iced::Color::TRANSPARENT),
            width: if lisiere.is_some() { 1.5 } else { 1.0 },
            radius: crate::ui::theme::jetons::RAYON.into(),
        },
        ..Default::default()
    }
}

/// Fond d'une infobulle.
fn tooltip_style(palette: Palette) -> container::Style {
    container::Style {
        background: Some(palette.surface_hover.into()),
        border: iced::Border {
            color: palette.border,
            width: 1.0,
            radius: crate::ui::theme::jetons::RAYON.into(),
        },
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les comptes de mots sont groupés par milliers : un projet de 12 000 mots
    /// doit se lire d'un coup d'œil, pas se déchiffrer.
    #[test]
    fn word_counts_are_grouped() {
        assert_eq!(format_count(0), "0");
        assert_eq!(format_count(42), "42");
        assert_eq!(format_count(999), "999");
        assert_eq!(format_count(1_000), "1\u{202f}000");
        assert_eq!(format_count(12_345), "12\u{202f}345");
        assert_eq!(format_count(1_234_567), "1\u{202f}234\u{202f}567");
    }
}

#[cfg(test)]
mod tests_filtre {
    use super::projets_visibles;
    use crate::project::Project;

    fn projet(nom: &str) -> Project {
        Project {
            dir: std::path::PathBuf::from(format!("/p/{nom}")),
            problemes: Vec::new(),
            name: nom.to_string(),
            main: std::path::PathBuf::from(format!("/p/{nom}/main.typ")),
            document: None,
            document_words: 0,
            chapters: Vec::new(),
            bibliography: None,
            bibliography_entries: 0,
            zotero: None,
        }
    }

    /// La règle du point 18 : l'étagère courante par défaut, tous sur
    /// demande, la recherche filtre par nom.
    #[test]
    fn la_liste_ne_va_que_son_etagere() {
        let courant = projet("these");
        let tous = vec![projet("these"), projet("devoir"), projet("article")];
        let etageres = std::collections::BTreeMap::from([
            ("these".to_string(), "travail".to_string()),
            ("devoir".to_string(), "travail".to_string()),
            ("article".to_string(), "revue".to_string()),
        ]);

        // Par défaut : l'étagère du projet courant, rien d'autre.
        let visibles = projets_visibles(&tous, &courant, &etageres, "Mon étagère", "");
        assert_eq!(visibles.len(), 2, "l'étagère du courant : {visibles:?}");
        assert!(visibles.iter().all(|p| p.name != "article"));

        // Sur demande : tous.
        let visibles = projets_visibles(&tous, &courant, &etageres, "Tous", "");
        assert_eq!(visibles.len(), 3);

        // La recherche filtre par nom, sur ce qui est montré.
        let visibles = projets_visibles(&tous, &courant, &etageres, "Tous", "ART");
        assert_eq!(visibles.len(), 1);
        assert_eq!(visibles[0].name, "article");
    }

    /// Un projet sans étagère forme le groupe des non-filés.
    #[test]
    fn les_sans_etagere_se_tiennent() {
        let courant = projet("these");
        let tous = vec![projet("these"), projet("brouillon")];
        let etageres = std::collections::BTreeMap::new();
        let visibles = projets_visibles(&tous, &courant, &etageres, "Mon étagère", "");
        assert_eq!(visibles.len(), 2, "les non-filés ensemble");
    }
}

#[cfg(test)]
mod tests_menu_etagere {
    use super::projets_visibles;
    use crate::project::Project;

    fn projet(nom: &str) -> Project {
        Project {
            dir: std::path::PathBuf::from(format!("/p/{nom}")),
            problemes: Vec::new(),
            name: nom.to_string(),
            main: std::path::PathBuf::from(format!("/p/{nom}/main.typ")),
            document: None,
            document_words: 0,
            chapters: Vec::new(),
            bibliography: None,
            bibliography_entries: 0,
            zotero: None,
        }
    }

    /// Le menu d'étagère (bug-report 2026-11-03) : une étagère nommée
    /// montre la sienne, « Tous » montre tout.
    #[test]
    fn une_etagore_nomme_montre_la_sienne() {
        let courant = projet("these");
        let tous = vec![projet("these"), projet("devoir"), projet("article")];
        let etageres = std::collections::BTreeMap::from([
            ("these".to_string(), "travail".to_string()),
            ("devoir".to_string(), "travail".to_string()),
            ("article".to_string(), "revue".to_string()),
        ]);

        let visibles = projets_visibles(&tous, &courant, &etageres, "revue", "");
        assert_eq!(visibles.len(), 1, "l'étagère nommée : {visibles:?}");
        assert_eq!(visibles[0].name, "article");

        let visibles = projets_visibles(&tous, &courant, &etageres, "Tous", "");
        assert_eq!(visibles.len(), 3);
    }
}

#[cfg(test)]
mod tests_barres {
    use super::{a_un_enfant, guides_du_sommaire, largeur_barres, segments};

    /// Une feuille suivie d'une sœur ne continue pas sa branche : le trait
    /// s'arrête au milieu, sinon il laisse un moignon au bord de la rangée.
    #[test]
    fn seuls_les_parents_prolongent_le_trait() {
        let niveaux = [0, 1, 1, 0];

        assert!(a_un_enfant(&niveaux, 0), "la racine a un enfant");
        assert!(
            !a_un_enfant(&niveaux, 1),
            "la première feuille n'a pas d'enfant : elle est suivie d'une sœur"
        );
        assert!(!a_un_enfant(&niveaux, 2));
        assert!(!a_un_enfant(&niveaux, 3));

        let avec_petit_enfant = [0, 1, 2, 1];
        assert!(
            a_un_enfant(&avec_petit_enfant, 1),
            "le niveau 2 a un enfant"
        );
        assert!(!a_un_enfant(&avec_petit_enfant, 2));
    }

    /// AMÉLIORATION-005 : deux enfants d'un même parent gardent le trait de
    /// leur parent ; le trait s'arrête quand on quitte le sous-arbre.
    #[test]
    fn les_guides_ne_coupent_pas_entre_deux_enfants() {
        // Niveau 1, deux enfants (niveau 2), puis un autre niveau 1.
        let niveaux = [0, 1, 1, 1, 0];

        assert_eq!(guides_du_sommaire(&niveaux, 0), Vec::<bool>::new());
        assert_eq!(guides_du_sommaire(&niveaux, 1), vec![true]);
        assert_eq!(
            guides_du_sommaire(&niveaux, 2),
            vec![true],
            "le parent continue vers son second enfant"
        );
        assert_eq!(
            guides_du_sommaire(&niveaux, 3),
            vec![false],
            "le dernier enfant ferme la branche"
        );
    }

    /// La géométrie des barres (bug-report 2026-11-03) : un niveau = une
    /// colonne, tous les verticaux au **même x** d'une ligne à l'autre,
    /// et la barre part du vertical vers le texte.
    #[test]
    fn les_barres_sont_alignees_et_regulieres() {
        let h = 32.0;

        // Un guide : le vertical d'ancêtre au milieu de sa colonne.
        let segs = segments(&[true], false, h);
        assert_eq!(segs[0], (8.0, 0.0, 8.0, h), "le guide occupe sa colonne");

        // La coude : le vertical de l'entrée à la colonne suivante, la
        // barre part de lui.
        let coude = segs[1];
        assert_eq!(coude, (24.0, 0.0, 24.0, h), "la coude est pleine");
        let barre = segs[2];
        assert_eq!(barre.0, coude.0, "la barre part du vertical");
        assert_eq!(barre.1, h / 2.0, "la barre est au milieu");
        assert_eq!(barre.2, 40.0, "la barre rejoint le bord de la colonne");

        // La dernière branche : la coude s'arrête au milieu.
        let segs = segments(&[true], true, h);
        assert_eq!(segs[1], (24.0, 0.0, 24.0, h / 2.0), "demi-trait");

        // La largeur suit le même pas ; la racine n'a que sa pastille.
        assert_eq!(largeur_barres(0), 24.0);
        assert_eq!(largeur_barres(2), 56.0);
    }

    use crate::ui::sidebar::{
        abrege, cles_du_sommaire, numero_de_page, place_du_titre, titres_caches,
    };

    /// Replier un chapitre cache ses sous-titres, et rien d'autre.
    #[test]
    fn une_branche_repliee_cache_ses_descendants() {
        use std::collections::HashSet;

        // 1. Chapitre — 2. Section — 2. Section — 1. Chapitre — 2. Section
        let niveaux = [0, 1, 1, 0, 1];
        let cles: Vec<String> = (0..niveaux.len())
            .map(|rang| format!("cle{rang}"))
            .collect();

        let mut replies = HashSet::new();
        replies.insert("cle0".to_string());

        let caches = titres_caches(&niveaux, &cles, &replies);

        assert_eq!(caches, vec![false, true, true, false, false]);
    }

    /// Une branche repliée puis rouverte rend ses descendants, et replier le
    /// second chapitre ne touche pas au premier.
    #[test]
    fn chaque_branche_se_replie_pour_son_compte() {
        use std::collections::HashSet;

        let niveaux = [0, 1, 1, 0, 1];
        let cles: Vec<String> = (0..niveaux.len())
            .map(|rang| format!("cle{rang}"))
            .collect();

        let mut replies = HashSet::new();
        replies.insert("cle3".to_string());

        assert_eq!(
            titres_caches(&niveaux, &cles, &replies),
            vec![false, false, false, false, true]
        );
    }

    /// Deux titres homonymes ont deux clés ; écrire au-dessus ne les change
    /// pas.
    #[test]
    fn les_homonymes_ont_des_cles_distinctes() {
        let outline: Vec<crate::typst::render::OutlineEntry> = ["Mise en situation"; 2]
            .iter()
            .map(|texte| crate::typst::render::OutlineEntry {
                level: 2,
                text: texte.to_string(),
                file: None,
                line: 10,
                page: 0,
            })
            .collect();

        let cles = cles_du_sommaire(&outline);

        assert_eq!(cles.len(), 2);
        assert_ne!(
            cles[0], cles[1],
            "deux homonymes ne se replient pas ensemble"
        );
    }

    /// Le numéro affiché est celui du lecteur, pas celui du moteur.
    #[test]
    fn la_page_affichee_compte_a_partir_de_un() {
        assert_eq!(numero_de_page(0), "1");
        assert_eq!(numero_de_page(11), "12");
    }

    /// La place suit la largeur du panneau, et se réduit avec la profondeur.
    #[test]
    fn la_place_du_titre_suit_la_largeur_du_panneau() {
        let large = place_du_titre(400.0, 0, 13.0, false);
        let etroit = place_du_titre(220.0, 0, 13.0, false);
        // À corps égal : les guides d'un niveau profond prennent sa place.
        let profond = place_du_titre(400.0, 2, 13.0, false);
        let avec_page = place_du_titre(400.0, 0, 13.0, true);

        assert!(large > etroit, "un panneau large porte plus de texte");
        assert!(large > profond, "un titre profond a moins de place");
        assert!(avec_page < large, "le numéro de page prend sa place");
        assert!(etroit >= 8, "on garde toujours de quoi lire un titre");
    }

    /// Un titre long est coupé avec des points de suspension ; un titre qui
    /// tient reste entier.
    #[test]
    fn un_titre_trop_long_est_abrege() {
        let long = "Pourquoi Dieu permet-il le Mal alors que le monde souffre ?";

        let coupe = abrege(long, 20);

        assert_eq!(coupe.chars().count(), 20, "la coupe tient dans la place");
        assert!(coupe.ends_with('…'));
        assert!(long.starts_with(coupe.trim_end_matches('…')));

        assert_eq!(abrege("Court", 20), "Court");
    }
}
