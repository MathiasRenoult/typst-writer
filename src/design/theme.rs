//! Thème et palette.
//!
//! L'application suit le thème du système : `iced` expose le mode courant
//! (`iced::system::theme`) et ses changements (`iced::system::theme_changes`),
//! détectés par `mundy` sous Linux. Tout le reste de l'interface dérive ses
//! couleurs de la palette iced plutôt que de coder des valeurs en dur, afin
//! que basculer entre clair et sombre ne demande aucun changement de code.

pub use crate::base::theme::ThemeMode;
use iced::{Color, Theme};

/// Le mode du système, tel que le rapportent `iced::system::theme` et
/// `theme_changes`. `None` signifie « pas de préférence déclarée ».
pub type SystemMode = Option<iced::theme::Mode>;

impl ThemeMode {
    /// L'apparence à appliquer, une fois le système consulté.
    ///
    /// C'est le seul point où le mode du système entre en jeu : partout
    /// ailleurs, l'application ne raisonne que par apparence — claire ou
    /// sombre — et choisit le thème retenu pour celle-ci.
    pub fn appearance(self, system: SystemMode) -> crate::theming::Appearance {
        let light = match self {
            ThemeMode::System => match system {
                Some(iced::theme::Mode::Light) => true,
                // Aucune préférence déclarée — ou pas de préférence du tout :
                // le sombre, thème historique de l'application et le plus
                // confortable pour écrire longtemps.
                _ => false,
            },
            ThemeMode::Light => true,
            ThemeMode::Dark => false,
        };

        if light {
            crate::theming::Appearance::Light
        } else {
            crate::theming::Appearance::Dark
        }
    }
}

/// Couleurs de l'interface, déduites du thème courant.
///
/// Centraliser ces valeurs évite que chaque panneau invente sa propre nuance
/// de gris — et garantit qu'un changement de thème se propage partout.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    /// Fond de l'application.
    ///
    /// Distinct du fond de panneau : c'est ce qui rend visibles les marges de
    /// la zone de rédaction, qui flotte sur le fond de l'application.
    pub background: Color,

    /// Fond d'un panneau (barre latérale, bandeaux).
    pub surface: Color,

    /// Fond survolé, légèrement détaché du fond de panneau.
    pub surface_hover: Color,

    /// Fond d'un élément actif ou sélectionné.
    pub surface_active: Color,

    /// Texte principal.
    pub text: Color,

    /// Texte secondaire : légendes, tailles de fichier, statuts discrets.
    pub text_muted: Color,

    /// Trait de séparation, bord de panneau, poignée de redimensionnement.
    pub border: Color,

    /// Couleur d'accent (liens, élément actif, surbrillance).
    pub accent: Color,

    /// Erreur.
    pub danger: Color,

    /// Avertissement.
    pub warning: Color,

    /// Succès.
    pub success: Color,

    /// Famille de la police d'interface.
    ///
    /// `iced` ne sait changer sa police par défaut qu'**au démarrage** : la
    /// famille choisie dans un thème ne peut donc s'appliquer qu'en la posant
    /// sur chaque texte. La porter ici, avec les couleurs, évite de la faire
    /// circuler en parallèle dans chaque vue.
    pub interface: iced::Font,
}

/// Police sans-serif par défaut de l'interface, résolue une fois via fontconfig.
///
/// `iced::Font::DEFAULT` demande `Family::SansSerif`, que `cosmic-text` associe
/// en dur à « Open Sans » : lorsqu'elle n'est pas installée, certains widgets
/// ou graisses peuvent retomber sur une police différente (y compris à empattements).
/// Résoudre `sans-serif` via `fc-match` garantit une famille sans-serif unique
/// et cohérente dans toute l'interface.
pub fn police_interface_defaut() -> iced::Font {
    static POLICE: std::sync::OnceLock<iced::Font> = std::sync::OnceLock::new();
    *POLICE.get_or_init(|| {
        #[cfg(unix)]
        {
            if let Ok(sortie) = std::process::Command::new("fc-match")
                .args(["-f", "%{family}\n", "sans-serif"])
                .output()
                && sortie.status.success()
            {
                let texte = String::from_utf8_lossy(&sortie.stdout);
                if let Some(famille) = texte
                    .lines()
                    .next()
                    .and_then(|ligne| ligne.split(',').next())
                    .map(str::trim)
                    .filter(|nom| !nom.is_empty())
                {
                    return iced::Font {
                        family: iced::font::Family::Name(crate::theming::intern_family(famille)),
                        ..iced::Font::DEFAULT
                    };
                }
            }
        }
        iced::Font::DEFAULT
    })
}

impl Palette {
    /// Déduit la palette du thème iced courant.
    pub fn from_theme(theme: &Theme) -> Self {
        let palette = theme.palette();
        let extended = theme.extended_palette();

        let surface = extended.background.weak.color;
        let text = palette.text;
        // Le texte secondaire doit rester **lisible** : la valeur dérivée
        // d'iced est parfois trop proche du fond. On la rapproche du texte
        // principal d'un cran, sans jamais l'égaler.
        let text_muted = melange_fin(extended.background.weak.text, palette.text, 0.25);

        Self {
            background: extended.background.base.color,
            surface,
            surface_hover: extended.background.strong.color,
            surface_active: extended.primary.weak.color,
            text,
            text_muted,
            border: extended.background.strong.color,
            accent: palette.primary,
            danger: palette.danger,
            warning: palette.warning,
            success: palette.success,
            // Police sans-serif cohérente résolue pour l'interface.
            interface: police_interface_defaut(),
        }
    }

    /// Construit la palette à partir des couleurs écrites dans un thème.
    ///
    /// Contrairement à [`Palette::from_theme`], rien n'est déduit du thème iced :
    /// on lit directement ce que l'auteur du thème a écrit, et l'on ne déduit
    /// que ce qu'il a omis. C'est ce qui donne à un fichier de thème un effet
    /// plus fin que les six couleurs cardinales qu'iced accepte.
    pub fn from_colors(colors: &crate::theming::Colors) -> Self {
        Self {
            background: colors.background.0,
            surface: colors.surface.0,
            surface_hover: colors.surface_hover(),
            surface_active: colors.surface_active(),
            text: colors.text.0,
            text_muted: colors.text_muted(),
            border: colors.border(),
            accent: colors.accent.0,
            danger: colors.danger(),
            warning: colors.warning(),
            success: colors.success(),
            // Rempli par l'appelant, qui seul connaît les polices du thème.
            interface: police_interface_defaut(),
        }
    }

    /// Un texte de l'interface, dans la police du thème.
    ///
    /// Raccourci pour ne pas répéter un `.font()` sur chaque texte : `iced` ne
    /// permet pas de changer sa police par défaut en cours d'exécution, la
    /// famille choisie doit donc être posée sur chacun.
    pub fn label<'a>(
        &self,
        text: impl iced::widget::text::IntoFragment<'a>,
    ) -> iced::widget::Text<'a, iced::Theme> {
        iced::widget::text(text).font(self.interface)
    }

    /// Un texte de l'interface en graisse demi-grasse (titres, repères, noms).
    pub fn label_gras<'a>(
        &self,
        text: impl iced::widget::text::IntoFragment<'a>,
    ) -> iced::widget::Text<'a, iced::Theme> {
        iced::widget::text(text).font(iced::Font {
            weight: iced::font::Weight::Semibold,
            ..self.interface
        })
    }
}

/// Icône Lucide, à la taille et dans la couleur voulues.
///
/// Les fonctions de `lucide_icons::iced` produisent un `Text` ; on le
/// dimensionne et le colore ici pour que les icônes de toute l'interface
/// partagent la même gravure.
pub fn icon<'a>(
    glyph: iced::widget::Text<'a, Theme>,
    size: f32,
    color: Color,
) -> iced::widget::Text<'a, Theme> {
    glyph.size(size).color(color)
}

/// Les jetons de dessin : le même rayon, les mêmes espacements, partout.
///
/// Une interface moderne est d'abord une interface **répétée** : un panneau,
/// un bouton, une rangée partagent un rayon, un pas, une échelle de corps.
/// Ce que les yeux appellent « épuré » est souvent cette seule régularité.
pub mod jetons {
    /// Petit rayon pour les badges, raccourcis clavier et boutons discrets.
    pub const RAYON_PETIT: f32 = 6.0;

    /// Rayon des contrôles : boutons, champs de saisie, listes déroulantes.
    pub const RAYON_CONTROLE: f32 = 8.0;

    /// Le rayon des surfaces : panneaux, cartes, infobulles.
    /// Un coin nettement arrondi — la douceur iOS — sans aller au pilule.
    pub const RAYON: f32 = 12.0;

    /// Rayon pilule pour les pastilles et sélecteurs de filtre.
    pub const RAYON_PILULE: f32 = 999.0;

    /// Le pas de l'entre-deux : entre des rangées, des blocs, des champs.
    pub const PAS: f32 = 8.0;

    /// Le pas large : entre les grandes sections d'une fenêtre.
    pub const GRAND_PAS: f32 = 12.0;

    /// L'espace entre deux grandes sections d'une page.
    pub const ESPACE_SECTION: f32 = 18.0;

    /// L'échelle des corps de texte, du plus discret au titre.
    pub const CHAPEAU: f32 = 10.0;
    /// Texte secondaire, mentions et aides.
    pub const DETAIL: f32 = 11.0;
    /// Corps courant des libellés.
    pub const CORPS: f32 = 12.0;
    /// Libellé qui doit ressortir dans une liste.
    pub const SAILLANT: f32 = 13.0;
    /// Sous-titre ou intitulé de carte.
    pub const SOUS_TITRE: f32 = 14.0;
    /// Titre de section ou de fenêtre.
    pub const TITRE: f32 = 15.0;
    /// Grand titre d'écran (bibliothèque, accueil, paramètres).
    pub const GRAND_TITRE: f32 = 18.0;
    /// Titre héroïque d'accueil.
    pub const HERO: f32 = 22.0;

    /// Marges internes harmonisées des contrôles et dialogues.
    pub const PAD_BOUTON: [u16; 2] = [6, 12];
    pub const PAD_BOUTON_COMPACT: [u16; 2] = [4, 9];
    pub const PAD_CHAMP: [u16; 2] = [6, 10];
    pub const PAD_DIALOGUE: u16 = 20;
}

/// Mélange deux couleurs — `poids` de 0 donne `a`, 1 donne `b`.
pub fn melange(a: Color, b: Color, poids: f32) -> Color {
    let p = poids.clamp(0.0, 1.0);
    Color {
        r: a.r + (b.r - a.r) * p,
        g: a.g + (b.g - a.g) * p,
        b: a.b + (b.b - a.b) * p,
        a: a.a + (b.a - a.a) * p,
    }
}

/// Teinte subtilement une surface de base avec une couleur sémantique.
pub fn teinte(base: Color, couleur: Color, poids: f32) -> Color {
    let resultat = melange(base, couleur, poids);
    Color { a: 1.0, ..resultat }
}

/// Luminance relative WCAG 2.1 d'une couleur sRGB (linéarisée).
pub fn luminance_wcag(c: Color) -> f32 {
    let lin = |v: f32| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
}

/// Ratio de contraste WCAG 2.1 entre deux couleurs (1.0 à 21.0).
pub fn ratio_contraste(a: Color, b: Color) -> f32 {
    let la = luminance_wcag(a);
    let lb = luminance_wcag(b);
    let (clair, sombre) = if la > lb { (la, lb) } else { (lb, la) };
    (clair + 0.05) / (sombre + 0.05)
}

/// Choisit un texte sombre ou clair offrant le meilleur contraste WCAG 2.1 sur
/// une couleur de fond donnée.
pub fn lisible_sur(fond: Color) -> Color {
    let sombre = Color::from_rgb(0.08, 0.07, 0.07);
    let clair = Color::from_rgb(0.99, 0.99, 0.99);
    if ratio_contraste(fond, sombre) >= ratio_contraste(fond, clair) {
        sombre
    } else {
        clair
    }
}

/// Ombre discrète d'une carte posée sur la page.
pub fn ombre_carte() -> iced::Shadow {
    iced::Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.14),
        offset: iced::Vector::new(0.0, 2.0),
        blur_radius: 10.0,
    }
}

/// Ombre d'une feuille ou couverture de document.
pub fn ombre_feuille() -> iced::Shadow {
    iced::Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.22),
        offset: iced::Vector::new(0.0, 4.0),
        blur_radius: 14.0,
    }
}

/// Ombre portée d'une fenêtre modale ou d'un panneau flottant.
pub fn ombre_modale() -> iced::Shadow {
    iced::Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, 0.34),
        offset: iced::Vector::new(0.0, 12.0),
        blur_radius: 32.0,
    }
}

/// Fond semi-transparent d'un voile de fenêtre modale.
pub fn voile_style() -> impl Fn(&iced::Theme) -> iced::widget::container::Style {
    |_| iced::widget::container::Style {
        background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.38).into()),
        ..Default::default()
    }
}

/// Le fond d'un panneau flottant : surface, lisière, rayon commun et ombre douce.
pub fn panneau(palette: Palette) -> impl Fn(&iced::Theme) -> iced::widget::container::Style {
    move |_| iced::widget::container::Style {
        background: Some(palette.surface.into()),
        border: iced::Border {
            color: palette.border,
            width: 1.0,
            radius: jetons::RAYON.into(),
        },
        shadow: ombre_modale(),
        ..Default::default()
    }
}

/// Une carte de contenu posée dans une page ou une modale.
pub fn carte(palette: Palette) -> impl Fn(&iced::Theme) -> iced::widget::container::Style {
    move |_| iced::widget::container::Style {
        background: Some(palette.surface.into()),
        border: iced::Border {
            color: palette.border,
            width: 1.0,
            radius: jetons::RAYON.into(),
        },
        shadow: ombre_carte(),
        ..Default::default()
    }
}

/// Une surface légèrement en retrait (rail latéral, cadre de vignette, pied discret).
pub fn surface_douce(palette: Palette) -> impl Fn(&iced::Theme) -> iced::widget::container::Style {
    move |_| iced::widget::container::Style {
        background: Some(melange(palette.background, palette.surface, 0.55).into()),
        border: iced::Border {
            color: alpha(palette.border, 0.7),
            width: 1.0,
            radius: jetons::RAYON_CONTROLE.into(),
        },
        ..Default::default()
    }
}

/// Style d'infobulle partagé dans toute l'application.
pub fn infobulle_style(
    palette: Palette,
) -> impl Fn(&iced::Theme) -> iced::widget::container::Style {
    move |_| iced::widget::container::Style {
        background: Some(palette.surface_hover.into()),
        border: iced::Border {
            color: palette.border,
            width: 1.0,
            radius: jetons::RAYON_PETIT.into(),
        },
        shadow: ombre_carte(),
        ..Default::default()
    }
}

/// Bouton d'action principale : accent plein, contraste garanti, survol doux.
pub fn bouton_principal(
    status: iced::widget::button::Status,
    palette: Palette,
) -> iced::widget::button::Style {
    use iced::widget::button::{Status, Style};
    let (fond, bord, texte) = match status {
        Status::Active => (palette.accent, palette.accent, lisible_sur(palette.accent)),
        Status::Hovered => {
            let f = melange(palette.accent, lisible_sur(palette.accent), 0.10);
            (f, f, lisible_sur(f))
        }
        Status::Pressed => {
            let f = melange(palette.accent, palette.background, 0.18);
            (f, f, lisible_sur(f))
        }
        Status::Disabled => (
            alpha(palette.accent, 0.35),
            alpha(palette.accent, 0.25),
            alpha(lisible_sur(palette.accent), 0.65),
        ),
    };
    Style {
        background: Some(fond.into()),
        text_color: texte,
        border: iced::Border {
            color: bord,
            width: 1.0,
            radius: jetons::RAYON_CONTROLE.into(),
        },
        ..Default::default()
    }
}

/// Bouton secondaire : surface calme, lisière nette, réagit au survol.
pub fn bouton_secondaire(
    status: iced::widget::button::Status,
    palette: Palette,
) -> iced::widget::button::Style {
    use iced::widget::button::{Status, Style};
    let (fond, bord, texte) = match status {
        Status::Active => (palette.surface, palette.border, palette.text),
        Status::Hovered => (
            palette.surface_hover,
            melange(palette.border, palette.accent, 0.45),
            palette.text,
        ),
        Status::Pressed => (palette.surface_active, palette.accent, palette.text),
        Status::Disabled => (
            alpha(palette.surface, 0.6),
            alpha(palette.border, 0.5),
            alpha(palette.text_muted, 0.65),
        ),
    };
    Style {
        background: Some(fond.into()),
        text_color: texte,
        border: iced::Border {
            color: bord,
            width: 1.0,
            radius: jetons::RAYON_CONTROLE.into(),
        },
        ..Default::default()
    }
}

/// Bouton discret (fantôme) : transparent au repos, léger halo au survol.
pub fn bouton_discret(
    status: iced::widget::button::Status,
    palette: Palette,
) -> iced::widget::button::Style {
    use iced::widget::button::{Status, Style};
    let (fond, texte) = match status {
        Status::Active => (None, palette.text_muted),
        Status::Hovered => (Some(palette.surface_hover), palette.text),
        Status::Pressed => (Some(palette.surface_active), palette.text),
        Status::Disabled => (None, alpha(palette.text_muted, 0.45)),
    };
    Style {
        background: fond.map(Into::into),
        text_color: texte,
        border: iced::Border {
            radius: jetons::RAYON_PETIT.into(),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Bouton de suppression discret : neutre au repos, teinté de danger au survol.
pub fn bouton_danger(
    status: iced::widget::button::Status,
    palette: Palette,
) -> iced::widget::button::Style {
    use iced::widget::button::{Status, Style};
    let (fond, bord, texte) = match status {
        Status::Active => (None, Color::TRANSPARENT, palette.text_muted),
        Status::Hovered => (
            Some(teinte(palette.surface, palette.danger, 0.16)),
            alpha(palette.danger, 0.65),
            palette.danger,
        ),
        Status::Pressed => (
            Some(teinte(palette.surface, palette.danger, 0.28)),
            palette.danger,
            palette.danger,
        ),
        Status::Disabled => (None, Color::TRANSPARENT, alpha(palette.text_muted, 0.45)),
    };
    Style {
        background: fond.map(Into::into),
        text_color: texte,
        border: iced::Border {
            color: bord,
            width: 1.0,
            radius: jetons::RAYON_CONTROLE.into(),
        },
        ..Default::default()
    }
}

/// Bouton destructif plein (confirmation de suppression).
pub fn bouton_danger_plein(
    status: iced::widget::button::Status,
    palette: Palette,
) -> iced::widget::button::Style {
    use iced::widget::button::{Status, Style};
    let fond = match status {
        Status::Active => palette.danger,
        Status::Hovered => melange(palette.danger, lisible_sur(palette.danger), 0.10),
        Status::Pressed => melange(palette.danger, palette.background, 0.18),
        Status::Disabled => alpha(palette.danger, 0.4),
    };
    Style {
        background: Some(fond.into()),
        text_color: lisible_sur(fond),
        border: iced::Border {
            color: fond,
            width: 1.0,
            radius: jetons::RAYON_CONTROLE.into(),
        },
        ..Default::default()
    }
}

/// Pilule de filtre, d'onglet segmenté ou de bascule d'état.
pub fn bouton_pilule(
    status: iced::widget::button::Status,
    palette: Palette,
    actif: bool,
) -> iced::widget::button::Style {
    use iced::widget::button::{Status, Style};
    let (fond, bord, texte) = if actif {
        let base = teinte(palette.surface, palette.accent, 0.18);
        match status {
            Status::Hovered => (
                teinte(palette.surface, palette.accent, 0.25),
                palette.accent,
                palette.accent,
            ),
            Status::Pressed => (
                teinte(palette.surface, palette.accent, 0.30),
                palette.accent,
                palette.accent,
            ),
            _ => (base, alpha(palette.accent, 0.65), palette.accent),
        }
    } else {
        match status {
            Status::Hovered => (palette.surface_hover, palette.border, palette.text),
            Status::Pressed => (palette.surface_active, palette.border, palette.text),
            Status::Disabled => (
                Color::TRANSPARENT,
                Color::TRANSPARENT,
                alpha(palette.text_muted, 0.5),
            ),
            Status::Active => (Color::TRANSPARENT, Color::TRANSPARENT, palette.text_muted),
        }
    };
    Style {
        background: Some(fond.into()),
        text_color: texte,
        border: iced::Border {
            color: bord,
            width: 1.0,
            radius: jetons::RAYON_CONTROLE.into(),
        },
        ..Default::default()
    }
}

/// Champ de saisie harmonisé : coins arrondis, bordure douce, accent au focus.
pub fn champ_style(
    status: iced::widget::text_input::Status,
    palette: Palette,
) -> iced::widget::text_input::Style {
    use iced::widget::text_input::{Status, Style};
    let (fond, bord) = match status {
        Status::Active => (palette.background, palette.border),
        Status::Hovered => (
            palette.background,
            melange(palette.border, palette.text_muted, 0.35),
        ),
        Status::Focused { .. } => (palette.background, palette.accent),
        Status::Disabled => (palette.surface, alpha(palette.border, 0.5)),
    };
    Style {
        background: fond.into(),
        border: iced::Border {
            color: bord,
            width: if matches!(status, Status::Focused { .. }) {
                1.5
            } else {
                1.0
            },
            radius: jetons::RAYON_CONTROLE.into(),
        },
        icon: palette.text_muted,
        placeholder: palette.text_muted,
        value: palette.text,
        selection: alpha(palette.accent, 0.32),
    }
}

/// Liste déroulante harmonisée avec les champs de saisie.
pub fn selecteur_style(
    status: iced::widget::pick_list::Status,
    palette: Palette,
) -> iced::widget::pick_list::Style {
    use iced::widget::pick_list::{Status, Style};
    let (fond, bord) = match status {
        Status::Active => (palette.background, palette.border),
        Status::Hovered => (
            palette.surface_hover,
            melange(palette.border, palette.accent, 0.45),
        ),
        Status::Opened { .. } => (palette.surface_hover, palette.accent),
    };
    Style {
        text_color: palette.text,
        placeholder_color: palette.text_muted,
        handle_color: palette.text_muted,
        background: fond.into(),
        border: iced::Border {
            color: bord,
            width: 1.0,
            radius: jetons::RAYON_CONTROLE.into(),
        },
    }
}

/// Menu déroulant d'une liste `pick_list` assorti à la palette courante.
pub fn menu_selecteur_style(palette: Palette) -> iced::overlay::menu::Style {
    iced::overlay::menu::Style {
        background: palette.surface.into(),
        border: iced::Border {
            color: palette.border,
            width: 1.0,
            radius: jetons::RAYON_CONTROLE.into(),
        },
        text_color: palette.text,
        selected_text_color: lisible_sur(palette.accent),
        selected_background: palette.accent.into(),
        shadow: ombre_carte(),
    }
}

/// Case à cocher harmonisée : coins arrondis, accent cochée, survol net.
pub fn case_style(
    status: iced::widget::checkbox::Status,
    palette: Palette,
) -> iced::widget::checkbox::Style {
    use iced::widget::checkbox::{Status, Style};
    let (fond, bord, coche, texte) = match status {
        Status::Active { is_checked: true } => (
            palette.accent,
            palette.accent,
            lisible_sur(palette.accent),
            palette.text,
        ),
        Status::Hovered { is_checked: true } => {
            let f = melange(palette.accent, lisible_sur(palette.accent), 0.12);
            (f, f, lisible_sur(f), palette.text)
        }
        Status::Active { is_checked: false } => (
            palette.background,
            palette.border,
            Color::TRANSPARENT,
            palette.text,
        ),
        Status::Hovered { is_checked: false } => (
            palette.surface_hover,
            melange(palette.border, palette.accent, 0.55),
            Color::TRANSPARENT,
            palette.text,
        ),
        Status::Disabled { is_checked } => (
            if is_checked {
                alpha(palette.accent, 0.4)
            } else {
                palette.surface
            },
            alpha(palette.border, 0.5),
            alpha(lisible_sur(palette.accent), 0.65),
            alpha(palette.text_muted, 0.65),
        ),
    };
    Style {
        background: fond.into(),
        icon_color: coche,
        border: iced::Border {
            color: bord,
            width: 1.0,
            radius: 4.0.into(),
        },
        text_color: Some(texte),
    }
}

/// Style unifié d'une ligne interactive dans une liste ou une bulle.
pub fn bouton_liste(
    status: iced::widget::button::Status,
    palette: Palette,
    selection: bool,
) -> iced::widget::button::Style {
    use iced::widget::button::{Status, Style};
    let fond = if selection {
        alpha(palette.accent, 0.16)
    } else if matches!(status, Status::Hovered | Status::Pressed) {
        palette.surface_hover
    } else {
        Color::TRANSPARENT
    };
    Style {
        background: Some(fond.into()),
        text_color: if selection {
            palette.accent
        } else {
            palette.text
        },
        border: iced::Border {
            color: if selection {
                alpha(palette.accent, 0.65)
            } else {
                Color::TRANSPARENT
            },
            width: 1.0,
            radius: jetons::RAYON_CONTROLE.into(),
        },
        ..Default::default()
    }
}

/// Champ de saisie multiligne (`text_editor`) assorti aux champs simples.
pub fn editeur_texte_style(
    status: iced::widget::text_editor::Status,
    palette: Palette,
) -> iced::widget::text_editor::Style {
    use iced::widget::text_editor::{Status, Style};
    let (fond, bord) = match status {
        Status::Active => (palette.background, palette.border),
        Status::Hovered => (
            palette.background,
            melange(palette.border, palette.text_muted, 0.35),
        ),
        Status::Focused { .. } => (palette.background, palette.accent),
        Status::Disabled => (palette.surface, alpha(palette.border, 0.5)),
    };
    Style {
        background: fond.into(),
        border: iced::Border {
            color: bord,
            width: if matches!(status, Status::Focused { .. }) {
                1.5
            } else {
                1.0
            },
            radius: jetons::RAYON_CONTROLE.into(),
        },
        placeholder: palette.text_muted,
        value: palette.text,
        selection: alpha(palette.accent, 0.32),
    }
}

/// Champ de saisie pré-harmonisé (police du thème, corps courant, style unifié).
pub fn champ<'a, M: Clone + 'a>(
    palette: Palette,
    placeholder: &str,
    value: &str,
) -> iced::widget::TextInput<'a, M> {
    iced::widget::text_input(placeholder, value)
        .font(palette.interface)
        .size(jetons::CORPS)
        .padding(jetons::PAD_CHAMP)
        .style(move |_, status| champ_style(status, palette))
}

/// Liste déroulante pré-harmonisée (police du thème, corps courant, menu assorti).
pub fn selecteur<'a, T, L, V, M>(
    palette: Palette,
    options: L,
    selected: Option<V>,
    on_selected: impl Fn(T) -> M + 'a,
) -> iced::widget::PickList<'a, T, L, V, M>
where
    T: ToString + PartialEq + Clone + 'a,
    L: std::borrow::Borrow<[T]> + 'a,
    V: std::borrow::Borrow<T> + 'a,
    M: Clone + 'a,
{
    iced::widget::pick_list(options, selected, on_selected)
        .font(palette.interface)
        .text_size(jetons::CORPS)
        .padding(jetons::PAD_CHAMP)
        .style(move |_, status| selecteur_style(status, palette))
        .menu_style(move |_| menu_selecteur_style(palette))
}

/// Case à cocher pré-harmonisée (police du thème, taille et style unifiés).
pub fn case<'a, M: 'a>(palette: Palette, is_checked: bool) -> iced::widget::Checkbox<'a, M> {
    iced::widget::checkbox(is_checked)
        .font(palette.interface)
        .text_size(jetons::CORPS)
        .size(15.0)
        .spacing(8.0)
        .style(move |_, status| case_style(status, palette))
}

/// Infobulle pré-harmonisée (police du thème, taille `DETAIL`, style commun).
pub fn infobulle<'a, M: 'a>(
    palette: Palette,
    contenu: impl Into<iced::Element<'a, M>>,
    texte: impl iced::widget::text::IntoFragment<'a>,
    position: iced::widget::tooltip::Position,
) -> iced::widget::Tooltip<'a, M> {
    iced::widget::tooltip(
        contenu,
        iced::widget::container(
            palette
                .label(texte)
                .size(jetons::DETAIL)
                .color(palette.text),
        )
        .padding([5, 9])
        .style(infobulle_style(palette)),
        position,
    )
    .gap(6.0)
}

/// En-tête de dialogue épuré : titre demi-gras et sous-titre discret facultatif.
pub fn entete_dialogue<'a, M: 'a>(
    palette: Palette,
    titre: impl iced::widget::text::IntoFragment<'a>,
    sous_titre: Option<impl iced::widget::text::IntoFragment<'a>>,
) -> iced::Element<'a, M> {
    let mut col = iced::widget::column![palette.label_gras(titre).size(jetons::TITRE)].spacing(2);
    if let Some(detail) = sous_titre {
        col = col.push(
            palette
                .label(detail)
                .size(jetons::DETAIL)
                .color(palette.text_muted),
        );
    }
    col.into()
}

/// En-tête de dialogue avec icône d'accent à gauche.
pub fn entete_dialogue_icone<'a, M: 'a>(
    palette: Palette,
    icone: iced::widget::Text<'a, Theme>,
    titre: impl iced::widget::text::IntoFragment<'a>,
    sous_titre: Option<impl iced::widget::text::IntoFragment<'a>>,
) -> iced::Element<'a, M> {
    iced::widget::row![
        icon(icone, 18.0, palette.accent),
        entete_dialogue(palette, titre, sous_titre),
    ]
    .spacing(10)
    .align_y(iced::Alignment::Center)
    .into()
}

/// Bouton d'action principale dans un pied de dialogue (`Enregistrer`, `Insérer`, `Appliquer`…).
pub fn action_principale<'a, M: Clone + 'a>(
    palette: Palette,
    libelle: impl iced::widget::text::IntoFragment<'a>,
    on_press: Option<M>,
) -> iced::Element<'a, M> {
    iced::widget::button(
        palette
            .label_gras(libelle)
            .size(jetons::CORPS)
            .color(lisible_sur(palette.accent)),
    )
    .on_press_maybe(on_press)
    .padding(jetons::PAD_BOUTON)
    .style(move |_, s| bouton_principal(s, palette))
    .into()
}

/// Bouton d'action secondaire dans un pied de dialogue (`Annuler`, `Fermer`…).
pub fn action_secondaire<'a, M: Clone + 'a>(
    palette: Palette,
    libelle: impl iced::widget::text::IntoFragment<'a>,
    on_press: M,
) -> iced::Element<'a, M> {
    iced::widget::button(palette.label(libelle).size(jetons::CORPS))
        .on_press(on_press)
        .padding(jetons::PAD_BOUTON)
        .style(move |_, s| bouton_secondaire(s, palette))
        .into()
}

/// Champ couleur unifié : pastille carrée arrondie `18×18` cliquable (ouvre
/// la roue chromatique) + saisie hexadécimale.
pub fn champ_couleur<'a, M: Clone + 'a>(
    palette: Palette,
    apercu: Color,
    valeur: &str,
    on_ouvrir_roue: M,
    on_input: impl Fn(String) -> M + 'a,
    on_submit: Option<M>,
    invalide: bool,
) -> iced::Element<'a, M> {
    let pastille = infobulle(
        palette,
        iced::widget::button(
            iced::widget::container(iced::widget::Space::new().width(18.0).height(18.0)).style(
                move |_| iced::widget::container::Style {
                    background: Some(apercu.into()),
                    border: iced::Border {
                        color: if invalide {
                            palette.danger
                        } else {
                            palette.border
                        },
                        width: 1.0,
                        radius: jetons::RAYON_PETIT.into(),
                    },
                    ..Default::default()
                },
            ),
        )
        .on_press(on_ouvrir_roue)
        .padding(0)
        .style(|_, _| iced::widget::button::Style::default()),
        "Cliquer pour choisir la couleur",
        iced::widget::tooltip::Position::Top,
    );
    let mut input = champ(palette, "#rrggbb", valeur)
        .on_input(on_input)
        .padding([5, 8])
        .width(iced::Length::Fixed(110.0));
    if let Some(msg) = on_submit {
        input = input.on_submit(msg);
    }
    iced::widget::row![pastille, input]
        .spacing(8)
        .align_y(iced::Alignment::Center)
        .into()
}

/// Bouton d'action destructive discrète dans un pied de dialogue (`Supprimer`…).
pub fn action_danger<'a, M: Clone + 'a>(
    palette: Palette,
    libelle: impl iced::widget::text::IntoFragment<'a>,
    on_press: M,
) -> iced::Element<'a, M> {
    iced::widget::button(
        palette
            .label(libelle)
            .size(jetons::CORPS)
            .color(palette.danger),
    )
    .on_press(on_press)
    .padding(jetons::PAD_BOUTON)
    .style(move |_, s| bouton_danger(s, palette))
    .into()
}

/// Filet horizontal discret entre deux zones.
pub fn separateur_horizontal<'a, M: 'a>(palette: Palette) -> iced::Element<'a, M> {
    iced::widget::rule::horizontal(1)
        .style(move |_| iced::widget::rule::Style {
            color: alpha(palette.border, 0.7),
            radius: 0.0.into(),
            fill_mode: iced::widget::rule::FillMode::Full,
            snap: true,
        })
        .into()
}

/// Filet vertical discret entre deux colonnes.
pub fn separateur_vertical<'a, M: 'a>(palette: Palette) -> iced::Element<'a, M> {
    iced::widget::rule::vertical(1)
        .style(move |_| iced::widget::rule::Style {
            color: alpha(palette.border, 0.7),
            radius: 0.0.into(),
            fill_mode: iced::widget::rule::FillMode::Full,
            snap: true,
        })
        .into()
}

/// Une pastille teintée (statut, compteur, étiquette de projet).
pub fn pastille<'a, M: 'a>(
    palette: Palette,
    texte: impl iced::widget::text::IntoFragment<'a>,
    couleur: Color,
) -> iced::Element<'a, M> {
    iced::widget::container(palette.label(texte).size(jetons::CHAPEAU).color(couleur))
        .padding([2, 7])
        .style(move |_| iced::widget::container::Style {
            background: Some(teinte(palette.surface, couleur, 0.16).into()),
            border: iced::Border {
                color: alpha(couleur, 0.35),
                width: 1.0,
                radius: jetons::RAYON_PILULE.into(),
            },
            ..Default::default()
        })
        .into()
}

/// Une touche de clavier (raccourci dans la palette, l'aide ou l'accueil).
pub fn touche_clavier<'a, M: 'a>(
    palette: Palette,
    texte: impl iced::widget::text::IntoFragment<'a>,
) -> iced::Element<'a, M> {
    iced::widget::container(
        palette
            .label(texte)
            .size(jetons::CHAPEAU)
            .color(palette.text_muted),
    )
    .padding([2, 6])
    .style(move |_| iced::widget::container::Style {
        background: Some(palette.background.into()),
        border: iced::Border {
            color: palette.border,
            width: 1.0,
            radius: jetons::RAYON_PETIT.into(),
        },
        ..Default::default()
    })
    .into()
}

/// Les polices résolues d'un thème.
#[derive(Debug, Clone, Copy)]
pub struct Typography {
    /// Famille de l'interface.
    pub interface: iced::Font,

    /// Famille de l'éditeur.
    pub editor: iced::Font,

    /// Corps du texte de l'éditeur, en pixels.
    pub editor_size: f32,

    /// Interligne de l'éditeur.
    pub line_height: f32,
}

impl Default for Typography {
    fn default() -> Self {
        Self {
            interface: police_interface_defaut(),
            editor: iced::Font::MONOSPACE,
            editor_size: crate::theming::DEFAULT_EDITOR_SIZE,
            line_height: crate::theming::DEFAULT_LINE_HEIGHT,
        }
    }
}

/// L'aspect de l'éditeur, quand un thème le décrit.
#[derive(Debug, Clone)]
pub struct EditorLook {
    /// Les couleurs de l'éditeur.
    pub style: iced_code_editor::Style,

    /// La palette de coloration syntaxique.
    pub syntax: iced_code_editor::SyntaxPalette,
}

/// Un thème prêt à l'emploi : tout ce que l'affichage consomme.
///
/// C'est le seul endroit où un thème de fichier devient des objets d'iced et du
/// widget d'édition. Le reste de l'application ne connaît que ce type, si bien
/// qu'aucun panneau n'a à savoir d'où vient le thème.
pub struct Resolved {
    /// Le thème iced : habille les widgets de la bibliothèque (boutons,
    /// listes, champs de saisie).
    pub iced: iced::Theme,

    /// La palette de nos propres panneaux.
    pub palette: Palette,

    /// Les polices.
    pub typography: Typography,

    /// L'aspect de l'éditeur. `None` : les défauts du widget, ce qui est le cas
    /// des thèmes natifs.
    pub editor: Option<EditorLook>,
}

impl Resolved {
    /// Résout un thème du magasin.
    pub fn of(theme: &crate::theming::Theme) -> Self {
        let Some(file) = &theme.file else {
            // Un thème natif délègue l'aspect de l'éditeur à iced, mais la
            // coloration reste la nôtre : les portées du `.tw` — une note,
            // une citation, une balise — n'existent pas dans le jeu
            // `base16` du widget, et un marqueur reconnu mais non coloré ne
            // se voit pas.
            let iced = match theme.appearance {
                crate::theming::Appearance::Light => iced::Theme::Light,
                crate::theming::Appearance::Dark => iced::Theme::Dark,
            };

            return Self {
                editor: Some(EditorLook {
                    style: iced_code_editor::from_iced_theme(&iced),
                    syntax: palette_native(&iced),
                }),
                palette: Palette::from_theme(&iced),
                iced,
                typography: Typography::default(),
                // Le thème natif garde la main sur l'aspect de l'éditeur,
                // mais la coloration est la nôtre : c'est la seule façon que
                // les marqueurs du `.tw` se voient, quel que soit le thème.
            };
        };

        let colors = &file.colors;

        // iced n'a besoin que des six couleurs cardinales : il en dérive
        // lui-même les nuances de survol, de bordure et de fond de ses propres
        // widgets. Nos panneaux, eux, ont leur propre jeu, plus fin.
        let iced = iced::Theme::custom(
            theme.name.clone(),
            iced::theme::Palette {
                background: colors.background.0,
                text: colors.text.0,
                primary: colors.accent.0,
                success: colors.success(),
                warning: colors.warning(),
                danger: colors.danger(),
            },
        );

        let police_interface = if file
            .fonts
            .interface
            .as_deref()
            .is_some_and(|nom| !nom.trim().is_empty())
        {
            file.fonts.interface_font()
        } else {
            police_interface_defaut()
        };

        let typography = Typography {
            interface: police_interface,
            editor: file.fonts.editor_font(),
            editor_size: file.fonts.editor_size(),
            line_height: file.fonts.line_height(),
        };

        // La police d'interface accompagne les couleurs : tous les textes la
        // lisent au même endroit.
        let palette = Palette {
            interface: typography.interface,
            ..Palette::from_colors(colors)
        };

        Self {
            palette,
            iced,
            typography,
            editor: Some(EditorLook {
                style: editor_style(file),
                syntax: syntax_palette(file),
            }),
        }
    }
}

/// Les couleurs de l'éditeur, déduites des couleurs d'interface.
///
/// Chaque champ de la section `[editor]` est facultatif ; ce qui n'est pas écrit
/// se déduit, pour qu'un thème de cinq lignes reste cohérent au lieu de laisser
/// des zones transparentes ou noires.
fn editor_style(file: &crate::theming::ThemeFile) -> iced_code_editor::Style {
    let colors = &file.colors;
    let editor = &file.editor;
    let pick = |declared: Option<crate::theming::HexColor>, fallback: Color| {
        declared.map(|color| color.0).unwrap_or(fallback)
    };

    // **Le fond de la rédaction est celui de l'application.** `surface` est le
    // ton des *panneaux* (barre latérale, bandeaux) : le donner à la zone de
    // rédaction inversait les deux rôles, et l'éditeur paraissait appartenir à
    // une autre fenêtre que celle qui l'entoure.
    let background = pick(editor.background, colors.background.0);

    iced_code_editor::Style {
        background,
        text_color: pick(editor.text, colors.text.0),
        gutter_background: pick(editor.gutter_background, background),
        gutter_border: pick(editor.line_number, colors.border()),
        line_number_color: pick(editor.line_number, colors.text_muted()),
        scrollbar_background: pick(editor.scrollbar, background),
        scroller_color: alpha(pick(editor.scroller, colors.surface_hover()), 0.4),
        // La ligne courante et la sélection doivent rester **discrètes** : un
        // aplat opaque au milieu du texte gênerait la lecture, ce qui est
        // exactement ce qu'on cherche à éviter dans un éditeur de rédaction.
        current_line_highlight: alpha(pick(editor.current_line, colors.surface_hover()), 0.45),
        whitespace_color: alpha(colors.text_muted(), 0.25),
        indent_guide_color: alpha(colors.border(), 0.6),
        // Les occurrences de recherche sont des repères, pas du texte : elles
        // doivent se voir sans masquer ce qu'elles désignent.
        search_match_color: alpha(pick(editor.search_match, colors.warning()), 0.35),
        search_match_current_color: alpha(pick(editor.search_match_current, colors.accent.0), 0.55),
        selection_color: alpha(pick(editor.selection, colors.surface_active()), 0.55),
        bracket_match_color: alpha(pick(editor.bracket_match, colors.accent.0), 0.4),
        ime_preedit_background_color: alpha(colors.surface_hover(), 0.5),
        // Les repères posés par l'éditeur sur le texte se teintent à
        // l'accent : un signal, pas du texte courant.
        mark_color: colors.accent.0,
    }
}

/// Une couleur rendue translucide.
fn alpha(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}

/// Mélange finement deux couleurs — `poids` de 0 donne `a`, 1 donne `b`.
fn melange_fin(a: Color, b: Color, poids: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * poids,
        g: a.g + (b.g - a.g) * poids,
        b: a.b + (b.b - a.b) * poids,
        a: a.a,
    }
}

/// Les teintes dont la coloration a besoin, quelle que soit leur origine.
///
/// Un thème de fichier les écrit ; un thème natif les prête à iced. La
/// coloration, elle, ne connaît que ces six rôles — c'est ce qui lui permet
/// d'être la même pour les deux, au lieu de dépendre du jeu `base16` du
/// widget.
struct Teintes {
    text: Color,
    fond: Color,
    accent: Color,
    muted: Color,
    success: Color,
    warning: Color,
}

impl Teintes {
    /// Les teintes d'un thème écrit.
    fn d_un_fichier(file: &crate::theming::ThemeFile) -> Self {
        let colors = &file.colors;

        Self {
            text: colors.text.0,
            // Le fond est celui de l'éditeur : c'est sur lui que syntect
            // départage ses règles internes.
            fond: editor_style(file).background,
            accent: colors.accent.0,
            muted: colors.text_muted(),
            success: colors.success(),
            warning: colors.warning(),
        }
    }

    /// Les teintes d'un thème natif : celles d'iced, dérivées comme les
    /// nôtres. Le texte atténué est un mélange du texte et du fond — la
    /// coloration ignore la transparence, un alpha ne l'atténuerait pas.
    fn d_un_theme(theme: &Theme) -> Self {
        let palette = theme.palette();
        let extended = theme.extended_palette();

        Self {
            text: palette.text,
            fond: extended.background.base.color,
            accent: palette.primary,
            muted: extended.background.weak.text,
            success: palette.success,
            warning: palette.warning,
        }
    }

    /// Une couleur déclarée par le thème, ou la teinte déduite.
    fn pick(&self, declared: Option<crate::theming::HexColor>, fallback: Color) -> Color {
        declared.map(|color| color.0).unwrap_or(fallback)
    }
}

/// Les règles de coloration, **dans l'ordre d'application**.
///
/// L'ordre est le point délicat : syntect retient la **dernière** règle qui
/// correspond à la portée, et il compare par préfixe — `constant` correspond
/// aussi bien à `constant.numeric` qu'à `constant.language`. Une règle générale
/// doit donc venir **avant** une règle plus fine, sans quoi la fine ne
/// s'appliquerait jamais : placée avant `constant`, la couleur des nombres
/// serait écrasée par celle des constantes, et un thème qui distingue les deux
/// n'aurait aucun effet visible.
///
/// Chaque rôle a une déduction à partir des couleurs d'interface : un thème qui
/// ne dit rien de la coloration obtient malgré tout une palette cohérente, et
/// non du texte brut.
fn regles(teintes: &Teintes, syntax: &crate::theming::Syntax) -> Vec<iced_code_editor::SyntaxRule> {
    // Général d'abord, spécifique ensuite.
    let rules: Vec<(&str, Color)> = vec![
        ("comment", teintes.pick(syntax.comment, teintes.muted)),
        ("string", teintes.pick(syntax.string, teintes.success)),
        // `keyword` couvre `keyword.control`, `keyword.operator`, etc.
        ("keyword", teintes.pick(syntax.keyword, teintes.accent)),
        ("storage", teintes.pick(syntax.keyword, teintes.accent)),
        // `constant` couvre `constant.numeric`, `constant.language`…
        ("constant", teintes.pick(syntax.constant, teintes.warning)),
        (
            "entity.name.type",
            teintes.pick(syntax.type_name, teintes.warning),
        ),
        (
            "support.type",
            teintes.pick(syntax.type_name, teintes.warning),
        ),
        (
            "storage.type",
            teintes.pick(syntax.type_name, teintes.warning),
        ),
        (
            "variable.function",
            teintes.pick(syntax.function, teintes.accent),
        ),
        (
            "support.function",
            teintes.pick(syntax.function, teintes.accent),
        ),
        (
            "entity.name.function",
            teintes.pick(syntax.function, teintes.accent),
        ),
        (
            "punctuation",
            teintes.pick(syntax.punctuation, teintes.muted),
        ),
        // Spécifiques : après leurs règles générales, donc.
        (
            "constant.numeric",
            teintes.pick(syntax.number, teintes.warning),
        ),
        (
            "keyword.operator",
            teintes.pick(syntax.operator, teintes.muted),
        ),
        // Le balisage Markdown/Typst : titres, emphases, listes et citations.
        (
            "markup.heading",
            teintes.pick(syntax.heading, teintes.accent),
        ),
        ("markup.bold", teintes.pick(syntax.strong, teintes.warning)),
        (
            "markup.italic",
            teintes.pick(syntax.emphasis, teintes.accent),
        ),
        ("markup.list", teintes.pick(syntax.keyword, teintes.accent)),
        ("markup.quote", teintes.pick(syntax.comment, teintes.muted)),
        ("markup.raw", teintes.pick(syntax.raw, teintes.success)),
        (
            "markup.underline.link",
            teintes.pick(syntax.link, teintes.accent),
        ),
        // Le `.tw` tel qu'il s'écrit : une note, une citation et son
        // localisateur, une balise, un saut de page, un échappement.
        (
            "markup.other.note",
            teintes.pick(syntax.note, teintes.muted),
        ),
        (
            "entity.name.label.citation",
            teintes.pick(syntax.citation, teintes.accent),
        ),
        (
            "constant.other.citation.locator",
            teintes.pick(syntax.number, teintes.warning),
        ),
        ("entity.name.tag", teintes.pick(syntax.tag, teintes.warning)),
        (
            "variable.parameter.tag",
            teintes.pick(syntax.operator, teintes.muted),
        ),
        (
            "markup.other.pagebreak",
            teintes.pick(syntax.keyword, teintes.accent),
        ),
        (
            "constant.character.escape",
            teintes.pick(syntax.constant, teintes.warning),
        ),
    ];

    rules
        .into_iter()
        .map(|(selector, color)| iced_code_editor::SyntaxRule {
            selector: selector.to_string(),
            color,
        })
        .collect()
}

/// La palette de coloration d'un thème écrit.
fn syntax_palette(file: &crate::theming::ThemeFile) -> iced_code_editor::SyntaxPalette {
    let teintes = Teintes::d_un_fichier(file);

    iced_code_editor::SyntaxPalette {
        text: teintes.pick(file.syntax.text, teintes.text),
        background: teintes.fond,
        rules: regles(&teintes, &file.syntax),
    }
}

/// La couleur d'une portée TextMate dans une palette.
///
/// La **dernière** règle qui couvre la portée l'emporte, par préfixe de
/// sélecteur — c'est la règle du moteur : `punctuation` couvre
/// `punctuation.definition.note.begin.tw`. Une portée que rien ne couvre
/// garde la couleur du texte.
pub(crate) fn couleur_de_portee(palette: &iced_code_editor::SyntaxPalette, portee: &str) -> Color {
    palette
        .rules
        .iter()
        .rev()
        .find(|regle| {
            portee == regle.selector || portee.starts_with(&format!("{}.", regle.selector))
        })
        .map(|regle| regle.color)
        .unwrap_or(palette.text)
}

/// La palette de coloration d'un thème natif.
///
/// Sans elle, le widget retomberait sur le jeu `base16` du moteur : les
/// portées du `.tw` — une note, une citation, une balise — n'y ont pas de
/// règle, et reconnaître un marqueur sans le colorer ne se voit pas.
fn palette_native(theme: &Theme) -> iced_code_editor::SyntaxPalette {
    let teintes = Teintes::d_un_theme(theme);

    iced_code_editor::SyntaxPalette {
        text: teintes.text,
        background: teintes.fond,
        rules: regles(&teintes, &crate::theming::Syntax::default()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un thème minimal, avec les quatre couleurs obligatoires.
    const MINIMAL: &str = r##"
[meta]
name = "Essai"
appearance = "dark"

[colors]
background = "#1e1e2e"
surface = "#181825"
text = "#cdd6f4"
accent = "#89b4fa"
"##;

    /// **La zone de rédaction prend le ton de l'application**, et le tour qui
    /// l'entoure celui des panneaux.
    ///
    /// Les deux rôles étaient inversés : `surface` — le ton des panneaux, dans
    /// un thème comme dans la documentation — était donné à la rédaction, si
    /// bien que l'éditeur paraissait appartenir à une autre fenêtre que la
    /// sienne. Et comme c'est leur **différence** qui rend les marges de la page
    /// visibles, les deux tons doivent rester distincts : l'invariant est donc
    /// vérifié ici.
    #[test]
    fn the_writing_area_takes_the_application_tone() {
        let file = crate::theming::ThemeFile::parse(MINIMAL, None).expect("thème valide");

        assert_eq!(
            editor_style(&file).background,
            file.colors.background.0,
            "la rédaction doit prendre le fond de l'application, pas celui des panneaux"
        );

        assert_ne!(
            file.colors.background.0, file.colors.surface.0,
            "les deux tons doivent différer, sinon les marges disparaissent"
        );
    }

    /// Les constructions du `.tw` ont leur rôle dans la palette : une note,
    /// une clé de citation, une balise, un saut de page. Sans règle, ces
    /// portées retomberaient sur le texte ordinaire — la grammaire les
    /// reconnaîtrait sans que rien ne se voie.
    #[test]
    fn la_coloration_du_tw_a_ses_roles() {
        let fichier = crate::theming::ThemeFile::parse(MINIMAL, None).expect("thème valide");
        let palette = syntax_palette(&fichier);

        let couleur = |selecteur: &str| {
            palette
                .rules
                .iter()
                .find(|regle| regle.selector == selecteur)
                .map(|regle| regle.color)
        };

        for selecteur in [
            "markup.other.note",
            "entity.name.label.citation",
            "entity.name.tag",
            "markup.other.pagebreak",
            "constant.character.escape",
        ] {
            let teinte =
                couleur(selecteur).unwrap_or_else(|| panic!("la règle {selecteur} existe"));
            assert_ne!(
                teinte, palette.text,
                "{selecteur} doit se distinguer du texte ordinaire"
            );
            assert_ne!(
                teinte, palette.background,
                "{selecteur} doit se lire sur le fond"
            );
        }
    }

    /// Un thème natif reçoit lui aussi la palette du `.tw`.
    ///
    /// Sans elle, le widget retombait sur `base16`, qui ne connaît ni une
    /// note de bas de page ni une balise : la grammaire les reconnaissait
    /// sans que rien ne se voie.
    /// L'aperçu du thème prend la couleur de la dernière règle qui couvre la
    /// portée — celle que le moteur appliquerait au texte.
    #[test]
    fn la_couleur_d_une_portee_suit_la_derniere_regle() {
        let fichier = crate::theming::ThemeFile::parse(MINIMAL, None).expect("thème valide");
        let palette = syntax_palette(&fichier);

        assert_ne!(
            couleur_de_portee(&palette, "markup.heading"),
            palette.text,
            "un titre a sa propre règle"
        );
        assert_eq!(
            couleur_de_portee(&palette, "punctuation.definition.note.begin.tw"),
            couleur_de_portee(&palette, "punctuation"),
            "la règle générale couvre ses portées fines"
        );
        assert_eq!(
            couleur_de_portee(&palette, "une.portee.inconnue"),
            palette.text,
            "une portée sans règle garde la couleur du texte"
        );
    }

    #[test]
    fn un_theme_natif_recoit_la_palette_du_tw() {
        let resolved = Resolved::of(&crate::theming::natives()[0]);
        let look = resolved.editor.expect("un thème natif a sa palette");

        for selecteur in [
            "markup.other.note",
            "entity.name.label.citation",
            "entity.name.tag",
            "markup.other.pagebreak",
        ] {
            assert!(
                look.syntax
                    .rules
                    .iter()
                    .any(|regle| regle.selector == selecteur),
                "le rôle {selecteur} manque à la palette native"
            );
        }

        assert_ne!(
            look.syntax.text, look.syntax.background,
            "le texte doit se lire sur le fond"
        );
    }

    #[test]
    fn theme_mode_cycles_through_all_three() {
        let mode = ThemeMode::System;

        let visited = [
            mode,
            mode.next(),
            mode.next().next(),
            mode.next().next().next(),
        ];

        assert_eq!(
            visited,
            [
                ThemeMode::System,
                ThemeMode::Light,
                ThemeMode::Dark,
                ThemeMode::System,
            ],
            "le cycle doit revenir à son point de départ"
        );
    }

    /// Une préférence système absente retombe sur le sombre : c'est le thème
    /// historique de l'application, et le plus lisible pour de la rédaction.
    #[test]
    fn a_silent_system_falls_back_to_dark() {
        assert_eq!(
            ThemeMode::System.appearance(None),
            crate::theming::Appearance::Dark
        );
    }

    #[test]
    fn lisible_sur_respecte_wcag_solarized_lumiere() {
        let solarized_bleu = Color::from_rgb8(0x26, 0x8b, 0xd2);
        let texte = lisible_sur(solarized_bleu);
        let ratio = ratio_contraste(solarized_bleu, texte);
        assert!(
            ratio >= 4.5,
            "contraste insuffisant sur Solarized bleu : {ratio:.2}:1"
        );
    }

    /// Un choix explicite l'emporte sur ce que dit le système.
    #[test]
    fn an_explicit_mode_overrides_the_system() {
        assert_eq!(
            ThemeMode::Light.appearance(Some(iced::theme::Mode::Dark)),
            crate::theming::Appearance::Light
        );
        assert_eq!(
            ThemeMode::Dark.appearance(Some(iced::theme::Mode::Light)),
            crate::theming::Appearance::Dark
        );
    }

    /// En mode système, c'est bien le système qui décide.
    #[test]
    fn the_system_mode_follows_the_system() {
        assert_eq!(
            ThemeMode::System.appearance(Some(iced::theme::Mode::Light)),
            crate::theming::Appearance::Light
        );
        assert_eq!(
            ThemeMode::System.appearance(Some(iced::theme::Mode::Dark)),
            crate::theming::Appearance::Dark
        );
    }

    /// Les deux thèmes doivent produire une palette exploitable : c'est ce qui
    /// garantit qu'aucun panneau ne dépende de couleurs codées en dur.
    #[test]
    fn palette_is_derivable_from_both_themes() {
        for theme in [Theme::Light, Theme::Dark] {
            let palette = Palette::from_theme(&theme);

            assert_eq!(palette.text, theme.palette().text);
            assert_eq!(palette.accent, theme.palette().primary);
            assert_eq!(palette.danger, theme.palette().danger);
        }
    }

    /// Le fond de l'application et le fond de panneau doivent différer.
    ///
    /// C'est cette différence qui fait apparaître la zone de rédaction comme une
    /// page — et donc ses marges. Sur deux teintes identiques, la marge existe
    /// en géométrie mais reste invisible ; c'est précisément ce qui la rendait
    /// imperceptible.
    #[test]
    fn background_and_surface_differ() {
        for theme in [Theme::Light, Theme::Dark] {
            let palette = Palette::from_theme(&theme);

            assert_ne!(
                palette.background, palette.surface,
                "la page ne se détacherait pas du fond en thème {theme:?}"
            );
        }
    }

    /// Les deux thèmes doivent se distinguer : si clair et sombre donnaient la
    /// même couleur de fond de panneau, suivre le système ne servirait à rien.
    #[test]
    fn light_and_dark_palettes_differ() {
        let light = Palette::from_theme(&Theme::Light);
        let dark = Palette::from_theme(&Theme::Dark);

        assert_ne!(light.surface, dark.surface);
        assert_ne!(light.text, dark.text);
    }

    #[test]
    fn lisible_sur_choisit_un_texte_contraste() {
        let clair = Color::from_rgb(0.95, 0.93, 0.88);
        let sombre = Color::from_rgb(0.12, 0.14, 0.18);

        assert!(lisible_sur(clair).r < 0.25, "texte sombre sur fond clair");
        assert!(lisible_sur(sombre).r > 0.85, "texte clair sur fond sombre");
    }

    #[test]
    fn bouton_principal_reste_contraste_sur_tous_les_themes_natifs() {
        for theme in [Theme::Light, Theme::Dark] {
            let palette = Palette::from_theme(&theme);
            let style = bouton_principal(iced::widget::button::Status::Active, palette);
            assert_eq!(style.background, Some(palette.accent.into()));
            assert_ne!(style.text_color, palette.accent);
        }
    }
}
