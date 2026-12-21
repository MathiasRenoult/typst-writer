//! La palette de commandes : un seul panneau, deux modes.
//!
//! `,,` y cherche les balises et snippets ; `/` ou `Ctrl+K` y cherche toutes
//! les commandes. Le panneau n'est pas une fenêtre modale : il flotte au-dessus
//! du texte, et Échap le referme sans toucher au déclencheur déjà écrit.

use iced::widget::{Id, Space, button, column, container, mouse_area, row, scrollable};
use iced::{Alignment, Element, Length, Theme};

use crate::app::Message;
use crate::app::palette::{Icone, Item, ModePalette, Palette};
use crate::app::state::State;
use crate::ui::editor::bubble_style;
use crate::ui::theme::{self, Palette as ThemePalette};

const LARGEUR: f32 = 620.0;

/// La palette, ou sa place vide.
pub fn view(state: &State) -> Element<'_, Message> {
    let Some(palette) = state.palette.as_ref() else {
        return Space::new().into();
    };

    let theme_palette = state.resolved.palette;
    let actifs = &state.reglages.fonctionnalites;
    let invitation = match palette.mode {
        crate::app::palette::ModePalette::Balises => {
            "Que voulez-vous insérer ?  (balise, snippet, métadonnée)"
        }
        crate::app::palette::ModePalette::Systeme
            if actifs.bibliographie && palette.remplacement.is_none() =>
        {
            if actifs.references_bibliques {
                "Commande, @source ou verset (Jn 3.16)…"
            } else {
                "Commande, atelier ou @source…"
            }
        }
        crate::app::palette::ModePalette::Systeme if actifs.references_bibliques => {
            "Commande, atelier ou verset (Jn 3.16)…"
        }
        crate::app::palette::ModePalette::Systeme => "Commande, atelier, balise…",
        crate::app::palette::ModePalette::Liens => "Vers quel titre ou quelle figure ?",
        ModePalette::Clavier(None) => "Chercher une commande ou sa touche…",
        ModePalette::Clavier(Some(_)) => "Écrire le nom de la touche : F4, Ctrl E…",
    };

    let champ = theme::champ(theme_palette, invitation, &palette.requete)
        .id(Palette::id_champ())
        .on_input(Message::PaletteRecherche)
        .padding([9, 12])
        .width(Length::Fill);

    let entete = row![
        theme_palette
            .label_gras(match palette.mode {
                crate::app::palette::ModePalette::Balises => "Insérer",
                crate::app::palette::ModePalette::Systeme => palette
                    .lecture
                    .as_ref()
                    .map_or("Commandes", crate::plugins::Lecture::titre),
                crate::app::palette::ModePalette::Liens => "Liens internes",
                ModePalette::Clavier(None) => "Modifier un raccourci",
                ModePalette::Clavier(Some(geste)) => geste.nom(),
            })
            .size(theme::jetons::TITRE),
        Space::new().width(Length::Fill),
        theme::touche_clavier(theme_palette, "Échap"),
    ]
    .spacing(theme::jetons::PAS)
    .align_y(Alignment::Center);

    let contenu: Element<'_, Message> = if let Some(lecture) = &palette.lecture {
        consultation(state, lecture, palette.selection)
    } else {
        let resultats = palette.resultats(state);
        let lignes: Vec<Element<'_, Message>> = resultats
            .iter()
            .enumerate()
            .map(|(rang, item)| ligne(item, rang, rang == palette.selection, theme_palette))
            .collect();

        let liste: Element<'_, Message> = if lignes.is_empty() {
            container(
                theme_palette
                    .label("Aucun résultat. Essayez un autre mot ou saisissez un alias.")
                    .size(theme::jetons::CORPS)
                    .color(theme_palette.text_muted),
            )
            .padding([10, 8])
            .into()
        } else {
            let hauteur_liste = (state.window_size.height - 220.0).clamp(160.0, 420.0);
            container(
                scrollable(column(lignes).spacing(2))
                    .id(Id::new("palette-liste"))
                    .height(Length::Shrink),
            )
            .max_height(hauteur_liste)
            .into()
        };

        let selectionne = resultats.get(palette.selection.min(resultats.len().saturating_sub(1)));
        let pied = theme_palette
            .label(match palette.mode {
                ModePalette::Liens => "↑↓ Choisir    Entrée/Tab Insérer",
                ModePalette::Clavier(None) => "↑↓ Choisir une commande    Entrée Voir les touches",
                ModePalette::Clavier(Some(_)) => {
                    "↑↓ Choisir une touche    Entrée Confirmer    Échap Annuler"
                }
                _ if selectionne
                    .is_some_and(|item| crate::app::palette::item_a_utilitaire(&item.action)) =>
                {
                    "↑↓ Choisir    Entrée Insérer directement    Tab Utilitaire de création"
                }
                ModePalette::Balises => "↑↓ Choisir    Entrée Insérer    Tab Utilitaire",
                _ => "↑↓ Choisir    Entrée Valider    Tab Utilitaire",
            })
            .size(theme::jetons::DETAIL)
            .color(theme_palette.text_muted);
        column![liste, pied].spacing(10).into()
    };

    let carte = mouse_area(
        container(column![entete, champ, contenu].spacing(10))
            .width(Length::Fixed(
                LARGEUR.min((state.window_size.width - 32.0).max(1.0)),
            ))
            .padding(16)
            .style(bubble_style(theme_palette)),
    )
    .on_press(Message::Rien);

    // Le panneau flotte au-dessus du texte, sans voile : cliquer dehors
    // le referme aussitôt pour reprendre l'écriture.
    mouse_area(
        container(carte)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .on_press(Message::PaletteFermer)
    .on_right_press(Message::PaletteFermer)
    .into()
}

/// La lecture garde le même champ de saisie que les commandes. La fiche
/// défile indépendamment : ni un long titre ni une liste d'auteurs ne
/// doivent repousser les commandes sous le bord de la fenêtre.
fn consultation(
    state: &State,
    lecture: &crate::plugins::Lecture,
    rang: usize,
) -> Element<'static, Message> {
    let couleurs = state.resolved.palette;
    let Some(fiche) = lecture.fiche(state, rang) else {
        let mut aide = column![
            couleurs
                .label(lecture.message_vide())
                .size(theme::jetons::CORPS)
                .color(couleurs.text_muted)
        ]
        .spacing(10);
        if let Some((libelle, _)) = lecture.remede(state) {
            aide = aide.push(
                button(
                    couleurs
                        .label(format!("{libelle}   Tab"))
                        .size(theme::jetons::DETAIL),
                )
                .padding([6, 10])
                .style(move |_, statut| style_ligne(couleurs, true, statut))
                .on_press(Message::PaletteConfigurer),
            );
        }
        return aide.into();
    };
    let corps = column![
        couleurs
            .label(fiche.titre)
            .size(theme::jetons::SAILLANT)
            .color(couleurs.accent),
        couleurs.label(fiche.description).size(theme::jetons::CORPS),
    ]
    .spacing(8)
    .width(Length::Fill);
    let mut actions = row![].align_y(Alignment::Center).spacing(6);
    let total = lecture.total();
    if total > 1 {
        let fleche = |texte: &'static str, delta| {
            button(couleurs.label(texte).size(theme::jetons::CORPS))
                .padding([4, 9])
                .style(move |_, s| theme::bouton_discret(s, couleurs))
                .on_press(Message::PaletteDeplacer(delta))
        };
        actions = actions
            .push(fleche("↑", -1))
            .push(
                couleurs
                    .label(format!("{} / {total}", rang + 1))
                    .size(theme::jetons::DETAIL),
            )
            .push(fleche("↓", 1));
    }
    actions = actions.push(Space::new().width(Length::Fill));
    if crate::app::palette::extrait_inserable(state) {
        actions = actions.push(
            button(
                couleurs
                    .label(format!("{}   ↵", lecture.action()))
                    .size(theme::jetons::DETAIL),
            )
            .padding([6, 10])
            .style(move |_, statut| style_ligne(couleurs, true, statut))
            .on_press(Message::PaletteExecuter),
        );
    } else {
        actions = actions.push(
            couleurs
                .label("Consultation seule")
                .size(theme::jetons::DETAIL)
                .color(couleurs.text_muted),
        );
    }
    column![
        container(iced::widget::scrollable(corps))
            .width(Length::Fill)
            .max_height((state.window_size.height - 218.0).clamp(50.0, 300.0)),
        actions,
    ]
    .spacing(12)
    .into()
}

fn ligne(
    item: &Item,
    rang: usize,
    selection: bool,
    palette: ThemePalette,
) -> Element<'static, Message> {
    let icone: Element<'_, Message> = icone(item.icone);

    let titre = palette
        .label(item.titre.clone())
        .size(theme::jetons::CORPS)
        .color(if selection {
            palette.accent
        } else {
            palette.text
        });

    let categorie = libelle_categorie(item.categorie);
    let description = palette
        .label(format!("{} · {}", item.description, categorie))
        .size(theme::jetons::DETAIL)
        .color(palette.text_muted);

    let mut contenu = row![
        icone,
        column![titre, description].spacing(1).width(Length::Fill),
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    if let Some(raccourci) = item.raccourci {
        contenu = contenu.push(theme::touche_clavier(palette, raccourci));
    }

    button(contenu)
        .on_press(Message::PaletteChoisir(rang))
        .padding([7, 9])
        .width(Length::Fill)
        .style(move |_, status| style_ligne(palette, selection, status))
        .into()
}

fn libelle_categorie(categorie: crate::app::palette::Categorie) -> &'static str {
    use crate::app::palette::Categorie;

    match categorie {
        Categorie::Fichier => "fichier",
        Categorie::Projet => "projet",
        Categorie::Insertion => "insertion",
        Categorie::Texte => "texte",
        Categorie::Affichage => "affichage",
        Categorie::Recherche => "recherche",
        Categorie::Aide => "aide",
        Categorie::Reglage => "réglage",
    }
}

fn style_ligne(palette: ThemePalette, selection: bool, status: button::Status) -> button::Style {
    theme::bouton_liste(status, palette, selection)
}

fn icone(icone: Icone) -> Element<'static, Message> {
    match icone {
        Icone::Fichier => lucide_icons::iced::icon_file::<Theme>().into(),
        Icone::Dossier => lucide_icons::iced::icon_folder_open::<Theme>().into(),
        Icone::Bibliotheque => lucide_icons::iced::icon_library::<Theme>().into(),
        Icone::Disquette => lucide_icons::iced::icon_save::<Theme>().into(),
        Icone::Telecharger => lucide_icons::iced::icon_download::<Theme>().into(),
        Icone::Mode => lucide_icons::iced::icon_scan::<Theme>().into(),
        Icone::Numeros => lucide_icons::iced::icon_list_ordered::<Theme>().into(),
        Icone::Focus => lucide_icons::iced::icon_maximize::<Theme>().into(),
        Icone::Recherche => lucide_icons::iced::icon_search::<Theme>().into(),
        Icone::Aide => lucide_icons::iced::icon_book_open::<Theme>().into(),
        Icone::Note => lucide_icons::iced::icon_text_quote::<Theme>().into(),
        Icone::Image => lucide_icons::iced::icon_image::<Theme>().into(),
        Icone::Citation => lucide_icons::iced::icon_book_marked::<Theme>().into(),
        Icone::Tableau => lucide_icons::iced::icon_table::<Theme>().into(),
        Icone::Graphique => lucide_icons::iced::icon_chart_column::<Theme>().into(),
        Icone::Encadre => lucide_icons::iced::icon_text_quote::<Theme>().into(),
        Icone::Glossaire => lucide_icons::iced::icon_book_a::<Theme>().into(),
        Icone::Bible => lucide_icons::iced::icon_book_open::<Theme>().into(),
        Icone::Etiquette => lucide_icons::iced::icon_tag::<Theme>().into(),
        Icone::Lien => lucide_icons::iced::icon_link::<Theme>().into(),
        Icone::Calendrier => lucide_icons::iced::icon_calendar::<Theme>().into(),
        Icone::Palette => lucide_icons::iced::icon_palette::<Theme>().into(),
        Icone::EtiquetteMeta => lucide_icons::iced::icon_tag::<Theme>().into(),
        Icone::Fragment => lucide_icons::iced::icon_file_text::<Theme>().into(),
        Icone::Reglages => lucide_icons::iced::icon_file_cog::<Theme>().into(),
        Icone::Parametres => lucide_icons::iced::icon_settings::<Theme>().into(),
        Icone::Puzzle => lucide_icons::iced::icon_puzzle::<Theme>().into(),
        Icone::Panneau => lucide_icons::iced::icon_panel_left_open::<Theme>().into(),
        Icone::Texte => lucide_icons::iced::icon_type::<Theme>().into(),
        Icone::Gras => lucide_icons::iced::icon_bold::<Theme>().into(),
        Icone::Italique => lucide_icons::iced::icon_italic::<Theme>().into(),
        Icone::Souligne => lucide_icons::iced::icon_underline::<Theme>().into(),
        Icone::Barre => lucide_icons::iced::icon_strikethrough::<Theme>().into(),
        Icone::Code => lucide_icons::iced::icon_code::<Theme>().into(),
        Icone::Titre => lucide_icons::iced::icon_heading::<Theme>().into(),
        Icone::Teinte => lucide_icons::iced::icon_highlighter::<Theme>().into(),
        Icone::Importer => lucide_icons::iced::icon_import::<Theme>().into(),
        Icone::Theme => lucide_icons::iced::icon_swatch_book::<Theme>().into(),
        Icone::Norme => lucide_icons::iced::icon_file_cog::<Theme>().into(),
        Icone::Plugin => lucide_icons::iced::icon_puzzle::<Theme>().into(),
    }
}
