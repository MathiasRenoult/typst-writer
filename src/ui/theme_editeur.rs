//! L'éditeur de thème : les couleurs de l'application, en place.
//!
//! Le thème est un fichier ; nous avons un éditeur ; il sert. La copie de
//! travail ne touche le fichier qu'à l'enregistrement — la règle de tout
//! dialogue.

use crate::app::Message;
use crate::ui::theme;
use iced::widget::{Space, button, column, container, pick_list, row, text_input};
use iced::{Element, Length};

// THEME-06-01 : le nuancier est supprimé — la pastille ouvre le picker.

/// Les champs de couleur, et le libellé qu'ils portent.
///
/// Un marqueur `("", "…")` est un titre de section ; les autres entrées sont
/// des champs. Les noms sont ceux du fichier de thème : les couleurs de
/// l'interface s'écrivent nues, celles de l'éditeur sont préfixées
/// (`editor.`), celles de la coloration aussi (`syntax.`). Le libellé dit
/// **où la couleur se voit** — « Notes (« ^[…] ») » plutôt que « note » : un
/// éditeur de thème qui nomme des rôles oblige à deviner.
pub(crate) const CHAMPS: &[(&str, &str)] = &[
    ("", "L'interface"),
    ("background", "Fond de l'application"),
    ("surface", "Fond des panneaux"),
    ("surface_hover", "Fond survolé"),
    ("surface_active", "Fond actif ou sélectionné"),
    ("text", "Texte"),
    ("text_muted", "Texte discret"),
    ("accent", "Accent : actif, lien, repère"),
    ("border", "Traits et lisières"),
    ("danger", "Erreur"),
    ("warning", "Avertissement"),
    ("success", "Succès"),
    ("", "La page d'écriture"),
    ("editor.background", "Fond de la page"),
    ("editor.text", "Texte"),
    ("editor.current_line", "Ligne du curseur"),
    ("editor.selection", "Sélection"),
    ("editor.gutter_background", "Fond de la gouttière"),
    ("editor.line_number", "Numéros de ligne"),
    ("editor.scrollbar", "Barre de défilement"),
    ("editor.scroller", "Curseur de la barre"),
    ("editor.search_match", "Occurrence cherchée"),
    ("editor.search_match_current", "Occurrence courante"),
    ("editor.bracket_match", "Délimiteurs appareillés"),
    ("", "La coloration du texte"),
    ("syntax.text", "Texte sans couleur propre"),
    ("syntax.heading", "Titres (« # Titre »)"),
    ("syntax.strong", "Gras (« **…** »)"),
    ("syntax.emphasis", "Italique (« *…* »)"),
    ("syntax.raw", "Code (« `…` »)"),
    ("syntax.link", "Liens (« […](…) »)"),
    ("syntax.note", "Notes de bas de page (« ^[…] »)"),
    ("syntax.citation", "Citations (« @clé »)"),
    ("syntax.tag", "Balises (« {{…}} »)"),
    ("syntax.keyword", "Mots de structure, listes, sauts de page"),
    ("syntax.string", "Chaînes"),
    ("syntax.number", "Nombres et pages citées (« p. 45 »)"),
    ("syntax.comment", "Commentaires et citations de bloc"),
    ("syntax.function", "Fonctions"),
    ("syntax.type_name", "Types"),
    ("syntax.constant", "Constantes et échappements (« \\x »)"),
    ("syntax.operator", "Opérateurs, paramètres de balise"),
    ("syntax.punctuation", "Ponctuation et délimiteurs"),
];

/// Une ligne d'aperçu : des fragments, chacun de sa couleur.
fn ligne_apercu(
    fragments: Vec<(String, iced::Color)>,
    police: iced::Font,
    taille: f32,
) -> Element<'static, Message> {
    let spans: Vec<iced::widget::text::Span<'static, (), iced::Font>> = fragments
        .into_iter()
        .map(|(texte, couleur)| iced::widget::span(texte).color(couleur))
        .collect();

    iced::widget::rich_text(spans)
        .font(police)
        .size(taille)
        .into()
}

/// L'aperçu du thème : le `.tw` tel que l'éditeur le compose.
///
/// Il n'invente aucune couleur : chaque fragment prend celle de **sa règle**
/// — celle-là même que l'éditeur applique au texte. C'est la réponse à
/// « à quoi sert cette couleur ? » : on la voit sur la construction qu'elle
/// colore, dans la police et sur le fond de la rédaction.
fn apercu(state: &crate::app::State) -> Element<'_, Message> {
    let palette = state.resolved.palette;

    let Some(look) = state.resolved.editor.as_ref() else {
        return Space::new().height(0).into();
    };

    let fond = look.style.background;
    let encre = look.style.text_color;
    let police = state.resolved.typography.editor;
    let taille = 13.0;

    // La couleur vient de la règle elle-même — celle que le moteur applique
    // au texte de l'éditeur.
    let teinte = |portee: &str| crate::design::theme::couleur_de_portee(&look.syntax, portee);

    let texte = |texte: &str| (texte.to_string(), encre);

    let mut lignes = column![].spacing(3);

    lignes = lignes.push(ligne_apercu(
        vec![("# Titre de chapitre".to_string(), teinte("markup.heading"))],
        police,
        taille,
    ));

    lignes = lignes.push(ligne_apercu(
        vec![
            texte("Un mot "),
            ("gras".to_string(), teinte("markup.bold")),
            texte(", un mot "),
            ("penché".to_string(), teinte("markup.italic")),
            texte(", du "),
            ("code".to_string(), teinte("markup.raw")),
            texte("."),
        ],
        police,
        taille,
    ));

    lignes = lignes.push(ligne_apercu(
        vec![
            texte("Une note"),
            ("^[".to_string(), teinte("punctuation")),
            ("à vérifier".to_string(), teinte("markup.other.note")),
            ("]".to_string(), teinte("punctuation")),
            texte(" et une citation "),
            (
                "@dupont2023".to_string(),
                teinte("entity.name.label.citation"),
            ),
            (
                "[p. 45]".to_string(),
                teinte("constant.other.citation.locator"),
            ),
        ],
        police,
        taille,
    ));

    lignes = lignes.push(ligne_apercu(
        vec![
            texte("Une balise"),
            (" {{b Jean 3:16}}".to_string(), teinte("entity.name.tag")),
            texte(", un lien "),
            (
                "[texte](cible)".to_string(),
                teinte("markup.underline.link"),
            ),
            texte(", un saut de page "),
            ("===".to_string(), teinte("markup.other.pagebreak")),
        ],
        police,
        taille,
    ));

    container(lignes)
        .padding(10)
        .width(Length::Fill)
        .style(move |_theme| container::Style {
            background: Some(iced::Background::from(fond)),
            border: iced::Border {
                width: 1.0,
                color: palette.border,
                radius: 4.0.into(),
            },
            ..Default::default()
        })
        .into()
}

/// La fenêtre, quand l'éditeur est ouvert.
pub fn view(state: &crate::app::State) -> Element<'_, Message> {
    let palette = state.resolved.palette;

    let Some(fichier) = state.editeur_theme.as_ref() else {
        return Space::new().width(Length::Fill).height(Length::Fill).into();
    };

    // Les thèmes à éditer — les natifs n'ont pas de fichier.
    let noms: Vec<String> = state
        .themes
        .iter()
        .filter(|theme| theme.file.is_some())
        .map(|theme| theme.name.clone())
        .collect();

    let picker = row![
        pick_list(
            noms,
            Some(fichier.meta.name.clone()),
            Message::ThemeEditeurChoisir
        )
        .width(Length::Fixed(200.0)),
        palette
            .label("le thème à éditer")
            .size(theme::jetons::DETAIL),
    ]
    .spacing(10)
    .align_y(iced::Alignment::Center);

    let mut corps = column![].spacing(10);

    for &(champ, libelle) in CHAMPS {
        // Un marqueur de section est un titre, pas un champ.
        if champ.is_empty() {
            corps = corps.push(
                palette
                    .label(libelle)
                    .size(theme::jetons::DETAIL)
                    .color(palette.text_muted),
            );
            continue;
        }
        // La saisie brute de l'utilisateur passe avant la valeur formatée :
        // une frappe incomplète (`#1a`) ne doit pas être éjectée. Un champ
        // laissé vide dans le fichier s'affiche vide : c'est une couleur
        // déduite, et la vider est un geste légitime.
        let valeur = state
            .editeur_theme_textes
            .get(champ)
            .cloned()
            .unwrap_or_else(|| {
                fichier
                    .couleur(champ)
                    .map(|couleur| couleur.hexa())
                    .unwrap_or_default()
            });

        // THEME-06-02 : la pastille est cliquable et ouvre le color picker.
        // THEME-06-01 : les pastilles redondantes et le bouton "…" sont
        // supprimés — la pastille suffit.
        let teinte = crate::theming::HexColor::parse(valeur.trim())
            .ok()
            .map(|c| c.0);

        let pastille = button(
            container(
                Space::new()
                    .width(Length::Fixed(18.0))
                    .height(Length::Fixed(18.0)),
            )
            .style(move |_theme| container::Style {
                background: teinte.map(iced::Background::from),
                border: iced::Border {
                    width: 1.0,
                    color: palette.border,
                    ..Default::default()
                },
                ..Default::default()
            }),
        )
        .on_press(Message::ThemeEditeurColorPicker(champ))
        .padding(2)
        .style(move |_, _| button::Style {
            background: None,
            border: iced::Border {
                width: 0.0,
                ..Default::default()
            },
            ..Default::default()
        });

        corps = corps.push(
            row![
                palette
                    .label(libelle)
                    .size(theme::jetons::DETAIL)
                    .width(Length::Fixed(250.0)),
                iced::widget::tooltip(
                    pastille,
                    palette.label("Cliquer pour choisir la couleur").size(11),
                    iced::widget::tooltip::Position::Top,
                ),
                text_input("#1a1a1a", &valeur)
                    .on_input(move |v| Message::ThemeEditeurChamp(champ, v))
                    .padding(5)
                    .width(Length::Fixed(110.0)),
            ]
            .spacing(8)
            .align_y(iced::Alignment::Center),
        );
    }

    // La liste dépasse la hauteur d'une fenêtre : elle défile seule. L'aperçu
    // et les gestes restent en place — on voit ce qu'on change, et on peut
    // toujours enregistrer.
    let liste = iced::widget::scrollable(corps)
        .height(Length::Fixed(330.0))
        .width(Length::Fill);

    let gestes = row![
        button(palette.label("Réinitialiser").size(theme::jetons::DETAIL))
            .on_press(Message::ThemeEditeurReset)
            .padding([5, 12]),
        button(palette.label("Enregistrer").size(theme::jetons::DETAIL))
            .on_press(Message::ThemeEditeurEnregistrer)
            .padding([5, 12]),
        button(palette.label("Fermer").size(theme::jetons::DETAIL))
            .on_press(Message::ThemeEditeurFermer)
            .padding([5, 12]),
    ]
    .spacing(theme::jetons::PAS);

    let fenetre = container(column![
        palette
            .label("L'éditeur de thème")
            .size(theme::jetons::SAILLANT),
        palette
            .label("Une couleur vide est déduite des couleurs de l'interface.")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        Space::new().height(6),
        picker,
        Space::new().height(4),
        palette
            .label("Aperçu — les couleurs du texte de la rédaction")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
        Space::new().height(4),
        apercu(state),
        Space::new().height(6),
        liste,
        Space::new().height(6),
        gestes,
    ])
    .padding(18)
    .width(Length::Fixed(560.0))
    .style(theme::panneau(palette));

    // La roue de couleur du texte sert aussi aux champs du thème : elle
    // s'ouvre par-dessus, via `ThemeEditeurColorPicker` (bug-report-7).
    crate::ui::voile(
        container(fenetre)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
}
