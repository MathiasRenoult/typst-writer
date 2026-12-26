//! L'éditeur de thème : les couleurs de l'application, en place.
//!
//! Le thème est un fichier ; nous avons un éditeur ; il sert. La copie de
//! travail ne touche le fichier qu'à l'enregistrement — la règle de tout
//! dialogue.

use crate::app::Message;
use crate::ui::theme;
use iced::widget::{Space, button, column, container, row};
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
                radius: theme::jetons::RAYON_CONTROLE.into(),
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
        theme::selecteur(
            palette,
            noms,
            Some(fichier.meta.name.clone()),
            Message::ThemeEditeurChoisir,
        )
        .width(Length::Fixed(200.0)),
        palette
            .label("le thème à éditer")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted),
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

        let hex_invalide =
            !valeur.trim().is_empty() && crate::theming::HexColor::parse(valeur.trim()).is_err();
        let controle_couleur = theme::champ_couleur(
            palette,
            teinte.unwrap_or(iced::Color::TRANSPARENT),
            &valeur,
            Message::ThemeEditeurColorPicker(champ),
            move |v| Message::ThemeEditeurChamp(champ, v),
            Some(Message::ThemeEditeurEnregistrer),
            hex_invalide,
        );

        let mut champ_ligne = row![
            palette
                .label(libelle)
                .size(theme::jetons::DETAIL)
                .width(Length::Fixed(240.0)),
            controle_couleur,
        ]
        .spacing(8)
        .align_y(iced::Alignment::Center);

        if hex_invalide {
            champ_ligne = champ_ligne.push(
                palette
                    .label("Format #rrggbb attendu")
                    .size(theme::jetons::CHAPEAU)
                    .color(palette.danger),
            );
        }

        corps = corps.push(champ_ligne);
    }

    // La liste dépasse la hauteur d'une fenêtre : elle défile seule. L'aperçu
    // et les gestes restent en place — on voit ce qu'on change, et on peut
    // toujours enregistrer.
    let largeur = 560.0_f32.min(state.window_size.width - 32.0).max(320.0);
    let hauteur_liste = (state.window_size.height - 310.0).clamp(150.0, 330.0);
    let liste = iced::widget::scrollable(corps)
        .height(Length::Fixed(hauteur_liste))
        .width(Length::Fill);

    let gestes = row![
        theme::touche_clavier(palette, "Échap"),
        button(palette.label("Réinitialiser").size(theme::jetons::CORPS))
            .on_press(Message::ThemeEditeurReset)
            .padding(theme::jetons::PAD_BOUTON)
            .style(move |_, s| theme::bouton_discret(s, palette)),
        Space::new().width(Length::Fill),
        theme::action_secondaire(palette, "Annuler", Message::ThemeEditeurFermer),
        theme::action_principale(
            palette,
            "Enregistrer",
            Some(Message::ThemeEditeurEnregistrer)
        ),
    ]
    .spacing(theme::jetons::PAS)
    .align_y(iced::Alignment::Center);

    let fenetre = container(
        column![
            theme::entete_dialogue(
                palette,
                "Éditeur de thème",
                Some("Une couleur vide est déduite des couleurs de l'interface."),
            ),
            theme::separateur_horizontal(palette),
            picker,
            palette
                .label("Aperçu — les couleurs du texte de la rédaction")
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
            apercu(state),
            liste,
            theme::separateur_horizontal(palette),
            gestes,
        ]
        .spacing(theme::jetons::PAS),
    )
    .padding(theme::jetons::PAD_DIALOGUE)
    .width(Length::Fixed(largeur))
    .max_height((state.window_size.height - 40.0).max(300.0))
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
