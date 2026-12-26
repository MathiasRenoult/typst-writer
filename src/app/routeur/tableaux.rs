//! La grille de tableau : choisir la taille, insérer la forme.

use crate::app::message::ActionTableau;
use crate::app::{Message, State};
use crate::langage::tableau::{FormatageTableau, SensDeplacement};
use iced::Task;

/// Applique un remplacement de tableau, sans toucher au reste du document.
pub(crate) fn appliquer_formatage(state: &mut State, formatage: FormatageTableau) -> Task<Message> {
    let contenu = state.editor.content();
    let change = contenu[formatage.plage.clone()] != formatage.texte;
    if change {
        state.rafraichir_statistiques_bibliques();
        state.mots_a_recalculer();
    }
    let remplacement = if change {
        state
            .editor
            .replace_span(formatage.plage.start, formatage.plage.end, &formatage.texte)
            .map(Message::Editor)
    } else {
        Task::none()
    };

    Task::batch([
        remplacement,
        state
            .editor
            .set_cursor_offset(formatage.curseur)
            .map(Message::Editor),
    ])
}

/// Traite les messages de ce domaine. La porte d'activation et la garde
/// du verrou sont appliquées par `update_interne` avant l'appel.
pub fn traiter(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::TableauOuvrir => {
            state.editor.editor.lose_focus();
            state.tableau = Some(crate::app::state::TableauDialogue {
                erreur: None,
                rangs: "3".to_string(),
                colonnes: "3".to_string(),
                titre: String::new(),
            });
            let id = crate::ui::tableau::id_du_champ();
            iced::widget::operation::focus(id.clone())
                .chain(iced::widget::operation::select_all(id))
        }
        Message::TableauTitre(valeur) => {
            if let Some(tableau) = state.tableau.as_mut() {
                tableau.titre = valeur;
            }
            Task::none()
        }
        Message::TableauRangs(valeur) => {
            if let Some(tableau) = state.tableau.as_mut() {
                tableau.rangs = valeur;
                tableau.erreur = None;
            }
            Task::none()
        }
        Message::TableauColonnes(valeur) => {
            if let Some(tableau) = state.tableau.as_mut() {
                tableau.colonnes = valeur;
                tableau.erreur = None;
            }
            Task::none()
        }
        Message::TableauTailleRapide(rangs, colonnes) => {
            if let Some(tableau) = state.tableau.as_mut() {
                tableau.rangs = rangs.to_string();
                tableau.colonnes = colonnes.to_string();
                tableau.erreur = None;
            }
            Task::none()
        }
        Message::TableauAction { offset, action } => {
            state.menu_contextuel = None;
            let contenu = state.editor.content();
            let cible = offset.unwrap_or_else(|| state.editor.cursor_offset());
            let formatage = match action {
                ActionTableau::InsererLigneDessus => {
                    crate::langage::tableau::inserer_ligne_au_dessus(&contenu, cible)
                }
                ActionTableau::InsererLigneDessous => {
                    crate::langage::tableau::inserer_ligne(&contenu, cible)
                }
                ActionTableau::DupliquerLigne => {
                    crate::langage::tableau::dupliquer_ligne(&contenu, cible)
                }
                ActionTableau::DeplacerLigneHaut => {
                    crate::langage::tableau::deplacer_ligne(&contenu, cible, SensDeplacement::Haut)
                }
                ActionTableau::DeplacerLigneBas => {
                    crate::langage::tableau::deplacer_ligne(&contenu, cible, SensDeplacement::Bas)
                }
                ActionTableau::ViderLigne => crate::langage::tableau::vider_ligne(&contenu, cible),
                ActionTableau::SupprimerLigne => {
                    crate::langage::tableau::supprimer_ligne(&contenu, cible)
                }
                ActionTableau::InsererColonneGauche => {
                    crate::langage::tableau::inserer_colonne_a_gauche(&contenu, cible)
                }
                ActionTableau::InsererColonneDroite => {
                    crate::langage::tableau::inserer_colonne(&contenu, cible)
                }
                ActionTableau::DupliquerColonne => {
                    crate::langage::tableau::dupliquer_colonne(&contenu, cible)
                }
                ActionTableau::DeplacerColonneGauche => crate::langage::tableau::deplacer_colonne(
                    &contenu,
                    cible,
                    SensDeplacement::Gauche,
                ),
                ActionTableau::DeplacerColonneDroite => crate::langage::tableau::deplacer_colonne(
                    &contenu,
                    cible,
                    SensDeplacement::Droite,
                ),
                ActionTableau::SupprimerColonne => {
                    crate::langage::tableau::supprimer_colonne(&contenu, cible)
                }
                ActionTableau::AlignerColonne(align) => {
                    crate::langage::tableau::definir_alignement_colonne(&contenu, cible, align)
                }
                ActionTableau::TrierColonneCroissant => {
                    crate::langage::tableau::trier_par_colonne(&contenu, cible, true)
                }
                ActionTableau::TrierColonneDecroissant => {
                    crate::langage::tableau::trier_par_colonne(&contenu, cible, false)
                }
                ActionTableau::FormaterTableau => {
                    crate::langage::tableau::formater_ce_tableau(&contenu, cible)
                }
                ActionTableau::ViderCellule => {
                    crate::langage::tableau::vider_cellule(&contenu, cible)
                }
                ActionTableau::SortirTableau => {
                    crate::langage::tableau::sortir_du_tableau(&contenu, cible)
                }
                ActionTableau::SupprimerTableau => {
                    crate::langage::tableau::supprimer_tableau(&contenu, cible)
                }
            };
            let Some(formatage) = formatage else {
                return Task::none();
            };
            Task::batch([
                appliquer_formatage(state, formatage),
                crate::app::palette::redonner_le_clavier(state),
            ])
        }
        Message::TableauAnnuler => {
            state.tableau = None;
            crate::app::palette::redonner_le_clavier(state)
        }
        Message::TableauNaviguer(sens) => {
            let contenu = state.editor.content();
            let Some(formatage) = crate::langage::tableau::naviguer_et_formater(
                &contenu,
                state.editor.cursor_offset(),
                sens,
            ) else {
                return Task::none();
            };
            appliquer_formatage(state, formatage)
        }
        Message::TableauInsererColonne => {
            let contenu = state.editor.content();
            let Some(formatage) =
                crate::langage::tableau::inserer_colonne(&contenu, state.editor.cursor_offset())
            else {
                return Task::none();
            };
            appliquer_formatage(state, formatage)
        }
        Message::TableauInsererLigne => {
            let contenu = state.editor.content();
            let Some(formatage) =
                crate::langage::tableau::inserer_ligne(&contenu, state.editor.cursor_offset())
            else {
                return Task::none();
            };
            appliquer_formatage(state, formatage)
        }
        Message::TableauSupprimerLigne => {
            let contenu = state.editor.content();
            let Some(formatage) =
                crate::langage::tableau::supprimer_ligne(&contenu, state.editor.cursor_offset())
            else {
                return Task::none();
            };
            appliquer_formatage(state, formatage)
        }
        Message::TableauSupprimerColonne => {
            let contenu = state.editor.content();
            let Some(formatage) =
                crate::langage::tableau::supprimer_colonne(&contenu, state.editor.cursor_offset())
            else {
                return Task::none();
            };
            appliquer_formatage(state, formatage)
        }
        Message::TableauDeplacer(sens) => {
            let contenu = state.editor.content();
            let formatage = match sens {
                SensDeplacement::Haut | SensDeplacement::Bas => {
                    crate::langage::tableau::deplacer_ligne(
                        &contenu,
                        state.editor.cursor_offset(),
                        sens,
                    )
                }
                SensDeplacement::Gauche | SensDeplacement::Droite => {
                    crate::langage::tableau::deplacer_colonne(
                        &contenu,
                        state.editor.cursor_offset(),
                        sens,
                    )
                }
            };
            let Some(formatage) = formatage else {
                return Task::none();
            };
            appliquer_formatage(state, formatage)
        }
        Message::TableauAlignerEntete => {
            let contenu = state.editor.content();
            let Some(formatage) =
                crate::langage::tableau::aligner_colonne(&contenu, state.editor.cursor_offset())
            else {
                return Task::none();
            };
            appliquer_formatage(state, formatage)
        }
        Message::BeautifierTableaux => {
            let contenu = state.editor.content();
            let mut formate = crate::langage::tableau::embellir(&contenu);
            if formate == contenu {
                return Task::none();
            }

            // Le saut de ligne final reste dans la source : le remplacer
            // aussi ajoutait une ligne vide à la fin du document.
            let fin = if contenu.ends_with('\n') && formate.ends_with('\n') {
                formate.pop();
                contenu.len() - 1
            } else {
                contenu.len()
            };

            state.rafraichir_statistiques_bibliques();
            state.mots_a_recalculer();
            state
                .editor
                .replace_span(0, fin, &formate)
                .map(Message::Editor)
        }
        Message::TableauInserer => {
            let Some(tableau) = state.tableau.as_mut() else {
                return Task::none();
            };
            let (Ok(rangs @ 1..=200), Ok(colonnes @ 1..=20)) = (
                tableau.rangs.trim().parse::<usize>(),
                tableau.colonnes.trim().parse::<usize>(),
            ) else {
                tableau.erreur = Some("Saisissez de 1 à 200 lignes et de 1 à 20 colonnes.");
                return Task::none();
            };

            let entete = format!("| {} |", vec![" "; colonnes].join(" | "));
            let trait_ = format!("| {} |", vec!["---"; colonnes].join(" | "));
            let rang = format!("| {} |", vec![" "; colonnes].join(" | "));

            let mut grille = vec![entete, trait_];
            grille.extend(std::iter::repeat_n(rang, rangs.saturating_sub(1)));

            let titre = tableau.titre.trim();
            let ouverture = if titre.is_empty() {
                "{{t}}".to_string()
            } else {
                let titre = titre.replace('\\', "\\\\").replace('"', "\\\"");
                format!("{{{{t \"{titre}\"}}}}")
            };
            let grille = format!("{ouverture}\n{}", grille.join("\n"));

            state.tableau = None;
            // Le curseur rejoint la première cellule, après le premier « | ».
            let recul = grille.len() - ouverture.len() - 3;
            let insertion = state
                .editor
                .insert_avec_curseur(&grille, recul)
                .map(Message::Editor);
            Task::batch([insertion, crate::app::palette::redonner_le_clavier(state)])
        }
        _ => Task::none(),
    }
}
