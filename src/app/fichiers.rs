//! Le domaine des fichiers : les ouvrir, les enregistrer, nommer les chapitres.

use crate::app::message::Message;
use crate::app::state::State;
use iced::Task;

/// Traite les messages de fichiers. L'appelant a déjà vérifié le motif.
pub(super) fn update(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::NewFile => {
            let path = match crate::project::migrate_to_document(&state.project) {
                Ok(path) => path,
                Err(error) => {
                    state.export_status = Some(format!("Création de document.tw : {error}"));
                    return Task::none();
                }
            };

            // Déjà sous les yeux : le bouton le dit — un geste qui ne fait
            // rien en silence a l'air d'un bouton mort.
            if state.editor.path.as_ref() == Some(&path) {
                state.note = Some(crate::app::state::Note::info(
                    "Le document d'écriture est déjà sous les yeux.".to_string(),
                ));
                return Task::none();
            }

            match std::fs::read_to_string(&path) {
                Ok(content) => state.open_document(path, content, false),
                Err(error) => {
                    state.export_status = Some(format!("Ouverture de document.tw : {error}"));
                }
            }

            Task::none()
        }

        Message::OpenFile => Task::perform(
            async {
                rfd::AsyncFileDialog::new()
                    .add_filter("Typst Writer / Typst", &["tw", "typ"])
                    .pick_file()
                    .await
                    .and_then(|file| {
                        let path = file.path().to_path_buf();

                        std::fs::read_to_string(&path)
                            .ok()
                            .map(|content| (path, content))
                    })
            },
            Message::FileOpened,
        ),

        // Un fichier venu du dehors : le même chemin que « Ouvrir… ».
        // Les images s'insèrent dans le projet et le texte, les `.zip`
        // importent une sauvegarde, et les formats binaires non gérés
        // expliquent ce qu'il faut déposer.
        Message::OuvrirLeFichier(chemin) => {
            let ext = chemin
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
                .unwrap_or_default();

            if matches!(
                ext.as_str(),
                "png" | "jpg" | "jpeg" | "gif" | "svg" | "webp"
            ) {
                return crate::app::update(state, Message::ImageChoisie(Some(chemin)));
            }

            if ext == "zip" {
                return crate::app::update(state, Message::ProjetImportChoisi(Some(chemin)));
            }

            match std::fs::read_to_string(&chemin) {
                Ok(contenu) => {
                    crate::app::update(state, Message::FileOpened(Some((chemin, contenu))))
                }
                Err(erreur) => {
                    let message = if erreur.kind() == std::io::ErrorKind::InvalidData
                        || matches!(
                            ext.as_str(),
                            "pdf" | "docx" | "doc" | "odt" | "rtf" | "epub"
                        ) {
                        format!(
                            "Format « .{ext} » non pris en charge à l'ouverture directe. Déposez une image, un document .tw/.typ ou une archive .zip."
                        )
                    } else {
                        format!("{} ne se lit pas : {erreur}.", chemin.display())
                    };
                    state.note = Some(crate::app::state::Note::erreur(message));
                    Task::none()
                }
            }
        }

        Message::FileOpened(result) => {
            let Some((path, content)) = result else {
                return Task::none();
            };

            // Un `.tw` qui porte sa clôture est un **projet**, pas un texte :
            // il se décompresse et s'ouvre, au lieu d'entrer dans le tampon
            // avec ses blocs embarqués.
            if crate::project::portable::est_un_projet(&content) {
                return ouvrir_le_projet_tw(state, path, &content);
            }

            if path.extension().is_some_and(|extension| extension == "tw") {
                // Le tampon ouvert n'est jamais remplacé sans préavis : ses
                // changements non sauvegardés sont du texte vivant.
                if state.editor.is_modified() {
                    if state
                        .editor
                        .path
                        .as_ref()
                        .is_some_and(|ouvert| crate::project::same_file(&path, ouvert))
                    {
                        // C'est déjà lui : rien à faire, surtout pas à perdre.
                        state.export_status = Some(
                            "Ce document est déjà ouvert, avec vos changements non sauvegardés."
                                .to_string(),
                        );
                        return Task::none();
                    }
                    // Sinon, le `.tw` rejoint le tampon ouvert, prévisualisé.
                    preparer_import_tw(state, path, &content);
                    return Task::none();
                }

                let document = match crate::project::import_writing_document(&state.project, &path)
                {
                    Ok(document) => document,
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                        // Le projet a déjà son document : le `.tw` rejoint le
                        // tampon ouvert, après prévisualisation.
                        preparer_import_tw(state, path, &content);
                        return Task::none();
                    }
                    Err(error) => {
                        state.export_status = Some(format!("Ouverture du document : {error}"));
                        return Task::none();
                    }
                };
                let imported = !crate::project::same_file(&document, &path);
                let content = if imported {
                    match std::fs::read_to_string(&document) {
                        Ok(content) => content,
                        Err(error) => {
                            state.export_status = Some(format!("Ouverture du document : {error}"));
                            return Task::none();
                        }
                    }
                } else {
                    content
                };

                state.open_document(document, content, false);

                if imported {
                    state.export_status =
                        Some("Document intermédiaire ajouté au projet.".to_string());
                }

                return Task::none();
            }

            // L'assemblage est le fichier du projet qui n'est pas un chapitre :
            // l'ouvrir doit le laisser où il est, et n'ajouter aucun chapitre.
            if crate::project::same_file(&path, &state.project.main) {
                state.open_document(path, content, false);

                return Task::none();
            }

            // Un chapitre inclus a déjà été migré : l'ouvrir comme source
            // éditable ferait diverger l'archive du document compilé. Un
            // chapitre orphelin, au contraire, n'a pas été migré et doit pouvoir
            // rejoindre le document s'il est explicitement sélectionné.
            let archived_chapter_included = state
                .project
                .chapters
                .iter()
                .find(|chapter| crate::project::same_file(&chapter.path, &path))
                .map(|chapter| chapter.included);

            if let Some(included) = archived_chapter_included {
                if included {
                    // Chapitre inclus : déjà migré, le document unique s'ouvre.
                    let document = match crate::project::migrate_to_document(&state.project) {
                        Ok(document) => document,
                        Err(error) => {
                            state.export_status = Some(format!("Import du chapitre : {error}"));
                            return Task::none();
                        }
                    };

                    match std::fs::read_to_string(&document) {
                        Ok(content) => state.open_document(document, content, false),
                        Err(error) => {
                            state.export_status =
                                Some(format!("Ouverture de document.tw : {error}"));
                            return Task::none();
                        }
                    }

                    state.export_status =
                        Some("Ce chapitre est archivé ; éditez le document unique.".to_string());
                } else {
                    // Chapitre hors assemblage : il rejoint le tampon ouvert,
                    // après prévisualisation de la conversion.
                    preparer_import(state, path, &content);
                }
                return Task::none();
            }

            // Tout autre `.typ` rejoint le tampon ouvert comme fragment, après
            // prévisualisation de la conversion.
            preparer_import(state, path, &content);

            Task::none()
        }

        Message::OpenChapter(path) => {
            let nouvel = state.maj_tenu;
            Task::perform(
                async move {
                    std::fs::read_to_string(&path)
                        .ok()
                        .map(|content| (path, content, nouvel))
                },
                |result| match result {
                    Some((path, content, nouvel)) => Message::ChapterOpened(path, content, nouvel),
                    None => Message::RefreshProject,
                },
            )
        }

        Message::ChapterOpened(path, content, nouvel) => {
            state.renaming = None;
            state.open_document(path, content, nouvel);

            // Le rendez-vous d'un aller à la définition : le chapitre est ouvert,
            // il reste à y poser le curseur.
            match state.jump.take() {
                Some((line, column)) => {
                    let pose = state.editor.set_cursor(line, column).map(Message::Editor);
                    let defilement = state
                        .editor
                        .defiler_vers_la_ligne(line)
                        .map(Message::Editor);

                    state.editor.memoriser_defilement();

                    Task::batch([pose, defilement])
                }
                None => Task::none(),
            }
        }

        Message::NewChapter => {
            let title = super::default_chapter_title(&state.project);

            match crate::project::create_chapter(&state.project, &title) {
                Ok(path) => {
                    state.refresh_context();

                    match std::fs::read_to_string(&path) {
                        Ok(content) => state.open_document(path, content, false),
                        Err(error) => {
                            state.export_status = Some(format!("Ouverture du chapitre : {error}"));
                        }
                    }
                }
                Err(error) => {
                    state.export_status = Some(format!("Création du chapitre : {error}"));
                }
            }

            Task::none()
        }

        Message::NewProject => {
            let name = super::next_project_name(&state.projects);

            match crate::project::create(&name) {
                Ok(dir) => {
                    state.project = crate::project::load(&dir);
                    state.projects = crate::project::list_projects();
                    state.editor = crate::editor::EditorState::default();
                    state.render.reset();
                    state.refresh_context();

                    update(state, Message::NewFile)
                }
                Err(error) => {
                    state.export_status = Some(format!("Création du projet : {error}"));

                    Task::none()
                }
            }
        }

        Message::OpenProject(dir) => {
            // Un projet ouvert a son onglet : il reste vivant, avec son
            // monde, même quand un autre prend l'écran.
            if !state.onglets.contains(&dir) {
                state.onglets.push(dir.clone());
            }

            state.project = crate::project::load(&dir);
            state.render.reset();

            if let Err(error) = crate::project::migrate_to_document(&state.project) {
                state.export_status = Some(format!("Ouverture du projet : {error}"));
                return Task::none();
            }

            state.refresh_context();

            match state.project.document.clone().or_else(|| {
                state
                    .project
                    .chapters
                    .first()
                    .map(|chapter| chapter.path.clone())
            }) {
                Some(path) => update(state, Message::OpenChapter(path)),
                None => {
                    state.editor = crate::editor::EditorState::default();
                    state.save_session();

                    Task::none()
                }
            }
        }

        Message::RefreshProject => {
            state.refresh_context();

            Task::none()
        }

        Message::DeleteChapter(path) => {
            match crate::project::remove_chapter(&state.project, &path) {
                Ok(destination) => {
                    state.note = Some(crate::app::state::Note::info(format!(
                        "Chapitre déplacé vers la corbeille : {}",
                        destination.display()
                    )));
                }
                Err(erreur) => {
                    state.note = Some(crate::app::state::Note::erreur(format!(
                        "Suppression impossible : {erreur}"
                    )));
                }
            }

            state.refresh_context();

            // Le chapitre ouvert vient d'être supprimé : on ouvre le suivant, ou
            // l'éditeur reste sur un fichier qui n'existe plus.
            if state.editor.path.as_deref() == Some(path.as_path()) {
                match state.project.chapters.first().map(|c| c.path.clone()) {
                    Some(next) => return update(state, Message::OpenChapter(next)),
                    None => {
                        state.editor = crate::editor::EditorState::default();
                        state.save_session();
                    }
                }
            }

            Task::none()
        }

        Message::ImageInserer => Task::perform(
            async {
                rfd::AsyncFileDialog::new()
                    .add_filter("Images", &["png", "jpg", "jpeg", "gif", "svg", "webp"])
                    .pick_file()
                    .await
                    .map(|file| file.path().to_path_buf())
            },
            Message::ImageChoisie,
        ),

        Message::StyleCslImporter => Task::perform(
            async {
                rfd::AsyncFileDialog::new()
                    .add_filter("Style CSL", &["csl"])
                    .pick_file()
                    .await
                    .map(|fichier| fichier.path().to_path_buf())
            },
            Message::StyleCslChoisi,
        ),

        Message::StyleCslChoisi(result) => {
            let Some(chemin) = result else {
                return Task::none();
            };

            // Entrée non fiable : la taille est bornée avant tout le reste,
            // et le texte doit être de l'UTF-8 lisible.
            let octets = std::fs::read(&chemin).unwrap_or_default();

            if octets.len() > 2 * 1024 * 1024 {
                state.note = Some(crate::app::state::Note::erreur(
                    "Fichier CSL trop grand : 2 Mo au plus.",
                ));

                return Task::none();
            }

            let Ok(texte) = std::str::from_utf8(&octets) else {
                state.note = Some(crate::app::state::Note::erreur(
                    "Fichier CSL illisible : il n'est pas en UTF-8.",
                ));

                return Task::none();
            };

            let nom = chemin
                .file_name()
                .map(|nom| nom.to_string_lossy().into_owned())
                .unwrap_or_else(|| "style.csl".to_string());

            let resultat = crate::project::importer_style_csl(
                &state.project.dir,
                &nom,
                texte,
                crate::zotero::data_dir()
                    .map(|dir| dir.join("styles"))
                    .as_deref(),
            );

            match resultat {
                Ok(resultat) => appliquer_style(state, resultat),
                Err(probleme) => {
                    // Rien ne change : le choix précédent reste.
                    state.note = Some(crate::app::state::Note::erreur(probleme));
                }
            }

            Task::none()
        }

        Message::StyleZoteroChoisi(id) => {
            // La troisième porte : un style installé dans Zotero, copié
            // dans le projet comme les autres — Zotero n'est jamais modifié.
            let Some(dialogue) = state.mise_en_page.as_ref() else {
                return Task::none();
            };
            let Some(style) = dialogue
                .styles_zotero
                .iter()
                .find(|style| style.id == id)
                .cloned()
            else {
                // Style manquant : un diagnostic, jamais un remplacement
                // discret.
                state.note = Some(crate::app::state::Note::erreur(
                    "Le style Zotero demandé n'est plus installé : rien n'a changé.",
                ));

                return Task::none();
            };

            let Ok(texte) = std::fs::read_to_string(&style.path) else {
                state.note = Some(crate::app::state::Note::erreur(format!(
                    "Le style « {} » est illisible : rien n'a changé.",
                    style.title
                )));

                return Task::none();
            };

            let nom = style
                .path
                .file_name()
                .map(|nom| nom.to_string_lossy().into_owned())
                .unwrap_or_else(|| "style.csl".to_string());
            let fratrie = style.path.parent().map(|parent| parent.to_path_buf());

            match crate::project::importer_style_csl(
                &state.project.dir,
                &nom,
                &texte,
                fratrie.as_deref(),
            ) {
                Ok(resultat) => appliquer_style(state, resultat),
                Err(probleme) => {
                    state.note = Some(crate::app::state::Note::erreur(probleme));
                }
            }

            Task::none()
        }

        Message::StyleParentTelecharger => {
            let Some((titre, parent)) = state.style_dependant_en_attente.clone() else {
                return Task::none();
            };
            state.style_dependant_en_attente = None;

            // Le consentement vient d'être donné par la question. Le
            // téléchargement se dit, et un échec n'empêche rien d'autre.
            state.note = Some(crate::app::state::Note::info(format!(
                "Téléchargement du style parent ({parent})…"
            )));

            match crate::zotero::styles::telecharger_style(&parent) {
                Ok(texte) => {
                    match crate::project::importer_style_csl(
                        &state.project.dir,
                        "parent.csl",
                        &texte,
                        crate::zotero::data_dir()
                            .map(|dir| dir.join("styles"))
                            .as_deref(),
                    ) {
                        Ok(crate::project::ImportationStyle::Choisi {
                            chemin,
                            avertissement: _,
                        }) => {
                            if let Some(dialogue) = state.mise_en_page.as_mut() {
                                dialogue.reglages.modifier(
                                    crate::mise_en_page::modele::Champ::BibliographieStyle,
                                    chemin.display().to_string(),
                                );
                                dialogue.modifie = true;
                            }

                            state.note = Some(crate::app::state::Note::info(format!(
                                "Style dépendant « {titre} » : le moteur utilise son parent, importé ({}) — écart connu : la locale du style dépendant n'est pas appliquée, c'est celle du document qui sert.",
                                chemin.display()
                            )));
                        }
                        Ok(crate::project::ImportationStyle::ParentManquant { .. }) => {
                            state.note = Some(crate::app::state::Note::erreur(
                                "Le parent téléchargé est lui-même dépendant : importez son parent à la main.",
                            ));
                        }
                        Err(probleme) => {
                            state.note = Some(crate::app::state::Note::erreur(probleme));
                        }
                    }
                }
                Err(probleme) => {
                    state.note = Some(crate::app::state::Note::erreur(format!(
                        "{probleme} Le choix précédent reste ; récupérez le parent ({parent}) et importez-le avec « Importer un fichier .csl… »."
                    )));
                }
            }

            Task::none()
        }

        Message::ImageChoisie(result) => {
            let Some(chemin) = result else {
                return Task::none();
            };

            // **L'image entre dans le projet.** Un document qui cite une
            // image dehors se casse dès que l'ordinateur change : la copie
            // vit sous `images/`, et le chemin est relatif (bug 9 du
            // rapport 2). Une image déjà dans le projet ne se copie pas.
            let relatif = match chemin.strip_prefix(&state.project.dir) {
                Ok(reste) => reste.to_path_buf(),
                Err(_) => match copier_image_dans_projet(&state.project.dir, &chemin) {
                    Ok(relatif) => relatif,
                    Err(erreur) => {
                        state.note = Some(crate::app::state::Note::erreur(format!(
                            "L'image n'a pas pu entrer dans le projet : {erreur}"
                        )));
                        return Task::none();
                    }
                },
            };

            let legende = chemin
                .file_stem()
                .and_then(|nom| nom.to_str())
                .unwrap_or_default()
                .replace(['_', '-'], " ");

            let chemin_norm = relatif.to_string_lossy().replace('\\', "/");
            let image = format!("![{legende}]({chemin_norm})");

            state.editor.insert_at_cursor(&image).map(Message::Editor)
        }

        Message::InsertCitation(key) => {
            let position = state.editor.cursor_offset();
            let texte = super::composeur::separer(state, position, position, format!("@{key}"));
            state.editor.insert_at_cursor(&texte).map(Message::Editor)
        }

        // La référence au terme du glossaire : le dialecte du tampon
        // décide de la forme — `{{g clé}}` en `.tw`, `#gls("clé")` en
        // `.typ` (bug-report-8 : l'écrivain ne tape jamais le code).
        // Les sections de fin s'insèrent au curseur, dans le dialecte du
        // tampon (bug-report-9).
        Message::BibliographieSectionInserer => {
            let texte = if sur_typst(&state.editor) {
                "#bibliography(\"references.bib\", full: true)".to_string()
            } else {
                "{{bib}}".to_string()
            };

            state.editor.insert_at_cursor(&texte).map(Message::Editor)
        }

        Message::BibleIndexInserer => {
            if sur_typst(&state.editor) {
                // Dans un fichier Typst brut, le bloc `{{idx}}` n'est pas
                // interprété : on y pose la liste calculée, comme le ferait
                // un index statique.
                let mut texte = String::from("= Index des citations\n\n");
                let references = state.plugins.bible.stats.plus_citees(usize::MAX);
                if references.is_empty() {
                    texte.push_str("_Aucune référence biblique citée._\n\n");
                } else {
                    for (reference, nombre) in references {
                        texte.push_str("- ");
                        texte.push_str(&reference);
                        if nombre > 1 {
                            texte.push_str(&format!(" ({nombre} citations)"));
                        }
                        texte.push('\n');
                    }
                    texte.push('\n');
                }
                return state.editor.insert_at_cursor(&texte).map(Message::Editor);
            }

            let contenu = state.editor.content();
            let curseur = state.editor.cursor_offset().min(contenu.len());
            let mut texte = String::new();
            // L'index est un bloc : il lui faut sa propre ligne, séparée du
            // paragraphe précédent. Sans la ligne vide, le paragraphe
            // l'avalerait et la balise serait perdue au rendu.
            if curseur > 0 {
                if contenu[..curseur].ends_with("\n\n") {
                    // Déjà séparé.
                } else if contenu[..curseur].ends_with('\n') {
                    texte.push('\n');
                } else {
                    texte.push_str("\n\n");
                }
            }
            texte.push_str("{{idx}}\n\n");
            state.editor.insert_at_cursor(&texte).map(Message::Editor)
        }

        Message::StatsReplier => {
            state.plugins.bible.repliees = !state.plugins.bible.repliees;
            Task::none()
        }

        Message::SommaireInserer => {
            let texte = if sur_typst(&state.editor) {
                "#outline()".to_string()
            } else {
                "{{s}}".to_string()
            };

            state.editor.insert_at_cursor(&texte).map(Message::Editor)
        }

        Message::GlossaireSectionInserer => {
            let texte = if sur_typst(&state.editor) {
                "#print-glossary(tw-glossaire)".to_string()
            } else {
                "{{gs}}".to_string()
            };

            state.editor.insert_at_cursor(&texte).map(Message::Editor)
        }

        Message::GlossaireInserer(cle) => {
            let texte = if sur_typst(&state.editor) {
                format!("#gls(\"{cle}\")")
            } else {
                format!("{{{{g {cle}}}}}")
            };

            state.editor.insert_at_cursor(&texte).map(Message::Editor)
        }

        // Les gestes d'insertion de R5 : le gabarit entre au curseur, le
        // curseur se pose là où l'on doit écrire — et le dialecte est celui
        // du tampon : le `.tw` écrit ses notes `^[…]`, un chapitre `.typ`
        // parle Typst.
        // Le composeur d'extension (bug-report-7, point 4) : les champs
        // naissent de `parametres()`, et le code se pose au curseur —
        // l'écrivain ne le tape jamais.
        Message::ExtensionOuvrir => {
            let mut valeurs = std::collections::BTreeMap::new();
            if let Some(ext) = crate::extensions::extensions().into_iter().next() {
                for (cle, defaut) in ext.parametres() {
                    valeurs.insert((*cle).to_string(), (*defaut).to_string());
                }
            }
            state.extension = Some(crate::app::state::ExtensionDialogue { choix: 0, valeurs });
            state.editor.editor.lose_focus();
            Task::none()
        }

        Message::ExtensionChoisir(choix) => {
            if let Some(dialogue) = state.extension.as_mut() {
                dialogue.choix = choix;
                dialogue.valeurs.clear();
                let exts = crate::extensions::extensions();
                if let Some(ext) = exts.get(choix) {
                    for (cle, defaut) in ext.parametres() {
                        dialogue
                            .valeurs
                            .insert((*cle).to_string(), (*defaut).to_string());
                    }
                }
            }
            Task::none()
        }

        Message::ExtensionParam(cle, valeur) => {
            if let Some(dialogue) = state.extension.as_mut() {
                dialogue.valeurs.insert(cle, valeur);
            }
            Task::none()
        }

        Message::ExtensionInserer => {
            let Some(dialogue) = state.extension.take() else {
                return Task::none();
            };
            let exts = crate::extensions::extensions();
            let Some(ext) = exts.get(dialogue.choix) else {
                return Task::none();
            };
            let code = ext.inserer(&dialogue.valeurs);
            let insertion = state
                .editor
                .insert_avec_curseur(&code, 0)
                .map(Message::Editor);
            Task::batch([insertion, crate::app::palette::redonner_le_clavier(state)])
        }

        Message::ExtensionAnnuler => {
            state.extension = None;
            crate::app::palette::redonner_le_clavier(state)
        }

        // La note s'écrit dans son panneau, et la seule marque vient dans
        // la ligne — jamais le texte de renvoi sous les doigts
        // (bug-report-7, point 15).
        Message::NoteInserer => {
            state.note_dialogue = Some(String::new());
            state.editor.editor.lose_focus();
            iced::widget::operation::focus(iced::widget::Id::new(crate::app::state::ID_NOTE_CHAMP))
        }

        Message::NoteTexte(texte) => {
            if let Some(note) = state.note_dialogue.as_mut() {
                *note = texte;
            }
            Task::none()
        }

        Message::NoteValider => {
            let Some(note) = state.note_dialogue.take() else {
                return Task::none();
            };
            let source = if sur_typst(&state.editor) {
                format!(
                    "#footnote[{}]",
                    crate::langage::serialiser::contenu_note(&note)
                )
            } else {
                crate::langage::serialiser::texte_note(&note)
            };

            let insertion = state
                .editor
                .insert_avec_curseur(&source, 0)
                .map(Message::Editor);
            Task::batch([insertion, crate::app::palette::redonner_le_clavier(state)])
        }

        Message::NoteAnnuler => {
            state.note_dialogue = None;
            crate::app::palette::redonner_le_clavier(state)
        }

        Message::FigureInserer => {
            if sur_typst(&state.editor) {
                let suffixe = "],\n) <fig:>\n";

                state
                    .editor
                    .insert_avec_curseur(
                        "#figure(\n  rect(width: 100%),\n  caption: [],\n) <fig:>\n",
                        suffixe.len(),
                    )
                    .map(Message::Editor)
            } else {
                // Sur un `.tw`, une figure est une image légendée : c'est le
                // sélecteur qui la choisit, jamais un gabarit cassé.
                Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .add_filter("Images", &["png", "jpg", "jpeg", "gif", "svg", "webp"])
                            .pick_file()
                            .await
                            .map(|fichier| fichier.path().to_path_buf())
                    },
                    Message::ImageChoisie,
                )
            }
        }

        Message::EtiquetteInserer => {
            // L'étiquette est `<nom>` dans les deux dialectes : le pipeline
            // lit déjà celles du `.tw`, et un renvoi `@fig:nom` les trouve.
            state
                .editor
                .insert_avec_curseur(" <>", ">".len())
                .map(Message::Editor)
        }

        Message::RenvoiInserer => state.editor.insert_at_cursor("@").map(Message::Editor),

        Message::SaveFile => {
            // Une demande explicite remet la question sur le tapis : un refus
            // antérieur ne condamne pas le texte à rester en mémoire.
            state.conflit_refuse = None;
            state.persist();
            state.refresh_context();

            Task::none()
        }

        Message::SauvegardeForcee(_) => {
            let Some(chemin) = state.editor.path.clone() else {
                return Task::none();
            };
            match state.sauvegarder_document(&chemin, true) {
                Ok(()) => {
                    state.save_session();
                    // Un enregistrement explicite remet l'instantané à
                    // l'heure : le projet entier, tout de suite, dans son
                    // fichier unique.
                    state.dernier_instantane = None;
                    state.ecrire_l_instantane();
                    state.note = Some(crate::app::state::Note::info(
                        "Enregistré ; la version remplacée reste dans « sauvegardes/ »."
                            .to_string(),
                    ));
                }
                Err(crate::app::SauvegardeRefusee::Echec(probleme)) => {
                    state.note = Some(crate::app::state::Note::erreur(format!(
                        "Sauvegarde impossible : {probleme}"
                    )));
                }
                Err(crate::app::SauvegardeRefusee::Conflit(empreinte)) => {
                    // Le disque a encore changé depuis la question : elle se
                    // repose pour ce changement-ci.
                    state.poser_la_question_du_conflit(empreinte);
                }
            }
            Task::none()
        }

        Message::ImportAppliquer => {
            let Some(importation) = state.importation.take() else {
                return Task::none();
            };

            // Le fichier d'origine a pu changer entre l'aperçu et la
            // décision : la conversion montrée n'est plus celle qu'on
            // appliquerait. On ne colle jamais un texte périmé.
            let actuel = std::fs::read(&importation.chemin)
                .map(|octets| crate::project::empreinte_contenu(&octets))
                .ok();
            if actuel != Some(importation.empreinte) {
                state.note = Some(crate::app::state::Note::erreur(format!(
                    "« {} » a changé depuis l'aperçu : l'import est annulé. Relancez-le pour le voir à jour.",
                    importation.chemin.display()
                )));
                return Task::none();
            }
            // Le fragment rejoint la fin du tampon ouvert, d'un seul geste :
            // l'annulation l'emportera d'un seul coup, l'original n'est jamais
            // touché, et rien ne s'écrit qu'à la sauvegarde.
            let taches = vec![
                super::update(state, Message::Editor(iced_code_editor::Message::CtrlEnd)),
                super::update(
                    state,
                    Message::Editor(iced_code_editor::Message::Paste(importation.texte)),
                ),
            ];
            state.export_status = Some(format!(
                "« {} » importé dans votre texte.",
                importation.chemin.display()
            ));
            Task::batch(taches)
        }

        Message::SaveAs => save_as_task(state.editor.is_intermediate()),

        Message::FileSaved(path) => {
            let Some(path) = path else {
                return Task::none();
            };
            if let Err(erreur) = verifier_destination_copie(state, &path) {
                state.note = Some(crate::app::state::Note::erreur(erreur));
                return Task::none();
            }
            // La copie ne devient pas la source du projet et ne marque pas
            // son tampon comme sauvé. On capture les dernières frappes après
            // le dialogue, jamais avant son ouverture.
            match crate::services::stockage::ecrire_atomique(&path, &state.editor.content()) {
                Ok(()) => {
                    state.export_status = Some(format!("Copie enregistrée : {}", path.display()))
                }
                Err(erreur) => {
                    state.note = Some(crate::app::state::Note::erreur(format!(
                        "Copie impossible : {erreur}"
                    )))
                }
            }
            Task::none()
        }

        Message::ExportPdf => {
            let dir = state.document_dir();
            let (entry, overrides) = state.compilation_unit();

            Task::perform(
                async move {
                    let Some(bytes) = crate::typst::render::render_pdf(&dir, &entry, &overrides)
                    else {
                        return Err(
                            "La compilation a échoué : corrigez les erreurs signalées dans le panneau."
                                .to_string(),
                        );
                    };

                    let Some(file) = rfd::AsyncFileDialog::new()
                        .add_filter("PDF", &["pdf"])
                        .set_file_name("export.pdf")
                        .save_file()
                        .await
                    else {
                        return Err("Export annulé".to_string());
                    };

                    Ok((file.path().to_path_buf(), bytes))
                },
                Message::PdfDestination,
            )
        }

        Message::PdfDestination(result) => {
            let resultat = result.and_then(|(path, bytes)| {
                verifier_destination_export(state, &path)?;
                crate::services::stockage::ecrire_atomique_octets(&path, &bytes)
                    .map(|_| path.display().to_string())
                    .map_err(|error| format!("Écriture du PDF : {error}"))
            });
            update(state, Message::PdfExported(resultat))
        }

        // Le projet voyage : une archive, son manifeste, et ce qui manque
        // déjà dit dans le compte rendu.
        // Le `.tw` unique : le projet entier dans un fichier (jalon 2 du
        // format transportable — bug-report-7, point 3).
        Message::ProjetExportTw => {
            let dir = state.project.dir.clone();
            let nom = dir
                .file_name()
                .map(|nom| nom.to_string_lossy().to_string())
                .unwrap_or_else(|| "projet".into());

            Task::perform(
                async move {
                    let Some(file) = rfd::AsyncFileDialog::new()
                        .add_filter("Document transportable", &["tw"])
                        .set_file_name(format!("{nom}.tw"))
                        .save_file()
                        .await
                    else {
                        return Err("Export annulé".to_string());
                    };

                    let texte = crate::project::portable::exporter_tw(&dir)?;
                    std::fs::write(file.path(), texte).map_err(|e| e.to_string())?;
                    Ok("Le projet voyage dans un seul fichier .tw.".to_string())
                },
                Message::ProjetTwExporte,
            )
        }

        Message::ProjetTwExporte(resultat) => {
            match resultat {
                Ok(message) => state.note = Some(crate::app::state::Note::info(message)),
                Err(e) if e == "Export annulé" => {
                    state.note = Some(crate::app::state::Note::info(e));
                }
                Err(e) => {
                    state.note = Some(crate::app::state::Note::erreur(format!("Export .tw : {e}")))
                }
            }
            Task::none()
        }

        Message::ProjetImportTw => Task::perform(
            async move {
                let Some(file) = rfd::AsyncFileDialog::new()
                    .add_filter("Document transportable", &["tw"])
                    .pick_file()
                    .await
                else {
                    return Err("Import annulé".to_string());
                };

                let texte = std::fs::read_to_string(file.path()).map_err(|e| e.to_string())?;
                let chemin = file.path().to_path_buf();

                // Le même geste que l'ouverture depuis l'OS : le fichier se
                // décompresse, un fichier déjà extrait se rouvre, et un autre
                // du même nom reçoit un dossier libre.
                let dir = crate::project::portable::extraire_projet(
                    &texte,
                    &chemin,
                    &crate::project::projects_dir(),
                )?;

                Ok(dir.to_string_lossy().to_string())
            },
            Message::ProjetTwImporte,
        ),

        Message::ProjetTwImporte(resultat) => {
            match resultat {
                Ok(chemin) => {
                    state.projects = crate::project::list_projects();
                    let dir = std::path::PathBuf::from(&chemin);
                    state.ouvrir_projet_espace(dir, crate::app::espace::Ouverture::Remplacer);
                    state.note = Some(crate::app::state::Note::info(
                        "Projet reconstruit depuis le .tw unique.".to_string(),
                    ));
                }
                Err(e) if e == "Import annulé" => {
                    state.note = Some(crate::app::state::Note::info(e));
                }
                Err(e) => {
                    state.note = Some(crate::app::state::Note::erreur(format!("Import .tw : {e}")))
                }
            }
            Task::none()
        }

        Message::ProjetExportPortable => {
            let dir = state.project.dir.clone();
            let nom = dir
                .file_name()
                .map(|nom| nom.to_string_lossy().to_string())
                .unwrap_or_else(|| "projet".into());
            let versions: Vec<String> = crate::langage::versions::indices()
                .into_iter()
                .filter_map(crate::langage::versions::code)
                .collect();

            Task::perform(
                async move {
                    let mut joindre = Vec::new();
                    if !versions.is_empty() {
                        let reponse = rfd::AsyncMessageDialog::new()
                            .set_title("Archive et versions bibliques")
                            .set_level(rfd::MessageLevel::Warning)
                            .set_description(
                                "Joindre les versions bibliques ajoutées à l'archive ? \
                                 Oui : les textes voyagent avec le projet, mais l'archive \
                                 contient alors des textes dont vous devez détenir les droits. \
                                 Non : l'archive ne contient que le projet ; vous pourrez \
                                 exporter les versions séparément.",
                            )
                            .set_buttons(rfd::MessageButtons::YesNoCancel)
                            .show()
                            .await;
                        match reponse {
                            rfd::MessageDialogResult::Yes => joindre = versions,
                            rfd::MessageDialogResult::No => {}
                            _ => return Err("Export annulé".to_string()),
                        }
                    }
                    let Some(file) = rfd::AsyncFileDialog::new()
                        .add_filter("Sauvegarde de projet", &["zip"])
                        .set_file_name(format!("{nom}.zip"))
                        .save_file()
                        .await
                    else {
                        return Err("Export annulé".to_string());
                    };

                    let resultat = if joindre.is_empty() {
                        crate::project::portable::exporter_projet(&dir, file.path())
                    } else {
                        crate::project::portable::exporter_projet_avec_versions(
                            &dir,
                            file.path(),
                            &joindre,
                        )
                    };
                    resultat.map(|inventaire| {
                        let manques = if inventaire.manquantes.is_empty() {
                            String::new()
                        } else {
                            format!(" Manque(nt) : {}.", inventaire.manquantes.join(", "))
                        };
                        let bibles = if inventaire.bibles.is_empty() {
                            String::new()
                        } else {
                            format!(
                                " {} version(s) biblique(s) jointe(s).",
                                inventaire.bibles.len()
                            )
                        };
                        format!(
                            "Projet exporté : {} fichier(s).{bibles}{manques}",
                            inventaire.fichiers().len()
                        )
                    })
                },
                Message::ProjetPortableExporte,
            )
        }

        Message::ProjetPortableExporte(resultat) => {
            match resultat {
                Ok(message) => state.note = Some(crate::app::state::Note::info(message)),
                Err(e) if e == "Export annulé" => {
                    state.note = Some(crate::app::state::Note::info(e));
                }
                Err(e) => {
                    state.note = Some(crate::app::state::Note::erreur(format!(
                        "Export portable : {e}"
                    )))
                }
            }
            Task::none()
        }

        Message::ProjetImportSauvegarde => Task::perform(
            async move {
                rfd::AsyncFileDialog::new()
                    .add_filter("Sauvegarde de projet", &["zip"])
                    .pick_file()
                    .await
                    .map(|fichier| fichier.path().to_path_buf())
            },
            Message::ProjetImportChoisi,
        ),

        Message::ProjetImportChoisi(archive) => {
            let Some(archive) = archive else {
                return Task::none();
            };

            let ouverture = crate::project::portable::lire_manifeste(&archive).map(|manifeste| {
                let destination = crate::project::projects_dir().join(&manifeste.nom);
                (
                    manifeste.nom,
                    destination,
                    !manifeste.inventaire.bibles.is_empty(),
                )
            });
            let (nom, destination, a_des_versions) = match ouverture {
                Ok(destin) => destin,
                Err(e) => {
                    state.note = Some(crate::app::state::Note::erreur(format!("Import : {e}")));
                    return Task::none();
                }
            };

            // Les textes bibliques joints à l'archive ne s'installent pas
            // sans un mot explicite sur les droits.
            if a_des_versions && !state.geste_confirme {
                state.confirmation = Some(crate::app::state::Confirmation {
                    question: format!(
                        "« {nom} » contient des versions bibliques. N'importez ces textes que \
                         si vous détenez les droits sur eux. Continuer l'import ?"
                    ),
                    action: Message::ProjetImportChoisi(Some(archive)),
                });
                return Task::none();
            }
            state.geste_confirme = false;

            // La question vient avant les écritures : la vérification ne
            // pose rien, elle reste synchrone ; les écritures, elles,
            // quittent le thread de l'interface.
            match crate::project::portable::collisions_import(&archive, &destination) {
                Err(crate::project::portable::ErreurImport::Collisions(_)) => {
                    state.confirmation = Some(crate::app::state::Confirmation {
                        question: format!(
                            "« {nom} » existe déjà. Remplacer ses fichiers en conflit ? Ils resteront dans la corbeille."
                        ),
                        action: Message::ProjetImportConfirmer(archive, destination),
                    });
                    return Task::none();
                }
                Err(e) => {
                    state.note = Some(crate::app::state::Note::erreur(format!("Import : {e}")));
                    return Task::none();
                }
                Ok(()) => {}
            }

            Task::perform(
                async move {
                    match crate::project::portable::importer_projet(
                        &archive,
                        &destination,
                        crate::project::portable::PolitiqueCollision::Refuser,
                    ) {
                        Ok(rapport) => {
                            let note = format!(
                                "Sauvegarde importée : {} fichier(s).",
                                rapport.ecrits.len()
                            );
                            let note = note_avec_versions(note, &archive);
                            crate::project::portable::SortieImport::Fait(destination, note)
                        }
                        Err(e) => {
                            crate::project::portable::SortieImport::Erreur(format!("Import : {e}"))
                        }
                    }
                },
                Message::ProjetImporte,
            )
        }

        Message::ProjetImportConfirmer(archive, destination) => {
            state.confirmation = None;
            // Le remplacement confirmé est un geste délibéré et rare : il
            // reste synchrone, et l'épreuve de l'import en tient le contrat
            // (la question vient avant, le mot venu remplace). La voie
            // commune, elle, écrit hors du thread de l'interface.
            match crate::project::portable::importer_projet(
                &archive,
                &destination,
                crate::project::portable::PolitiqueCollision::VersCorbeille,
            ) {
                Ok(rapport) => {
                    let note = format!(
                        "Sauvegarde importée : {} fichier(s), {} remplacé(s) — dans la corbeille.",
                        rapport.ecrits.len(),
                        rapport.remplaces.len()
                    );
                    // Les versions jointes sont installées avant d'ouvrir le
                    // projet : le premier rendu doit déjà les connaître.
                    let note = note_avec_versions(note, &archive);
                    state.projects = crate::project::list_projects();
                    state.ouvrir_projet_espace(
                        destination,
                        crate::app::espace::Ouverture::Remplacer,
                    );
                    state.note = Some(crate::app::state::Note::info(note));
                }
                Err(e) => {
                    state.note = Some(crate::app::state::Note::erreur(format!("Import : {e}")))
                }
            }
            Task::none()
        }

        Message::ProjetImporte(sortie) => {
            match sortie {
                crate::project::portable::SortieImport::Fait(destination, mot) => {
                    state.projects = crate::project::list_projects();
                    state.ouvrir_projet_espace(
                        destination,
                        crate::app::espace::Ouverture::Remplacer,
                    );
                    state.note = Some(crate::app::state::Note::info(mot));
                }
                crate::project::portable::SortieImport::Erreur(e) => {
                    state.note = Some(crate::app::state::Note::erreur(e));
                }
            }
            Task::none()
        }

        // Les exports décidés par l'expérience DOCX/Markdown : le
        // Markdown au canonique, le DOCX par LibreOffice — les notes y
        // deviennent de vraies notes de bas de page.
        Message::ExportMarkdownStandard => Task::perform(
            async move {
                rfd::AsyncFileDialog::new()
                    .add_filter("Markdown", &["md", "markdown"])
                    .set_file_name("document.md")
                    .save_file()
                    .await
                    .map(|fichier| fichier.path().to_path_buf())
            },
            Message::ExportMarkdownStandardChoisi,
        ),

        Message::ExportMarkdownStandardChoisi(cible) => {
            let Some(cible) = cible else {
                return Task::none();
            };
            let texte = crate::langage::export::vers_markdown_standard(&state.editor.content());
            match crate::services::stockage::ecrire_atomique(&cible, &texte) {
                Ok(()) => {
                    state.note = Some(crate::app::state::Note::info(format!(
                        "Markdown standard exporté : {}.",
                        cible.display()
                    )))
                }
                Err(e) => {
                    state.note = Some(crate::app::state::Note::erreur(format!(
                        "Export Markdown standard : {e}"
                    )))
                }
            }
            Task::none()
        }

        Message::ExportMarkdown => Task::perform(
            async move {
                rfd::AsyncFileDialog::new()
                    .add_filter("Markdown", &["md", "markdown"])
                    .set_file_name("document.md")
                    .save_file()
                    .await
                    .map(|fichier| fichier.path().to_path_buf())
            },
            Message::ExportMarkdownChoisi,
        ),

        Message::ExportMarkdownChoisi(cible) => {
            let Some(cible) = cible else {
                return Task::none();
            };
            let texte = crate::langage::export::vers_markdown(&state.editor.content());
            match crate::services::stockage::ecrire_atomique(&cible, &texte) {
                Ok(()) => {
                    state.note = Some(crate::app::state::Note::info(format!(
                        "Markdown exporté : {}.",
                        cible.display()
                    )))
                }
                Err(e) => {
                    state.note = Some(crate::app::state::Note::erreur(format!(
                        "Export Markdown : {e}"
                    )))
                }
            }
            Task::none()
        }

        Message::ExportDocx => Task::perform(
            async move {
                let reponse = rfd::AsyncMessageDialog::new()
                    .set_title("Exporter en DOCX")
                    .set_level(rfd::MessageLevel::Info)
                    .set_description(
                        "Le DOCX passe par LibreOffice : titres, tableaux, images et notes de \
                         bas de page sont conservés. La composition exacte du document reste \
                         celle du PDF.",
                    )
                    .set_buttons(rfd::MessageButtons::OkCancel)
                    .show()
                    .await;
                if reponse != rfd::MessageDialogResult::Ok {
                    return None;
                }
                rfd::AsyncFileDialog::new()
                    .add_filter("DOCX", &["docx"])
                    .set_file_name("document.docx")
                    .save_file()
                    .await
                    .map(|fichier| fichier.path().to_path_buf())
            },
            Message::ExportDocxChoisi,
        ),

        Message::ExportDocxChoisi(cible) => {
            let Some(cible) = cible else {
                state.note = Some(crate::app::state::Note::info("Export annulé".to_string()));
                return Task::none();
            };
            let source = state.editor.content();
            let dossier_projet = state.project.dir.clone();
            state.export_status = Some("Export DOCX en cours…".to_string());
            Task::perform(
                smol::unblock(move || {
                    let resultat = crate::langage::export::vers_docx_projet(
                        &source,
                        Some(&dossier_projet),
                        &cible,
                    );
                    (cible, resultat)
                }),
                |(cible, resultat)| Message::ExportDocxTermine(cible, resultat),
            )
        }

        Message::ExportDocxTermine(cible, resultat) => {
            state.export_status = None;
            match resultat {
                Ok(()) => {
                    state.note = Some(crate::app::state::Note::info(format!(
                        "DOCX exporté : {}. Les notes y sont de vraies notes de bas de page.",
                        cible.display()
                    )))
                }
                Err(e) => {
                    state.note = Some(crate::app::state::Note::erreur(format!(
                        "Export DOCX : {e}"
                    )))
                }
            }
            Task::none()
        }

        Message::PdfExported(result) => {
            state.export_status = Some(match result {
                Ok(path) => format!("PDF exporté : {path}"),
                Err(error) => error,
            });

            Task::none()
        }

        Message::StartRename(path) => {
            // Le titre actuel amorce la saisie : on corrige plus souvent qu'on
            // ne réécrit entièrement.
            let buffer = state
                .project
                .chapters
                .iter()
                .find(|chapter| chapter.path == path)
                .map(|chapter| chapter.title.clone())
                .unwrap_or_default();

            state.renaming = Some(super::ChapterRename { path, buffer });

            // Le focus va à la saisie : sans lui, la frappe part dans
            // l'éditeur et s'insère dans le document.
            iced::widget::operation::focus(crate::ui::rename::id_du_renommage())
        }

        Message::RenameChanged(text) => {
            if let Some(renaming) = state.renaming.as_mut() {
                renaming.buffer = text;
            }

            Task::none()
        }

        Message::RenameCancel => {
            state.renaming = None;

            Task::none()
        }

        Message::RenameCommit => {
            let Some(renaming) = state.renaming.clone() else {
                return Task::none();
            };

            let title = renaming.buffer.trim().to_string();

            // Un titre vide laisserait un nom de fichier sans signification.
            if title.is_empty() {
                state.export_status = Some("Le titre ne peut pas être vide.".to_string());

                return Task::none();
            }

            match crate::project::rename_chapter(&state.project, &renaming.path, &title) {
                Ok(new_path) => {
                    state.renaming = None;

                    // Le chapitre renommé peut être celui qui est ouvert : son
                    // chemin a changé, l'éditeur doit suivre.
                    if state.editor.path.as_deref() == Some(renaming.path.as_path()) {
                        state.editor.path = Some(new_path);
                    }

                    state.refresh_context();

                    Task::none()
                }
                Err(error) => {
                    // Le message reste affiché : sans lui, un renommage refusé
                    // (titre déjà pris) serait indiscernable d'un clic perdu.
                    state.export_status = Some(format!("Renommage : {error}"));

                    Task::none()
                }
            }
        }

        // L'appelant ne route ici que les messages de fichiers ; ce bras
        // n'existe que pour que le match soit complet.
        _ => Task::none(),
    }
}

/// Ajoute à la note d'import ce qu'il est advenu des versions bibliques
/// jointes. Une archive sans versions ne change rien ; une archive abîmée le
/// dit sans effacer le compte rendu de l'import.
fn note_avec_versions(note: String, archive: &std::path::Path) -> String {
    match crate::project::portable::restaurer_versions(archive) {
        Ok(0) => note,
        Ok(nombre) => format!("{note} {nombre} version(s) biblique(s) jointe(s) restaurée(s)."),
        Err(erreur) => format!("{note} Versions bibliques non restaurées : {erreur}"),
    }
}

/// Prévisualise l'import d'un fragment : la conversion est calculée d'avance
/// et montrée — ce qui s'est converti, ce qui reste brut — avant d'entrer
/// dans le tampon. Le fichier d'origine ne se touche jamais.
fn preparer_import(
    state: &mut crate::app::state::State,
    chemin: std::path::PathBuf,
    contenu: &str,
) {
    let (document, rapport) = crate::langage::migration::importer_typst_avec_rapport(contenu);
    let texte = crate::langage::serialiser(&document);
    let nom = chemin
        .file_name()
        .map(|nom| nom.to_string_lossy().into_owned())
        .unwrap_or_else(|| "le fragment".to_string());
    let mut question = format!(
        "Importer « {nom} » à la fin de votre texte ? {} convertis, {} restés en Typst brut.",
        rapport.elements_convertis, rapport.blocs_bruts
    );
    if !rapport.avertissements.is_empty() {
        question.push(' ');
        question.push_str(&rapport.avertissements.join(" "));
    }
    let empreinte = crate::project::empreinte_contenu(&std::fs::read(&chemin).unwrap_or_default());
    state.importation = Some(crate::app::state::Importation {
        chemin,
        texte,
        empreinte,
    });
    state.confirmation = Some(crate::app::state::Confirmation {
        question,
        action: Message::ImportAppliquer,
    });
}

/// Le même aperçu pour un fichier `.tw` : la transformation est la
/// normalisation — lecture puis écriture — et aucune pièce n'y perd rien.
fn preparer_import_tw(
    state: &mut crate::app::state::State,
    chemin: std::path::PathBuf,
    contenu: &str,
) {
    let document = crate::langage::parse(contenu);
    let texte = crate::langage::serialiser(&document);
    let nom = chemin
        .file_name()
        .map(|nom| nom.to_string_lossy().into_owned())
        .unwrap_or_else(|| "le fichier".to_string());
    let question = format!(
        "Importer « {nom} » à la fin de votre texte ? {} éléments.",
        document.blocs.len()
    );
    let empreinte = crate::project::empreinte_contenu(&std::fs::read(&chemin).unwrap_or_default());
    state.importation = Some(crate::app::state::Importation {
        chemin,
        texte,
        empreinte,
    });
    state.confirmation = Some(crate::app::state::Confirmation {
        question,
        action: Message::ImportAppliquer,
    });
}

/// Décompresse un projet `.tw` et l'ouvre — le geste qu'on attend d'un
/// fichier de projet, depuis l'OS comme depuis « Ouvrir… ».
///
/// Le texte vivant n'est jamais jeté : une sauvegarde passe d'abord. Un
/// fichier déjà extrait se rouvre sans créer de copie ; un autre reçoit un
/// dossier libre.
fn ouvrir_le_projet_tw(
    state: &mut crate::app::state::State,
    chemin: std::path::PathBuf,
    contenu: &str,
) -> Task<Message> {
    if state.editor.is_modified() {
        let _ = state.persist();
    }

    match crate::project::portable::extraire_projet(
        contenu,
        &chemin,
        &crate::project::projects_dir(),
    ) {
        Ok(dir) => {
            state.projects = crate::project::list_projects();
            state.ouvrir_projet_espace(dir, crate::app::espace::Ouverture::Remplacer);
            state.note = Some(crate::app::state::Note::info(format!(
                "Projet reconstruit depuis {}.",
                chemin.display()
            )));
            state.export_status = None;
        }
        Err(probleme) => {
            state.note = Some(crate::app::state::Note::erreur(format!(
                "Ouverture du projet : {probleme}"
            )));
        }
    }

    Task::none()
}

/// Importe une image sans remplacer une image homonyme déjà présente.
fn copier_image_dans_projet(
    projet: &std::path::Path,
    chemin: &std::path::Path,
) -> std::io::Result<std::path::PathBuf> {
    use std::io::{Error, ErrorKind};

    let dossier = projet.join("images");
    std::fs::create_dir_all(&dossier)?;
    let racine = projet.canonicalize()?;
    let images = dossier.canonicalize()?;
    if images.parent() != Some(racine.as_path()) {
        return Err(Error::new(
            ErrorKind::PermissionDenied,
            "Le dossier images se trouve hors du projet.",
        ));
    }
    let nom = chemin
        .file_name()
        .ok_or_else(|| Error::new(ErrorKind::InvalidInput, "Nom d'image absent"))?;
    let base = chemin.file_stem().unwrap_or(nom);
    let extension = chemin.extension();
    let mut source = std::fs::File::open(chemin)?;
    for indice in 1u64.. {
        let nom = if indice == 1 {
            nom.to_os_string()
        } else {
            let mut nom = base.to_os_string();
            nom.push(format!("-{indice}"));
            if let Some(extension) = extension {
                nom.push(".");
                nom.push(extension);
            }
            nom
        };
        let destination = dossier.join(&nom);
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&destination)
        {
            Ok(mut copie) => {
                std::io::copy(&mut source, &mut copie)
                    .and_then(|_| copie.sync_all())
                    .map_err(|erreur| {
                        Error::new(
                            erreur.kind(),
                            format!(
                                "{erreur}. Copie éventuellement incomplète : {}",
                                destination.display()
                            ),
                        )
                    })?;
                return Ok(std::path::PathBuf::from("images").join(nom));
            }
            Err(erreur) if erreur.kind() == ErrorKind::AlreadyExists => continue,
            Err(erreur) => return Err(erreur),
        }
    }
    Err(Error::other("Aucun nom disponible pour l'image."))
}

/// Empêche un export d'écraser un document ouvert ou un projet sans verrou.
pub(super) fn verifier_destination_export(
    state: &State,
    chemin: &std::path::Path,
) -> Result<(), String> {
    let parent = chemin
        .parent()
        .ok_or("Destination sans dossier parent")?
        .canonicalize()
        .map_err(|e| format!("Dossier de destination inaccessible : {e}"))?;
    let nom = chemin.file_name().ok_or("Nom de destination absent")?;
    let destination = parent.join(nom);
    let est_ouvert = state
        .editor
        .path
        .as_ref()
        .is_some_and(|p| crate::project::same_file(p, &destination))
        || state.espace.vues.values().any(|v| {
            v.editor
                .path
                .as_ref()
                .is_some_and(|p| crate::project::same_file(p, &destination))
        });
    if est_ouvert {
        return Err(
            "La copie remplacerait un document ouvert. Choisissez un autre nom.".to_string(),
        );
    }
    let mut racines: Vec<_> = crate::project::list_projects()
        .into_iter()
        .map(|p| p.dir)
        .collect();
    racines.push(state.project.dir.clone());
    racines.extend(state.espace.vues.values().map(|v| v.project.dir.clone()));
    for ancetre in parent.ancestors() {
        let marqueur = ancetre
            .join(".verrou-natif")
            .try_exists()
            .map_err(|e| format!("Destination inaccessible : {e}"))?
            || ancetre
                .join(".verrou")
                .try_exists()
                .map_err(|e| format!("Destination inaccessible : {e}"))?;
        // Un dossier qui porte la signature de l'appli (`document.tw`) est un
        // de ses projets, même sans verrou : elle ne le détient pas, elle
        // n'écrit pas dedans. Un dossier Typst ordinaire, lui, reste libre :
        // `main.typ` seul n'est pas notre marque.
        let structure_projet = ancetre
            .join("document.tw")
            .try_exists()
            .map_err(|e| format!("Destination inaccessible : {e}"))?;
        if marqueur || structure_projet {
            racines.push(ancetre.to_path_buf());
        }
    }
    for racine in racines {
        let Ok(resolue) = racine.canonicalize() else {
            if chemin.starts_with(&racine) {
                return Err("Le projet de destination est inaccessible.".to_string());
            }
            continue;
        };
        if !destination.starts_with(&resolue) {
            continue;
        }
        let possede_verrou = state
            .espace
            .verrous
            .keys()
            .any(|p| p.canonicalize().is_ok_and(|p| p == resolue))
            || (state.verrou.is_some()
                && state.project.dir.canonicalize().is_ok_and(|p| p == resolue));
        if !possede_verrou {
            return Err("Le projet de destination n'est pas ouvert en écriture. Choisissez un autre dossier ou ouvrez d'abord ce projet.".to_string());
        }
        let existe = match std::fs::symlink_metadata(&destination) {
            Ok(_) => true,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
            Err(e) => return Err(format!("Destination inaccessible : {e}")),
        };
        if existe
            && (destination.extension().is_some_and(|e| {
                ["tw", "typ", "bib", "toml", "json"]
                    .iter()
                    .any(|x| e.eq_ignore_ascii_case(x))
            }) || nom == ".verrou"
                || nom == ".verrou-natif")
        {
            return Err(
                "Cette copie remplacerait un fichier du projet. Choisissez un autre nom."
                    .to_string(),
            );
        }
    }
    Ok(())
}

fn verifier_destination_copie(state: &State, chemin: &std::path::Path) -> Result<(), String> {
    let extension_attendue = if state.editor.is_intermediate() {
        "tw"
    } else {
        "typ"
    };
    if chemin
        .extension()
        .is_none_or(|extension| !extension.eq_ignore_ascii_case(extension_attendue))
    {
        return Err(format!(
            "La copie de cette source doit porter l'extension .{extension_attendue}. Choisissez un autre nom."
        ));
    }
    verifier_destination_export(state, chemin)
}

fn save_as_task(intermediaire: bool) -> Task<Message> {
    let (filtre, extension, nom) = if intermediaire {
        ("Typst Writer", "tw", "copie.tw")
    } else {
        ("Typst", "typ", "copie.typ")
    };
    Task::perform(
        async move {
            rfd::AsyncFileDialog::new()
                .add_filter(filtre, &[extension])
                .set_file_name(nom)
                .save_file()
                .await
                .map(|file| file.path().to_path_buf())
        },
        Message::FileSaved,
    )
}

/// Applique les modifications du renommage aux fichiers.
///
/// Chaque fichier est écrit par **remplacement** : le contenu nouveau est
/// complet avant d'exister, jamais à moitié — une coupure au milieu laisse
/// l'ancien ou le nouveau, jamais entre les deux. Le document ouvert, s'il est
/// touché, est rouvert sur son contenu neuf : la même opération qu'à
/// Les trois issues d'un import de style, tenues en un seul endroit :
/// choisi (avec l'écart éventuel à dire), parent manquant (le geste se
/// propose), ou refusé (rien ne change).
fn appliquer_style(state: &mut State, resultat: crate::project::ImportationStyle) {
    match resultat {
        crate::project::ImportationStyle::Choisi {
            chemin,
            avertissement,
        } => {
            if let Some(dialogue) = state.mise_en_page.as_mut() {
                dialogue.reglages.modifier(
                    crate::mise_en_page::modele::Champ::BibliographieStyle,
                    chemin.display().to_string(),
                );
                dialogue.modifie = true;
            }

            let message = match avertissement {
                Some(ecart) => format!("Style importé : {} — {ecart}", chemin.display()),
                None => format!(
                    "Style importé : {} est une copie du projet, l'original n'a pas bougé.",
                    chemin.display()
                ),
            };
            state.note = Some(crate::app::state::Note::info(message));
        }
        crate::project::ImportationStyle::ParentManquant {
            chemin,
            titre,
            parent,
        } => {
            // Le style dépendant est conservé, mais rien n'est choisi : le
            // parent manque, et le geste se propose — jamais un
            // téléchargement silencieux.
            state.style_dependant_en_attente = Some((titre.clone(), parent.clone()));
            state.note = Some(crate::app::state::Note::info(format!(
                "« {titre} » est conservé ({}) mais son parent ({parent}) n'est pas sur cette machine : le choix précédent reste.",
                chemin.display()
            )));
            state.confirmation = Some(crate::app::state::Confirmation {
                question: format!(
                    "Le style « {titre} » a besoin de son parent ({parent}). Le télécharger depuis le dépôt des styles ?"
                ),
                action: Message::StyleParentTelecharger,
            });
        }
    }
}

/// Le tampon est-il un chapitre `.typ` (Typst brut) plutôt qu'un document
/// `.tw` ? Le dialecte des gestes d'insertion en dépend (R5).
fn sur_typst(editor: &crate::editor::EditorState) -> bool {
    editor
        .path
        .as_deref()
        .and_then(|chemin| chemin.extension())
        .is_some_and(|extension| extension == "typ")
}
