//! Navigateur biblique : lecture ergonomique par livre et chapitre, saut
//! rapide (`rm 8 28` ou `119`), recherche par livre / testament / Bible entière
//! avec surlignage direct, deutérocanoniques avec traduction de repli, panier
//! multi-passages (`Tab`) vers l'utilitaire de citation, repères des versets
//! déjà cités dans le projet, comparaison multi-versions avec diff visuel et
//! panneau latéral Statistiques / Citations du projet.

use crate::app::Message;
use crate::app::state::State;
use crate::plugins::bible::{
    NavigateurBiblique, PorteeStatsBiblique, Reference, Traduction, afficher, chapitres_du_livre,
    filtrer_livres,
    navigateur::{
        ChoixChapitre, FormatCitationBiblique, OngletDroitNavigateur, PorteeRechercheBiblique,
        comparer_versets, diff_mots, est_chapitre_entier, livres_navigateur, segments_surlignes,
        traduction_effective,
    },
    versets,
};
use crate::ui::theme::{self, Palette};
use iced::widget::{
    Space, button, column, container, mouse_area, rich_text, row, scrollable, span,
};
use iced::{Alignment, Element, Length};

pub fn id_liste_versets() -> iced::widget::Id {
    iced::widget::Id::new("bible-navigateur-versets")
}

const LARGEUR_LIVRES: f32 = 212.0;
const LARGEUR_STATS: f32 = 304.0;

pub fn view<'a>(state: &'a State) -> Element<'a, Message> {
    let Some(nav) = state.plugins.bible.navigateur.as_ref() else {
        return Space::new().width(0).height(0).into();
    };

    let palette = state.resolved.palette;
    let traduction = state.plugins.bible.traduction;
    let reference = nav.reference_selection();
    let ref_affichee = afficher(&reference, &state.reglages.references);
    let est_fav = nav.est_favori(&reference);

    let mut traductions = Traduction::toutes();
    traductions.sort_by_key(|t| match t.groupe() {
        "Français" => 0,
        "FR · Deutéro. / Apoc." => 1,
        "Anglais" => 2,
        "EN · Apocryphes" => 3,
        "Langues sources" => 4,
        _ => 5,
    });
    let libelles_versions: Vec<String> = traductions.iter().map(Traduction::libelle).collect();
    let selecteur_version = theme::selecteur(
        palette,
        libelles_versions,
        Some(traduction.libelle()),
        move |choix: String| {
            let t = traductions
                .iter()
                .copied()
                .find(|t| t.libelle() == choix)
                .unwrap_or_default();
            Message::BibleTraduction(t)
        },
    )
    .text_size(theme::jetons::DETAIL)
    .width(Length::Fixed(272.0));

    let entete = row![
        theme::icon(
            lucide_icons::iced::icon_book_open::<iced::Theme>(),
            18.0,
            palette.accent,
        ),
        palette
            .label_gras("Navigateur biblique")
            .size(theme::jetons::TITRE),
        theme::champ(palette, "Aller à : Rm 8 28 ou 119", &nav.saut_rapide)
            .on_input(Message::BibleNavigateurSautSaisie)
            .on_submit(Message::BibleNavigateurSautValider)
            .width(Length::Fixed(204.0)),
        Space::new().width(Length::Fill),
        selecteur_version,
        button(theme::icon(
            lucide_icons::iced::icon_star::<iced::Theme>(),
            15.0,
            if est_fav {
                iced::Color::from_rgb8(0xD9, 0x9B, 0x26)
            } else {
                palette.text_muted
            },
        ))
        .on_press(Message::BibleNavigateurFavoriBascule)
        .padding([6, 8])
        .style(move |_, statut| theme::bouton_pilule(statut, palette, est_fav)),
        button(
            palette
                .label(if nav.afficher_strongs {
                    "Strong's actifs"
                } else {
                    "Strong's"
                })
                .size(theme::jetons::DETAIL),
        )
        .on_press(Message::BibleNavigateurStrongsBascule)
        .padding([6, 10])
        .style(move |_, statut| theme::bouton_pilule(
            statut,
            palette,
            nav.afficher_strongs
        )),
        if nav.afficher_strongs {
            Element::from(
                button(palette.label("Gloses").size(theme::jetons::DETAIL))
                    .on_press(Message::BibleNavigateurGlosesBascule)
                    .padding([6, 8])
                    .style(move |_, statut| {
                        theme::bouton_pilule(statut, palette, nav.afficher_gloses_strongs)
                    }),
            )
        } else {
            Space::new().width(0).into()
        },
        button(
            palette
                .label(if nav.comparer {
                    "Comparaison active"
                } else {
                    "Comparer"
                })
                .size(theme::jetons::DETAIL),
        )
        .on_press(Message::BibleNavigateurComparerBascule)
        .padding([6, 10])
        .style(move |_, statut| theme::bouton_pilule(statut, palette, nav.comparer)),
        button(theme::icon(
            lucide_icons::iced::icon_x::<iced::Theme>(),
            16.0,
            palette.text_muted,
        ))
        .on_press(Message::BibleNavigateurFermer)
        .padding(6)
        .style(move |_, statut| theme::bouton_discret(statut, palette)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let colonne_livres = vue_livres(state, nav, traduction, palette);
    let colonne_lecture = vue_lecture(nav, traduction, &reference, palette);
    let colonne_droite = vue_droite(state, nav, &ref_affichee, palette);

    let corps = row![
        colonne_livres,
        theme::separateur_vertical(palette),
        colonne_lecture,
        theme::separateur_vertical(palette),
        colonne_droite,
    ]
    .spacing(12)
    .height(Length::Fill);

    let mut panier_row = row![
        palette
            .label(if nav.panier.is_empty() {
                format!("Sélection : {ref_affichee}")
            } else {
                format!("Citation ({}) :", nav.panier.len())
            })
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    for (idx, r) in nav.panier.iter().enumerate() {
        let lib = afficher(r, &state.reglages.references);
        panier_row = panier_row.push(
            button(
                palette
                    .label(format!("{lib} ×"))
                    .size(theme::jetons::CHAPEAU)
                    .color(palette.accent),
            )
            .on_press(Message::BibleNavigateurRetirerPanier(idx))
            .padding([2, 7])
            .style(move |_, s| theme::bouton_pilule(s, palette, true)),
        );
    }

    let selecteur_format = theme::selecteur(
        palette,
        FormatCitationBiblique::TOUS.to_vec(),
        Some(nav.format_citation),
        Message::BibleNavigateurFormat,
    )
    .text_size(theme::jetons::DETAIL)
    .width(Length::Fixed(164.0));

    let pied = column![
        scrollable(panier_row)
            .direction(scrollable::Direction::Horizontal(
                scrollable::Scrollbar::new().width(3).scroller_width(3),
            ))
            .width(Length::Fill),
        row![
            theme::action_secondaire(
                palette,
                "+ Ajouter · Tab",
                Message::BibleNavigateurAjouterPanier,
            ),
            Space::new().width(Length::Fill),
            palette
                .label("Format :")
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
            selecteur_format,
            theme::action_secondaire(palette, "Fermer", Message::BibleNavigateurFermer),
            theme::action_secondaire(palette, "Insérer direct", Message::BibleNavigateurInserer,),
            theme::action_principale(
                palette,
                "Composer la citation…",
                Some(Message::BibleNavigateurVersPanneau),
            ),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    ]
    .spacing(6);

    let largeur = (state.window_size.width - 52.0).clamp(900.0, 1300.0);
    let hauteur = (state.window_size.height - 68.0).clamp(520.0, 800.0);

    let carte = container(
        column![
            entete,
            theme::separateur_horizontal(palette),
            corps,
            theme::separateur_horizontal(palette),
            pied,
        ]
        .spacing(10),
    )
    .padding(16)
    .width(Length::Fixed(largeur))
    .height(Length::Fixed(hauteur))
    .style(theme::panneau(palette));

    mouse_area(
        container(mouse_area(carte).on_press(Message::Rien))
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(theme::voile_style()),
    )
    .on_press(Message::BibleNavigateurFermer)
    .into()
}

fn vue_livres<'a>(
    state: &'a State,
    nav: &'a NavigateurBiblique,
    traduction: Traduction,
    palette: Palette,
) -> Element<'a, Message> {
    let tous = livres_navigateur(traduction, nav.inclure_deuterocanoniques);
    let filtres = filtrer_livres(&tous, &nav.filtre_livre);

    let mut col = column![
        theme::champ(palette, "Filtrer un livre…", &nav.filtre_livre)
            .on_input(Message::BibleNavigateurFiltreLivre)
            .width(Length::Fill),
        row![
            theme::case(palette, nav.inclure_deuterocanoniques)
                .on_toggle(|_| Message::BibleNavigateurDeuteroBascule),
            palette
                .label("Deutérocanoniques")
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    ]
    .spacing(6);

    if !nav.favoris.is_empty() {
        col = col.push(
            palette
                .label_gras("Favoris")
                .size(theme::jetons::CHAPEAU)
                .color(palette.text_muted),
        );
        let mut favs = row![].spacing(4);
        for r in nav.favoris.iter().take(4) {
            let label = afficher(r, &state.reglages.references);
            let livre_osis = r.livre.clone();
            let chapitre = r.chapitre;
            let verset = (r.verset_debut > 0).then_some(r.verset_debut);
            favs = favs.push(
                button(palette.label(label).size(theme::jetons::CHAPEAU))
                    .on_press(Message::BibleNavigateurAller {
                        livre_osis,
                        chapitre,
                        verset,
                    })
                    .padding([2, 6])
                    .style(move |_, s| theme::bouton_pilule(s, palette, false)),
            );
        }
        col = col.push(
            scrollable(favs)
                .direction(scrollable::Direction::Horizontal(
                    scrollable::Scrollbar::new().width(3).scroller_width(3),
                ))
                .width(Length::Fill),
        );
    }

    if !nav.recents.is_empty() {
        col = col.push(
            palette
                .label_gras("Récents")
                .size(theme::jetons::CHAPEAU)
                .color(palette.text_muted),
        );
        let mut recs = row![].spacing(4);
        for r in nav.recents.iter().take(4) {
            let label = afficher(r, &state.reglages.references);
            let livre_osis = r.livre.clone();
            let chapitre = r.chapitre;
            let verset = (r.verset_debut > 0).then_some(r.verset_debut);
            recs = recs.push(
                button(palette.label(label).size(theme::jetons::CHAPEAU))
                    .on_press(Message::BibleNavigateurAller {
                        livre_osis,
                        chapitre,
                        verset,
                    })
                    .padding([2, 6])
                    .style(move |_, s| theme::bouton_discret(s, palette)),
            );
        }
        col = col.push(
            scrollable(recs)
                .direction(scrollable::Direction::Horizontal(
                    scrollable::Scrollbar::new().width(3).scroller_width(3),
                ))
                .width(Length::Fill),
        );
    }

    let mut liste = column![].spacing(2);
    for livre in filtres {
        let actif = livre.osis == nav.livre_osis;
        let osis = livre.osis.clone();
        let hors_canon = crate::langage::references::est_hors_canon(&livre.osis);
        liste = liste.push(
            button(
                row![
                    palette
                        .label(livre.nom.clone())
                        .size(theme::jetons::DETAIL)
                        .color(if actif { palette.accent } else { palette.text })
                        .width(Length::Fill),
                    if hors_canon {
                        palette
                            .label("DC")
                            .size(theme::jetons::CHAPEAU)
                            .color(palette.text_muted)
                    } else {
                        palette.label("").size(theme::jetons::CHAPEAU)
                    },
                ]
                .align_y(Alignment::Center),
            )
            .on_press(Message::BibleNavigateurLivre(osis))
            .padding([5, 8])
            .width(Length::Fill)
            .style(move |_, statut| theme::bouton_pilule(statut, palette, actif)),
        );
    }

    col.push(
        scrollable(container(liste).padding(iced::Padding {
            right: 12.0,
            ..Default::default()
        }))
        .height(Length::Fill),
    )
    .width(Length::Fixed(LARGEUR_LIVRES))
    .height(Length::Fill)
    .into()
}

fn vue_lecture<'a>(
    nav: &'a NavigateurBiblique,
    traduction: Traduction,
    reference: &Reference,
    palette: Palette,
) -> Element<'a, Message> {
    let (trad_eff, est_repli) = traduction_effective(&nav.livre_osis, traduction);
    let chapitres = chapitres_du_livre(&nav.livre_osis, trad_eff);
    let total_chapitres = chapitres.len();
    let idx_courant = chapitres
        .iter()
        .position(|c| *c == nav.chapitre)
        .unwrap_or(0);
    let choix_chapitres: Vec<ChoixChapitre> = chapitres.into_iter().map(ChoixChapitre).collect();

    let nom_livre = livres_navigateur(trad_eff, true)
        .into_iter()
        .find(|l| l.osis == nav.livre_osis)
        .map(|l| l.nom)
        .unwrap_or_else(|| nav.livre_osis.clone());

    let barre_chapitre = row![
        palette
            .label_gras(nom_livre)
            .size(theme::jetons::CORPS)
            .color(palette.text),
        Space::new().width(Length::Fill),
        button(theme::icon(
            lucide_icons::iced::icon_chevron_left::<iced::Theme>(),
            15.0,
            palette.text,
        ))
        .on_press_maybe((idx_courant > 0).then_some(Message::BibleNavigateurChapitreDelta(-1)))
        .padding([4, 7])
        .style(move |_, s| theme::bouton_secondaire(s, palette)),
        theme::selecteur(
            palette,
            choix_chapitres,
            Some(ChoixChapitre(nav.chapitre)),
            |c| Message::BibleNavigateurChapitre(c.0),
        )
        .text_size(theme::jetons::DETAIL)
        .width(Length::Fixed(136.0)),
        palette
            .label(format!("/ {total_chapitres}"))
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        button(theme::icon(
            lucide_icons::iced::icon_chevron_right::<iced::Theme>(),
            15.0,
            palette.text,
        ))
        .on_press_maybe(
            (idx_courant + 1 < total_chapitres).then_some(Message::BibleNavigateurChapitreDelta(1)),
        )
        .padding([4, 7])
        .style(move |_, s| theme::bouton_secondaire(s, palette)),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let barre_recherche = row![
        theme::champ(
            palette,
            "Rechercher un mot ou une expression…",
            &nav.filtre_verset,
        )
        .on_input(Message::BibleNavigateurFiltreVerset)
        .width(Length::Fill),
        theme::selecteur(
            palette,
            PorteeRechercheBiblique::TOUTES.to_vec(),
            Some(nav.portee_recherche),
            Message::BibleNavigateurPorteeRecherche,
        )
        .text_size(theme::jetons::DETAIL)
        .width(Length::Fixed(156.0)),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let mut col = column![barre_chapitre, barre_recherche]
        .spacing(8)
        .width(Length::Fill)
        .height(Length::Fill);

    if est_repli {
        col = col.push(
            container(
                palette
                    .label(format!(
                        "Ce livre est absent de {} — affichage automatique via {}.",
                        traduction.abreviation(),
                        trad_eff.libelle()
                    ))
                    .size(theme::jetons::CHAPEAU)
                    .color(palette.warning),
            )
            .padding([4, 8])
            .width(Length::Fill)
            .style(theme::surface_douce(palette)),
        );
    }

    let nb_chapitre_entier = nav.citations_du_chapitre_entier(&nav.livre_osis, nav.chapitre);
    if nb_chapitre_entier > 0 {
        let mention = if nb_chapitre_entier == 1 {
            "Chapitre entier mentionné dans ce projet.".to_string()
        } else {
            format!("Chapitre entier mentionné ×{nb_chapitre_entier} dans ce projet.")
        };
        col = col.push(
            palette
                .label(mention)
                .size(theme::jetons::CHAPEAU)
                .color(palette.text_muted),
        );
    }

    let contenu_principal: Element<'a, Message> = if nav.portee_recherche
        != PorteeRechercheBiblique::Chapitre
        && nav.filtre_verset.trim().chars().count() >= 2
    {
        let mut liste = column![].spacing(4);
        if nav.resultats_recherche.is_empty() {
            liste = liste.push(
                palette
                    .label("Aucun verset trouvé.")
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            );
        } else {
            for res in &nav.resultats_recherche {
                let livre_osis = res.livre_osis.clone();
                let chapitre = res.chapitre;
                let verset = res.verset;
                let corps = texte_surligne(&res.texte, &nav.filtre_verset, palette);
                liste = liste.push(
                    button(
                        column![
                            palette
                                .label_gras(format!(
                                    "{} {}:{}",
                                    res.livre_nom, res.chapitre, res.verset
                                ))
                                .size(theme::jetons::DETAIL)
                                .color(palette.accent),
                            corps,
                        ]
                        .spacing(2),
                    )
                    .on_press(Message::BibleNavigateurAller {
                        livre_osis,
                        chapitre,
                        verset: Some(verset),
                    })
                    .padding([6, 8])
                    .width(Length::Fill)
                    .style(move |_, s| theme::bouton_discret(s, palette)),
                );
            }
        }
        scrollable(liste).height(Length::Fill).into()
    } else {
        let ref_chapitre = Reference::chapitres(&nav.livre_osis, nav.chapitre, nav.chapitre);
        let tous_versets = versets(&ref_chapitre, trad_eff);
        let filtre = nav.filtre_verset.trim();

        let mut liste_versets = column![].spacing(4);
        if tous_versets.is_empty() {
            liste_versets = liste_versets.push(
                palette
                    .label("Aucune traduction installée ne contient le texte de ce livre.")
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            );
        } else {
            for (num, texte) in tous_versets {
                if !filtre.is_empty()
                    && num.to_string() != filtre
                    && !segments_surlignes(&texte, filtre).iter().any(|(_, h)| *h)
                {
                    continue;
                }
                let sel = nav.est_selectionne(num);
                let nb_cites = nav.citations_du_verset_portee(&nav.livre_osis, nav.chapitre, num);
                let mots_strong = if nav.afficher_strongs {
                    crate::plugins::bible::strongs::mots_du_verset(
                        trad_eff,
                        &nav.livre_osis,
                        nav.chapitre,
                        num,
                    )
                } else {
                    Vec::new()
                };
                let corps: Element<'a, Message> = if nav.afficher_strongs && !mots_strong.is_empty()
                {
                    let est_orig = matches!(trad_eff, Traduction::Gnt | Traduction::Wlc);
                    let ligne_mots = mots_strong.into_iter().fold(
                        row![].spacing(4).align_y(Alignment::Center),
                        |r, mot| {
                            let code = mot.code.clone();
                            let code_act = !code.is_empty()
                                && nav.strong_selection.as_deref() == Some(code.as_str());
                            let morph = (!mot.morphologie.is_empty()).then_some(mot.morphologie);
                            let mut ligne_haut =
                                row![palette.label(mot.texte).size(theme::jetons::DETAIL).color(
                                    if code_act {
                                        palette.accent
                                    } else {
                                        palette.text
                                    }
                                ),]
                                .spacing(3)
                                .align_y(Alignment::Center);
                            if !code.is_empty() {
                                ligne_haut = ligne_haut.push(
                                    palette
                                        .label(code.clone())
                                        .size(theme::jetons::CHAPEAU)
                                        .color(palette.accent),
                                );
                            }
                            let contenu_mot: Element<'a, Message> =
                                if nav.afficher_gloses_strongs && !mot.glose.is_empty() {
                                    column![
                                        ligne_haut,
                                        palette
                                            .label(mot.glose)
                                            .size(theme::jetons::CHAPEAU)
                                            .color(palette.text_muted),
                                    ]
                                    .spacing(1)
                                    .into()
                                } else {
                                    ligne_haut.into()
                                };
                            let bouton = button(contenu_mot)
                                .on_press(Message::BibleNavigateurChoisirStrong {
                                    code,
                                    morphologie: morph,
                                })
                                .padding([2, 6])
                                .style(move |_, s| theme::bouton_pilule(s, palette, code_act));
                            r.push(bouton)
                        },
                    );
                    let bande = ligne_mots.wrap();
                    if est_orig {
                        bande.into()
                    } else {
                        let base_txt = if filtre.is_empty() {
                            Element::from(
                                palette
                                    .label(texte)
                                    .size(theme::jetons::CORPS)
                                    .width(Length::Fill),
                            )
                        } else {
                            texte_surligne(&texte, filtre, palette)
                        };
                        column![base_txt, bande].spacing(4).into()
                    }
                } else if filtre.is_empty() {
                    Element::from(
                        palette
                            .label(texte)
                            .size(theme::jetons::CORPS)
                            .width(Length::Fill),
                    )
                } else {
                    texte_surligne(&texte, filtre, palette)
                };
                let badge: Element<'a, Message> = if nb_cites > 0 {
                    button(
                        palette
                            .label(format!("Cité ×{nb_cites}"))
                            .size(theme::jetons::CHAPEAU)
                            .color(palette.accent),
                    )
                    .on_press(Message::BibleNavigateurVoirStatsVerset(num))
                    .padding([1, 6])
                    .style(move |_, s| theme::bouton_pilule(s, palette, false))
                    .into()
                } else {
                    Space::new().width(0).into()
                };
                liste_versets = liste_versets.push(
                    button(
                        row![
                            palette
                                .label_gras(format!("{num}"))
                                .size(theme::jetons::DETAIL)
                                .color(if sel {
                                    palette.accent
                                } else {
                                    palette.text_muted
                                })
                                .width(Length::Fixed(28.0)),
                            corps,
                            badge,
                        ]
                        .spacing(6)
                        .align_y(Alignment::Start),
                    )
                    .on_press(Message::BibleNavigateurVerset(num, false))
                    .padding([6, 8])
                    .width(Length::Fill)
                    .style(move |_, statut| theme::bouton_pilule(statut, palette, sel)),
                );
            }
        }
        scrollable(container(liste_versets).padding(iced::Padding {
            right: 12.0,
            ..Default::default()
        }))
        .id(id_liste_versets())
        .height(Length::Fill)
        .into()
    };

    col = col.push(contenu_principal);

    if nav.comparer {
        col = col
            .push(theme::separateur_horizontal(palette))
            .push(vue_comparaison(reference, trad_eff, palette));
    }

    col.into()
}

fn texte_surligne<'a>(texte: &str, requete: &str, palette: Palette) -> Element<'a, Message> {
    let fond_surligne = iced::Color {
        a: 0.28,
        ..palette.accent
    };
    let spans: Vec<iced::widget::text::Span<'a, (), iced::Font>> =
        segments_surlignes(texte, requete)
            .into_iter()
            .map(|(morceau, hit)| {
                let s = span(morceau).size(theme::jetons::CORPS);
                if hit {
                    s.background(fond_surligne)
                        .color(palette.text)
                        .font(iced::Font {
                            weight: iced::font::Weight::Bold,
                            ..palette.interface
                        })
                } else {
                    s.color(palette.text).font(palette.interface)
                }
            })
            .collect();
    rich_text(spans).width(Length::Fill).into()
}

fn vue_comparaison<'a>(
    reference: &Reference,
    traduction_active: Traduction,
    palette: Palette,
) -> Element<'a, Message> {
    let comparaisons = comparer_versets(reference);
    let texte_ref = comparaisons
        .iter()
        .find(|(v, _)| *v == traduction_active)
        .map(|(_, lignes)| {
            lignes
                .iter()
                .map(|(_, t)| t.trim())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .unwrap_or_default();

    let mut bloc = column![
        palette
            .label_gras("Comparaison entre versions (mots divergents surlignés)")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
    ]
    .spacing(6);

    let fond_diff = iced::Color {
        a: 0.20,
        ..iced::Color::from_rgb8(0xD9, 0x9B, 0x26)
    };

    for (version, lignes) in comparaisons {
        let corps: Element<'a, Message> = if lignes.is_empty() {
            palette
                .label("Verset absent de cette version.")
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted)
                .into()
        } else {
            let texte = lignes
                .into_iter()
                .map(|(n, t)| format!("{n}  {}", t.trim()))
                .collect::<Vec<_>>()
                .join(" ");
            let meme_langue = version.code_langue() == traduction_active.code_langue()
                && version.code_langue() != "autre";
            if version == traduction_active || texte_ref.is_empty() || !meme_langue {
                palette.label(texte).size(theme::jetons::DETAIL).into()
            } else {
                let spans: Vec<iced::widget::text::Span<'a, (), iced::Font>> =
                    diff_mots(&texte_ref, &texte)
                        .into_iter()
                        .map(|(morceau, different)| {
                            let s = span(morceau)
                                .size(theme::jetons::DETAIL)
                                .font(palette.interface);
                            if different {
                                s.background(fond_diff).color(palette.text)
                            } else {
                                s.color(palette.text)
                            }
                        })
                        .collect();
                rich_text(spans).width(Length::Fill).into()
            }
        };
        bloc = bloc.push(
            container(
                column![
                    palette
                        .label_gras(version.libelle())
                        .size(theme::jetons::DETAIL)
                        .color(palette.accent),
                    corps,
                ]
                .spacing(2),
            )
            .padding([6, 10])
            .width(Length::Fill)
            .style(theme::surface_douce(palette)),
        );
    }

    container(
        scrollable(container(bloc).padding(iced::Padding {
            right: 12.0,
            ..Default::default()
        }))
        .height(Length::Fixed(164.0)),
    )
    .width(Length::Fill)
    .into()
}

fn vue_droite<'a>(
    state: &'a State,
    nav: &'a NavigateurBiblique,
    ref_affichee: &str,
    palette: Palette,
) -> Element<'a, Message> {
    let onglets = row![
        button(palette.label("Stats").size(theme::jetons::DETAIL))
            .on_press(Message::BibleNavigateurOngletDroit(
                OngletDroitNavigateur::Statistiques
            ))
            .padding([4, 6])
            .width(Length::Fill)
            .style(move |_, s| theme::bouton_pilule(
                s,
                palette,
                nav.onglet_droit == OngletDroitNavigateur::Statistiques
            )),
        button(
            palette
                .label(format!(
                    "Projet ({})",
                    nav.citations_projet
                        .iter()
                        .filter(|c| !est_chapitre_entier(&c.reference))
                        .count()
                ))
                .size(theme::jetons::DETAIL),
        )
        .on_press(Message::BibleNavigateurOngletDroit(
            OngletDroitNavigateur::CitationsProjet
        ))
        .padding([4, 6])
        .width(Length::Fill)
        .style(move |_, s| theme::bouton_pilule(
            s,
            palette,
            nav.onglet_droit == OngletDroitNavigateur::CitationsProjet
        )),
        button(palette.label("Strong's").size(theme::jetons::DETAIL))
            .on_press(Message::BibleNavigateurOngletDroit(
                OngletDroitNavigateur::Strongs
            ))
            .padding([4, 6])
            .width(Length::Fill)
            .style(move |_, s| theme::bouton_pilule(
                s,
                palette,
                nav.onglet_droit == OngletDroitNavigateur::Strongs
            )),
    ]
    .spacing(4);

    let corps: Element<'a, Message> = match nav.onglet_droit {
        OngletDroitNavigateur::Statistiques => vue_stats(nav, ref_affichee, palette),
        OngletDroitNavigateur::CitationsProjet => vue_citations_projet(state, nav, palette),
        OngletDroitNavigateur::Strongs => vue_strongs(state, nav, palette),
    };

    column![onglets, corps]
        .spacing(8)
        .width(Length::Fixed(LARGEUR_STATS))
        .height(Length::Fill)
        .into()
}

fn texte_surligne_detail<'a>(texte: &str, requete: &str, palette: Palette) -> Element<'a, Message> {
    let fond_surligne = iced::Color {
        a: 0.28,
        ..palette.accent
    };
    let spans: Vec<iced::widget::text::Span<'a, (), iced::Font>> =
        segments_surlignes(texte, requete)
            .into_iter()
            .map(|(morceau, hit)| {
                let s = span(morceau).size(theme::jetons::CHAPEAU);
                if hit {
                    s.background(fond_surligne)
                        .color(palette.text)
                        .font(iced::Font {
                            weight: iced::font::Weight::Bold,
                            ..palette.interface
                        })
                } else {
                    s.color(palette.text_muted).font(palette.interface)
                }
            })
            .collect();
    rich_text(spans).width(Length::Fill).into()
}

fn terme_a_surligner_dans_traduction(
    texte: &str,
    occ: &crate::plugins::bible::strongs::OccurrenceStrong,
    entree: Option<&crate::plugins::bible::strongs::EntreeStrong>,
    est_langue_orig: bool,
) -> Option<String> {
    if est_langue_orig && !occ.mot.is_empty() {
        return Some(occ.mot.clone());
    }
    let entree = entree?;
    // Chercher le premier mot significatif (>= 3 lettres) issu de la glose/usage présent dans le verset.
    let candidats = entree
        .usage
        .split(|c: char| !c.is_alphabetic())
        .filter(|m| m.chars().count() >= 3);
    for cand in candidats {
        if segments_surlignes(texte, cand).iter().any(|(_, h)| *h) {
            return Some(cand.to_string());
        }
    }
    None
}

fn vue_strongs<'a>(
    state: &'a State,
    nav: &'a NavigateurBiblique,
    palette: Palette,
) -> Element<'a, Message> {
    let champ = theme::champ(
        palette,
        "Code (G3056, H7225) ou mot…",
        &nav.strong_recherche,
    )
    .on_input(Message::BibleNavigateurRechercheStrong)
    .width(Length::Fill);

    let mut col = column![champ].spacing(8).height(Length::Fill);

    if let Some(entree) = nav.strong_entree.as_ref() {
        let mut fiche = column![
            row![
                theme::pastille(palette, entree.code.clone(), palette.accent),
                palette
                    .label_gras(entree.lemma.clone())
                    .size(theme::jetons::TITRE)
                    .color(palette.text),
                Space::new().width(Length::Fill),
                theme::pastille(palette, entree.langue_libelle(), palette.text_muted),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        ]
        .spacing(4);

        let mut phonetique = Vec::new();
        if !entree.transliteration.is_empty() {
            phonetique.push(entree.transliteration.as_str());
        }
        if !entree.prononciation.is_empty() {
            phonetique.push(entree.prononciation.as_str());
        }
        if !phonetique.is_empty() {
            fiche = fiche.push(
                palette
                    .label(phonetique.join(" · "))
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            );
        }

        if let Some(morph) = nav.strong_morph.as_deref() {
            let lisible = crate::plugins::bible::strongs::libelle_morphologie(morph);
            if !lisible.is_empty() {
                fiche = fiche.push(
                    palette
                        .label(format!("Analyse : {lisible}"))
                        .size(theme::jetons::CHAPEAU)
                        .color(palette.accent),
                );
            }
        }

        if !entree.derivation.is_empty() {
            fiche = fiche.push(
                palette
                    .label(format!("Origine : {}", entree.derivation))
                    .size(theme::jetons::CHAPEAU)
                    .color(palette.text_muted),
            );
        }

        if !entree.definition.is_empty() {
            fiche = fiche.push(
                palette
                    .label(entree.definition.clone())
                    .size(theme::jetons::DETAIL)
                    .color(palette.text),
            );
        }

        if !entree.usage.is_empty() {
            fiche = fiche.push(
                palette
                    .label(format!("Sens / usages : {}", entree.usage))
                    .size(theme::jetons::CHAPEAU)
                    .color(palette.text_muted),
            );
        }

        if !nav.strong_codes_lies.is_empty() {
            let mut liens = row![
                palette
                    .label("Voir aussi :")
                    .size(theme::jetons::CHAPEAU)
                    .color(palette.text_muted),
            ]
            .spacing(4)
            .align_y(Alignment::Center);
            for code_lie in &nav.strong_codes_lies {
                let c = code_lie.clone();
                liens = liens.push(
                    button(
                        palette
                            .label(code_lie.clone())
                            .size(theme::jetons::CHAPEAU)
                            .color(palette.accent),
                    )
                    .on_press(Message::BibleNavigateurChoisirStrong {
                        code: c,
                        morphologie: None,
                    })
                    .padding([1, 5])
                    .style(move |_, s| theme::bouton_pilule(s, palette, false)),
                );
            }
            fiche = fiche.push(liens.wrap());
        }

        fiche = fiche.push(
            button(
                row![
                    theme::icon(
                        lucide_icons::iced::icon_corner_down_left::<iced::Theme>(),
                        12.0,
                        palette.accent,
                    ),
                    palette
                        .label("Insérer la fiche dans le texte")
                        .size(theme::jetons::CHAPEAU)
                        .color(palette.accent),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .on_press(Message::BibleNavigateurStrongInserer)
            .padding([3, 6])
            .style(move |_, s| theme::bouton_discret(s, palette)),
        );

        col = col.push(
            container(fiche)
                .padding([8, 10])
                .width(Length::Fill)
                .style(theme::carte(palette)),
        );

        if !nav.strong_distribution.is_empty() {
            let mut barres = row![].spacing(4).align_y(Alignment::Center);
            let tout_actif = nav.strong_filtre_livre.is_none();
            barres = barres.push(
                button(palette.label("Tous").size(theme::jetons::CHAPEAU))
                    .on_press(Message::BibleNavigateurStrongFiltrerLivre(None))
                    .padding([2, 6])
                    .style(move |_, s| theme::bouton_pilule(s, palette, tout_actif)),
            );
            for (osis, nom_court, nb) in &nav.strong_distribution {
                let actif = nav.strong_filtre_livre.as_deref() == Some(osis.as_str());
                let cible = if actif { None } else { Some(osis.clone()) };
                barres = barres.push(
                    button(
                        palette
                            .label(format!("{nom_court} ×{nb}"))
                            .size(theme::jetons::CHAPEAU),
                    )
                    .on_press(Message::BibleNavigateurStrongFiltrerLivre(cible))
                    .padding([2, 6])
                    .style(move |_, s| theme::bouton_pilule(s, palette, actif)),
                );
            }
            col = col.push(barres.wrap());
        }

        let corpus = if entree.est_grec() {
            "le NT grec (GNT)"
        } else {
            "l'AT hébreu (WLC)"
        };
        let suffixe_lim = if nav.strong_total_occurrences > nav.strong_occurrences.len() {
            format!(" ({} affichées)", nav.strong_occurrences.len())
        } else {
            String::new()
        };
        col = col.push(
            palette
                .label_gras(format!(
                    "{} occurrences dans {corpus}{suffixe_lim}",
                    nav.strong_total_occurrences
                ))
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );

        let mut liste_occ = column![].spacing(4);
        let trad_sel = state.plugins.bible.traduction;
        let est_orig_sel = matches!(
            trad_sel,
            Traduction::Gnt | Traduction::Wlc | Traduction::Lxx
        );
        for occ in &nav.strong_occurrences {
            let livre_osis = occ.livre_osis.clone();
            let chapitre = occ.chapitre;
            let verset = occ.verset;
            let texte_affiche = {
                let ref_v = Reference::verset(&occ.livre_osis, occ.chapitre, occ.verset);
                let lignes = versets(&ref_v, trad_sel);
                if let Some((_, t)) = lignes.first() {
                    t.trim().to_string()
                } else {
                    occ.contexte.clone()
                }
            };
            let mot_surligne = terme_a_surligner_dans_traduction(
                &texte_affiche,
                occ,
                nav.strong_entree.as_ref(),
                est_orig_sel,
            );
            let corps_occ: Element<'a, Message> = if let Some(ref terme) = mot_surligne {
                texte_surligne_detail(&texte_affiche, terme, palette)
            } else {
                palette
                    .label(texte_affiche)
                    .size(theme::jetons::CHAPEAU)
                    .color(palette.text_muted)
                    .into()
            };
            liste_occ = liste_occ.push(
                button(
                    column![
                        row![
                            palette
                                .label_gras(format!(
                                    "{} {}:{}",
                                    occ.livre_nom, occ.chapitre, occ.verset
                                ))
                                .size(theme::jetons::DETAIL)
                                .color(palette.accent)
                                .width(Length::Fill),
                            container(
                                palette
                                    .label(occ.mot.clone())
                                    .size(theme::jetons::CHAPEAU)
                                    .color(palette.accent),
                            )
                            .padding([1, 5])
                            .style(theme::surface_douce(palette)),
                        ]
                        .align_y(Alignment::Center),
                        corps_occ,
                    ]
                    .spacing(2),
                )
                .on_press(Message::BibleNavigateurAller {
                    livre_osis,
                    chapitre,
                    verset: Some(verset),
                })
                .padding([5, 8])
                .width(Length::Fill)
                .style(move |_, s| theme::bouton_discret(s, palette)),
            );
        }
        col = col.push(
            scrollable(container(liste_occ).padding(iced::Padding {
                right: 12.0,
                ..Default::default()
            }))
            .height(Length::Fill),
        );
    } else if !nav.strong_resultats_dict.is_empty() {
        let mut liste = column![].spacing(4);
        for entry in &nav.strong_resultats_dict {
            let code = entry.code.clone();
            liste = liste.push(
                button(
                    column![
                        row![
                            palette
                                .label_gras(format!("{} · {}", entry.code, entry.lemma))
                                .size(theme::jetons::DETAIL)
                                .color(palette.accent)
                                .width(Length::Fill),
                            palette
                                .label(entry.langue_libelle())
                                .size(theme::jetons::CHAPEAU)
                                .color(palette.text_muted),
                        ]
                        .align_y(Alignment::Center),
                        palette
                            .label(format!("{} — {}", entry.transliteration, entry.definition))
                            .size(theme::jetons::CHAPEAU)
                            .color(palette.text_muted),
                    ]
                    .spacing(1),
                )
                .on_press(Message::BibleNavigateurChoisirStrong {
                    code,
                    morphologie: None,
                })
                .padding([5, 8])
                .width(Length::Fill)
                .style(move |_, s| theme::bouton_discret(s, palette)),
            );
        }
        col = col.push(
            scrollable(container(liste).padding(iced::Padding {
                right: 12.0,
                ..Default::default()
            }))
            .height(Length::Fill),
        );
    } else {
        col = col.push(
            palette
                .label(
                    "Activez « Strong's » pour cliquer sur chaque mot grec ou hébreu du texte, \
                     ou cherchez un code (ex. G3056, H7225) ou un mot dans le dictionnaire.",
                )
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    }

    col.into()
}

fn vue_citations_projet<'a>(
    state: &'a State,
    nav: &'a NavigateurBiblique,
    palette: Palette,
) -> Element<'a, Message> {
    use crate::plugins::bible::navigateur::TriCitationsProjet;

    let barre_tri = row![
        button(palette.label("Ordre d'appel").size(theme::jetons::CHAPEAU))
            .on_press(Message::BibleNavigateurTriProjet(
                TriCitationsProjet::OrdreAppel
            ))
            .padding([3, 8])
            .width(Length::Fill)
            .style(move |_, s| theme::bouton_pilule(
                s,
                palette,
                nav.tri_citations_projet == TriCitationsProjet::OrdreAppel
            )),
        button(palette.label("Canonique").size(theme::jetons::CHAPEAU))
            .on_press(Message::BibleNavigateurTriProjet(
                TriCitationsProjet::Canonique
            ))
            .padding([3, 8])
            .width(Length::Fill)
            .style(move |_, s| theme::bouton_pilule(
                s,
                palette,
                nav.tri_citations_projet == TriCitationsProjet::Canonique
            )),
    ]
    .spacing(4);

    let mut citations_triees: Vec<&crate::plugins::bible::navigateur::CitationProjet> =
        nav.citations_projet.iter().collect();
    if nav.tri_citations_projet == TriCitationsProjet::Canonique {
        citations_triees.sort_by(|a, b| {
            crate::plugins::bible::strongs::rang_livre(&a.reference.livre)
                .cmp(&crate::plugins::bible::strongs::rang_livre(
                    &b.reference.livre,
                ))
                .then_with(|| a.reference.chapitre.cmp(&b.reference.chapitre))
                .then_with(|| a.reference.verset_debut.cmp(&b.reference.verset_debut))
                .then_with(|| a.reference.verset_fin.cmp(&b.reference.verset_fin))
        });
    }

    let mut liste = column![].spacing(4);
    if citations_triees.is_empty() {
        liste = liste.push(
            palette
                .label("Aucune citation biblique dans ce projet.")
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    } else {
        for cit in citations_triees {
            let chapitre_entier = est_chapitre_entier(&cit.reference);
            let label = afficher(&cit.reference, &state.reglages.references);
            let livre_osis = cit.reference.livre.clone();
            let chapitre = cit.reference.chapitre;
            let verset = (!chapitre_entier && cit.reference.verset_debut > 0)
                .then_some(cit.reference.verset_debut);
            let entete_ligne = if chapitre_entier {
                row![
                    palette
                        .label(label)
                        .size(theme::jetons::DETAIL)
                        .color(palette.text_muted)
                        .width(Length::Fill),
                    palette
                        .label(if cit.occurrences > 1 {
                            format!("chap. entier · ×{}", cit.occurrences)
                        } else {
                            "chap. entier".to_string()
                        })
                        .size(theme::jetons::CHAPEAU)
                        .color(palette.text_muted),
                ]
                .spacing(4)
                .align_y(Alignment::Center)
            } else {
                row![
                    palette
                        .label_gras(label)
                        .size(theme::jetons::DETAIL)
                        .color(palette.accent)
                        .width(Length::Fill),
                    palette
                        .label(format!("×{}", cit.occurrences))
                        .size(theme::jetons::CHAPEAU)
                        .color(palette.text_muted),
                ]
                .spacing(4)
                .align_y(Alignment::Center)
            };
            let mut contenu_ligne = column![entete_ligne].spacing(1);
            if cit.fichier != "document.tw" {
                contenu_ligne = contenu_ligne.push(
                    palette
                        .label(cit.fichier.clone())
                        .size(theme::jetons::CHAPEAU)
                        .color(palette.text_muted),
                );
            }
            liste = liste.push(
                button(contenu_ligne)
                    .on_press(Message::BibleNavigateurAller {
                        livre_osis,
                        chapitre,
                        verset,
                    })
                    .padding([5, 8])
                    .width(Length::Fill)
                    .style(move |_, s| theme::bouton_discret(s, palette)),
            );
        }
    }

    column![
        barre_tri,
        palette
            .label("Cliquez pour afficher le passage")
            .size(theme::jetons::CHAPEAU)
            .color(palette.text_muted),
        scrollable(container(liste).padding(iced::Padding {
            right: 12.0,
            ..Default::default()
        }))
        .height(Length::Fill),
    ]
    .spacing(6)
    .height(Length::Fill)
    .into()
}

fn vue_stats<'a>(
    nav: &'a NavigateurBiblique,
    ref_affichee: &str,
    palette: Palette,
) -> Element<'a, Message> {
    let mut portees = vec![PorteeStatsBiblique::ProjetCourant];
    for etagere in crate::project::etageres_ordonnees() {
        portees.push(PorteeStatsBiblique::Etagere(etagere));
    }
    portees.push(PorteeStatsBiblique::TousProjets);

    let selecteur_portee = theme::selecteur(
        palette,
        portees,
        Some(nav.portee_stats.clone()),
        Message::BibleNavigateurPorteeStats,
    )
    .text_size(theme::jetons::DETAIL)
    .width(Length::Fill);

    let s = &nav.stats;
    let mut details = column![].spacing(4);
    if s.details.is_empty() {
        details = details.push(
            palette
                .label("Aucune citation trouvée dans cette portée.")
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
        );
    } else {
        for occ in &s.details {
            let projet_dir = occ.projet_dir.clone();
            let chemin_fichier = occ.chemin_fichier.clone();
            details = details.push(
                button(
                    column![
                        palette
                            .label_gras(format!("{} · {}", occ.projet, occ.fichier))
                            .size(theme::jetons::DETAIL),
                        palette
                            .label(format!(
                                "{} verset · {} chapitre — cliquer pour ouvrir",
                                occ.citations_verset, occ.citations_chapitre
                            ))
                            .size(theme::jetons::CHAPEAU)
                            .color(palette.text_muted),
                    ]
                    .spacing(1),
                )
                .on_press(Message::BibleNavigateurOuvrirDocument {
                    projet_dir,
                    chemin_fichier,
                })
                .padding([5, 8])
                .width(Length::Fill)
                .style(move |_, s| theme::bouton_discret(s, palette)),
            );
        }
    }

    column![
        palette
            .label(ref_affichee.to_string())
            .size(theme::jetons::DETAIL)
            .color(palette.accent),
        selecteur_portee,
        container(
            column![
                ligne_stat(palette, "Verset exact", s.citations_verset),
                ligne_stat(palette, "Même chapitre", s.citations_chapitre),
                ligne_stat(palette, "Même livre", s.citations_livre),
                ligne_stat(palette, "Documents lus", s.documents_analyses),
            ]
            .spacing(4),
        )
        .padding([8, 10])
        .width(Length::Fill)
        .style(theme::carte(palette)),
        palette
            .label("Détail par document")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        scrollable(container(details).padding(iced::Padding {
            right: 12.0,
            ..Default::default()
        }))
        .height(Length::Fill),
    ]
    .spacing(8)
    .height(Length::Fill)
    .into()
}

fn ligne_stat<'a>(palette: Palette, libelle: &'a str, valeur: usize) -> Element<'a, Message> {
    row![
        palette
            .label(libelle)
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted)
            .width(Length::Fill),
        palette
            .label_gras(valeur.to_string())
            .size(theme::jetons::DETAIL)
            .color(palette.text),
    ]
    .align_y(Alignment::Center)
    .into()
}
