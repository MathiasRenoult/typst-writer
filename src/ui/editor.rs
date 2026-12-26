use crate::app::{Message, State};

use crate::editor::completion::Completion;
use crate::ui::theme::Palette;

use iced::advanced::layout::{self, Limits};
use iced::advanced::overlay;
use iced::advanced::widget::Tree;
use iced::advanced::{Clipboard, Layout, Shell, Widget};
use iced::widget::{button, column, container, row, sensor};
use iced::{Element, Event, Fill, Length, Padding, Rectangle, Size, Vector, alignment, mouse};

/// Mesure de lecture : la largeur maximale du texte, en pixels.
///
/// Environ 75 caractères à la police monospace de l'éditeur (un caractère
/// occupe ≈ 0,6 fois la taille du texte). Au-delà, retrouver le début de la
/// ligne suivante demande à l'œil un repérage qui coûte à la lecture ; en
/// deçà, la ligne se coupe trop souvent.
const MEASURE: f32 = 760.0;

/// Marge latérale minimale.
///
/// Elle n'a d'effet que si le panneau est plus étroit que la mesure ; sinon
/// c'est la mesure elle-même qui laisse du blanc de chaque côté.
const SIDE_MARGIN: f32 = 40.0;

/// Marge en haut du texte : respirer avant la première ligne.
const TOP_MARGIN: f32 = 28.0;

#[allow(dead_code)] // Rebranché par la complétion locale (feuille de route).
/// Largeur de la liste de complétion.
const COMPLETION_WIDTH: f32 = 320.0;

/// Hauteur approximative d'une ligne de la liste, en pixels.
///
/// C'est une **estimation**, et elle suffit : la place calculée est bornée au
/// panneau, donc une imprécision ne peut pas faire sortir la liste de l'écran.
const COMPLETION_ROW: f32 = 28.0;

/// Combien d'éléments la liste montre d'un coup.
const COMPLETION_VISIBLE: usize = 8;

fn empty_completion_message(trigger: char, items_empty: bool, awaiting: bool) -> &'static str {
    if awaiting {
        return "Recherche des suggestions…";
    }

    if trigger == crate::editor::completion::CITATION {
        if items_empty {
            "Aucune référence dans le projet"
        } else {
            "Aucune référence correspondante"
        }
    } else if items_empty {
        "Aucune suggestion disponible"
    } else {
        "Aucune suggestion correspondante"
    }
}

/// Marge en bas : de quoi voir venir la suite sans que le texte touche le bord.
const BOTTOM_MARGIN: f32 = 64.0;

#[allow(dead_code)] // Rebranché par la complétion locale (feuille de route).
/// Combien de lignes un survol montre au plus.
///
/// Un survol est une réponse courte, pas une page de documentation : au-delà, il
/// couvrirait le texte qu'on est en train d'écrire.
const HOVER_LINES: usize = 12;

/// L'ancrage d'une bulle : près du curseur, ou exactement au point cliqué.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Placement {
    AutourDuCurseur,
    AuPoint,
}

/// Ce qui flotte au-dessus de l'éditeur : le composeur, un survol, ou le
/// menu contextuel.
struct Bulle<'a> {
    contenu: Element<'a, Message>,
    /// Coin haut-gauche, en coordonnées de la vue de l'éditeur.
    position: iced::Point,
    placement: Placement,
}

/// L'éditeur, et ce qui flotte au-dessus de lui.
///
/// Le recouvrement est un véritable `overlay` iced, pas un enfant de pile.
/// Deux conséquences, mesurées l'une contre l'autre :
///
/// - il ne participe pas à la mise en page : ouvrir la liste ne fait pas
///   repartir le défilement de l'éditeur de zéro, et l'arbre n'a plus à garder
///   une forme invariable pour préserver ce défilement ;
/// - iced lui donne les événements d'abord, mais ne les retire à la base que là
///   où la bulle est réellement interactive (ses boutons). Un clic hors de la
///   bulle tombe donc dans l'éditeur, et le placement du curseur reste, de bout
///   en bout, l'affaire de l'éditeur.
struct EditorOverlay<'a> {
    editor: Element<'a, Message>,
    bulle: Option<Bulle<'a>>,
    /// Le menu contextuel, au point exact du clic.
    menu: Option<Bulle<'a>>,
    /// Une fenêtre est ouverte : l'éditeur ne reçoit plus le pointeur.
    bloquee: bool,
}

/// Ce que la bulle doit montrer, et où.
///
/// Elle porte le composeur de citation, et le survol d'une référence
/// biblique (tinymist). Le composeur est posé près du curseur, sans voile.
fn bulle(state: &State, palette: Palette) -> Option<Bulle<'_>> {
    // Le composeur de citation : une bulle près du curseur, sans voile. Le
    // texte reste visible et cliquable derrière elle.
    if let Some(composeur) = state.composeur.as_ref() {
        return Some(Bulle {
            contenu: crate::ui::completion::contenu_composeur(
                composeur,
                palette,
                state.editor.is_intermediate(),
            ),
            position: state.editor.cursor_view_position(),
            placement: Placement::AutourDuCurseur,
        });
    }

    // L'autocomplétion en ligne des balises personnes (`{{p …`).
    if let Some(completion) = state.plugins.personnes.completion.as_ref() {
        return Some(Bulle {
            contenu: crate::ui::personne_completion::contenu(completion, palette),
            position: state.editor.cursor_view_position(),
            placement: Placement::AutourDuCurseur,
        });
    }

    // Infobulle dynamique Wiktionnaire (ouverte par clic droit sur n'importe quel mot).
    if let Some(info) = state.wiktionnaire_infobulle.as_ref() {
        return Some(Bulle {
            contenu: contenu_wiktionnaire(info, palette),
            position: info.position,
            placement: Placement::AuPoint,
        });
    }

    // Le survol d'une référence biblique (avec Ctrl tenu) : aperçu compact
    // borné aux cinq premiers versets du passage.
    if let Some((point, reference)) = state.plugins.bible.survol.as_ref() {
        let contenu = crate::plugins::bible::domaine::extrait_limite(
            std::slice::from_ref(reference),
            state.plugins.bible.traduction,
            Some(5),
        );
        let boite = container(
            palette
                .label(contenu)
                .size(crate::ui::theme::jetons::CORPS)
                .color(palette.text),
        )
        .padding(10)
        .width(Length::Fixed(420.0))
        .style(crate::ui::theme::panneau(palette));
        return Some(Bulle {
            contenu: boite.into(),
            position: *point,
            placement: Placement::AutourDuCurseur,
        });
    }
    // ÉPREUVE : une bulle de forme connue, sans rien à proposer.
    if crate::app::epreuves::menu_ouvert() {
        let essai = container(
            column![
                palette
                    .label("premier essai")
                    .size(crate::ui::theme::jetons::SAILLANT),
                palette
                    .label("deuxieme essai")
                    .size(crate::ui::theme::jetons::SAILLANT),
                palette
                    .label("troisieme essai")
                    .size(crate::ui::theme::jetons::SAILLANT),
            ]
            .spacing(4.0),
        )
        .padding(8)
        .style(crate::ui::theme::panneau(palette));

        return Some(Bulle {
            contenu: essai.into(),
            position: iced::Point::new(80.0, 80.0),
            placement: Placement::AutourDuCurseur,
        });
    }

    None
}

/// Le menu contextuel, quand il est ouvert : sa position est celle du clic
/// dans la vue de rédaction, pas une coordonnée approximative de fenêtre.
fn menu(state: &State) -> Option<Bulle<'_>> {
    let menu = state.menu_contextuel.as_ref()?;
    Some(Bulle {
        contenu: crate::ui::menu_contextuel::carte(state)?,
        position: menu.position,
        placement: Placement::AuPoint,
    })
}

fn contenu_wiktionnaire<'a>(
    info: &'a crate::editor::wiktionnaire::InfobulleWiktionnaire,
    palette: Palette,
) -> Element<'a, Message> {
    use crate::editor::wiktionnaire::EtatWiktionnaire;
    use crate::ui::theme;
    use iced::widget::{Space, scrollable};

    let mot_pour_wiki = info.mot.clone();
    let entete = row![
        palette
            .label_gras(info.mot.clone())
            .size(theme::jetons::SAILLANT)
            .color(palette.text),
        theme::pastille(
            palette,
            info.langue.code_wiktionnaire().to_uppercase(),
            palette.accent,
        ),
        Space::new().width(Length::Fill),
        theme::infobulle(
            palette,
            button(theme::icon(
                lucide_icons::iced::icon_external_link::<iced::Theme>(),
                13.0,
                palette.text_muted,
            ))
            .on_press(Message::OrthographeWiktionnaire(mot_pour_wiki))
            .padding(4)
            .style(move |_, s| theme::bouton_discret(s, palette)),
            "Ouvrir la page Wiktionnaire",
            iced::widget::tooltip::Position::Top,
        ),
        button(theme::icon(
            lucide_icons::iced::icon_x::<iced::Theme>(),
            13.0,
            palette.text_muted,
        ))
        .on_press(Message::WiktionnaireFermer)
        .padding(4)
        .style(move |_, s| theme::bouton_discret(s, palette)),
    ]
    .spacing(6)
    .align_y(alignment::Vertical::Center);

    let corps: Element<'a, Message> = match &info.etat {
        EtatWiktionnaire::EnChargement => palette
            .label("Recherche sur le Wiktionnaire…")
            .size(theme::jetons::DETAIL)
            .color(palette.text_muted)
            .into(),
        EtatWiktionnaire::Introuvable => column![
            palette
                .label(format!(
                    "Aucune définition trouvée pour « {} » ({}).",
                    info.mot,
                    info.langue.libelle()
                ))
                .size(theme::jetons::DETAIL)
                .color(palette.text_muted),
            button(
                row![
                    theme::icon(
                        lucide_icons::iced::icon_external_link::<iced::Theme>(),
                        12.0,
                        palette.accent,
                    ),
                    palette
                        .label("Ouvrir la page Wiktionnaire")
                        .size(theme::jetons::DETAIL)
                        .color(palette.accent),
                ]
                .spacing(6)
                .align_y(alignment::Vertical::Center),
            )
            .on_press(Message::OrthographeWiktionnaire(info.mot.clone()))
            .padding([4, 8])
            .style(move |_, s| theme::bouton_discret(s, palette)),
        ]
        .spacing(8)
        .into(),
        EtatWiktionnaire::Erreur(err) => column![
            palette
                .label(err.clone())
                .size(theme::jetons::DETAIL)
                .color(palette.warning),
            button(
                row![
                    theme::icon(
                        lucide_icons::iced::icon_external_link::<iced::Theme>(),
                        12.0,
                        palette.accent,
                    ),
                    palette
                        .label("Ouvrir la page Wiktionnaire")
                        .size(theme::jetons::DETAIL)
                        .color(palette.accent),
                ]
                .spacing(6)
                .align_y(alignment::Vertical::Center),
            )
            .on_press(Message::OrthographeWiktionnaire(info.mot.clone()))
            .padding([4, 8])
            .style(move |_, s| theme::bouton_discret(s, palette)),
        ]
        .spacing(8)
        .into(),
        EtatWiktionnaire::Trouve(def) => {
            let mut blocs = column![].spacing(8);
            for entree in &def.entrees {
                let mut bloc = column![
                    palette
                        .label_gras(entree.categorie.clone())
                        .size(theme::jetons::DETAIL)
                        .color(palette.accent),
                ]
                .spacing(3);
                for (i, d) in entree.definitions.iter().enumerate() {
                    bloc = bloc.push(
                        row![
                            palette
                                .label(format!("{}.", i + 1))
                                .size(theme::jetons::DETAIL)
                                .color(palette.text_muted),
                            palette
                                .label(d.clone())
                                .size(theme::jetons::DETAIL)
                                .color(palette.text)
                                .width(Length::Fill),
                        ]
                        .spacing(5)
                        .align_y(alignment::Vertical::Top),
                    );
                }
                blocs = blocs.push(bloc);
            }
            blocs = blocs.push(theme::separateur_horizontal(palette)).push(
                button(
                    row![
                        theme::icon(
                            lucide_icons::iced::icon_external_link::<iced::Theme>(),
                            12.0,
                            palette.text_muted,
                        ),
                        palette
                            .label("Voir l'article complet sur le Wiktionnaire")
                            .size(theme::jetons::CHAPEAU)
                            .color(palette.text_muted),
                    ]
                    .spacing(6)
                    .align_y(alignment::Vertical::Center),
                )
                .on_press(Message::OrthographeWiktionnaire(info.mot.clone()))
                .padding([3, 6])
                .style(move |_, s| theme::bouton_discret(s, palette)),
            );
            scrollable(blocs).height(Length::Shrink).into()
        }
    };

    container(
        column![entete, theme::separateur_horizontal(palette), corps]
            .spacing(8)
            .width(Length::Fixed(348.0)),
    )
    .padding(10)
    .max_height(320.0)
    .style(crate::ui::theme::panneau(palette))
    .into()
}

impl<'a> Widget<Message, iced::Theme, iced::Renderer> for EditorOverlay<'a> {
    fn size(&self) -> Size<Length> {
        self.editor.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.editor.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &Limits,
    ) -> layout::Node {
        self.editor
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn children(&self) -> Vec<Tree> {
        let vide: Element<'_, Message> = iced::widget::Space::new()
            .width(Length::Fixed(0.0))
            .height(Length::Fixed(0.0))
            .into();

        let bulle = match &self.bulle {
            Some(bulle) => &bulle.contenu,
            None => &vide,
        };

        let menu = match &self.menu {
            Some(menu) => &menu.contenu,
            None => &vide,
        };

        vec![Tree::new(&self.editor), Tree::new(bulle), Tree::new(menu)]
    }

    fn diff(&self, tree: &mut Tree) {
        let vide: Element<'_, Message> = iced::widget::Space::new()
            .width(Length::Fixed(0.0))
            .height(Length::Fixed(0.0))
            .into();

        let bulle = match &self.bulle {
            Some(bulle) => &bulle.contenu,
            None => &vide,
        };

        let menu = match &self.menu {
            Some(menu) => &menu.contenu,
            None => &vide,
        };

        tree.diff_children(&[self.editor.as_widget(), bulle.as_widget(), menu.as_widget()]);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if self.bloquee {
            return;
        }

        self.editor.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &iced::advanced::renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.editor.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if self.bloquee {
            return mouse::Interaction::Idle;
        }

        self.editor.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn iced::advanced::widget::Operation,
    ) {
        self.editor
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, iced::Theme, iced::Renderer>> {
        // Les recouvrements de l'éditeur d'abord : les perdre, c'est perdre
        // ses propres panneaux. Puis la bulle, à sa place absolue — les
        // deux vivent dans un même groupe, comme le fait le `tooltip`
        // d'iced.
        let mut enfants = Vec::new();

        let (premier, reste) = tree.children.split_at_mut(1);
        let (arbre_bulle, arbre_menu) = reste.split_at_mut(1);

        let editeur = self.editor.as_widget_mut().overlay(
            &mut premier[0],
            layout,
            renderer,
            viewport,
            translation,
        );

        enfants.extend(editeur);

        if let Some(bulle) = self.bulle.as_mut() {
            enfants.push(overlay::Element::new(Box::new(BulleRecouvrement {
                contenu: &mut bulle.contenu,
                arbre: &mut arbre_bulle[0],
                position: layout.position()
                    + translation
                    + Vector::new(bulle.position.x, bulle.position.y),
                placement: bulle.placement,
            })));
        }

        if let Some(menu) = self.menu.as_mut() {
            enfants.push(overlay::Element::new(Box::new(BulleRecouvrement {
                contenu: &mut menu.contenu,
                arbre: &mut arbre_menu[0],
                position: layout.position()
                    + translation
                    + Vector::new(menu.position.x, menu.position.y),
                placement: menu.placement,
            })));
        }

        if enfants.is_empty() {
            None
        } else {
            Some(overlay::Group::with_children(enfants).overlay())
        }
    }
}

impl<'a> From<EditorOverlay<'a>> for Element<'a, Message> {
    fn from(widget: EditorOverlay<'a>) -> Self {
        Element::new(widget)
    }
}

/// Le coin haut-gauche de la bulle : au-dessus du texte et centrée, ou en
/// dessous quand le haut manque de place ; toujours dans la fenêtre.
///
/// Le choix se fait sur la place réellement disponible, **pas** seulement sur
/// le bord supérieur : une bulle près du bas qui basculait sous le curseur
/// était ensuite ramenée par le `clamp` et restait collée au bas de l'écran.
fn position_bulle(position: iced::Point, size: Size, bounds: Size) -> iced::Point {
    const MARGE: f32 = 12.0;

    let au_dessus = position.y - size.height - MARGE;
    let en_dessous = position.y + MARGE;
    let y = if au_dessus >= MARGE {
        au_dessus
    } else if en_dessous + size.height <= bounds.height - MARGE {
        en_dessous
    } else if position.y > bounds.height / 2.0 {
        // Les deux côtés manquent de place : garder la bulle au-dessus du
        // texte, puis la borner à la fenêtre.
        au_dessus
    } else {
        en_dessous
    };

    let x = position.x - size.width / 2.0;

    iced::Point::new(
        x.clamp(0.0, (bounds.width - size.width).max(0.0)),
        y.clamp(0.0, (bounds.height - size.height).max(0.0)),
    )
}

/// Le point exact du clic, sans décalage ni centrage : le menu s'ouvre
/// là où le curseur de la souris se trouve, puis reste dans la fenêtre.
fn position_au_point(position: iced::Point, size: Size, bounds: Size) -> iced::Point {
    iced::Point::new(
        position.x.clamp(0.0, (bounds.width - size.width).max(0.0)),
        position
            .y
            .clamp(0.0, (bounds.height - size.height).max(0.0)),
    )
}

/// Le recouvrement lui-même : la bulle, dessinée à une place absolue.
struct BulleRecouvrement<'a, 'b> {
    contenu: &'b mut Element<'a, Message>,
    arbre: &'b mut Tree,
    /// Coin haut-gauche, en coordonnées absolues de la fenêtre.
    position: iced::Point,
    placement: Placement,
}

impl overlay::Overlay<Message, iced::Theme, iced::Renderer> for BulleRecouvrement<'_, '_> {
    fn layout(&mut self, renderer: &iced::Renderer, bounds: Size) -> layout::Node {
        let contenu = self.contenu.as_widget_mut().layout(
            self.arbre,
            renderer,
            &Limits::new(Size::ZERO, bounds),
        );

        let size = contenu.bounds().size();
        let position = match self.placement {
            Placement::AutourDuCurseur => position_bulle(self.position, size, bounds),
            Placement::AuPoint => position_au_point(self.position, size, bounds),
        };

        layout::Node::with_children(size, vec![contenu])
            .translate(Vector::new(position.x, position.y))
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &iced::advanced::renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.contenu.as_widget().draw(
            self.arbre,
            renderer,
            theme,
            style,
            layout.children().next().unwrap(),
            cursor,
            &Rectangle::with_size(Size::INFINITE),
        );
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        self.contenu.as_widget_mut().update(
            self.arbre,
            event,
            layout.children().next().unwrap(),
            cursor,
            renderer,
            clipboard,
            shell,
            &Rectangle::with_size(Size::INFINITE),
        );

        // Un clic ou un défilement à l'intérieur de la bulle ne doit jamais
        // traverser jusqu'à l'éditeur derrière elle (sinon cliquer sur son
        // fond ou son en-tête fermerait immédiatement le composeur).
        if !shell.is_event_captured()
            && cursor.is_over(layout.bounds())
            && matches!(
                event,
                Event::Mouse(
                    mouse::Event::ButtonPressed(_)
                        | mouse::Event::ButtonReleased(_)
                        | mouse::Event::WheelScrolled { .. }
                )
            )
        {
            shell.capture_event();
        }
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn iced::advanced::widget::Operation,
    ) {
        self.contenu.as_widget_mut().operate(
            self.arbre,
            layout.children().next().unwrap(),
            renderer,
            operation,
        );
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.contenu.as_widget().mouse_interaction(
            self.arbre,
            layout.children().next().unwrap(),
            cursor,
            &Rectangle::with_size(Size::INFINITE),
            renderer,
        )
    }
}

/// La zone de rédaction.
///
/// Le texte est borné par la mesure et centré dans le panneau : c'est ce qui
/// donne à l'éditeur des marges latérales sur une fenêtre large, et ce qui
/// borne le retour à la ligne à une longueur lisible.
pub fn view(state: &State) -> Element<'_, Message> {
    vue(state, &state.editor, true)
}

pub fn vue<'a>(
    state: &'a State,
    source: &'a crate::editor::EditorState,
    active: bool,
) -> Element<'a, Message> {
    let palette = state.resolved.palette;
    let editor = source.editor.view().map(Message::Editor);
    // La taille réelle du widget n'est pas connue du modèle : le `Sensor`
    // la lui rend après la disposition. Sans elle, le rendu peut garder la
    // hauteur ou la largeur d'avant un redimensionnement et laisser les
    // dernières lignes invisibles.
    let editor: Element<'_, Message> = sensor::Sensor::new(editor)
        .on_show(Message::EditeurViewport)
        .on_resize(Message::EditeurViewport)
        .into();
    let bloquee = crate::app::pointeur_bloque(state);
    let bulle = if active && !bloquee {
        bulle(state, palette)
    } else {
        None
    };
    let menu = if active && !bloquee {
        menu(state)
    } else {
        None
    };
    crate::app::epreuves::note_vue(source.editor.viewport_scroll(), bulle.is_some());

    let page = container(EditorOverlay {
        editor,
        bulle,
        menu,
        bloquee,
    })
    .width(Fill)
    .height(Fill)
    .max_width(MEASURE);

    // La zone de rédaction se détache sur le fond de l'application : sans
    // cette différence de teinte, la marge existe en géométrie mais reste
    // invisible — on ne voit pas de marge sur un fond uniforme.
    container(page)
        .width(Fill)
        .height(Fill)
        .align_x(alignment::Horizontal::Center)
        .padding(Padding {
            top: TOP_MARGIN,
            right: SIDE_MARGIN,
            bottom: BOTTOM_MARGIN,
            left: SIDE_MARGIN,
        })
        // **Le cadre de la rédaction est de la rédaction.** Lui donner le ton
        // des panneaux dessinait une bande sombre tout autour du texte, et
        // l'éditeur paraissait posé sur le fond de l'application au lieu d'y
        // être. La zone de rédaction et son cadre portent donc la même teinte —
        // celle du fond de l'application — et il n'y a plus de couture. Les
        // panneaux gardent la leur : ce sont eux qui se détachent, et non le
        // texte.
        .style(move |_| container::Style {
            background: Some(palette.background.into()),
            ..Default::default()
        })
        .into()
}

#[allow(dead_code)] // Rebranché par la complétion locale (feuille de route).
/// Les premières lignes d'un texte, empruntées et non copiées.
///
/// Le survol d'un symbole de tinymist peut être long ; ce qui s'affiche ne l'est
/// pas. Découper la chaîne pour n'en garder qu'un morceau coûterait une
/// allocation par image — et l'application en dessine soixante par seconde.
fn clamp_lines(text: &str, lines: usize) -> &str {
    let mut end = text.len();

    for (count, (index, _)) in text.match_indices('\n').enumerate() {
        if count + 1 == lines {
            end = index;

            break;
        }
    }

    &text[..end]
}

/// La liste de complétion, posée dans la fenêtre centrale.
pub(super) fn completion_popup<'a>(
    open: &'a Completion,
    palette: Palette,
    width: f32,
    awaiting: bool,
) -> Element<'a, Message> {
    let total = open.shown.len();

    // La fenêtre suit la sélection : on doit pouvoir choisir au clavier plus bas
    // que ce qui tient à l'écran.
    let first = open
        .selected
        .saturating_sub(COMPLETION_VISIBLE.saturating_sub(1))
        .min(total.saturating_sub(COMPLETION_VISIBLE));

    if open.shown.is_empty() {
        let message = empty_completion_message(open.trigger, open.items.is_empty(), awaiting);

        return container(
            container(
                palette
                    .label(message)
                    .size(crate::ui::theme::jetons::SAILLANT)
                    .color(palette.text_muted),
            )
            .width(Fill)
            .height(Length::Fixed(COMPLETION_ROW))
            .padding([5, 8]),
        )
        .width(Length::Fixed(width))
        .style(crate::ui::theme::panneau(palette))
        .into();
    }

    let mut list = column![].spacing(0.0).width(Length::Fixed(width));

    for (position, index) in open
        .shown
        .iter()
        .enumerate()
        .skip(first)
        .take(COMPLETION_VISIBLE)
    {
        let Some(item) = open.items.get(*index) else {
            continue;
        };

        let selected = position == open.selected;

        let mut line = row![]
            .width(Fill)
            .padding([5, 8])
            .spacing(8)
            .align_y(alignment::Vertical::Center);

        line = line.push(
            palette
                .label(&item.label)
                .size(crate::ui::theme::jetons::SAILLANT)
                .color(if selected {
                    palette.accent
                } else {
                    palette.text
                }),
        );

        list = list.push(
            button(line)
                .width(Fill)
                .padding(0)
                .style(move |_, status| crate::ui::theme::bouton_liste(status, palette, selected))
                .on_press(Message::CompletionPick(position)),
        );
    }

    container(list)
        .width(Length::Fixed(width))
        .style(crate::ui::theme::panneau(palette))
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La mesure doit rester dans la fourchette de lisibilité : entre 45 et
    /// 90 caractères. À la police de l'éditeur, un caractère vaut environ 0,6
    /// fois la taille du texte.
    #[test]
    fn measure_is_within_readable_bounds() {
        let character_width = crate::editor::BODY_SIZE * 0.6;
        let characters = MEASURE / character_width;

        assert!(
            (45.0..=90.0).contains(&characters),
            "{characters:.0} caractères par ligne : hors de la fourchette lisible"
        );
    }

    /// Un survol long se borne, sans rien copier et sans couper au milieu d'un
    /// caractère.
    #[test]
    fn a_long_hover_is_clamped() {
        assert_eq!(clamp_lines("une\ndeux\ntrois", 2), "une\ndeux");
        assert_eq!(clamp_lines("une\ndeux", 5), "une\ndeux");
        assert_eq!(clamp_lines("sans fin", 3), "sans fin");
        assert_eq!(clamp_lines("", 3), "");

        // Une ligne accentuée se coupe à sa frontière, jamais avant.
        assert_eq!(clamp_lines("éé\nà", 1), "éé");
    }

    /// La bulle est au-dessus du curseur, centrée ; elle bascule dessous en
    /// haut de fenêtre et reste toujours dans les bornes.
    #[test]
    fn la_bulle_est_au_dessus_du_curseur_et_centree() {
        let position = iced::Point::new(200.0, 200.0);
        let size = Size::new(100.0, 50.0);
        let bounds = Size::new(800.0, 600.0);

        let place = position_bulle(position, size, bounds);
        assert_eq!(place.x, 150.0, "centrée sur le curseur");
        assert_eq!(place.y, 138.0, "au-dessus, avec la marge");

        // En haut de la fenêtre, elle passe en dessous.
        let place = position_bulle(iced::Point::new(200.0, 30.0), size, bounds);
        assert_eq!(place.y, 42.0, "elle bascule sous le curseur");

        // En bas de la fenêtre, elle reste au-dessus : le bas ne doit jamais
        // l'aimanter au bord.
        let place = position_bulle(iced::Point::new(200.0, 550.0), size, bounds);
        assert_eq!(place.y, 488.0, "elle reste au-dessus du texte");

        // Près du bord droit, elle reste entièrement visible.
        let place = position_bulle(iced::Point::new(780.0, 200.0), size, bounds);
        assert_eq!(place.x, 700.0, "elle est ramenée dans la fenêtre");

        // Plus grande que la fenêtre : elle est ramenée à l'origine.
        let place = position_bulle(position, Size::new(900.0, 700.0), bounds);
        assert_eq!(place, iced::Point::ORIGIN);
    }

    /// Le menu contextuel s'ouvre au point exact du clic, puis reste dans la
    /// fenêtre quand le clic touche un bord.
    #[test]
    fn le_menu_contextuel_s_ouvre_au_point_du_clic() {
        let bounds = Size::new(800.0, 600.0);
        let size = Size::new(232.0, 242.0);

        assert_eq!(
            position_au_point(iced::Point::new(120.0, 90.0), size, bounds),
            iced::Point::new(120.0, 90.0)
        );
        assert_eq!(
            position_au_point(iced::Point::new(790.0, 590.0), size, bounds),
            iced::Point::new(568.0, 358.0)
        );
    }

    /// Même sans résultat, la fenêtre annonce ce qu'elle attend.
    #[test]
    fn empty_completion_message_matches_its_trigger_and_wait_state() {
        assert_eq!(
            empty_completion_message(crate::editor::completion::CITATION, true, false),
            "Aucune référence dans le projet"
        );
        assert_eq!(
            empty_completion_message('#', true, true),
            "Recherche des suggestions…"
        );
        assert_eq!(
            empty_completion_message('#', true, false),
            "Aucune suggestion disponible"
        );
    }

    /// Les marges doivent laisser de la place au texte, et le texte ne doit
    /// toucher aucun bord.
    ///
    /// Vérifié à la **compilation** : un invariant de mise en page qui se casse
    /// doit arrêter la construction, et non une épreuve qu'on peut ignorer.
    const _: () = assert!(MEASURE > SIDE_MARGIN * 2.0);
    const _: () = assert!(TOP_MARGIN > 0.0);
    const _: () = assert!(BOTTOM_MARGIN > 0.0);
}
