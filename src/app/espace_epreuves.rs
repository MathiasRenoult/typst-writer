//! Épreuves d'intégration exécutées uniquement dans un HOME jetable.
use super::*;

/// Crée un projet par le vrai geste : le dialogue, puis la validation.
fn creer_un_projet(state: &mut crate::app::State, nom: &str) {
    let _ = update(state, Message::ProjetCreer);
    let _ = update(state, Message::ProjetNom(nom.to_string()));
    let _ = update(state, Message::ProjetValider);
}

/// Crée un projet depuis une base — un projet-modèle (demande de
/// l'auteur : un modèle est un projet comme un autre).
fn creer_depuis(state: &mut crate::app::State, nom: &str, base: &str) {
    let _ = update(state, Message::ProjetCreer);
    let _ = update(state, Message::ProjetNom(nom.to_string()));
    let _ = update(state, Message::ProjetBase(base.to_string()));
    let _ = update(state, Message::ProjetValider);
}
fn etat_isole_avec_accueil() -> State {
    assert_eq!(
        std::env::var("TYPST_WRITER_TEST_ESPACE").as_deref(),
        Ok("1"),
        "cette épreuve exige un HOME jetable explicite"
    );
    let home = PathBuf::from(std::env::var_os("HOME").unwrap());
    assert!(home.starts_with(std::env::temp_dir()));
    State::new()
}

/// L'état d'une épreuve ordinaire : l'accueil de première ouverture est
/// déjà passé, comme chez un utilisateur qui rouvre son travail. Les
/// épreuves de l'accueil lui-même utilisent `etat_isole_avec_accueil`.
fn etat_isole() -> State {
    let mut state = etat_isole_avec_accueil();
    if state.accueil.is_some() {
        let _ = update(&mut state, Message::AccueilPasser);
    }
    state
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_panneau_personne_repond() {
    let mut state = etat_isole();

    let _ = update(&mut state, Message::PersonnePanneauOuvrir);
    assert!(
        state.plugins.personnes.panneau.is_some(),
        "le panneau s'ouvre"
    );

    let _ = update(&mut state, Message::PersonnePanneauNouvelle);
    let _ = update(
        &mut state,
        Message::PersonnePanneauChamp("cle".into(), "augustin".into()),
    );

    let panneau = state.plugins.personnes.panneau.as_ref().expect("panneau");
    assert_eq!(
        panneau.edition.cle, "augustin",
        "la saisie arrive au panneau"
    );

    let _ = update(&mut state, Message::PersonnePanneauFermer);
    assert!(
        state.plugins.personnes.panneau.is_none(),
        "le panneau se ferme"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_composeur_cree_et_insere_une_personne() {
    let mut state = etat_isole();
    let _ = update(&mut state, Message::PersonnePanneauOuvrir);
    let _ = update(&mut state, Message::PersonnePanneauNouvelle);

    for (champ, valeur) in [("cle", "augustin"), ("nom", "Augustin d'Hippone")] {
        let _ = update(
            &mut state,
            Message::PersonnePanneauChamp(champ.to_string(), valeur.to_string()),
        );
    }

    let panneau = state.plugins.personnes.panneau.as_ref().expect("panneau");
    assert_eq!(panneau.edition.cle, "augustin");
    assert_eq!(panneau.edition.nom, "Augustin d'Hippone");

    // La fiche s'enregistre, puis la balise s'insère.
    let _ = update(&mut state, Message::PersonnePanneauEnregistrer);
    assert!(
        state
            .plugins
            .personnes
            .entrees
            .iter()
            .any(|entree| entree.cle == "augustin"),
        "la fiche est entrée dans le registre"
    );

    let _ = update(&mut state, Message::PersonnePanneauInserer);
    assert!(
        state.editor.content().contains("{{p augustin}}"),
        "la balise est insérée : {}",
        state.editor.content()
    );
    assert!(
        state.plugins.personnes.panneau.is_none(),
        "le panneau s'est refermé"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_registre_ne_se_ferme_pas_quand_on_change_d_onglet() {
    let mut state = etat_isole();

    // Deux projets, donc deux contextes de plugins différents.
    creer_un_projet(&mut state, "onglet-un");
    let premier = state.project.dir.clone();
    creer_un_projet(&mut state, "onglet-deux");
    let second = state.project.dir.clone();
    assert_ne!(premier, second);

    // Le second ouvre un onglet de plus ; le premier redevient l'actif.
    state.maj_tenu = true;
    let _ = update(&mut state, Message::OpenProject(premier.clone()));
    state.maj_tenu = false;
    assert_eq!(state.project.dir, premier);
    assert!(
        !state.espace.vues.is_empty(),
        "l'autre projet reste ouvert dans un onglet"
    );

    let actif = state.espace.active;
    let autre = *state
        .espace
        .vues
        .iter()
        .find(|(_, vue)| vue.project.dir == second)
        .map(|(id, _)| id)
        .expect("l'onglet du second projet");

    // Le registre est ouvert dans l'onglet regardé.
    let _ = update(&mut state, Message::PersonnesFenetreOuvrir);
    assert!(state.plugins.personnes.fenetre);

    // Un résultat de fond revient à l'autre onglet : l'application change de
    // contexte pour le servir, puis revient au nôtre.
    let _ = update(
        &mut state,
        Message::RetourVue(autre, Box::new(Message::RenderTick)),
    );

    assert_eq!(
        state.espace.active, actif,
        "l'onglet regardé reprend la main"
    );
    assert!(
        state.plugins.personnes.fenetre,
        "le registre survit au passage dans l'autre onglet"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_panneau_cherche_dans_les_trois_etendues() {
    use crate::plugins::personnes::Portee;

    let mut state = etat_isole();
    creer_un_projet(&mut state, "etendues-personnes");

    // Par défaut, la liste livrée avec l'application : le catalogue est là.
    let _ = update(&mut state, Message::PersonnePanneauOuvrir);
    assert_eq!(state.plugins.personnes.portee, Portee::Application);
    assert!(
        state.plugins.personnes.portee_entrees.len() >= 900,
        "le catalogue livré : {}",
        state.plugins.personnes.portee_entrees.len()
    );
    assert!(
        state
            .plugins
            .personnes
            .portee_entrees
            .iter()
            .any(|entree| entree.cle == "augustin")
    );

    // Choisir une fiche du catalogue la remplit avec tous ses champs
    // (nom simple, alias, naissance et mort séparées, qualité, variantes),
    // puis l'insérer l'écrit dans le registre du projet et pose la balise.
    let _ = update(
        &mut state,
        Message::PersonnePanneauChoisir("augustin".to_string()),
    );
    {
        let ed = &state
            .plugins
            .personnes
            .panneau
            .as_ref()
            .expect("panneau ouvert")
            .edition;
        assert_eq!(ed.nom, "Augustin d'Hippone");
        assert_eq!(ed.nom_simple, "Augustin");
        assert_eq!(ed.alias, "Saint Augustin");
        assert_eq!(ed.naissance, "354");
        assert_eq!(ed.mort, "430");
        assert!(ed.dates.is_empty(), "naissance et mort sont séparées");
        assert!(!ed.qualite.is_empty());
        assert!(!ed.variantes.is_empty());
    }
    let _ = update(&mut state, Message::PersonnePanneauInserer);
    assert!(
        state
            .plugins
            .personnes
            .entrees
            .iter()
            .any(|entree| entree.cle == "augustin"),
        "la fiche du catalogue entre dans le registre du projet"
    );
    assert!(state.editor.content().contains("{{p augustin}}"));

    // « Ce document » : la personne désormais citée, et elle seule.
    let _ = update(&mut state, Message::PersonnePanneauOuvrir);
    let _ = update(&mut state, Message::PersonnePanneauPortee(Portee::Fichier));
    let citees: Vec<&str> = state
        .plugins
        .personnes
        .portee_entrees
        .iter()
        .map(|entree| entree.cle.as_str())
        .collect();
    assert_eq!(citees, vec!["augustin"], "le document ne cite qu'Augustin");

    // « Tous les projets » : le registre de ce projet s'y retrouve.
    let _ = update(&mut state, Message::PersonnePanneauPortee(Portee::Projets));
    assert!(
        state
            .plugins
            .personnes
            .portee_entrees
            .iter()
            .any(|entree| entree.cle == "augustin"),
        "le registre du projet est dans la liste des projets"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_seule_surface_personnes_a_la_fois() {
    let mut state = etat_isole();

    // Le panneau du composeur reste ouvert…
    let _ = update(&mut state, Message::PersonnePanneauOuvrir);
    assert!(state.plugins.personnes.panneau.is_some());

    // … puis on demande le registre : il ne doit pas s'ouvrir sous le
    // panneau, sinon celui du dessus mange tous les gestes.
    let _ = update(&mut state, Message::PersonnesFenetreOuvrir);
    assert!(
        state.plugins.personnes.panneau.is_none(),
        "le registre s'ouvre sans panneau au-dessus de lui"
    );
    assert!(state.plugins.personnes.fenetre);

    // Le même nettoyage pour la fiche de création.
    let _ = update(&mut state, Message::PersonnePanneauOuvrir);
    let _ = update(&mut state, Message::PersonnesCreer);
    assert!(state.plugins.personnes.edition.is_some());
    assert!(
        state.plugins.personnes.panneau.is_none(),
        "la fiche de création s'ouvre seule"
    );

    // Et elle répond : la saisie arrive, l'enregistrement entre au registre.
    let _ = update(
        &mut state,
        Message::EditionPersonneChamp("cle".into(), "augustin".into()),
    );
    let _ = update(
        &mut state,
        Message::EditionPersonneChamp("nom".into(), "Augustin d'Hippone".into()),
    );

    let edition = state
        .plugins
        .personnes
        .edition
        .as_ref()
        .expect("fiche de création");
    assert_eq!(edition.cle, "augustin", "la clé s'écrit");
    assert_eq!(edition.nom, "Augustin d'Hippone", "le nom s'écrit");

    let _ = update(&mut state, Message::EditionPersonneEnregistrer);
    assert!(
        state
            .plugins
            .personnes
            .entrees
            .iter()
            .any(|entree| entree.cle == "augustin"),
        "la personne est enregistrée"
    );
    assert!(
        state.plugins.personnes.edition.is_none(),
        "la fiche se ferme"
    );
}

/// Ouvrir un `.tw` de projet le décompresse : le dossier de travail naît,
/// le texte s'affiche sans sa clôture, et le fichier d'origine est retenu.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn ouvrir_un_tw_de_projet_le_decompresse() {
    let mut state = etat_isole();

    let texte = "= Chapitre reconstruit\n\nUn texte^[note].\n\n~~~~ tw-portable:3\n  @normes\n  langue = \"fr\"\n~~~~\n";
    let fichier = std::env::temp_dir().join(format!("livre-ouvert-{}.tw", std::process::id()));
    std::fs::write(&fichier, texte).expect("fichier");

    let _ = update(
        &mut state,
        Message::FileOpened(Some((fichier.clone(), texte.to_string()))),
    );

    let attendu = fichier
        .file_stem()
        .map(|nom| nom.to_string_lossy().to_string())
        .expect("nom du fichier");
    assert_eq!(
        state.project.dir.file_name().and_then(|nom| nom.to_str()),
        Some(attendu.as_str()),
        "le dossier de travail porte le nom du fichier"
    );
    assert!(
        state.project.dir.join("document.tw").is_file(),
        "le document est décompressé"
    );
    assert_eq!(
        crate::project::portable::origine(&state.project.dir)
            .map(|chemin| chemin.canonicalize().unwrap_or(chemin)),
        Some(fichier.canonicalize().expect("fichier")),
        "le projet retient le fichier dont il vient"
    );

    let document = state.editor.content();
    assert!(document.contains("Chapitre reconstruit"), "{document}");
    assert!(
        !document.contains("tw-portable"),
        "la clôture n'entre pas dans le texte : {document}"
    );

    let _ = std::fs::remove_file(&fichier);
}

/// Une sauvegarde écrit l'instantané : le projet entier dans un seul `.tw`,
/// à la racine du dossier, ressource comprise.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_sauvegarde_ecrit_l_instantane_du_projet() {
    let mut state = etat_isole();

    // Un projet neuf, né dans l'application : la session ne désigne pas un
    // projet extrait d'un fichier, dont l'instantané vit ailleurs.
    let dir = crate::project::creer_au_nom(&crate::project::projects_dir(), "reprise")
        .expect("projet neuf");
    state.ouvrir_projet_espace(dir, crate::app::espace::Ouverture::Remplacer);

    // Une image du projet : elle doit voyager dans le fichier unique.
    let images = state.project.dir.join("images");
    std::fs::create_dir_all(&images).expect("images");
    std::fs::write(images.join("coupe.png"), b"\x89PNG\r\n").expect("image");

    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "Un texte de travail\n".into(),
        )),
    );
    let _ = update(&mut state, Message::SaveTick);

    let nom = state
        .project
        .dir
        .file_name()
        .expect("nom du projet")
        .to_string_lossy()
        .to_string();
    let instantane = state.project.dir.join(format!("{nom}.tw"));

    assert!(
        instantane.is_file(),
        "la sauvegarde écrit l'instantané : {}",
        instantane.display()
    );

    let texte = std::fs::read_to_string(&instantane).expect("instantané");
    assert!(texte.contains("tw-portable:3"), "{texte}");
    assert!(
        texte.contains("Un texte de travail"),
        "le texte y est : {texte}"
    );
    assert!(
        texte.contains("@ressource images/coupe.png"),
        "l'image y est : {texte}"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn l_accueil_de_premiere_ouverture_ecrit_les_metadonnees() {
    let mut state = etat_isole_avec_accueil();

    assert!(
        state.accueil.is_some(),
        "premier démarrage : l'accueil s'ouvre"
    );

    let _ = update(&mut state, Message::AccueilTitre("Une étude".to_string()));
    let _ = update(&mut state, Message::AccueilAuteur("Augustin".to_string()));
    let _ = update(&mut state, Message::AccueilCommencer);

    assert!(
        state.accueil.is_none(),
        "l'accueil se ferme après validation"
    );

    let metadonnees = crate::project::metadonnees::Metadonnees::charger(&state.project.dir);
    assert_eq!(metadonnees.valeur("titre"), Some("Une étude"));
    assert_eq!(metadonnees.valeur("auteur"), Some("Augustin"));

    let session = crate::project::load_session();
    assert!(
        session.accueil_vu,
        "l'accueil ne revient pas au prochain démarrage"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn l_accueil_se_passe_sans_ecrire_de_metadonnees() {
    let mut state = etat_isole_avec_accueil();

    let _ = update(&mut state, Message::AccueilPasser);

    assert!(state.accueil.is_none());
    assert!(
        !state.project.dir.join("metadonnees.toml").exists(),
        "passer l'accueil ne crée pas de fichier"
    );
    assert!(crate::project::load_session().accueil_vu);
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_tic_d_edition_ne_lance_pas_de_compilation() {
    let mut state = etat_isole();
    assert_eq!(state.mode, crate::app::state::ModeVue::Edition);
    state.render.done = false;

    let _ = update(&mut state, Message::RenderTick);

    assert!(
        !state.render.pending,
        "sans vue de rendu, l'édition ne doit pas compiler le document"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_selection_et_la_recherche_du_rendu_se_routent() {
    use typst::layout::{Abs, Point, Rect, Size};
    use typst::syntax::Span;

    let mut state = etat_isole();
    let page = crate::typst::texte::PageTexte {
        taille: Size::new(Abs::pt(500.0), Abs::pt(700.0)),
        glyphes: vec![
            crate::typst::texte::GlyphePlace {
                texte: "Bonjour".into(),
                rect: Rect::new(
                    Point::new(Abs::pt(10.0), Abs::pt(10.0)),
                    Point::new(Abs::pt(60.0), Abs::pt(24.0)),
                ),
                ligne: 0,
                span: Span::detached(),
            },
            crate::typst::texte::GlyphePlace {
                texte: " monde".into(),
                rect: Rect::new(
                    Point::new(Abs::pt(60.0), Abs::pt(10.0)),
                    Point::new(Abs::pt(110.0), Abs::pt(24.0)),
                ),
                ligne: 0,
                span: Span::detached(),
            },
        ],
        liens: Vec::new(),
        texte: "Bonjour monde".to_string(),
        recherche: "bonjour monde".to_string(),
        ancres: vec![Some(0); 7]
            .into_iter()
            .chain(vec![Some(1); 6])
            .collect(),
    };
    let texte = std::sync::Arc::new(crate::typst::texte::DocumentTexte { pages: vec![page] });
    state.render.lecteur_empreinte = Some("v1".to_string());
    state.render.texte = Some(texte);
    state.render.texte_empreinte = Some("v1".to_string());

    let _ = update(
        &mut state,
        Message::SelectionApercuAppuyer {
            page: 0,
            point: (15.0, 15.0),
            etendue: false,
            clics: 1,
        },
    );
    assert_eq!(
        state
            .render
            .selection
            .map(|selection| selection.ancre.glyphe),
        Some(0)
    );

    let _ = update(
        &mut state,
        Message::SelectionApercuGlisser {
            page: 0,
            point: (70.0, 15.0),
        },
    );
    assert_eq!(
        state
            .render
            .selection
            .map(|selection| selection.focus.glyphe),
        Some(1)
    );

    let _ = update(&mut state, Message::RechercheApercuOuvrir);
    let _ = update(
        &mut state,
        Message::RechercheApercuMotif("BONJOUR".to_string()),
    );

    assert!(state.render.recherche_apercu.visible);
    assert_eq!(state.render.recherche_apercu.resultats.len(), 1);
    assert_eq!(state.render.recherche_apercu.resultats[0].debut, 0);

    let _ = update(&mut state, Message::RechercheApercuFermer);
    assert!(!state.render.recherche_apercu.visible);
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_migration_a_plat_reprend_les_documents_dun_premier_lancement() {
    assert_eq!(
        std::env::var("TYPST_WRITER_TEST_ESPACE").as_deref(),
        Ok("1")
    );
    let home = PathBuf::from(std::env::var_os("HOME").unwrap());
    assert!(home.starts_with(std::env::temp_dir()));
    let ancien = crate::services::stockage::work_dir().join("ancien.typ");
    std::fs::write(&ancien, "= Chapitre\n\nTexte conservé.\n").expect("source synthétique");
    let state = etat_isole();
    let texte =
        std::fs::read_to_string(state.project.dir.join("document.tw")).expect("document migré");
    assert!(
        texte.contains("Texte conservé"),
        "le texte migré est présent"
    );
    assert!(!ancien.exists(), "la source se trouve dans le projet");
    assert!(
        state.project.dir.join("chapitres/01-ancien.typ").is_file(),
        "l'original est conservé"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn creer_un_projet_existant_ne_reutilise_pas_son_dossier() {
    let state = etat_isole();
    let dir = state.project.dir.clone();
    let document = dir.join("document.tw");
    std::fs::write(&document, "TEXTE EXISTANT").expect("document synthétique");
    let resultat = crate::project::create(&state.project.name);
    assert!(
        resultat.is_err(),
        "une création ne doit pas réutiliser un projet existant"
    );
    assert_eq!(std::fs::read_to_string(document).unwrap(), "TEXTE EXISTANT");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn renommer_un_projet_enregistre_la_nouvelle_session_sans_frappe_supplementaire() {
    let mut state = etat_isole();
    let ancien = state.project.dir.clone();
    let nouveau = ancien.parent().unwrap().join("nouveau-nom");
    let _ = update(&mut state, Message::VueDupliquer);
    let _ = update(&mut state, Message::ProjetRenommer(ancien));
    let _ = update(&mut state, Message::ProjetNom("nouveau nom".into()));
    let _ = update(&mut state, Message::ProjetValider);
    drop(state);
    let restauree = etat_isole();
    assert_eq!(restauree.project.dir, nouveau);
    let disposition = restauree.disposition_complete().expect("espace restauré");
    assert_eq!(disposition.vues.len(), 2);
    assert!(disposition.vues.iter().all(|vue| vue.projet == nouveau));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn renommer_un_projet_conserve_toutes_ses_vues_et_leur_source_partagee() {
    let mut state = etat_isole();
    let ancien = state.project.dir.clone();
    let nouveau = ancien.parent().unwrap().join("nouveau-nom");
    let premiere_vue = state.espace.active;
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("AVANT ".into())),
    );
    let _ = update(&mut state, Message::VueDupliquer);
    let double = state.espace.active;
    let _ = update(&mut state, Message::ProjetRenommer(ancien));
    let _ = update(&mut state, Message::ProjetNom("nouveau nom".into()));
    let _ = update(&mut state, Message::ProjetValider);
    let _ = update(&mut state, Message::VueChoisir(premiere_vue));
    assert_eq!(state.project.dir, nouveau, "la vue garde le projet renommé");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("APRES ".into())),
    );
    let contenu = state.editor.content();
    assert_eq!(
        state.espace.vues[&double].editor.content(),
        contenu,
        "les vues partagent encore la source"
    );
    let _ = update(&mut state, Message::SaveTick);
    assert_eq!(
        std::fs::read_to_string(nouveau.join("document.tw")).unwrap(),
        contenu
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_exports_tardifs_dune_vue_remplacee_necrivent_pas() {
    let mut state = etat_isole();
    let ancienne_vue = state.espace.active;
    let home = PathBuf::from(std::env::var_os("HOME").unwrap());
    let pdf = home.join("tardif.pdf");
    let mise = home.join("tardif.toml");
    let _ = update(&mut state, Message::NewProject);
    let _ = update(
        &mut state,
        Message::RetourVue(
            ancienne_vue,
            Box::new(Message::PdfDestination(Ok((pdf.clone(), b"PDF".to_vec())))),
        ),
    );
    let _ = update(
        &mut state,
        Message::RetourVue(
            ancienne_vue,
            Box::new(Message::MiseEnPageDestination(mise.clone(), "TOML".into())),
        ),
    );
    assert!(!pdf.exists());
    assert!(!mise.exists());
}

#[cfg(unix)]
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_export_refuse_un_lien_vers_un_autre_projet() {
    let premiere = etat_isole();
    let home = PathBuf::from(std::env::var_os("HOME").unwrap());
    let lien = home.join("alias-projet");
    std::os::unix::fs::symlink(&premiere.project.dir, &lien).unwrap();
    let mut seconde = etat_isole();
    let _ = update(&mut seconde, Message::NewProject);
    let cible = lien.join("export.pdf");
    let _ = update(
        &mut seconde,
        Message::PdfDestination(Ok((cible.clone(), b"PDF".to_vec()))),
    );
    assert!(!cible.exists());
    assert!(
        seconde
            .export_status
            .as_ref()
            .is_some_and(|message| message.contains("projet"))
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_sauvegarde_conserve_la_version_precedente() {
    let mut state = etat_isole();
    let chemin = state.editor.path.clone().expect("document");
    let original = std::fs::read_to_string(&chemin).expect("document initial");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("NOUVELLE VERSION ".into())),
    );
    let attendu = state.editor.content();
    let _ = update(&mut state, Message::SaveTick);
    assert_eq!(std::fs::read_to_string(&chemin).unwrap(), attendu);
    let sauvegardes = state.project.dir.join("sauvegardes");
    let mut copies: Vec<_> = std::fs::read_dir(&sauvegardes)
        .expect("dossier des versions")
        .filter_map(Result::ok)
        .map(|entree| entree.path())
        .collect();
    copies.sort();
    assert_eq!(copies.len(), 1, "la version remplacée est conservée");
    assert_eq!(std::fs::read_to_string(&copies[0]).unwrap(), original);
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_changement_externe_nest_pas_ecrase_par_la_sauvegarde() {
    let mut state = etat_isole();
    let chemin = state.editor.path.clone().expect("document");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("EN MÉMOIRE ".into())),
    );
    let tampon = state.editor.content();
    std::fs::write(&chemin, "MODIFIÉ DEHORS").expect("changement extérieur");
    let _ = update(&mut state, Message::SaveTick);
    assert_eq!(std::fs::read_to_string(&chemin).unwrap(), "MODIFIÉ DEHORS");
    assert_eq!(
        state.editor.content(),
        tampon,
        "les frappes restent en mémoire"
    );
    assert!(
        state.confirmation.is_some(),
        "la question est posée une fois"
    );
    let _ = update(&mut state, Message::SaveTick);
    assert!(
        state.confirmation.is_some(),
        "la question reste posée, jamais répétée"
    );
    assert_eq!(std::fs::read_to_string(&chemin).unwrap(), "MODIFIÉ DEHORS");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn resoudre_le_conflit_conserve_la_version_du_disque() {
    let mut state = etat_isole();
    let chemin = state.editor.path.clone().expect("document");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("EN MÉMOIRE ".into())),
    );
    let tampon = state.editor.content();
    std::fs::write(&chemin, "MODIFIÉ DEHORS").expect("changement extérieur");
    let _ = update(&mut state, Message::SaveTick);
    let _ = update(&mut state, Message::ConfirmationConfirmer);
    assert_eq!(
        std::fs::read_to_string(&chemin).unwrap(),
        tampon,
        "le texte tapé est écrit"
    );
    let sauvegardes = state.project.dir.join("sauvegardes");
    let conservee = std::fs::read_dir(&sauvegardes)
        .expect("dossier des versions")
        .filter_map(Result::ok)
        .map(|entree| std::fs::read_to_string(entree.path()).unwrap_or_default())
        .any(|contenu| contenu == "MODIFIÉ DEHORS");
    assert!(conservee, "la version du disque reste récupérable");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn annuler_le_conflit_ne_le_repose_pas_au_tic_suivant() {
    let mut state = etat_isole();
    let chemin = state.editor.path.clone().expect("document");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("EN MÉMOIRE ".into())),
    );
    let tampon = state.editor.content();
    std::fs::write(&chemin, "MODIFIÉ DEHORS").expect("changement extérieur");
    let _ = update(&mut state, Message::SaveTick);
    let _ = update(&mut state, Message::ConfirmationAnnuler);
    assert!(state.confirmation.is_none());
    let _ = update(&mut state, Message::SaveTick);
    assert!(
        state.confirmation.is_none(),
        "un refus ne rouvre pas la question à chaque tic"
    );
    assert_eq!(std::fs::read_to_string(&chemin).unwrap(), "MODIFIÉ DEHORS");
    assert_eq!(state.editor.content(), tampon);
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_sauvegardes_suivantes_ne_demandent_plus_rien() {
    let mut state = etat_isole();
    let chemin = state.editor.path.clone().expect("document");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("PREMIER ".into())),
    );
    let _ = update(&mut state, Message::SaveTick);
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("SECOND ".into())),
    );
    let _ = update(&mut state, Message::SaveTick);
    assert!(
        state.confirmation.is_none(),
        "notre propre écriture n'est pas un conflit"
    );
    assert_eq!(
        std::fs::read_to_string(&chemin).unwrap(),
        state.editor.content()
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_copie_de_securite_impossible_ne_remplace_pas_le_document() {
    let mut state = etat_isole();
    let chemin = state.editor.path.clone().expect("document");
    let original = std::fs::read_to_string(&chemin).expect("document initial");
    // Un obstacle porte le nom du dossier des copies : conserver échoue.
    std::fs::write(state.project.dir.join("sauvegardes"), "obstacle").expect("obstacle");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("NOUVEAU TEXTE ".into())),
    );
    let tampon = state.editor.content();
    let _ = update(&mut state, Message::SaveTick);
    assert_eq!(
        std::fs::read_to_string(&chemin).unwrap(),
        original,
        "rien n'est remplacé sans sa copie"
    );
    assert_eq!(state.editor.content(), tampon, "le texte reste en mémoire");
    assert!(
        state.note.as_ref().is_some_and(|note| note.erreur),
        "l'erreur est dite"
    );
}

#[cfg(unix)]
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_ecriture_impossible_conserve_le_document_et_sa_copie() {
    use std::os::unix::fs::PermissionsExt;

    let mut state = etat_isole();
    let chemin = state.editor.path.clone().expect("document");
    let dossier = chemin.parent().expect("dossier du document").to_path_buf();
    let original = std::fs::read_to_string(&chemin).expect("document initial");
    let sauvegardes = state.project.dir.join("sauvegardes");
    std::fs::create_dir(&sauvegardes).expect("dossier des copies");
    // Le dossier devient inscriptible ; les copies, elles, restent possibles.
    std::fs::set_permissions(&dossier, std::fs::Permissions::from_mode(0o555)).expect("permission");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("NOUVEAU TEXTE ".into())),
    );
    let tampon = state.editor.content();
    let _ = update(&mut state, Message::SaveTick);
    std::fs::set_permissions(&dossier, std::fs::Permissions::from_mode(0o755))
        .expect("permission rendue");
    assert_eq!(
        std::fs::read_to_string(&chemin).unwrap(),
        original,
        "le document n'est pas touché"
    );
    assert_eq!(state.editor.content(), tampon, "le texte reste en mémoire");
    assert!(
        state.note.as_ref().is_some_and(|note| note.erreur),
        "l'erreur est dite"
    );
    let conservee = std::fs::read_dir(&sauvegardes)
        .expect("dossier des versions")
        .filter_map(Result::ok)
        .map(|entree| std::fs::read_to_string(entree.path()).unwrap_or_default())
        .any(|contenu| contenu == original);
    assert!(conservee, "la version remplacée est déjà conservée");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_temporaire_abandonne_devient_une_version_recuperable() {
    let mut state = etat_isole();
    let chemin = state.editor.path.clone().expect("document");
    let nom = chemin
        .file_name()
        .expect("nom du document")
        .to_string_lossy()
        .into_owned();
    let dossier = chemin.parent().expect("dossier du document").to_path_buf();
    // Une écriture interrompue par une panne : son auteur n'existe plus.
    let mut enfant = std::process::Command::new("sh")
        .arg("-c")
        .arg("exit 0")
        .spawn()
        .expect("processus témoin");
    let pid = enfant.id();
    enfant.wait().expect("le témoin s'est achevé");
    let temporaire = dossier.join(format!(".{nom}.tmp-{pid}-0"));
    std::fs::write(&temporaire, "VERSION PERDUE").expect("temporaire oublié");
    // La réouverture du document le ramasse.
    let contenu = std::fs::read_to_string(&chemin).expect("document");
    let _ = update(
        &mut state,
        Message::FileOpened(Some((chemin.clone(), contenu))),
    );
    assert!(
        !temporaire.exists(),
        "le temporaire n'est plus laissé pour compte"
    );
    let sauvegardes = state.project.dir.join("sauvegardes");
    let recuperee = std::fs::read_dir(&sauvegardes)
        .expect("dossier des versions")
        .filter_map(Result::ok)
        .map(|entree| std::fs::read_to_string(entree.path()).unwrap_or_default())
        .any(|contenu| contenu == "VERSION PERDUE");
    assert!(recuperee, "la version interrompue devient récupérable");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_temporaire_vivant_nest_pas_deplace() {
    let mut state = etat_isole();
    let chemin = state.editor.path.clone().expect("document");
    let nom = chemin
        .file_name()
        .expect("nom du document")
        .to_string_lossy()
        .into_owned();
    let dossier = chemin.parent().expect("dossier du document").to_path_buf();
    // L'auteur de ce temporaire est vivant : c'est une écriture en cours.
    let temporaire = dossier.join(format!(".{nom}.tmp-{}-0", std::process::id()));
    std::fs::write(&temporaire, "EN COURS").expect("temporaire vivant");
    let contenu = std::fs::read_to_string(&chemin).expect("document");
    let _ = update(
        &mut state,
        Message::FileOpened(Some((chemin.clone(), contenu))),
    );
    assert!(
        temporaire.exists(),
        "l'écriture d'un confrère vivant ne se touche pas"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_import_ne_perd_pas_les_frappes_non_sauvegardees() {
    let mut state = etat_isole();
    let chemin = state.editor.path.clone().expect("document");
    let disque = std::fs::read(&chemin).expect("document");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("FRAPPES ".into())),
    );
    let tampon = state.editor.content();
    let source = PathBuf::from(std::env::var_os("HOME").unwrap()).join("fragment.typ");
    let contenu = "= Fragment\n\nTexte à importer.\n";
    std::fs::write(&source, contenu).expect("fragment synthétique");
    let _ = update(
        &mut state,
        Message::FileOpened(Some((source.clone(), contenu.into()))),
    );
    // La transformation se prévisualise : rien ne bouge avant la décision.
    assert!(
        state.confirmation.is_some(),
        "la transformation se prévisualise"
    );
    assert_eq!(
        state.editor.content(),
        tampon,
        "le tampon reste intact avant la décision"
    );
    assert_eq!(
        std::fs::read(&chemin).unwrap(),
        disque,
        "le disque non plus"
    );
    let _ = update(&mut state, Message::ConfirmationConfirmer);
    let apres = state.editor.content();
    assert!(apres.len() > tampon.len(), "l'import rejoint le tampon");
    assert!(
        apres.contains(&tampon),
        "les frappes non sauvegardées sont gardées"
    );
    assert!(
        apres.contains("Texte à importer"),
        "le fragment converti y est"
    );
    assert_eq!(
        std::fs::read(&chemin).unwrap(),
        disque,
        "rien n'écrit avant la sauvegarde"
    );
    assert_eq!(
        std::fs::read_to_string(&source).unwrap(),
        contenu,
        "l'original est préservé"
    );
    let _ = update(&mut state, Message::SaveTick);
    let sauve = std::fs::read_to_string(&chemin).unwrap();
    assert!(sauve.contains("FRAPPES"), "la sauvegarde porte les frappes");
    assert!(sauve.contains("Texte à importer"), "et l'import");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_import_se_annule_dun_seul_geste() {
    let mut state = etat_isole();
    let avant = state.editor.content();
    let source = PathBuf::from(std::env::var_os("HOME").unwrap()).join("fragment.typ");
    let contenu = "= Fragment\n\nTexte à importer.\n";
    std::fs::write(&source, contenu).expect("fragment synthétique");
    let _ = update(
        &mut state,
        Message::FileOpened(Some((source.clone(), contenu.into()))),
    );
    let _ = update(&mut state, Message::ConfirmationConfirmer);
    let importe = state.editor.content();
    assert_ne!(importe, avant, "l'import est arrivé");
    let _ = update(&mut state, Message::Editor(iced_code_editor::Message::Undo));
    assert_eq!(
        state.editor.content(),
        avant,
        "l'import part d'un seul geste"
    );
    let _ = update(&mut state, Message::Editor(iced_code_editor::Message::Redo));
    assert_eq!(
        state.editor.content(),
        importe,
        "et revient d'un seul geste"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn annuler_un_import_ne_change_rien() {
    let mut state = etat_isole();
    let chemin = state.editor.path.clone().expect("document");
    let disque = std::fs::read(&chemin).expect("document");
    let tampon = state.editor.content();
    let source = PathBuf::from(std::env::var_os("HOME").unwrap()).join("fragment.typ");
    let contenu = "= Fragment\n\nTexte à importer.\n";
    std::fs::write(&source, contenu).expect("fragment synthétique");
    let _ = update(
        &mut state,
        Message::FileOpened(Some((source.clone(), contenu.into()))),
    );
    let _ = update(&mut state, Message::ConfirmationAnnuler);
    assert!(state.confirmation.is_none());
    assert_eq!(state.editor.content(), tampon, "le tampon est intact");
    assert_eq!(std::fs::read(&chemin).unwrap(), disque, "le disque aussi");
    assert!(source.exists(), "l'original est là");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_import_annule_si_le_fichier_a_change_depuis_l_apercu() {
    let mut state = etat_isole();
    let source = PathBuf::from(std::env::var_os("HOME").unwrap()).join("fragment.typ");
    let contenu = "= Fragment\n\nPremière version.\n";
    std::fs::write(&source, contenu).expect("fragment synthétique");
    let _ = update(
        &mut state,
        Message::FileOpened(Some((source.clone(), contenu.into()))),
    );
    assert!(state.confirmation.is_some(), "l'aperçu est là");
    let tampon = state.editor.content();

    // Le fichier change entre l'aperçu et la décision : la conversion
    // montrée n'est plus celle qu'on appliquerait.
    std::fs::write(&source, "= Fragment\n\nSeconde version.\n").expect("changement extérieur");
    let _ = update(&mut state, Message::ConfirmationConfirmer);

    assert_eq!(
        state.editor.content(),
        tampon,
        "rien ne s'applique par-dessus un aperçu périmé"
    );
    assert!(
        state.note.as_ref().is_some_and(|note| note.erreur),
        "le changement est dit : {:?}",
        state.note
    );
    assert!(
        state.importation.is_none(),
        "l'import périmé n'attend pas une seconde chance"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_fichier_tw_rejoint_le_tampon_apres_apercu() {
    let mut state = etat_isole();
    let chemin = state.editor.path.clone().expect("document");
    let disque = std::fs::read(&chemin).expect("document");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("FRAPPES ".into())),
    );
    let tampon = state.editor.content();
    let source = PathBuf::from(std::env::var_os("HOME").unwrap()).join("autre.tw");
    let contenu = "Un paragraphe importé.\n";
    std::fs::write(&source, contenu).expect("fichier synthétique");
    let _ = update(
        &mut state,
        Message::FileOpened(Some((source.clone(), contenu.into()))),
    );
    assert!(
        state.confirmation.is_some(),
        "la transformation se prévisualise"
    );
    assert_eq!(state.editor.content(), tampon, "rien avant la décision");
    let _ = update(&mut state, Message::ConfirmationConfirmer);
    let apres = state.editor.content();
    assert!(
        apres.contains("Un paragraphe importé"),
        "le .tw rejoint le tampon"
    );
    assert!(apres.contains(&tampon), "les frappes sont gardées");
    assert_eq!(
        std::fs::read_to_string(&source).unwrap(),
        contenu,
        "l'original est préservé"
    );
    assert_eq!(
        std::fs::read(&chemin).unwrap(),
        disque,
        "rien n'écrit avant la sauvegarde"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_projet_sans_verrou_ne_peut_pas_creer_de_bibliographie() {
    let _premiere = etat_isole();
    let mut seconde = etat_isole();
    let bib = seconde.project.dir.join("references.bib");
    std::fs::remove_file(&bib).expect("retrait de la bibliographie");
    let _ = update(&mut seconde, Message::BibliographieCreer);
    assert!(
        !bib.exists(),
        "aucune bibliographie n'est créée sans verrou"
    );
    assert!(seconde.note.as_ref().is_some_and(|note| note.erreur));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn ouvrir_un_vieux_projet_sous_verrou_vivant_est_en_lecture_seule() {
    let mut state = etat_isole();
    let vieux = crate::project::create("vieux").expect("projet hérité");
    // Un ancien binaire a laissé son marqueur, et son processus tourne encore.
    std::fs::write(vieux.join(".verrou"), format!("{}\n", std::process::id()))
        .expect("marqueur hérité");
    let _ = update(&mut state, Message::OpenProject(vieux.clone()));
    assert!(
        state.note.as_ref().is_some_and(|note| note.erreur),
        "le verrou hérité est dit"
    );
    assert!(
        !state.espace.verrous.contains_key(&vieux),
        "aucun verrou n'est pris"
    );
    let document = vieux.join("document.tw");
    let avant = std::fs::read(&document).expect("document");
    let _ = update(&mut state, Message::NewChapter);
    assert_eq!(
        std::fs::read(&document).unwrap(),
        avant,
        "le projet hérité reste intact"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_temporaire_de_creation_abandonne_part_a_la_corbeille() {
    let projets = crate::project::projects_dir();
    // Une création interrompue : son auteur n'existe plus.
    let mut enfant = std::process::Command::new("sh")
        .arg("-c")
        .arg("exit 0")
        .spawn()
        .expect("processus témoin");
    let pid = enfant.id();
    enfant.wait().expect("le témoin s'est achevé");
    let abandonne = projets.join(format!(".mort.creation-{pid}-0"));
    std::fs::create_dir_all(&abandonne).expect("temporaire abandonné");
    std::fs::write(abandonne.join("document.tw"), "CREATION INTERROMPUE").expect("fichier");
    // Une création en cours, elle, ne se touche pas.
    let en_cours = projets.join(format!(".vivant.creation-{}-0", std::process::id()));
    std::fs::create_dir_all(&en_cours).expect("temporaire vivant");
    let _state = etat_isole();
    assert!(
        !abandonne.exists(),
        "le temporaire abandonné ne reste pas à la place"
    );
    assert!(en_cours.exists(), "une création en cours ne se touche pas");
    let recuperee = std::fs::read_dir(crate::services::stockage::corbeille())
        .expect("corbeille")
        .filter_map(Result::ok)
        .map(|entree| entree.path().join("document.tw"))
        .any(|fichier| {
            std::fs::read_to_string(fichier).unwrap_or_default() == "CREATION INTERROMPUE"
        });
    assert!(
        recuperee,
        "le temporaire abandonné reste récupérable dans la corbeille"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_balayage_des_projets_ignore_un_projet_en_creation() {
    let _state = etat_isole();
    let projets = crate::project::projects_dir();
    let en_cours = projets.join(".mi-creation-999-0");
    std::fs::create_dir_all(&en_cours).expect("temporaire caché");
    std::fs::write(en_cours.join("document.tw"), "DEMI-PROJET").expect("fichier");
    let noms: Vec<String> = crate::project::list_projects()
        .iter()
        .map(|projet| projet.name.clone())
        .collect();
    assert!(
        !noms.iter().any(|nom| nom.contains("mi-creation")),
        "un projet en création ne se voit pas : {noms:?}"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_creation_publiee_ne_laisse_qu_un_projet_complet() {
    let _state = etat_isole();
    let projets = crate::project::projects_dir();
    let dir = crate::project::create("neuf").expect("création");
    assert!(dir.is_dir());
    for fichier in ["main.typ", "document.tw", "references.bib"] {
        assert!(
            dir.join(fichier).is_file(),
            "{fichier} présent avant d'être visible"
        );
    }
    let restes: Vec<String> = std::fs::read_dir(&projets)
        .expect("dossier des projets")
        .filter_map(Result::ok)
        .map(|entree| entree.file_name().to_string_lossy().into_owned())
        .filter(|nom| nom.starts_with(".neuf.creation-"))
        .collect();
    assert!(
        restes.is_empty(),
        "aucun temporaire de création ne subsiste : {restes:?}"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_style_zotero_choisi_se_copie_et_se_choisit() {
    let mut state = etat_isole();
    let _ = update(&mut state, Message::MiseEnPageOuvrir);

    // Un style installé dans un Zotero fabriqué — jamais les données de la
    // machine. Le fichier est lu à son chemin absolu, la copie part au
    // projet, et Zotero ne bouge pas.
    let zotero = std::env::temp_dir().join(format!("tw-style-zotero-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&zotero);
    std::fs::create_dir_all(&zotero).expect("styles Zotero");
    let csl = r#"<?xml version="1.0" encoding="utf-8"?>
<style xmlns="http://purl.org/net/xbiblio/csl" version="1.0" class="note">
  <info>
    <id>https://example.org/styles/zotero</id>
    <title>Style Zotero</title>
    <updated>2026-01-01T00:00:00+00:00</updated>
  </info>
  <citation><layout><text variable="title"/></layout></citation>
  <bibliography><layout><text variable="title"/></layout></bibliography>
</style>"#;
    std::fs::write(zotero.join("zotero.csl"), csl).expect("style Zotero");

    let dialogue = state.mise_en_page.as_mut().expect("fenêtre ouverte");
    dialogue.styles_zotero = vec![crate::zotero::styles::CslStyle {
        id: "https://example.org/styles/zotero".to_string(),
        title: "Style Zotero".to_string(),
        path: zotero.join("zotero.csl"),
    }];

    let _ = update(
        &mut state,
        Message::StyleZoteroChoisi("https://example.org/styles/zotero".to_string()),
    );

    let copie = state.project.dir.join("styles").join("zotero.csl");
    assert!(copie.is_file(), "la copie suit le projet");
    assert_eq!(
        std::fs::read_to_string(&copie).expect("copie"),
        csl,
        "la copie est fidèle"
    );
    assert_eq!(
        std::fs::read_to_string(zotero.join("zotero.csl")).expect("Zotero"),
        csl,
        "Zotero n'est jamais modifié"
    );
    let dialogue = state.mise_en_page.as_ref().expect("fenêtre ouverte");
    assert_eq!(
        dialogue.reglages.bibliographie.style.as_deref(),
        Some("styles/zotero.csl"),
        "le choix est fait"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_style_zotero_disparu_est_un_diagnostic() {
    let mut state = etat_isole();
    let _ = update(&mut state, Message::MiseEnPageOuvrir);

    let dialogue = state.mise_en_page.as_mut().expect("fenêtre ouverte");
    dialogue.styles_zotero = vec![crate::zotero::styles::CslStyle {
        id: "https://example.org/styles/fantome".to_string(),
        title: "Style fantôme".to_string(),
        path: std::env::temp_dir().join("style-qui-nexiste-plus.csl"),
    }];

    let _ = update(
        &mut state,
        Message::StyleZoteroChoisi("https://example.org/styles/fantome".to_string()),
    );

    // Style manquant : un diagnostic, aucun remplacement discret.
    assert!(
        state.note.as_ref().is_some_and(|note| note.erreur),
        "le problème se dit : {:?}",
        state.note
    );
    let dialogue = state.mise_en_page.as_ref().expect("fenêtre ouverte");
    assert_eq!(
        dialogue.reglages.bibliographie.style, None,
        "rien n'est choisi"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_directive_de_bibliographie_dans_main_ne_suffit_pas() {
    let mut state = etat_isole();
    let dir = state.project.dir.clone();
    std::fs::write(
        dir.join("references.bib"),
        "@book{dupont2023, title={T}, author={Dupont, A.}, year={2023}}\n",
    )
    .expect("bibliographie");

    // Une ancienne directive reste dans l'assemblage ; le texte `.tw`, lui,
    // ne demande pas de section.
    std::fs::write(
        dir.join("main.typ"),
        "#set page(margin: 2cm)\n#bibliography(\"references.bib\")\n",
    )
    .expect("assemblage");

    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "Voir @dupont2023.\n".to_string(),
        )),
    );
    let (entree, corrections, _) = state.compilation_unit_avec_diagnostics();

    assert!(
        !entree.contains("#hide["),
        "aucune section visible ne vient de main.typ : {entree}"
    );
    assert!(
        entree.contains("#show bibliography: it => none"),
        "les notices restent chargées pour les citations : {entree}"
    );
    assert!(
        !corrections
            .iter()
            .any(|(_, contenu)| contenu.contains("#bibliography")),
        "le texte ne demande pas de bibliographie : {corrections:?}"
    );

    let rendu = crate::typst::render::compile(&state.project.dir, &entree, &corrections);
    assert!(
        rendu.errors.is_empty(),
        "les citations se résolvent sans section : {:?}",
        rendu.errors
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_apercu_affiche_sous_des_erreurs_est_indique_ancien() {
    let mut state = etat_isole();
    // Une vraie compilation, pour un vrai document affiché.
    let (entree, substitutions, _) = state.compilation_unit_avec_diagnostics();
    let dossier = state.document_dir();
    let rendu = crate::typst::render::compile(&dossier, &entree, &substitutions);
    assert!(
        rendu.errors.is_empty(),
        "le projet témoin compile : {rendu:?}"
    );
    let cle = state.cle_document().expect("document du projet");
    let _ = update(
        &mut state,
        Message::RetourDocument(cle.clone(), Box::new(Message::RenderDone(rendu))),
    );
    assert!(state.render.document.is_some(), "des pages sont affichées");
    assert!(
        !state.render.apercu_perime(),
        "un aperçu à jour n'est pas ancien"
    );

    // La compilation suivante échoue : l'ancien aperçu reste affiché — et
    // cette fois, il se dit ancien.
    let echec = crate::typst::render::CompileOutcome {
        content: state.compilation_fingerprint(),
        errors: vec![crate::typst::render::Diagnostic {
            origine: crate::typst::render::Origine::CompilationTypst,
            message: "Une panne synthétique.".into(),
            line: Some(1),
            column: None,
            file: None,
        }],
        warnings: vec![],
        chapter_page: None,
        outline: vec![],
        document: None,
    };
    let _ = update(
        &mut state,
        Message::RetourDocument(cle, Box::new(Message::RenderDone(echec))),
    );
    assert!(
        state.render.document.is_some(),
        "le dernier aperçu valide reste affiché"
    );
    assert!(
        state.render.apercu_perime(),
        "l'aperçu affiché est déclaré ancien"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_retour_de_compilation_perime_ne_remplace_pas_le_rendu_courant() {
    let mut state = etat_isole();
    let cle = state.cle_document().expect("document du projet");
    let courante = state.compilation_fingerprint();
    let revision = state.render.revision;
    let perime = crate::typst::render::CompileOutcome {
        content: "empreinte d'un autre texte".to_string(),
        errors: vec![],
        warnings: vec![],
        chapter_page: None,
        outline: vec![],
        document: None,
    };
    let _ = update(
        &mut state,
        Message::RetourDocument(cle.clone(), Box::new(Message::RenderDone(perime))),
    );
    assert_ne!(state.render.content, "empreinte d'un autre texte");
    assert_eq!(
        state.render.revision, revision,
        "un retour périmé ne produit aucune révision"
    );
    let frais = crate::typst::render::CompileOutcome {
        content: courante.clone(),
        errors: vec![],
        warnings: vec![],
        chapter_page: None,
        outline: vec![],
        document: None,
    };
    let _ = update(
        &mut state,
        Message::RetourDocument(cle, Box::new(Message::RenderDone(frais))),
    );
    assert_eq!(
        state.render.content, courante,
        "le retour à jour s'installe"
    );
    assert!(state.render.revision > revision);
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_compilation_dun_projet_remplace_ne_simpose_pas_au_projet_de_meme_nom() {
    let mut state = etat_isole();
    let premier_dir = state.project.dir.clone();
    let ancienne_cle = state.cle_document().expect("document du projet");
    let ancienne_empreinte = state.compilation_fingerprint();
    let second = crate::project::create("second").expect("second projet");
    let _ = update(&mut state, Message::OpenProject(second));
    let _ = update(&mut state, Message::ProjetSupprimer(premier_dir.clone()));
    let _ = update(&mut state, Message::ConfirmationConfirmer);
    let nouveau = crate::project::create("mon-travail").expect("réutilisation du nom");
    assert_eq!(nouveau, premier_dir);
    let _ = update(&mut state, Message::OpenProject(nouveau));
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("NOUVEAU TEXTE ".into())),
    );
    assert_ne!(state.compilation_fingerprint(), ancienne_empreinte);
    let perime = crate::typst::render::CompileOutcome {
        content: ancienne_empreinte.clone(),
        errors: vec![],
        warnings: vec![],
        chapter_page: None,
        outline: vec![],
        document: None,
    };
    let _ = update(
        &mut state,
        Message::RetourDocument(ancienne_cle, Box::new(Message::RenderDone(perime))),
    );
    assert_ne!(
        state.render.content, ancienne_empreinte,
        "le rendu de l'ancien projet ne s'impose pas au nouveau"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_export_refuse_un_projet_exterieur_sans_fichier_de_verrou() {
    let mut state = etat_isole();
    let projet = PathBuf::from(std::env::var_os("HOME").unwrap()).join("projet-exterieur");
    let sorties = projet.join("sorties");
    std::fs::create_dir_all(&sorties).unwrap();
    std::fs::write(projet.join("main.typ"), "#include \"document.tw\"").unwrap();
    std::fs::write(projet.join("document.tw"), "DOCUMENT À CONSERVER").unwrap();
    let cible = sorties.join("ouvrage.pdf");
    let contenu = "PDF À CONSERVER".as_bytes();
    std::fs::write(&cible, contenu).unwrap();
    let _ = update(
        &mut state,
        Message::PdfDestination(Ok((cible.clone(), b"AUTRE PDF".to_vec()))),
    );
    assert_eq!(std::fs::read(cible).unwrap(), contenu);
    assert!(
        state
            .export_status
            .as_ref()
            .is_some_and(|message| message.contains("projet"))
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_export_secrit_dans_un_dossier_typst_ordinaire() {
    let mut state = etat_isole();
    let dossier = PathBuf::from(std::env::var_os("HOME").unwrap()).join("typst-ordinaire");
    std::fs::create_dir_all(&dossier).unwrap();
    std::fs::write(dossier.join("main.typ"), "#set page(a4)").unwrap();
    let cible = dossier.join("ouvrage.pdf");
    let _ = update(
        &mut state,
        Message::PdfDestination(Ok((cible.clone(), b"PDF".to_vec()))),
    );
    assert_eq!(std::fs::read(cible).unwrap(), b"PDF");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_export_de_mise_en_page_secrit_hors_projet() {
    let mut state = etat_isole();
    let mise = crate::mise_en_page::modele::MiseEnPage::default();
    let texte = mise.ecrire().expect("sérialisation des réglages");
    let cible = PathBuf::from(std::env::var_os("HOME").unwrap()).join("export.toml");
    let _ = update(
        &mut state,
        Message::MiseEnPageDestination(cible.clone(), texte),
    );
    let copie = std::fs::read_to_string(cible).expect("fichier exporté");
    assert_eq!(
        crate::mise_en_page::modele::MiseEnPage::lire(&copie).unwrap(),
        mise
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_export_de_mise_en_page_necrit_pas_dans_un_autre_projet_verrouille() {
    let premiere = etat_isole();
    let cible = premiere.project.dir.join("mise-en-page.toml");
    std::fs::write(&cible, "RÉGLAGES À PRÉSERVER").expect("fichier synthétique");
    let mut seconde = etat_isole();
    let _ = update(&mut seconde, Message::NewProject);
    let _ = update(
        &mut seconde,
        Message::MiseEnPageDestination(cible.clone(), "AUTRES RÉGLAGES".into()),
    );
    assert_eq!(
        std::fs::read_to_string(cible).unwrap(),
        "RÉGLAGES À PRÉSERVER"
    );
    assert!(
        seconde
            .export_status
            .as_ref()
            .is_some_and(|message| message.contains("projet"))
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_export_pdf_compile_et_secrit_hors_projet() {
    let mut state = etat_isole();
    let (entree, substitutions) = state.compilation_unit();
    let pdf = crate::typst::render::render_pdf(&state.project.dir, &entree, &substitutions)
        .expect("compilation Typst réelle");
    assert!(pdf.starts_with(b"%PDF"));
    let cible = PathBuf::from(std::env::var_os("HOME").unwrap()).join("export.pdf");
    let _ = update(
        &mut state,
        Message::PdfDestination(Ok((cible.clone(), pdf.clone()))),
    );
    assert_eq!(std::fs::read(cible).unwrap(), pdf);
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_export_pdf_necrit_pas_dans_un_autre_projet_verrouille() {
    let premiere = etat_isole();
    let cible = premiere.project.dir.join("rapport.pdf");
    std::fs::write(&cible, b"PDF EXISTANT").expect("fichier synthétique");
    let mut seconde = etat_isole();
    let _ = update(&mut seconde, Message::NewProject);
    let _ = update(
        &mut seconde,
        Message::PdfDestination(Ok((cible.clone(), b"AUTRE PDF".to_vec()))),
    );
    assert_eq!(std::fs::read(cible).unwrap(), b"PDF EXISTANT");
    assert!(
        seconde
            .export_status
            .as_ref()
            .is_some_and(|message| message.contains("projet"))
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_copie_necrit_pas_dans_un_autre_projet_verrouille() {
    let premiere = etat_isole();
    let cible = premiere.project.dir.join("copie.tw");
    std::fs::write(&cible, "À PRÉSERVER").expect("fichier synthétique");
    let mut seconde = etat_isole();
    let _ = update(&mut seconde, Message::NewProject);
    let _ = update(&mut seconde, Message::FileSaved(Some(cible.clone())));
    assert_eq!(std::fs::read_to_string(cible).unwrap(), "À PRÉSERVER");
    assert!(seconde.note.as_ref().is_some_and(|note| note.erreur));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_copie_ne_remplace_pas_le_document_ouvert() {
    let mut state = etat_isole();
    let cible = state.editor.path.clone().expect("document");
    let avant = std::fs::read(&cible).expect("source initiale");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("EN MÉMOIRE".into())),
    );
    let _ = update(&mut state, Message::FileSaved(Some(cible.clone())));
    assert_eq!(std::fs::read(cible).unwrap(), avant);
    assert!(state.editor.is_modified());
    assert!(state.note.as_ref().is_some_and(|note| note.erreur));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_source_tw_ne_peut_pas_etre_enregistree_comme_un_typst() {
    let mut state = etat_isole();
    let cible = PathBuf::from(std::env::var_os("HOME").unwrap()).join("copie.typ");
    let _ = update(&mut state, Message::FileSaved(Some(cible.clone())));
    assert!(!cible.exists());
    assert!(state.note.as_ref().is_some_and(|note| note.erreur));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn enregistrer_une_copie_ne_fait_pas_perdre_les_frappes_pendant_le_dialogue() {
    let mut state = etat_isole();
    let original = state.editor.path.clone().expect("document du projet");
    let copie = PathBuf::from(std::env::var_os("HOME").unwrap()).join("copie.tw");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("AVANT ".into())),
    );
    std::fs::write(&copie, state.editor.content()).expect("snapshot ancien");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("APRÈS ".into())),
    );
    let attendu = state.editor.content();
    let _ = update(&mut state, Message::FileSaved(Some(copie.clone())));
    assert_eq!(
        state.editor.path.as_ref(),
        Some(&original),
        "la copie ne remplace pas le document du projet"
    );
    assert!(
        state.editor.is_modified(),
        "la copie n'acquitte pas le document"
    );
    assert_eq!(
        std::fs::read_to_string(copie).unwrap(),
        attendu,
        "la copie contient les dernières frappes"
    );
    let _ = update(&mut state, Message::SaveTick);
    assert_eq!(
        std::fs::read_to_string(original).unwrap(),
        attendu,
        "le document du projet est sauvegardé"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn supprimer_le_dernier_projet_ouvre_un_remplacement_sans_recreer_la_cible() {
    let mut state = etat_isole();
    let ancien = state.project.dir.clone();
    let ancienne_vue = state.espace.active;
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("À RETROUVER ".into())),
    );
    let texte = state.editor.content();
    let _ = update(&mut state, Message::ProjetSupprimer(ancien.clone()));
    let _ = update(&mut state, Message::ConfirmationConfirmer);
    assert!(!ancien.exists());
    assert_ne!(state.project.dir, ancien);
    assert!(state.project.dir.is_dir());
    assert!(!state.espace.vues.contains_key(&ancienne_vue));
    assert!(
        state
            .espace
            .grille
            .get(state.espace.focus)
            .is_some_and(|p| p.onglets.contains(&state.espace.active))
    );
    assert_eq!(
        std::fs::read_to_string(
            crate::services::stockage::corbeille()
                .join(ancien.file_name().unwrap())
                .join("document.tw")
        )
        .unwrap(),
        texte
    );
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("NOUVEAU ".into())),
    );
    let _ = update(&mut state, Message::SaveTick);
    assert!(
        !ancien.exists(),
        "les frappes suivantes ne recréent pas l'ancien dossier"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn supprimer_un_projet_retire_toutes_ses_vues_et_reponses_tardives() {
    let mut state = etat_isole();
    let ancien = state.project.dir.clone();
    let ancien_id = state.espace.active;
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("À CONSERVER ".into())),
    );
    let attendu = state.editor.content();
    let _ = update(
        &mut state,
        Message::Scinder(iced::widget::pane_grid::Edge::Left),
    );
    let double = state.espace.active;
    assert_eq!(state.espace.grille.len(), 2);
    let second = crate::project::create("second").expect("autre projet");
    state.projects = crate::project::list_projects();
    state.etageres = crate::project::etageres();
    state.maj_tenu = true;
    let _ = update(&mut state, Message::OpenProject(second.clone()));
    state.maj_tenu = false;
    assert_eq!(state.project.dir, second);
    let _ = update(&mut state, Message::ProjetSupprimer(ancien.clone()));
    assert!(state.confirmation.is_some());
    let _ = update(&mut state, Message::ConfirmationConfirmer);
    assert!(!ancien.exists(), "le projet a été déplacé");
    assert_eq!(
        std::fs::read_to_string(
            crate::services::stockage::corbeille()
                .join(ancien.file_name().unwrap())
                .join("document.tw")
        )
        .unwrap(),
        attendu
    );
    assert!(
        state
            .espace
            .grille
            .iter()
            .all(|(_, p)| !p.onglets.contains(&ancien_id) && !p.onglets.contains(&double))
    );
    assert_eq!(
        state.espace.grille.len(),
        1,
        "le panneau devenu vide est fermé"
    );
    assert!(
        state
            .espace
            .grille
            .get(state.espace.focus)
            .is_some_and(|p| p.onglets.contains(&state.espace.active))
    );
    assert!(!state.espace.vues.contains_key(&ancien_id));
    assert!(!state.espace.vues.contains_key(&double));
    assert!(
        state
            .espace
            .documents
            .keys()
            .all(|(projet, _)| projet != &ancien)
    );

    let nouveau = crate::project::create("mon-travail").expect("réutilisation du nom");
    assert_eq!(nouveau, ancien);
    let _ = update(
        &mut state,
        Message::RetourVue(
            ancien_id,
            Box::new(Message::ZoteroExport(
                "ancienne".into(),
                "Ancienne".into(),
                ancien.clone(),
                Ok("@book{ancien,title={Ancien}}".into()),
            )),
        ),
    );
    assert!(
        !nouveau.join("references-zotero.bib").exists(),
        "une tâche périmée n'atteint pas le nouveau projet"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_echec_de_sauvegarde_annule_la_suppression_du_projet() {
    let mut state = etat_isole();
    let dir = state.project.dir.clone();
    let chemin = state.editor.path.clone().unwrap();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("À GARDER ".into())),
    );
    let contenu = state.editor.content();
    std::fs::rename(&chemin, chemin.with_extension("original")).expect("fichier initial à l'abri");
    std::fs::create_dir(&chemin).expect("échec de remplacement");
    state.geste_confirme = true;
    let _ = update(&mut state, Message::ProjetSupprimer(dir.clone()));
    assert!(dir.is_dir(), "le projet ne part pas à la corbeille");
    assert_eq!(state.editor.content(), contenu);
    assert!(state.editor.is_modified());
    assert!(state.note.as_ref().is_some_and(|note| note.erreur));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn renommer_un_projet_sauve_le_texte_et_conserve_le_verrou() {
    let mut state = etat_isole();
    let ancien = state.project.dir.clone();
    let nouveau = ancien.parent().unwrap().join("nouveau-nom");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("AVANT ".into())),
    );
    let avant = state.editor.content();
    let _ = update(&mut state, Message::ProjetRenommer(ancien.clone()));
    let _ = update(&mut state, Message::ProjetNom("nouveau nom".into()));
    let _ = update(&mut state, Message::ProjetValider);
    assert_eq!(state.project.dir, nouveau);
    assert_eq!(
        std::fs::read_to_string(nouveau.join("document.tw")).unwrap(),
        avant
    );
    assert!(state.espace.verrous.contains_key(&nouveau));
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("APRES ".into())),
    );
    let apres = state.editor.content();
    let _ = update(&mut state, Message::SaveTick);
    assert_eq!(
        std::fs::read_to_string(nouveau.join("document.tw")).unwrap(),
        apres
    );
    assert!(!ancien.exists(), "l'ancien dossier ne renaît pas");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_projet_verrouille_ne_peut_pas_etre_renomme_par_une_autre_instance() {
    let premiere = etat_isole();
    let dir = premiere.project.dir.clone();
    let destination = dir.parent().unwrap().join("nouveau-nom");
    let mut seconde = etat_isole();
    let _ = update(&mut seconde, Message::ProjetRenommer(dir.clone()));
    let _ = update(&mut seconde, Message::ProjetNom("nouveau nom".into()));
    let _ = update(&mut seconde, Message::ProjetValider);
    assert!(dir.is_dir(), "le projet reste à sa place");
    assert!(!destination.exists());
    assert!(seconde.note.as_ref().is_some_and(|note| note.erreur));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn supprimer_un_projet_conserve_les_dernieres_frappes_dans_la_corbeille() {
    let mut state = etat_isole();
    let dir = state.project.dir.clone();
    let nom = dir.file_name().expect("nom du projet").to_owned();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "DERNIERES FRAPPES ".into(),
        )),
    );
    let contenu = state.editor.content();
    state.geste_confirme = true;
    let _ = update(&mut state, Message::ProjetSupprimer(dir.clone()));
    let destination = crate::services::stockage::corbeille().join(nom);
    assert!(!dir.exists());
    assert_eq!(
        std::fs::read_to_string(destination.join("document.tw")).unwrap(),
        contenu
    );
    assert!(
        !destination.join(".verrou").exists(),
        "la copie reste récupérable"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_projet_verrouille_ne_peut_pas_etre_supprime_par_une_autre_instance() {
    let premiere = etat_isole();
    let dir = premiere.project.dir.clone();
    let mut seconde = etat_isole();
    seconde.geste_confirme = true;
    let _ = update(&mut seconde, Message::ProjetSupprimer(dir.clone()));
    assert!(
        dir.is_dir(),
        "le projet utilisé par la première instance doit rester en place"
    );
    assert!(seconde.note.as_ref().is_some_and(|note| note.erreur));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_projet_sans_verrou_refuse_la_suppression_dun_mot() {
    let premiere = etat_isole();
    let document = premiere.project.dir.join("document.tw");
    std::fs::write(&document, "Premier mot à conserver.\n").expect("source synthétique");
    let mut seconde = etat_isole();
    let avant = seconde.editor.content();
    let _ = update(
        &mut seconde,
        Message::Editor(iced_code_editor::Message::GotoPosition(0, 0)),
    );
    let _ = update(
        &mut seconde,
        Message::Editor(iced_code_editor::Message::DeleteWord),
    );
    assert_eq!(
        seconde.editor.content(),
        avant,
        "le tampon en lecture seule reste intact"
    );
    assert_eq!(std::fs::read_to_string(document).unwrap(), avant);
    assert!(!seconde.editor.is_modified());
    assert!(seconde.note.as_ref().is_some_and(|note| note.erreur));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_projet_sans_verrou_refuse_la_frappe_au_lieu_de_la_perdre() {
    let _premiere = etat_isole();
    let mut seconde = etat_isole();
    let avant = seconde.editor.content();
    let _ = update(
        &mut seconde,
        Message::Editor(iced_code_editor::Message::Paste("TEXTE ".into())),
    );
    assert_eq!(seconde.editor.content(), avant);
    assert!(!seconde.editor.is_modified());
    assert!(seconde.note.as_ref().is_some_and(|note| note.erreur));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_reponse_tardive_ne_modifie_pas_le_projet_dun_onglet_remplace() {
    let mut state = etat_isole();
    let ancien_id = state.espace.active;
    let ancien_dossier = state.project.dir.clone();
    let document = ancien_dossier.join("document.tw");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("TEXTE NON SAUVÉ ".into())),
    );
    let texte = state.editor.content();
    let _ = update(&mut state, Message::NewProject);
    assert_ne!(state.espace.active, ancien_id);
    let nouveau = state.project.dir.clone();
    let _ = update(
        &mut state,
        Message::RetourVue(
            ancien_id,
            Box::new(Message::ZoteroExport(
                "ancienne-collection".into(),
                "Ancienne".into(),
                ancien_dossier.clone(),
                Ok("@book{ancien,title={Ancien}}".into()),
            )),
        ),
    );
    assert!(
        !ancien_dossier.join("references-zotero.bib").exists(),
        "la réponse d'une vue remplacée est périmée"
    );
    assert!(!nouveau.join("references-zotero.bib").exists());
    let _ = update(&mut state, Message::SaveTick);
    assert_eq!(
        std::fs::read_to_string(document).unwrap(),
        texte,
        "le tampon de la vue remplacée reste sauvegardable"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_export_zotero_en_cours_ne_s_ecrit_pas_dans_un_autre_projet() {
    let mut state = etat_isole();

    // La requête part d'un projet, la réponse revient après un changement :
    // elle est rattachée au demandeur, jamais au projet courant.
    let ancien = state.project.dir.clone();
    let _ = update(&mut state, Message::NewProject);
    assert_ne!(state.project.dir, ancien);

    let _ = update(
        &mut state,
        Message::ZoteroExport(
            "collection".into(),
            "Test".into(),
            ancien,
            Ok("@book{test, title={Test}}".into()),
        ),
    );

    // Rien n'est écrit dans le projet qui n'a rien demandé — ni clés, ni
    // bibliothèque, ni liaison.
    let nouveau = state.project.dir.clone();
    assert!(!nouveau.join("references-zotero.bib").exists());
    assert!(!nouveau.join("citations.json").exists());
    assert!(!nouveau.join("zotero.json").exists());
    assert!(
        state.note.as_ref().is_some_and(|note| !note.erreur),
        "la péremption se dit sans faire peur : {:?}",
        state.note
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_export_zotero_ecrit_ses_fichiers_en_transaction() {
    let mut state = etat_isole();
    let dir = state.project.dir.clone();

    let _ = update(
        &mut state,
        Message::ZoteroExport(
            "collection".into(),
            "Test".into(),
            dir.clone(),
            Ok("@book{test, title={Test}}".into()),
        ),
    );

    // Les trois fichiers produits sont là, ensemble. La clé est stabilisée
    // (« test » devient une clé dérivée) mais le contenu tient — c'est la
    // politique des clés stables, éprouvée ailleurs.
    let bibliotheque = std::fs::read_to_string(dir.join("references-zotero.bib")).expect("bib");
    assert!(
        bibliotheque.contains("title={Test}"),
        "le contenu tient : {bibliotheque}"
    );
    assert!(dir.join("citations.json").is_file(), "les clés suivent");
    assert!(dir.join("zotero.json").is_file(), "la liaison suit");

    // Aucun débris de transaction.
    let debris: Vec<_> = std::fs::read_dir(&dir)
        .expect("projet")
        .filter_map(|entree| entree.ok())
        .map(|entree| entree.file_name().to_string_lossy().into_owned())
        .filter(|nom| nom.contains("transaction-"))
        .collect();
    assert!(debris.is_empty(), "aucun débris : {debris:?}");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_import_bib_sans_plugin_rejoint_la_bibliographie() {
    let mut state = etat_isole();

    // Une bibliothèque locale avec une notice — l'import ne l'écrasera pas.
    let dir = state.project.dir.clone();
    std::fs::write(
        dir.join("references.bib"),
        "@book{dupont2023,\n  author = {Dupont},\n  title = {Premier},\n}\n",
    )
    .expect("bibliothèque");
    let _ = update(&mut state, Message::RefreshProject);

    // L'export Zotero (un `.bib`, sans plugin) : une notice neuve, et la
    // même clé avec un autre contenu.
    let source = dir.join("export.bib");
    std::fs::write(
        &source,
        "@book{dupont2023,\n  author = {Dupont},\n  title = {Second},\n}\n\n@article{martin2024,\n  author = {Martin},\n  title = {Neuf},\n}\n",
    )
    .expect("export");

    let _ = update(&mut state, Message::BibImporte(Some(source)));

    let bibliotheque = std::fs::read_to_string(dir.join("references.bib")).expect("bibliothèque");
    assert!(
        bibliotheque.contains("Premier") && !bibliotheque.contains("Second"),
        "la première tient : {bibliotheque}"
    );
    assert!(
        bibliotheque.contains("martin2024"),
        "la notice neuve entre : {bibliotheque}"
    );

    // Le rapport se lit : entrée, et conflit dit.
    let note = state.note.as_ref().expect("rapport").texte.clone();
    assert!(note.contains("martin2024"), "{note}");
    assert!(
        note.contains("conflit") && note.contains("dupont2023"),
        "le conflit se dit : {note}"
    );
    assert_eq!(state.bibliography.len(), 2, "l'état est rafraîchi");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_devoir_synthetique_tient_ses_promesses() {
    let mut state = etat_isole();

    // Le geste : le devoir naît du dialogue.
    creer_un_projet(&mut state, "devoir-synthetique");
    let dir = state.project.dir.clone();
    // Le devoir lui-même : ce que l'auteur écrirait (les modèles
    // intégrés sont retirés — demande de l'auteur).
    std::fs::write(
        dir.join("document.tw"),
        "= Introduction

Selon @dupont2023, la thèse est posée^[note exacte].

= Conclusion

La synthèse.

= Bibliographie

La liste se compose elle-même, d'après vos citations.
",
    )
    .expect("document");
    // Les normes du devoir : page de titre et sommaire — c'est le
    // sommaire qui nomme chaque section dans le PDF.
    let mut normes = crate::mise_en_page::charger(&dir);
    normes.page_de_titre = true;
    normes.sommaire = true;
    let _ = crate::mise_en_page::appliquer(&dir, &normes, true);

    // Une notice, pour la bibliographie.
    std::fs::write(
        dir.join("references.bib"),
        "@book{dupont2023, title = {La théologie du lien}, author = {Dupont, Jean}, year = {2023}}\n",
    )
    .expect("bibliographie");

    // Un chapitre, par le geste de l'application : il parle Typst, où
    // notes, légendes et renvois ont leur vraie syntaxe.
    let _ = update(&mut state, Message::NewChapter);
    let chapitre = std::fs::read_dir(dir.join("chapitres"))
        .expect("chapitres")
        .filter_map(|entree| entree.ok())
        .map(|entree| entree.path())
        .find(|chemin| chemin.extension().is_some_and(|ext| ext == "typ"))
        .expect("chapitre créé");
    std::fs::write(
        &chapitre,
        concat!(
            "= Introduction\n\n",
            "Selon @dupont2023, la thèse est posée#footnote[La note exacte.] suite.\n\n",
            "#figure(\n  rect(width: 2cm),\n  caption: [La légende exacte.],\n) <fig:une>\n\n",
            "Comme le montre @fig:une, le renvoi tient.\n\n",
            "= Développement\n\n",
            "Un second passage.\n\n",
            "= Conclusion\n\n",
            "Le devoir se termine.\n",
        ),
    )
    .expect("chapitre");

    // Le même chemin que l'application : l'assemblage du modèle, le
    // document d'écriture, et ses diagnostics. La bibliographie est un geste
    // explicite — ce test l'écrit comme le ferait l'auteur.
    let mut main = std::fs::read_to_string(dir.join("main.typ")).expect("assemblage");
    main.push_str("\n#bibliography(\"references.bib\")\n");
    let (entry, corrections, rapports) =
        crate::langage::pipeline::compilation_unit_avec_diagnostics(&dir, &main, "");

    assert!(
        !rapports
            .iter()
            .any(|diagnostic| diagnostic.message.contains("neutralisée")),
        "rien n'est neutralisé : {rapports:?}"
    );

    let pdf = crate::typst::render::render_pdf(&dir, &entry, &corrections).expect("PDF");

    // L'export : le fichier produit est le PDF du moteur.
    let cible = dir.join("devoir.pdf");
    let _ = update(
        &mut state,
        Message::PdfDestination(Ok((cible.clone(), pdf.clone()))),
    );
    assert_eq!(
        std::fs::read(&cible).expect("export"),
        pdf,
        "l'export est le PDF"
    );

    // Le texte extrait porte chaque promesse : titres, sommaire, sauts,
    // notes, légendes, renvois, bibliographie.
    let fichier = dir.join("sortie.pdf");
    std::fs::write(&fichier, &pdf).expect("PDF sur disque");
    let extrait = std::process::Command::new("pdftotext")
        .arg(&fichier)
        .arg("-")
        .output();
    let Ok(sortie) = extrait else {
        eprintln!("pdftotext absent — course d'acceptation sautée");
        return;
    };
    assert!(sortie.status.success(), "pdftotext s'exécute");
    let texte = String::from_utf8_lossy(&sortie.stdout).to_lowercase();

    // « titre du devoir » et « sommaire » ont déménagé : le titre vient
    // des métadonnées, le sommaire du gabarit (bug-report-7, points 8-9).
    for promesse in [
        "introduction",
        "développement",
        "conclusion",
        "la note exacte",
        "la légende exacte",
        "dupont",
        "bibliographie",
    ] {
        assert!(texte.contains(promesse), "« {promesse} » manque : {texte}");
    }

    // Le renvoi s'est résolu, jamais neutralisé.
    assert!(!texte.contains("[fig"), "aucun renvoi neutralisé : {texte}");

    // Les sauts : la page de titre, le sommaire, le corps — au moins trois
    // pages séparées.
    let pages = texte.split('\u{c}').count();
    assert!(pages >= 3, "les sauts tiennent : {pages} pages");
}

/// La seconde course : une thèse synthétique, du modèle au PDF — avec son
/// en-tête courant résolu par le moteur (R5, acceptation).
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_these_synthetique_tient_ses_promesses() {
    let mut state = etat_isole();

    creer_un_projet(&mut state, "these-synthetique");
    let dir = state.project.dir.clone();

    std::fs::write(
        dir.join("references.bib"),
        "@book{dupont2023, title = {La théologie du lien}, author = {Dupont, Jean}, year = {2023}}\n",
    )
    .expect("bibliographie");

    let _ = update(&mut state, Message::NewChapter);
    let chapitre = std::fs::read_dir(dir.join("chapitres"))
        .expect("chapitres")
        .filter_map(|entree| entree.ok())
        .map(|entree| entree.path())
        .find(|chemin| chemin.extension().is_some_and(|ext| ext == "typ"))
        .expect("chapitre créé");
    std::fs::write(
        &chapitre,
        concat!(
            "= Premier chapitre <chap:un>\n\n",
            "Selon @dupont2023#footnote[La note de thèse.] la matière tient.\n\n",
            "#figure(\n  rect(width: 2cm),\n  caption: [La planche exacte.],\n) <fig:planche>\n\n",
            "Le renvoi @fig:planche et le chapitre @chap:un se lisent.\n\n",
            "#figure(\n  table(columns: 2, [Colonne], [Autre]),\n  caption: [Le tableau exact.],\n) <tab:un>\n\n",
            "Le tableau @tab:un se cite aussi.\n\n",
            "= Second chapitre\n\n",
            "Le développement continue sur plusieurs pages.\n\n",
            "#pagebreak()\n\n",
            "Une page de plus, pour les sauts.\n",
        ),
    )
    .expect("chapitre");

    // Les métadonnées nourrissent la page de titre et les quick parts —
    // c'est elles que la compilation reçoit (bug-report-7, points 8-9).
    let mut meta = crate::project::metadonnees::Metadonnees::base();
    meta.definir("", "titre".to_string(), "Titre du travail".to_string());
    meta.sauver(&dir).expect("métadonnées");
    let entrees = crate::project::metadonnees::Metadonnees::charger(&dir).entrees();

    // Et les normes portent la page de titre — appliquées, accroche
    // comprise, comme le fait l'application.
    let normes = crate::mise_en_page::modele::MiseEnPage {
        page_de_titre: true,
        sommaire: true,
        typographie: crate::mise_en_page::modele::Typographie {
            base: "francaise".to_string(),
            ..Default::default()
        },
        ..Default::default()
    };
    let _ = crate::mise_en_page::appliquer(&dir, &normes, true).expect("normes");

    // La bibliographie est un geste explicite de l'auteur : ce test l'écrit
    // dans l'assemblage, comme l'application le ferait.
    let mut main = std::fs::read_to_string(dir.join("main.typ")).expect("assemblage");
    main.push_str("\n#bibliography(\"references.bib\")\n");
    let (entry, corrections, rapports) =
        crate::langage::pipeline::compilation_unit_avec_diagnostics(&dir, &main, "");

    assert!(
        !rapports
            .iter()
            .any(|diagnostic| diagnostic.message.contains("neutralisée")),
        "rien n'est neutralisé : {rapports:?}"
    );

    let outcome = crate::typst::render::compile_avec_entrees(&dir, &entry, &corrections, &entrees);
    assert!(
        outcome.errors.is_empty(),
        "erreurs moteur : {:?}",
        outcome.errors
    );
    let pdf = crate::typst::render::render_pdf(&dir, &entry, &corrections).expect("PDF");
    let fichier = dir.join("sortie.pdf");
    std::fs::write(&fichier, &pdf).expect("PDF sur disque");
    let extrait = std::process::Command::new("pdftotext")
        .arg(&fichier)
        .arg("-")
        .output();
    let Ok(sortie) = extrait else {
        eprintln!("pdftotext absent — course d'acceptation sautée");
        return;
    };
    assert!(sortie.status.success(), "pdftotext s'exécute");
    let texte = String::from_utf8_lossy(&sortie.stdout).to_lowercase();

    // « titre du travail » et « sommaire » ont déménagé : le titre vient
    // des métadonnées et de la page de titre, le sommaire du gabarit
    // (`outline()` — éprouvé dans `tests_legendes` et
    // `tests_modeles_visibles`, bug-report-7, points 8-9).
    for promesse in [
        "premier chapitre",
        "premier chapitre",
        "second chapitre",
        "la note de thèse",
        "la planche exacte",
        "le tableau exact",
        "dupont",
        "bibliographie",
    ] {
        assert!(texte.contains(promesse), "« {promesse} » manque : {texte}");
    }

    assert!(
        !texte.contains("[fig") && !texte.contains("[chap") && !texte.contains("[tab"),
        "aucun renvoi neutralisé : {texte}"
    );

    // L'en-tête courant a déménagé : le titre vient des métadonnées et de
    // la page de titre (bug-report-7, points 8-9) — la chaîne complète
    // (métadonnées → `sys.inputs` → gabarit) est éprouvée à sa maison
    // (`tests_modeles_visibles`, `les_metadonnées_se_reglent_et_se_sauvent`).

    // Les sauts : titre, sommaire, chapitres — au moins quatre pages.
    let pages = texte.split('\u{c}').count();
    assert!(pages >= 4, "les sauts tiennent : {pages} pages");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_saut_de_diagnostic_ne_touche_pas_la_saisie() {
    let mut state = etat_isole();

    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("le texte écrit".into())),
    );
    let avant = state.editor.content();

    // Le saut à un diagnostic déplace la vue — jamais le texte, jamais
    // l'annulation.
    let _ = update(&mut state, Message::GotoError(1, 2));
    assert_eq!(state.editor.content(), avant, "le texte ne bouge pas");

    // La saisie continue d'aller au texte.
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(" — la suite".into())),
    );
    assert!(
        state.editor.content().contains("la suite"),
        "on écrit toujours"
    );

    // Et l'annulation ne révèle aucun geste fantôme : le saut n'en a pas
    // ajouté un, une seule annulation remonte au texte d'avant.
    let _ = update(&mut state, Message::Editor(iced_code_editor::Message::Undo));
    assert_eq!(
        state.editor.content(),
        avant,
        "le saut n'a laissé aucun geste dans l'annulation"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_selection_de_bibliographie_ouvre_la_bonne_notice() {
    let mut state = etat_isole();
    let dir = state.project.dir.clone();

    std::fs::write(
        dir.join("references.bib"),
        concat!(
            "@book{premiere, title = {Premier}, author = {A, A}, year = {2020}}\n",
            "@article{seconde, title = {Second}, author = {B, B}, year = {2021}}\n",
        ),
    )
    .expect("bibliographie");
    let _ = update(&mut state, Message::RefreshProject);

    // La sélection : la **bonne** notice s'ouvre dans la fiche.
    let _ = update(&mut state, Message::ModifierReference("seconde".into()));
    let fiche = state
        .plugins
        .bibliographie
        .edition
        .as_ref()
        .expect("fiche ouverte");
    assert_eq!(fiche.cle, "seconde", "la bonne notice est sélectionnée");
    assert_eq!(fiche.kind, "article", "c'est bien elle");

    // Fermer sans rien écrire ne touche pas la bibliothèque.
    let _ = update(&mut state, Message::EditionReferenceFermer);
    assert!(
        state.plugins.bibliographie.edition.is_none(),
        "la fiche se ferme"
    );
    let bibliotheque = std::fs::read_to_string(dir.join("references.bib")).expect("bibliographie");
    assert!(bibliotheque.contains("premiere") && bibliotheque.contains("seconde"));
    assert_eq!(
        crate::project::parse_bibliography(&dir.join("references.bib")).len(),
        2,
        "aucune notice n'a bougé"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_selection_de_note_s_ecrit_a_la_fin() {
    let mut state = etat_isole();
    let dir = state.project.dir.clone();

    std::fs::write(
        dir.join("references.bib"),
        "@book{dupont2023, title = {Un titre}, author = {Dupont, Jean}, year = {2023}}\n",
    )
    .expect("bibliographie");
    let _ = update(&mut state, Message::RefreshProject);

    // Le composeur, ouvert comme l'application l'ouvre : ses clés, son
    // ancre — puis la note se choisit et s'écrit.
    let cles = state
        .bibliography
        .iter()
        .map(|entree| (entree.key.clone(), entree.kind.clone(), String::new()))
        .collect();
    state.composeur = Some(crate::app::composeur::Composeur::ouvert(cles, 0));

    let _ = update(&mut state, Message::ComposeurSaisie("dupont".into()));
    let _ = update(&mut state, Message::ComposeurChoisir(0));
    let _ = update(&mut state, Message::ComposeurTerminer);

    assert!(
        state.editor.content().contains("dupont2023"),
        "la note choisie s'écrit : {:?}",
        state.editor.content()
    );
    assert!(
        state.composeur.is_none(),
        "le composeur se ferme en écrivant"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_changement_d_onglet_alterne_les_vues_sans_perdre_le_tampon() {
    let mut state = etat_isole();
    let premier = state.espace.active;

    // Deux vues : la seconde dérive de la première, et le document partagé
    // reste partagé — c'est le contrat des vues.
    let _ = update(&mut state, Message::VueDupliquer);
    let double = state.espace.active;
    assert_ne!(premier, double, "deux onglets, deux vues");

    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("LE TEXTE PARTAGE".into())),
    );
    let contenu = state.editor.content();
    assert!(contenu.contains("LE TEXTE PARTAGE"), "{contenu}");

    // Le changement d'onglet alterne les deux vues, dans les deux sens —
    // et le tampon ne se perd dans aucun.
    let mut alternance = Vec::new();
    for _ in 0..4 {
        let _ = update(&mut state, Message::OngletSuivant);
        alternance.push(state.espace.active);
    }

    assert_eq!(alternance.len(), 4);
    assert!(
        alternance.contains(&premier) && alternance.contains(&double),
        "les deux onglets reviennent : {alternance:?}"
    );
    assert_eq!(
        state.editor.content(),
        contenu,
        "aucun changement d'onglet ne perd le tampon"
    );
    // Les vues garées tiennent le même document partagé.
    for (id, vue) in &state.espace.vues {
        assert_eq!(
            vue.editor.content(),
            contenu,
            "la vue garée {id} tient le document"
        );
    }
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_longue_liste_bibliographique_restee_vivante() {
    let mut state = etat_isole();
    let dir = state.project.dir.clone();

    // Trois cents notices : la liste longue de l'acceptation. Aucune ne se
    // perd, aucune ne se tronque.
    let mut bibliotheque = String::new();
    for rang in 0..300 {
        bibliotheque.push_str(&format!(
            "@book{{notice{rang}, title = {{Titre {rang}}}, author = {{Auteur {rang}}}, year = {{2020}}}}\n"
        ));
    }
    std::fs::write(dir.join("references.bib"), bibliotheque).expect("bibliographie");
    let _ = update(&mut state, Message::RefreshProject);

    assert_eq!(
        state.bibliography.len(),
        300,
        "les trois cents notices sont là, sans troncature"
    );

    // Le filtre vit sur la liste, et ne perd aucune entrée.
    let _ = update(&mut state, Message::ReferencesFiltrer("notice123".into()));
    assert_eq!(
        state.plugins.bibliographie.filtre, "notice123",
        "le filtre tient"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_mode_focus_rend_la_disposition_d_avant() {
    let mut state = etat_isole();

    // La disposition d'avant, telle que le contrat la promet.
    let avant = format!("{:?}", state.espace.grille);

    let _ = update(&mut state, Message::ToggleFocusMode);
    assert!(state.layout.focus_mode, "le mode focus s'ouvre");

    let _ = update(&mut state, Message::ToggleFocusMode);
    assert!(!state.layout.focus_mode, "le mode focus se ferme");

    assert_eq!(
        format!("{:?}", state.espace.grille),
        avant,
        "sortir du mode focus rend la disposition exactement comme avant"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_reglages_annules_ne_s_enregistrent_pas() {
    let mut state = etat_isole();
    let dir = state.project.dir.clone();

    // Les normes du projet, telles qu'elles sont enregistrées.
    let avant = std::fs::read_to_string(dir.join("mise-en-page.toml")).ok();

    // L'aperçu : la fenêtre ouverte, un réglage changé — le document
    // n'enregistre rien tant qu'on n'applique pas.
    let _ = update(&mut state, Message::MiseEnPageOuvrir);
    let _ = update(
        &mut state,
        Message::MiseEnPageChamp(
            crate::mise_en_page::modele::Champ::BibliographieStyle,
            "styles/aperçu.csl".to_string(),
        ),
    );

    // L'annulation : la fenêtre se ferme sans appliquer.
    let _ = update(&mut state, Message::MiseEnPageFermer);

    let apres = std::fs::read_to_string(dir.join("mise-en-page.toml")).ok();
    assert_eq!(
        avant, apres,
        "un aperçu annulé n'enregistre aucun réglage prématurément"
    );

    // Et la réouverture montre l'ancienne valeur, pas celle de l'aperçu.
    let _ = update(&mut state, Message::MiseEnPageOuvrir);
    let dialogue = state.mise_en_page.as_ref().expect("fenêtre ouverte");
    assert_ne!(
        dialogue.reglages.bibliographie.style.as_deref(),
        Some("styles/aperçu.csl"),
        "l'aperçu annulé ne devient pas un réglage"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_theme_annule_ne_s_enregistre_pas() {
    let mut state = etat_isole();

    // Un thème qui a un fichier : c'est lui qu'un enregistrement
    // prématuré changerait. Ses octets d'abord.
    let fichier = state
        .themes
        .iter()
        .filter_map(|theme| theme.file.as_ref())
        .find_map(|fichier| fichier.source.clone());
    let Some(path) = fichier else {
        eprintln!("aucun thème à fichier — épreuve sautée");
        return;
    };
    let avant = std::fs::read_to_string(&path).ok();

    // L'aperçu : l'éditeur ouvert, une couleur changée dans la copie de
    // travail.
    let _ = update(&mut state, Message::ThemeEditeurOuvrir);
    let _ = update(
        &mut state,
        Message::ThemeEditeurChamp("background", "#123456".to_string()),
    );

    // L'annulation : fermer sans enregistrer.
    let _ = update(&mut state, Message::ThemeEditeurFermer);

    let apres = std::fs::read_to_string(&path).ok();
    assert_eq!(
        avant,
        apres,
        "un aperçu de thème annulé n'enregistre rien : {}",
        path.display()
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_remplacement_s_annule_d_un_geste() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "un chat et un chat".into(),
        )),
    );
    let avant = state.editor.content();

    // La recherche, son motif, son remplacement — puis tout remplacer.
    let _ = update(&mut state, Message::RechercheOuvrir);
    let _ = update(&mut state, Message::RechercheMotif("chat".into()));
    let _ = update(&mut state, Message::RechercheRemplacement("chien".into()));
    let _ = update(&mut state, Message::RechercheRemplacerTout);

    // Le remplacement total demande son mot : rien n'a encore bougé.
    let confirmation = state.confirmation.as_ref().expect("confirmation");
    assert!(
        confirmation.question.contains("2 occurrences"),
        "la question dit le compte : {}",
        confirmation.question
    );
    assert_eq!(
        state.editor.content(),
        avant,
        "rien n'est remplacé avant la réponse"
    );

    let _ = update(&mut state, Message::RechercheRemplacerToutConfirme);

    let remplace = state.editor.content();
    assert_ne!(remplace, avant, "le remplacement est passé");
    assert!(!remplace.contains("chat"), "{remplace}");

    // L'aperçu avait dit le changement avant qu'il n'arrive.
    let etat = state.recherche.as_ref().expect("recherche ouverte");
    assert!(
        etat.apercu
            .iter()
            .all(|(avant, apres)| avant == "chat" && apres == "chien"),
        "l'aperçu dit le changement : {:?}",
        etat.apercu
    );

    // Une seule annulation remet tout : le remplacement est un geste.
    let _ = update(&mut state, Message::Editor(iced_code_editor::Message::Undo));
    assert_eq!(
        state.editor.content(),
        avant,
        "une annulation remplace tout d'un geste"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_note_supprimee_se_retrouve_a_l_annulation() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "texte^[la note exacte.] suite".into(),
        )),
    );
    let avant = state.editor.content();

    // La suppression de la note : une sélection, une frappe — le document
    // ne la perd qu'en un geste.
    let debut = avant.find("^[").expect("note");
    let fin = debut + "^[la note exacte.]".len();
    let _ = state.editor.selectionner_plage(debut, fin);
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Backspace),
    );
    assert!(
        !state.editor.content().contains("note exacte"),
        "la note est partie"
    );

    // L'annulation la remet, entière.
    let _ = update(&mut state, Message::Editor(iced_code_editor::Message::Undo));
    assert_eq!(
        state.editor.content(),
        avant,
        "la note supprimée revient entière"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_gestes_d_insertion_placent_texte_et_curseur() {
    // Sur un document `.tw` : la note s'écrit à son panneau, et la marque
    // `^[…]` seule vient au curseur (bug-report-7, point 15).
    let mut state = etat_isole();
    let _ = update(&mut state, Message::NoteInserer);
    assert!(state.note_dialogue.is_some(), "le panneau de la note");
    let _ = update(&mut state, Message::NoteTexte("une note".to_string()));
    let _ = update(&mut state, Message::NoteValider);
    let contenu = state.editor.content();
    assert_eq!(contenu, "^[une note]");

    // Le renvoi : le `@` ouvre la complétion.
    let _ = state.editor.set_cursor_offset(state.editor.content().len());
    let _ = update(&mut state, Message::RenvoiInserer);
    let contenu = state.editor.content();
    assert!(contenu.ends_with('@'), "{contenu}");
    assert_eq!(state.editor.cursor_offset(), contenu.len());

    // L'étiquette s'écrit dans les deux dialectes : `<nom>` est la syntaxe
    // que le pipeline lit déjà comme étiquette (bug-report-7, point 7).
    let _ = update(&mut state, Message::EtiquetteInserer);
    let contenu = state.editor.content();
    assert!(contenu.ends_with(" <>"), "l'étiquette se pose : {contenu}");
    assert_eq!(
        state.editor.cursor_offset(),
        contenu.len() - ">".len(),
        "le curseur est entre les chevrons"
    );

    // Sur un chapitre `.typ` : la note parle Typst, l'étiquette entre, et le
    // curseur se pose à l'intérieur.
    state.editor.path = Some(state.project.dir.join("chapitres").join("01.typ"));
    let _ = state.editor.set_cursor_offset(state.editor.content().len());
    let _ = update(&mut state, Message::NoteInserer);
    let _ = update(&mut state, Message::NoteTexte("un *mot*".to_string()));
    let _ = update(&mut state, Message::NoteValider);
    let contenu = state.editor.content();
    assert!(
        contenu.ends_with("#footnote[un *mot*]"),
        "les balises Typst restent dans la note : {contenu}"
    );

    let _ = state.editor.set_cursor_offset(state.editor.content().len());
    let _ = update(&mut state, Message::EtiquetteInserer);
    let contenu = state.editor.content();
    assert!(contenu.ends_with(" <>"), "{contenu}");
    assert_eq!(
        state.editor.cursor_offset(),
        contenu.len() - ">".len(),
        "le curseur est dans les chevrons"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_geste_cree_le_projet_de_la_base_choisie() {
    let mut state = etat_isole();

    // La base : un projet comme un autre, marqué comme modèle.
    creer_un_projet(&mut state, "mon-modele");
    let base = state.project.dir.clone();
    std::fs::write(base.join("document.tw"), "Le squelette de mes devoirs.").expect("contenu");
    let mut normes = crate::mise_en_page::charger(&base);
    normes.page_de_titre = true;
    let _ = crate::mise_en_page::appliquer(&base, &normes, true);
    let _ = update(&mut state, Message::ProjetModeleBascule);

    // Le geste : le nouveau projet naît de la base choisie.
    creer_depuis(&mut state, "un-devoir", "mon-modele");
    let neuf = state.project.dir.clone();
    assert_ne!(neuf, base, "deux projets, deux dossiers");

    let contenu = std::fs::read_to_string(neuf.join("document.tw")).expect("document");
    assert!(
        contenu.contains("Le squelette de mes devoirs."),
        "le contenu de la base suit"
    );
    let normes = crate::mise_en_page::charger(&neuf);
    assert!(normes.page_de_titre, "les normes de la base suivent");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_projet_existant_garde_son_rendu() {
    // Un projet d'avant R5 : le gabarit classique, inchangé.
    let vieux = crate::project::create("heritage").expect("projet hérité");
    let avant = std::fs::read_to_string(vieux.join("main.typ")).expect("assemblage");

    // La réouverture — et même l'ouverture de la fenêtre des normes — ne
    // réécrit rien sans choix explicite.
    let mut state = etat_isole();
    let _ = update(&mut state, Message::OpenProject(vieux.clone()));
    let _ = update(&mut state, Message::MiseEnPageOuvrir);
    let _ = update(&mut state, Message::RefreshProject);

    let apres = std::fs::read_to_string(vieux.join("main.typ")).expect("assemblage");
    assert_eq!(
        avant, apres,
        "un projet existant garde son rendu sans choix explicite"
    );
}

/// Une norme appliquée doit lancer une compilation **réelle** : sinon
/// `pending` reste levé, le tick s'arrête et le document semble compiler
/// jusqu'au redémarrage.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn appliquer_les_normes_relance_une_compilation_reelle() {
    let mut state = etat_isole();
    let _ = update(&mut state, Message::MiseEnPageOuvrir);
    let _ = update(
        &mut state,
        Message::MiseEnPageChamp(
            crate::mise_en_page::modele::Champ::TexteInterligne,
            "1.2em".to_string(),
        ),
    );

    let _ = update(&mut state, Message::MiseEnPageAppliquer);

    assert!(
        state.render.pending,
        "l'application des normes doit demander une compilation"
    );
    let cle = state.cle_document().expect("la vue courante a une clé");
    assert!(
        state.espace.compilations.contains(&cle),
        "une tâche de compilation doit être enregistrée, pas seulement le drapeau"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_projet_relu_hors_ligne_conserve_son_style() {
    let mut state = etat_isole();
    let dir = state.project.dir.clone();

    // Un style importé dans le projet, puis choisi dans les normes.
    std::fs::create_dir_all(dir.join("styles")).expect("styles");
    let csl = r#"<?xml version="1.0" encoding="utf-8"?>
<style xmlns="http://purl.org/net/xbiblio/csl" version="1.0" class="note">
  <info>
    <id>https://example.org/styles/mien</id>
    <title>Le mien</title>
    <updated>2026-01-01T00:00:00+00:00</updated>
  </info>
  <citation><layout><text variable="title"/></layout></citation>
  <bibliography><layout><text variable="title"/></layout></bibliography>
</style>"#;
    std::fs::write(dir.join("styles").join("mien.csl"), csl).expect("style");

    let _ = update(&mut state, Message::MiseEnPageOuvrir);
    let _ = update(
        &mut state,
        Message::MiseEnPageChamp(
            crate::mise_en_page::modele::Champ::BibliographieStyle,
            "styles/mien.csl".to_string(),
        ),
    );
    let _ = update(&mut state, Message::MiseEnPageAppliquer);

    // Le redémarrage, hors ligne : un état neuf sur le même projet. Le
    // style vient du disque — aucune requête, aucun réseau, aucun Zotero.
    let mut seconde = etat_isole();
    let _ = update(&mut seconde, Message::MiseEnPageOuvrir);

    let dialogue = seconde.mise_en_page.as_ref().expect("fenêtre ouverte");
    assert_eq!(
        dialogue.reglages.bibliographie.style.as_deref(),
        Some("styles/mien.csl"),
        "le choix survit au redémarrage"
    );
    assert!(
        dialogue
            .apercu_style
            .as_ref()
            .is_some_and(|texte| !texte.is_empty()),
        "l'aperçu se rend hors ligne : {:?}",
        dialogue.apercu_style
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_coupure_zotero_n_ecrit_rien_et_le_dit() {
    let mut state = etat_isole();
    let dir = state.project.dir.clone();

    // Zotero tombe pendant la requête : la réponse est une erreur.
    let _ = update(
        &mut state,
        Message::ZoteroExport(
            "collection".into(),
            "Test".into(),
            dir.clone(),
            Err("connexion coupée".into()),
        ),
    );

    // Rien n'est écrit, et le problème se dit.
    assert!(!dir.join("references-zotero.bib").exists());
    assert!(!dir.join("citations.json").exists());
    assert!(!dir.join("zotero.json").exists());
    let liaison = state.liaison.as_ref().expect("état de liaison");
    let crate::app::state::LiaisonZotero::Erreur { motif, reglable } = liaison else {
        panic!("une erreur est annoncée : {liaison:?}")
    };
    assert!(motif.contains("coupée"), "{motif}");
    assert!(!reglable, "un réseau coupé ne se règle pas dans l'app");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_echec_de_stockage_ne_laisse_rien() {
    let mut state = etat_isole();
    let dir = state.project.dir.clone();

    // Le stockage refuse : un dossier occupe la place du trousseau. La
    // transaction doit renoncer **en entier**, pas à moitié.
    std::fs::create_dir_all(dir.join("citations.json")).expect("obstacle");

    let _ = update(
        &mut state,
        Message::ZoteroExport(
            "collection".into(),
            "Test".into(),
            dir.clone(),
            Ok("@book{test, title={Test}}".into()),
        ),
    );

    assert!(
        !dir.join("references-zotero.bib").exists() && !dir.join("zotero.json").exists(),
        "rien n'est écrit quand la transaction échoue"
    );
    let liaison = state.liaison.as_ref().expect("état de liaison");
    let crate::app::state::LiaisonZotero::Erreur { motif, reglable: _ } = liaison else {
        panic!("une erreur est annoncée : {liaison:?}")
    };
    assert!(
        motif.contains("rien n'a changé"),
        "l'absence de changement se dit : {motif}"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_projet_sans_verrou_ne_peut_pas_appliquer_un_export_zotero() {
    let premiere = etat_isole();
    let bib = premiere.project.dir.join("references-zotero.bib");
    let mut seconde = etat_isole();
    let dir = seconde.project.dir.clone();
    let _ = update(
        &mut seconde,
        Message::ZoteroExport(
            "collection".into(),
            "Test".into(),
            dir,
            Ok("@book{test, title={Test}}".into()),
        ),
    );
    assert!(
        !bib.exists(),
        "une réponse tardive ne doit pas écrire dans le projet"
    );
    assert!(seconde.note.as_ref().is_some_and(|note| note.erreur));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_projet_sans_verrou_ne_peut_pas_creer_de_chapitre() {
    let premiere = etat_isole();
    let main = premiere.project.main.clone();
    let avant = std::fs::read(&main).expect("assemblage initial");
    let mut seconde = etat_isole();
    let _ = update(&mut seconde, Message::NewChapter);
    assert_eq!(std::fs::read(&main).expect("assemblage"), avant);
    assert!(seconde.note.as_ref().is_some_and(|note| note.erreur));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_projet_sans_verrou_ne_peut_pas_appliquer_de_norme() {
    let premiere = etat_isole();
    let norme = premiere.project.dir.join(crate::mise_en_page::REGLAGES);
    let avant = std::fs::read(&norme).ok();
    let mut seconde = etat_isole();
    let _ = update(&mut seconde, Message::MiseEnPageOuvrir);
    let _ = update(&mut seconde, Message::MiseEnPageAppliquer);
    assert_eq!(std::fs::read(&norme).ok(), avant);
    assert!(seconde.note.as_ref().is_some_and(|note| note.erreur));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_projet_sans_verrou_ne_peut_pas_importer_un_fragment() {
    let premiere = etat_isole();
    let document = premiere.project.dir.join("document.tw");
    let avant = std::fs::read(&document).expect("document initial");
    let source = PathBuf::from(std::env::var_os("HOME").unwrap()).join("fragment.typ");
    let contenu = "= Fragment\n\nTexte à importer.\n";
    std::fs::write(&source, contenu).expect("fragment synthétique");
    let mut seconde = etat_isole();
    let _ = update(
        &mut seconde,
        Message::FileOpened(Some((source, contenu.into()))),
    );
    assert_eq!(std::fs::read(&document).expect("document"), avant);
    assert!(seconde.note.as_ref().is_some_and(|note| note.erreur));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_image_homonyme_ne_crase_pas_la_premiere() {
    let mut state = etat_isole();
    let premiere = state.project.dir.join("images").join("photo.png");
    std::fs::create_dir_all(premiere.parent().expect("dossier images")).expect("dossier images");
    std::fs::write(&premiere, "PREMIERE").expect("première image");
    let source = state
        .project
        .dir
        .parent()
        .expect("le projet a un parent")
        .join("photo.png");
    std::fs::write(&source, "SECONDE").expect("image source");

    let _ = update(&mut state, Message::ImageChoisie(Some(source)));

    assert_eq!(
        std::fs::read_to_string(&premiere).expect("première image"),
        "PREMIERE",
        "la première image est intacte"
    );
    let seconde = state.project.dir.join("images").join("photo-2.png");
    assert_eq!(
        std::fs::read_to_string(&seconde).expect("la copie"),
        "SECONDE",
        "la nouvelle image est la copie, sous un nom qui n'appartient à personne"
    );
    assert!(
        state.editor.content().contains("photo-2.png"),
        "le document cite la copie : {}",
        state.editor.content()
    );
}

#[cfg(unix)]
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn importer_une_image_refuse_un_dossier_images_pointant_hors_du_projet() {
    use std::os::unix::fs::symlink;
    let mut state = etat_isole();
    let dehors = PathBuf::from(std::env::var_os("HOME").unwrap()).join("exterieur");
    std::fs::create_dir(&dehors).expect("dossier synthétique extérieur");
    symlink(&dehors, state.project.dir.join("images")).expect("lien sortant");
    let source = PathBuf::from(std::env::var_os("HOME").unwrap()).join("figure.png");
    std::fs::write(&source, "IMAGE").expect("source synthétique");
    let avant = state.editor.content();
    let _ = update(&mut state, Message::ImageChoisie(Some(source)));
    assert!(!dehors.join("figure.png").exists());
    assert_eq!(state.editor.content(), avant);
    assert!(state.note.as_ref().is_some_and(|note| note.erreur));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn importer_une_image_necrase_pas_une_image_de_meme_nom() {
    let mut state = etat_isole();
    let images = state.project.dir.join("images");
    std::fs::create_dir_all(&images).expect("images du projet");
    let existante = images.join("figure.png");
    std::fs::write(&existante, "IMAGE EXISTANTE").expect("image initiale");
    let source = PathBuf::from(std::env::var_os("HOME").unwrap()).join("figure.png");
    std::fs::write(&source, "NOUVELLE IMAGE").expect("image source");
    let _ = update(&mut state, Message::ImageChoisie(Some(source)));
    assert_eq!(
        std::fs::read_to_string(existante).unwrap(),
        "IMAGE EXISTANTE"
    );
    assert_eq!(
        std::fs::read_to_string(images.join("figure-2.png")).unwrap(),
        "NOUVELLE IMAGE"
    );
    assert!(state.editor.content().contains("images/figure-2.png"));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_projet_sans_verrou_ne_peut_pas_importer_une_image() {
    let premiere = etat_isole();
    let chemin = PathBuf::from(std::env::var_os("HOME").unwrap()).join("image.png");
    std::fs::write(&chemin, "image synthétique").expect("image");
    let destination = premiere.project.dir.join("images/image.png");
    let mut seconde = etat_isole();
    let _ = update(&mut seconde, Message::ImageChoisie(Some(chemin)));
    assert!(!destination.exists(), "l'image ne doit pas être copiée");
    assert!(seconde.note.as_ref().is_some_and(|note| note.erreur));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_notice_supprimee_vraiment_a_la_corbeille() {
    let mut state = etat_isole();
    let bib = state.project.dir.join("references.bib");
    let contenu = "@book{exemple, title = {À conserver}}\n";
    std::fs::write(&bib, contenu).expect("bibliographie synthétique");
    state.geste_confirme = true;
    let _ = update(&mut state, Message::ReferenceSupprimer("exemple".into()));
    assert!(
        !std::fs::read_to_string(&bib)
            .expect("bibliographie")
            .contains("exemple"),
        "la notice quitte la bibliographie"
    );
    let corbeille = crate::services::stockage::corbeille();
    let conservee = std::fs::read_dir(&corbeille)
        .expect("corbeille")
        .filter_map(Result::ok)
        .map(|entree| std::fs::read_to_string(entree.path()).unwrap_or_default())
        .any(|texte| texte.contains("À conserver"));
    assert!(conservee, "la notice est vraiment à la corbeille");
    assert!(
        state.derniere_notice_supprimee.is_some(),
        "le chemin de la copie est dit, pour se raviser"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_notice_supprimee_se_restaure() {
    let mut state = etat_isole();
    let bib = state.project.dir.join("references.bib");
    let contenu = "@book{exemple, title = {À conserver}}\n";
    std::fs::write(&bib, contenu).expect("bibliographie synthétique");
    state.geste_confirme = true;
    let _ = update(&mut state, Message::ReferenceSupprimer("exemple".into()));
    let copie = state.derniere_notice_supprimee.clone().expect("chemin dit");
    let _ = update(&mut state, Message::ReferenceRestaurer(copie));
    assert!(
        std::fs::read_to_string(&bib)
            .expect("bibliographie")
            .contains("exemple"),
        "la notice est de retour dans la bibliographie"
    );
    assert!(
        state
            .bibliography
            .iter()
            .any(|entree| entree.key == "exemple"),
        "la bibliographie la voit"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_projet_sans_verrou_ne_peut_pas_supprimer_une_reference() {
    let premiere = etat_isole();
    let bib = premiere.project.dir.join("references.bib");
    let contenu = "@book{exemple, title = {À conserver}}\n";
    std::fs::write(&bib, contenu).expect("bibliographie synthétique");
    let mut seconde = etat_isole();
    assert!(!seconde.espace.verrous.contains_key(&seconde.project.dir));
    seconde.geste_confirme = true;
    let _ = update(&mut seconde, Message::ReferenceSupprimer("exemple".into()));
    assert_eq!(
        std::fs::read_to_string(&bib).expect("bibliographie"),
        contenu
    );
    assert!(seconde.note.as_ref().is_some_and(|note| note.erreur));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn fermer_la_fenetre_sauvegarde_tous_les_documents_modifies() {
    let mut state = etat_isole();
    state.window = Some(iced::window::Id::unique());
    let premier = state.editor.path.clone().expect("premier document");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("PREMIER ".into())),
    );
    let premier_contenu = state.editor.content();
    let nouveau = crate::project::create("second").expect("second projet");
    state.maj_tenu = true;
    let _ = update(&mut state, Message::OpenProject(nouveau));
    state.maj_tenu = false;
    let second = state.editor.path.clone().expect("second document");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("SECOND ".into())),
    );
    let second_contenu = state.editor.content();
    let fermeture = super::super::message_evenement(
        iced::event::Event::Window(iced::window::Event::CloseRequested),
        iced::event::Status::Ignored,
    )
    .expect("la fermeture est interceptée");
    let tache = update(&mut state, fermeture);
    assert_eq!(std::fs::read_to_string(premier).unwrap(), premier_contenu);
    assert_eq!(std::fs::read_to_string(second).unwrap(), second_contenu);
    assert!(
        tache.units() > 0,
        "la fenêtre peut se fermer après sauvegarde"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn fermer_la_fenetre_garde_le_tampon_si_la_sauvegarde_echoue() {
    let mut state = etat_isole();
    state.window = Some(iced::window::Id::unique());
    let chemin = state.editor.path.clone().expect("document");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("A_CONSERVER ".into())),
    );
    let contenu = state.editor.content();
    std::fs::rename(&chemin, chemin.with_extension("original"))
        .expect("mettre le fichier à l'abri");
    std::fs::create_dir(&chemin).expect("simuler un échec de remplacement");
    let fermeture = super::super::message_evenement(
        iced::event::Event::Window(iced::window::Event::CloseRequested),
        iced::event::Status::Ignored,
    )
    .expect("la fermeture est interceptée");
    let tache = update(&mut state, fermeture);
    assert_eq!(state.editor.content(), contenu, "le tampon reste intact");
    assert!(state.editor.is_modified(), "la modification reste signalée");
    assert_eq!(tache.units(), 0, "l'échec interdit la fermeture");
    assert!(state.note.is_some(), "l'erreur est signalée");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_migration_a_plat_ne_touche_pas_un_projet_existant_verrouille() {
    let premiere = etat_isole();
    let dossier = premiere.project.dir.clone();
    let source = crate::services::stockage::work_dir().join("ancien.typ");
    let assemblage = std::fs::read(&premiere.project.main).expect("assemblage initial");
    std::fs::write(&source, "= Ancien\n\nTexte à conserver.\n").expect("source synthétique");

    let seconde = etat_isole();
    assert!(
        source.exists(),
        "la source à plat ne doit pas être déplacée"
    );
    assert_eq!(
        std::fs::read(dossier.join("main.typ")).expect("assemblage"),
        assemblage
    );
    drop(seconde);
    drop(premiere);
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_migration_ne_modifie_pas_un_projet_verrouille() {
    let premiere = etat_isole();
    let dossier = premiere.project.dir.clone();
    let document = dossier.join("document.tw");
    if document.exists() {
        std::fs::remove_file(&document).expect("retirer le document de la fixture");
    }
    std::fs::create_dir_all(dossier.join("chapitres")).expect("chapitres");
    std::fs::write(
        dossier.join("chapitres/01-ancien.typ"),
        "= Ancien\n\nTexte.\n",
    )
    .expect("chapitre synthétique");
    std::fs::write(
        dossier.join("main.typ"),
        "#include \"chapitres/01-ancien.typ\"\n",
    )
    .expect("assemblage synthétique");

    let seconde = etat_isole();
    assert!(
        !document.exists(),
        "une seconde instance ne doit pas migrer un projet déjà verrouillé"
    );
    assert!(seconde.verrou.is_none() && !seconde.espace.verrous.contains_key(&dossier));
    drop(seconde);
    drop(premiere);
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_documents_les_vues_et_la_session_restent_coherents() {
    let mut state = etat_isole();
    let premier = state.espace.active;
    let premier_path = state.editor.path.clone().unwrap();
    let premiere_source = state.editor.content();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::MouseClick(
            iced::Point::ORIGIN,
            0,
        )),
    );
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("PARTAGE_UNIQUE ".into())),
    );
    let source = state.editor.content();
    assert!(source.contains("PARTAGE_UNIQUE"));
    let _ = update(&mut state, Message::VueDupliquer);
    let double = state.espace.active;
    assert_ne!(premier, double);
    assert_eq!(state.editor.content(), source);
    assert_eq!(state.espace.vues[&premier].editor.content(), source);
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::MouseClick(
            iced::Point::ORIGIN,
            0,
        )),
    );
    let _ = update(&mut state, Message::Editor(iced_code_editor::Message::Undo));
    assert_eq!(state.editor.content(), premiere_source);
    assert_eq!(
        state.espace.vues[&premier].editor.content(),
        premiere_source
    );
    let _ = update(&mut state, Message::Editor(iced_code_editor::Message::Redo));
    assert_eq!(state.espace.vues[&premier].editor.content(), source);
    let _ = update(&mut state, Message::ModeBasculer);
    assert_eq!(state.mode, ModeVue::Rendu);
    assert_eq!(state.espace.vues[&premier].mode, ModeVue::Edition);
    let pane = state.espace.focus;
    state
        .espace
        .deplacer(double, pane, Some(iced::widget::pane_grid::Edge::Left));
    state.choisir_vue(double);
    assert_eq!(state.espace.grille.len(), 2);
    // Ouvrir explicitement le second projet dans un nouvel onglet :
    // NewProject remplace la vue active depuis le changement NAV-06-01.
    let nouveau = crate::project::create("projet de test").expect("second projet synthétique");
    state.maj_tenu = true;
    let _ = update(&mut state, Message::OpenProject(nouveau));
    state.maj_tenu = false;
    let second_projet = state.project.dir.clone();
    let second = state.espace.active;
    assert_ne!(state.editor.path.as_ref(), Some(&premier_path));
    let deuxieme_source = state.editor.content();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::MouseClick(
            iced::Point::ORIGIN,
            0,
        )),
    );
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("AUTRE_PROJET ".into())),
    );
    assert!(state.editor.content().contains("AUTRE_PROJET"));
    assert_eq!(state.espace.vues[&premier].editor.content(), source);
    // Un retour asynchrone ne change ni le projet actif ni son texte.
    let _ = update(
        &mut state,
        Message::RetourVue(premier, Box::new(Message::ModeTypst)),
    );
    assert_eq!(state.espace.active, second);
    assert_eq!(state.project.dir, second_projet);
    assert_eq!(state.espace.vues[&premier].mode, ModeVue::Typst);
    assert!(!state.espace.vues[&premier].typst.is_empty());
    let _ = update(&mut state, Message::SaveTick);
    assert_eq!(std::fs::read_to_string(&premier_path).unwrap(), source);
    assert!(
        std::fs::read_to_string(state.editor.path.as_ref().unwrap())
            .unwrap()
            .contains("AUTRE_PROJET")
    );
    assert!(!deuxieme_source.contains("AUTRE_PROJET"));
    state.save_session();
    let disposition = state.disposition_complete().unwrap();
    let session = crate::project::load_session();
    assert_eq!(session.espace.as_ref(), Some(&disposition));
    drop(state);
    let mut restauree = State::new();
    let relue = restauree.disposition_complete().unwrap();
    assert_eq!(relue.arbre, disposition.arbre);
    assert_eq!(relue.focus, disposition.focus);
    assert_eq!(relue.vues.len(), 3);
    assert_eq!(restauree.project.dir, second_projet);
    let _ = update(&mut restauree, Message::VueChoisir(premier));
    assert_eq!(restauree.mode, ModeVue::Typst);
    assert_eq!(restauree.editor.content(), source);
    let _ = update(&mut restauree, Message::VueChoisir(double));
    assert_eq!(restauree.mode, ModeVue::Rendu);
    println!(
        "[espace] 2 projets, 3 vues, 2 panneaux : source/undo partagés, modes indépendants, retour asynchrone routé, sauvegarde et restauration vérifiés"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_import_de_sauvegarde_se_questionne_avant_de_remplacer() {
    let mut state = etat_isole();

    // Le projet ouvert a déjà son document — c'est lui qui sera en
    // collision avec la sauvegarde.
    std::fs::write(state.project.dir.join("document.tw"), "CE QUE J'AVAIS").expect("document");

    // Le projet de l'archive porte le nom du projet ouvert : à l'import, la
    // destination est le projet lui-même — collision assurée.
    let nom = state
        .project
        .dir
        .file_name()
        .map(|nom| nom.to_string_lossy().to_string())
        .expect("nom du projet");
    let racine = std::env::temp_dir().join(format!("tw-portable-question-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&racine);
    let source = racine.join(&nom);
    std::fs::create_dir_all(&source).expect("source");
    std::fs::write(source.join("document.tw"), "CE QUE L'ARCHIVE PORTE").expect("document");
    let archive =
        std::env::temp_dir().join(format!("tw-portable-question-{}.zip", std::process::id()));
    let _ = std::fs::remove_file(&archive);
    crate::project::portable::exporter_projet(&source, &archive).expect("export");

    // L'import entre : collision sur document.tw, donc question — et rien ne
    // bouge tant que la réponse n'est pas venue.
    let _ = update(
        &mut state,
        Message::ProjetImportChoisi(Some(archive.clone())),
    );
    assert!(state.confirmation.is_some(), "la question est la barrière");
    let avant = std::fs::read_to_string(state.project.dir.join("document.tw")).expect("document");
    assert_eq!(avant, "CE QUE J'AVAIS", "rien n'est écrasé sans le mot");

    // Le mot venu : le remplacement passe par la corbeille, réversible.
    let destination = crate::project::projects_dir().join(&nom);
    let _ = update(
        &mut state,
        Message::ProjetImportConfirmer(archive, destination),
    );
    let apres = std::fs::read_to_string(state.project.dir.join("document.tw")).expect("document");
    assert_eq!(
        apres, "CE QUE L'ARCHIVE PORTE",
        "le mot venu, la sauvegarde remplace"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_export_markdown_ecrit_le_document_canonique() {
    let mut state = etat_isole();

    let source = "# Un titre\n\nUn paragraphe avec une note^[la note] et @dupont2023[p. 45].\n";
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(source.into())),
    );

    let cible = std::env::temp_dir().join(format!("tw-export-md-{}.md", std::process::id()));
    let _ = std::fs::remove_file(&cible);
    let _ = update(
        &mut state,
        Message::ExportMarkdownChoisi(Some(cible.clone())),
    );

    let ecrit = std::fs::read_to_string(&cible).expect("markdown");
    assert_eq!(
        crate::langage::parse::parse(&ecrit),
        crate::langage::parse::parse(source),
        "le Markdown exporté redonne le même document"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_export_docx_dit_le_geste_ou_ecrit_le_docx() {
    let mut state = etat_isole();

    let source = "# Un titre\n\nUn paragraphe avec une note^[la note].\n";
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(source.into())),
    );

    let cible = std::env::temp_dir().join(format!("tw-export-docx-{}.docx", std::process::id()));
    let _ = std::fs::remove_file(&cible);
    let _ = update(&mut state, Message::ExportDocxChoisi(None));
    assert!(
        state
            .note
            .as_ref()
            .is_some_and(|n| !n.erreur && n.texte == "Export annulé"),
        "annuler un export DOCX donne une note neutre"
    );

    let contenu = state.editor.content();
    let resultat =
        crate::langage::export::vers_docx_projet(&contenu, Some(&state.project.dir), &cible);
    let _ = update(
        &mut state,
        Message::ExportDocxTermine(cible.clone(), resultat),
    );

    if crate::langage::export::soffice_disponible() {
        let octets = std::fs::read(&cible).expect("docx");
        assert!(!octets.is_empty(), "le DOCX a du contenu");
        assert!(
            String::from_utf8_lossy(&octets).contains("footnotes.xml"),
            "le DOCX porte sa partie de notes"
        );
        let note = state.note.as_ref().expect("une note");
        assert!(
            note.texte.contains("notes de bas de page"),
            "l'export dit ce qu'il a fait : {}",
            note.texte
        );
    } else {
        // Sans LibreOffice, l'état d'erreur propose son remède : le geste,
        // pas seulement le nom du réglage.
        let note = state.note.as_ref().expect("une note");
        assert!(note.erreur, "c'est une erreur : {}", note.texte);
        assert!(note.texte.contains("LibreOffice"), "{}", note.texte);
        assert!(note.texte.contains("Markdown"), "{}", note.texte);
    }
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn l_aide_se_bascule_et_dit_le_chemin_des_donnees() {
    let mut state = etat_isole();

    // F1 (plan_touche) porte ce message : la fenêtre d'aide se bascule.
    assert!(!state.aide);
    let _ = update(&mut state, Message::AideBasculer);
    assert!(state.aide, "l'aide s'ouvre");
    let _ = update(&mut state, Message::AideBasculer);
    assert!(!state.aide, "l'aide se ferme");

    // Le chemin qu'elle montre est celui des données : réel, créé, et
    // reconnaissable à l'œil.
    let chemin = crate::services::stockage::work_dir();
    assert!(chemin.is_dir(), "le dossier des données existe");
    assert!(
        chemin.to_string_lossy().contains("typst-writer"),
        "le chemin est reconnaissable : {}",
        chemin.display()
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_glissement_de_separateur_regle_la_disposition() {
    let mut state = etat_isole();

    // L'origine du glissement est la position réelle du clic.
    let _ = update(
        &mut state,
        Message::MouseMoved(iced::Point::new(200.0, 100.0)),
    );
    let depart = state.layout.sidebar_width;
    let _ = update(
        &mut state,
        Message::SplitterPressed(crate::app::state::Splitter::Sidebar),
    );
    assert!(state.layout.dragging.is_some(), "le séparateur est tenu");

    // Le glissement suit le delta depuis l'origine — jamais cumulé.
    let _ = update(
        &mut state,
        Message::MouseMoved(iced::Point::new(250.0, 100.0)),
    );
    let apres_50 = state.layout.sidebar_width;
    assert!(
        (apres_50 - (depart + 50.0)).abs() < 0.5,
        "50 px de plus : {apres_50} pour {depart}"
    );
    let _ = update(
        &mut state,
        Message::MouseMoved(iced::Point::new(260.0, 100.0)),
    );
    assert!(
        (state.layout.sidebar_width - (depart + 60.0)).abs() < 0.5,
        "le delta part de l'origine, pas de la valeur courante"
    );

    // Les bornes tiennent : le séparateur ne va pas écraser la disposition.
    let _ = update(
        &mut state,
        Message::MouseMoved(iced::Point::new(-5000.0, 100.0)),
    );
    assert!(
        state.layout.sidebar_width >= 1.0,
        "la borne tient : {}",
        state.layout.sidebar_width
    );

    // Le relâchement rend la main.
    let _ = update(&mut state, Message::SplitterReleased);
    assert!(state.layout.dragging.is_none(), "le séparateur est relâché");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn l_aide_dit_le_diagnostic_et_la_recuperation() {
    let mut state = etat_isole();

    // Le diagnostic du poste, en une ligne — chaque état dit son remède.
    let resume = crate::ui::aide::diagnostic_resume(&state);
    assert!(resume.contains(env!("CARGO_PKG_VERSION")), "{resume}");
    assert!(resume.contains("diagnostic(s)"), "{resume}");
    assert!(resume.contains("rendu"), "la promesse est dite : {resume}");
    assert!(
        resume.contains("l'écriture reste entière"),
        "le remède est dit : {resume}"
    );
    assert!(resume.contains("bibliothèque"), "{resume}");

    // Les deux gestes de récupération sont portés par l'aide.
    let _ = update(&mut state, Message::AideBasculer);
    assert!(state.aide, "l'aide ouvre le centre");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_devoir_se_produit_et_se_recupere() {
    let mut state = etat_isole();
    let chemin = state.editor.path.clone().expect("document");

    // Produire : le devoir s'écrit et s'enregistre.
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("LE DEVOIR PREMIER".into())),
    );
    let _ = update(&mut state, Message::SaveTick);
    assert_eq!(
        std::fs::read_to_string(&chemin).expect("document"),
        "LE DEVOIR PREMIER",
        "le devoir est écrit"
    );

    // Le coup du sort : une autre main touche le fichier pendant ce temps.
    std::fs::write(&chemin, "CE QUI A ÉTÉ PERDU").expect("changement extérieur");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(" — LA SUITE".into())),
    );
    let _ = update(&mut state, Message::SaveTick);
    // La sauvegarde refuse le conflit — et le confirmer garde ce qui allait
    // être remplacé.
    let _ = update(&mut state, Message::ConfirmationConfirmer);
    assert_eq!(
        std::fs::read_to_string(&chemin).expect("document"),
        state.editor.content(),
        "le travail de l'utilisateur est écrit"
    );

    // Récupérer : ce qui a été perdu se relit dans les sauvegardes.
    let sauvegardes = crate::project::sauvegardes_dir(&state.project.dir);
    let retrouve = std::fs::read_dir(&sauvegardes)
        .map(|entrees| {
            entrees.filter_map(Result::ok).any(|entree| {
                std::fs::read_to_string(entree.path())
                    .map(|texte| texte.contains("CE QUI A ÉTÉ PERDU"))
                    .unwrap_or(false)
            })
        })
        .unwrap_or(false);
    assert!(
        retrouve,
        "la version perdue se récupère dans {}",
        sauvegardes.display()
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_boutons_de_format_agissent_sur_le_bloc() {
    let mut state = etat_isole();

    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("Une ligne".into())),
    );
    let depart = state.editor.content();
    eprintln!("SONDAGE départ={depart:?}");

    let _ = update(
        &mut state,
        Message::Format(crate::app::message::FormatAction::ListePuce),
    );
    eprintln!("SONDAGE puce={:?}", state.editor.content());

    let _ = update(
        &mut state,
        Message::Format(crate::app::message::FormatAction::ListeNumero),
    );
    eprintln!("SONDAGE numero={:?}", state.editor.content());

    let _ = update(
        &mut state,
        Message::Format(crate::app::message::FormatAction::CitationBloc),
    );
    eprintln!("SONDAGE citation={:?}", state.editor.content());

    let _ = update(
        &mut state,
        Message::Format(crate::app::message::FormatAction::Titre(2)),
    );
    eprintln!("SONDAGE titre={:?}", state.editor.content());

    assert_ne!(state.editor.content(), depart, "quelque chose a bougé");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_bloc_vide_se_formate_en_puce() {
    // L'éditeur vient de naître : le document est vide — c'est le cas des
    // projets neufs et des modèles. Le bouton y écrit la marque, il ne se
    // tait jamais.
    let mut state = etat_isole();
    assert_eq!(state.editor.content(), "");
    let _ = update(
        &mut state,
        Message::Format(crate::app::message::FormatAction::ListePuce),
    );
    assert_eq!(state.editor.content(), "- ", "la puce s'écrit");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_bloc_vide_se_formate_en_numero() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Format(crate::app::message::FormatAction::ListeNumero),
    );
    assert_eq!(state.editor.content(), "1. ", "le numéro s'écrit");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_bloc_vide_se_formate_en_citation() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Format(crate::app::message::FormatAction::CitationBloc),
    );
    assert_eq!(state.editor.content(), "> ", "la citation s'écrit");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_bloc_vide_se_formate_en_titre() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Format(crate::app::message::FormatAction::Titre(1)),
    );
    assert_eq!(state.editor.content(), "# ", "le titre s'écrit");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_bouton_document_ecriture_agit_toujours() {
    let mut state = etat_isole();

    // Cas 1 : le document d'écriture est déjà sous les yeux — le bouton le
    // dit, il ne se tait jamais.
    let _ = update(&mut state, Message::NewFile);
    let note = state.note.as_ref().expect("une note");
    assert!(
        note.texte.contains("déjà sous les yeux"),
        "le geste répond : {}",
        note.texte
    );

    // Cas 2 : ailleurs dans le projet — un chapitre — le bouton ramène au
    // document d'écriture.
    let dir = state.project.dir.clone();
    std::fs::create_dir_all(dir.join("chapitres")).expect("chapitres");
    std::fs::write(dir.join("chapitres/ch.typ"), "AUTRE FICHIER").expect("chapitre");
    state.project = crate::project::load(&dir);
    state.open_document(
        dir.join("chapitres/ch.typ"),
        "AUTRE FICHIER".to_string(),
        false,
    );
    assert!(
        state
            .editor
            .path
            .as_ref()
            .is_some_and(|p| p.ends_with("ch.typ")),
        "le chapitre est sous les yeux"
    );
    let _ = update(&mut state, Message::NewFile);
    assert!(
        state
            .editor
            .path
            .as_ref()
            .is_some_and(|p| p.ends_with("document.tw")),
        "le document d'écriture revient : {:?}",
        state.editor.path
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_bouton_etiquette_pose_une_etiquette() {
    let mut state = etat_isole();

    // Le geste écrit la marque `<…>` dans les deux dialectes — c'est la
    // syntaxe que le pipeline lit déjà comme étiquette, et qu'un renvoi
    // `@fig:nom` trouve.
    let _ = update(&mut state, Message::EtiquetteInserer);
    let contenu = state.editor.content();
    assert!(
        contenu.contains('<') && contenu.contains('>'),
        "l'étiquette se pose : {contenu:?}"
    );
    assert!(
        state.note.is_none(),
        "plus de refus périmé : la syntaxe existe"
    );
}

/// **Bug-report-8, T6.1-T6.2** : la pastille d'une couleur ouvre la roue
/// pour ce champ-là, et la couleur choisie s'écrit dans les normes —
/// section « Couleurs » comme « Défauts du décor », le même contrôle.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
/// **Bug-report-8, T9.1** : les contrôles d'une même section cohabitent
/// — la grille des titres règle des niveaux indépendants, les mesures
/// refusent le négatif, la langue des dates s'écrit en code.
fn une_section_se_regle_dans_son_entier() {
    use crate::mise_en_page::modele::{Champ, normaliser_mesure};

    let mut state = etat_isole();
    let _ = update(&mut state, Message::MiseEnPageOuvrir);

    // La grille des titres : chaque niveau reste indépendant.
    let _ = update(
        &mut state,
        Message::MiseEnPageChamp(Champ::TitresTaille2, "15".into()),
    );
    let _ = update(
        &mut state,
        Message::MiseEnPageChamp(Champ::TitresGras2, "false".into()),
    );
    let _ = update(
        &mut state,
        Message::MiseEnPageChamp(Champ::TitresItalique2, "true".into()),
    );
    let _ = update(
        &mut state,
        Message::MiseEnPageChamp(Champ::TitresSouligne3, "true".into()),
    );
    let _ = update(
        &mut state,
        Message::MiseEnPageChamp(Champ::TitresEspacement1, "0.5".into()),
    );

    let dialogue = state.mise_en_page.as_ref().expect("le dialogue");
    assert_eq!(
        dialogue.reglages.valeur(Champ::TitresTaille2),
        "15em",
        "une taille nue devient une mesure"
    );
    assert_eq!(dialogue.reglages.valeur(Champ::TitresGras2), "false");
    assert_eq!(dialogue.reglages.valeur(Champ::TitresItalique2), "true");
    assert_eq!(dialogue.reglages.valeur(Champ::TitresSouligne3), "true");
    assert_eq!(
        dialogue.reglages.valeur(Champ::TitresEspacement1),
        "0.5em",
        "un nombre nu devient une mesure"
    );
    assert_eq!(
        dialogue.reglages.valeur(Champ::TitresItalique1),
        "",
        "le niveau 1 n'est pas touché par le niveau 2"
    );

    // Le négatif refuse, à la mesure comme à la molette.
    let avant = dialogue.reglages.valeur(Champ::TitresEspacement1);
    let _ = update(
        &mut state,
        Message::MiseEnPageChamp(Champ::TitresEspacement1, "-2em".into()),
    );
    let _ = update(
        &mut state,
        Message::MiseEnPageMolette(Champ::TitresEspacement1, -1),
    );
    let dialogue = state.mise_en_page.as_ref().expect("le dialogue");
    assert_eq!(
        dialogue.reglages.valeur(Champ::TitresEspacement1),
        avant,
        "le négatif ne passe pas"
    );
    assert!(
        normaliser_mesure("-2em").is_none(),
        "le cœur le refuse aussi"
    );

    // La langue des dates s'écrit en code, pas en libellé.
    let _ = update(
        &mut state,
        Message::MiseEnPageChamp(Champ::DatesLangue, "de".into()),
    );
    let dialogue = state.mise_en_page.as_ref().expect("le dialogue");
    assert_eq!(dialogue.reglages.valeur(Champ::DatesLangue), "de");

    // Tout cela cohabite dans un même modèle.
    let gabarit = crate::mise_en_page::gabarit::generer(&dialogue.reglages);
    assert!(gabarit.contains("0.5em"), "l'espacement part : {gabarit}");
    assert!(gabarit.contains("style: \"italic\""), "l'italique part");
    assert!(gabarit.contains("underline"), "le souligné part");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_pastille_d_une_couleur_ecrit_sa_valeur() {
    use crate::mise_en_page::modele::Champ;

    let mut state = etat_isole();
    let _ = update(&mut state, Message::MiseEnPageOuvrir);

    // La section « Couleurs » : le texte se teinte de la roue.
    let _ = update(
        &mut state,
        Message::PickerCouleurPourReglage(Champ::CouleurTexte),
    );
    let _ = update(&mut state, Message::PickerCouleurHex("#3498db".to_string()));
    let _ = update(&mut state, Message::PickerCouleurAppliquer);
    let dialogue = state.mise_en_page.as_ref().expect("le dialogue");
    let attendu = {
        let (t, s, v) = crate::ui::picker_couleur::hex_vers_hsv("#3498db").expect("le hex");
        crate::ui::picker_couleur::hsv_vers_hex(t, s, v)
    };
    assert_eq!(
        dialogue.reglages.valeur(Champ::CouleurTexte),
        attendu,
        "la couleur choisie s'écrit dans les normes"
    );

    // Le décor reçoit le même traitement.
    let _ = update(
        &mut state,
        Message::PickerCouleurPourReglage(Champ::DecorRemplissage),
    );
    let _ = update(&mut state, Message::PickerCouleurHex("#e74c3c".to_string()));
    let _ = update(&mut state, Message::PickerCouleurAppliquer);
    let dialogue = state.mise_en_page.as_ref().expect("le dialogue");
    let attendu = {
        let (t, s, v) = crate::ui::picker_couleur::hex_vers_hsv("#e74c3c").expect("le hex");
        crate::ui::picker_couleur::hsv_vers_hex(t, s, v)
    };
    assert_eq!(
        dialogue.reglages.valeur(Champ::DecorRemplissage),
        attendu,
        "le décor se règle de la même roue"
    );

    // Un niveau de titre se teinte de la même roue (bug-report-8, T2.1).
    let _ = update(
        &mut state,
        Message::PickerCouleurPourReglage(Champ::TitresCouleur1),
    );
    let _ = update(&mut state, Message::PickerCouleurHex("#27ae60".to_string()));
    let _ = update(&mut state, Message::PickerCouleurAppliquer);
    let dialogue = state.mise_en_page.as_ref().expect("le dialogue");
    let attendu = {
        let (t, s, v) = crate::ui::picker_couleur::hex_vers_hsv("#27ae60").expect("le hex");
        crate::ui::picker_couleur::hsv_vers_hex(t, s, v)
    };
    assert_eq!(
        dialogue.reglages.valeur(Champ::TitresCouleur1),
        attendu,
        "chaque niveau de titre porte sa couleur"
    );
}

/// **Bug-report-8, T4.2-T4.4** : une image choisie se pose dans le lieu
/// visé ; un format non composable est refusé avec son mot ; la hauteur
/// se règle en pourcentage.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_image_s_insere_et_se_regle() {
    use crate::mise_en_page::modele::Champ;

    let mut state = etat_isole();
    let _ = update(&mut state, Message::MiseEnPageOuvrir);

    // Un vrai fichier image, pour la vérification de lecture.
    let image = std::env::temp_dir().join("tw-image-epreuve.png");
    std::fs::write(&image, [137u8, 80, 78, 71]).expect("l'image s'écrit");

    let _ = update(
        &mut state,
        Message::EntetePiedImageChoisie(Champ::EnteteGauche, image.to_string_lossy().into_owned()),
    );
    let dialogue = state.mise_en_page.as_ref().expect("le dialogue");
    let valeur = dialogue.reglages.valeur(Champ::EnteteGauche);
    assert!(
        valeur.contains(&format!("![  ]({})", image.display())),
        "l'image se pose dans le lieu : {valeur}"
    );

    // Un format non composable : refusé, et le champ ne bouge pas.
    let avant = valeur.clone();
    let _ = update(
        &mut state,
        Message::EntetePiedImageChoisie(Champ::EnteteGauche, "/tmp/une-video.mp4".to_string()),
    );
    let dialogue = state.mise_en_page.as_ref().expect("le dialogue");
    assert_eq!(
        dialogue.reglages.valeur(Champ::EnteteGauche),
        avant,
        "un format non composable ne s'insère pas"
    );
    assert!(state.note.is_some(), "le refus se dit, jamais en silence");

    // La hauteur se règle en pourcentage (T4.4).
    let _ = update(
        &mut state,
        Message::MiseEnPageChamp(Champ::ImagesHauteur, "60".to_string()),
    );
    let dialogue = state.mise_en_page.as_ref().expect("le dialogue");
    assert_eq!(
        dialogue.reglages.valeur(Champ::ImagesHauteur),
        "60",
        "la hauteur des images se règle"
    );

    let _ = std::fs::remove_file(&image);
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_roue_s_entend_avec_le_hex_et_les_rapides() {
    let mut state = etat_isole();
    let _ = update(&mut state, Message::PickerCouleurOuvrir);

    // Le hex tape pilote la roue.
    let _ = update(&mut state, Message::PickerCouleurHex("#3498db".to_string()));
    let picker = state.picker_couleur.as_ref().expect("la roue est ouverte");
    assert_eq!(
        picker.hex_saisi.as_deref(),
        Some("#3498db"),
        "la saisie reste sous les doigts"
    );
    assert!(
        (200.0..230.0).contains(&picker.teinte),
        "le bleu vient sur la roue : {}°",
        picker.teinte
    );

    // Appliquer ferme et teinte le texte du hex courant.
    let _ = update(&mut state, Message::PickerCouleurAppliquer);
    assert!(state.picker_couleur.is_none(), "la roue se referme");
    assert!(
        state.editor.content().contains("#3498db"),
        "la couleur vient : {:?}",
        state.editor.content()
    );

    // Une couleur rapide **montre** sa couleur dans la roue ; elle ne touche
    // pas encore le texte.
    let _ = update(&mut state, Message::PickerCouleurOuvrir);
    let avant = state.editor.content();
    let _ = update(
        &mut state,
        Message::PickerCouleurRapide("#e74c3c".to_string()),
    );
    assert!(
        state.picker_couleur.is_some(),
        "la roue reste ouverte pour la suite"
    );
    assert_eq!(
        state.editor.content(),
        avant,
        "un clic de pastille ne modifie pas le texte"
    );
    assert_eq!(
        state
            .picker_couleur
            .as_ref()
            .and_then(|picker| picker.hex_saisi.as_deref()),
        Some("#e74c3c"),
        "la pastille devient la couleur proposée"
    );

    // C'est « Appliquer » qui l'emploie.
    let _ = update(&mut state, Message::PickerCouleurAppliquer);
    assert!(
        state.editor.content().contains("#e74c3c"),
        "la couleur s'applique au texte : {:?}",
        state.editor.content()
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_roue_du_theme_vise_son_champ() {
    let mut state = etat_isole();

    // Le bouton de couleur d'un champ du thème ouvre la même roue, visée
    // sur ce champ.
    let _ = update(&mut state, Message::ThemeEditeurColorPicker("accent"));
    let picker = state.picker_couleur.as_ref().expect("la roue est ouverte");
    assert_eq!(picker.champ, Some("accent"), "la roue vise le champ");

    // La couleur choisie va au champ du thème, et la roue se referme.
    let _ = update(&mut state, Message::PickerCouleurHex("#e67e22".to_string()));
    let _ = update(&mut state, Message::PickerCouleurAppliquer);
    assert!(state.picker_couleur.is_none(), "la roue se referme");
    assert_eq!(
        state.editeur_theme_textes.get("accent").map(String::as_str),
        Some("#e67e22"),
        "le champ du thème reçoit la couleur"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_normes_sont_une_fenetre_au_contrat_de_clavier() {
    let mut state = etat_isole();

    // La fenêtre des normes est comptée comme fenêtre : `Tabulation`
    // circule, `Maj+Tabulation` revient — le contrat de toutes les
    // fenêtres (éprouvé par ailleurs), dont la navigation clavier des
    // normes (bug-report-7, point 19).
    let _ = update(&mut state, Message::MiseEnPageOuvrir);
    assert!(
        state.mise_en_page.is_some(),
        "la fenêtre des normes est ouverte"
    );
    assert!(
        super::super::fenetre_ouverte(&state),
        "elle entre dans le contrat des fenêtres"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_note_se_ecrit_dans_son_panneau_et_pose_sa_marque() {
    let mut state = etat_isole();

    // Le geste n'écrit rien dans la ligne : il ouvre le panneau.
    let _ = update(&mut state, Message::NoteInserer);
    assert!(state.note_dialogue.is_some(), "le panneau s'ouvre");
    assert_eq!(state.editor.content(), "", "rien dans la ligne");

    // La note s'écrit au panneau, puis la seule marque vient au curseur.
    let _ = update(&mut state, Message::NoteTexte("voici ma note".to_string()));
    let _ = update(&mut state, Message::NoteValider);
    assert!(state.note_dialogue.is_none(), "le panneau se referme");
    assert_eq!(
        state.editor.content(),
        "^[voici ma note]",
        "la marque porte la note"
    );

    // Le panneau accepte le balisage inline : ce sont les mêmes balises que
    // dans le texte, pas du texte échappé.
    let _ = state.editor.set_cursor_offset(state.editor.content().len());
    let _ = update(&mut state, Message::NoteInserer);
    let _ = update(
        &mut state,
        Message::NoteTexte("Voir **gras** et *italique*".to_string()),
    );
    let _ = update(&mut state, Message::NoteValider);
    assert!(
        state
            .editor
            .content()
            .ends_with("^[Voir **gras** et *italique*]"),
        "les balises vivent dans la note : {}",
        state.editor.content()
    );

    // Annuler n'écrit rien du tout.
    let _ = update(&mut state, Message::NoteInserer);
    let _ = update(&mut state, Message::NoteTexte("abandonnée".to_string()));
    let _ = update(&mut state, Message::NoteAnnuler);
    assert_eq!(
        state.editor.content(),
        "^[voici ma note]^[Voir **gras** et *italique*]",
        "rien de plus"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_metadonnées_se_reglent_et_se_sauvent() {
    let mut state = etat_isole();
    let _ = update(&mut state, Message::MiseEnPageOuvrir);

    // Une paire change : le dialogue la porte, et le fichier la garde —
    // des données, elles ne s'annulent pas.
    let _ = update(
        &mut state,
        Message::MetaChamp(
            "directeur".to_string(),
            "directeur".to_string(),
            "M. X".to_string(),
        ),
    );
    let _ = update(&mut state, Message::MetaAjouter);
    let dialogue = state.mise_en_page.as_ref().expect("le dialogue");
    assert_eq!(
        dialogue.metadonnees.valeur("directeur"),
        Some("M. X"),
        "la quick part a sa valeur"
    );
    assert_eq!(
        dialogue.metadonnees.paires.len(),
        2,
        "la ligne de l'auteur + la ligne neuve"
    );

    // Le fichier n'est pas encore touché tant que l'utilisateur n'a pas
    // appliqué la copie de travail (contrat unifié Normes & Plugins §2.5).
    let avant = crate::project::metadonnees::Metadonnees::charger(&state.project.dir);
    assert!(
        avant.valeur("directeur").is_none(),
        "la copie de travail ne modifie pas le disque avant Appliquer"
    );

    let _ = update(&mut state, Message::MiseEnPageAppliquer);
    let relue = crate::project::metadonnees::Metadonnees::charger(&state.project.dir);
    assert_eq!(relue.valeur("directeur"), Some("M. X"));

    // Supprimer retire la ligne du dialogue ; Appliquer propage au fichier.
    let _ = update(&mut state, Message::MiseEnPageOuvrir);
    let derniere = relue.paires.last().expect("une ligne").0.clone();
    let _ = update(&mut state, Message::MetaSupprimer(derniere.clone()));
    let _ = update(&mut state, Message::MiseEnPageAppliquer);
    let relue = crate::project::metadonnees::Metadonnees::charger(&state.project.dir);
    assert!(relue.valeur(&derniere).is_none(), "la ligne est partie");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_creation_porte_les_metadonnées() {
    let mut state = etat_isole();

    // Le dialogue de création propose les métadonnées, et le projet naît
    // avec (bug-report-7, point 9).
    let _ = update(&mut state, Message::ProjetCreer);
    let _ = update(&mut state, Message::ProjetNom("un-devoir".to_string()));
    let _ = update(
        &mut state,
        Message::ProjetMeta("titre".to_string(), "Un devoir".to_string()),
    );
    let _ = update(
        &mut state,
        Message::ProjetMeta("auteur".to_string(), "Alice".to_string()),
    );
    let _ = update(&mut state, Message::ProjetValider);

    let meta = crate::project::metadonnees::Metadonnees::charger(
        &crate::project::projects_dir().join("un-devoir"),
    );
    assert_eq!(meta.valeur("titre"), Some("Un devoir"));
    assert_eq!(meta.valeur("auteur"), Some("Alice"));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_composeur_ecrit_le_code_a_sa_place() {
    let mut state = etat_isole();

    // Le panneau graphique unifié s'ouvre (remplace l'ancien composeur d'extension).
    let _ = update(&mut state, Message::ChartOuvrir);
    let dialogue = state.chart.as_ref().expect("le panneau graphique");
    assert!(
        !dialogue.largeur.is_empty(),
        "la largeur a une valeur par défaut"
    );

    // Le choix devient le code posé au curseur — l'écrivain ne le tape
    // jamais (bug-report-7, point 4).
    let _ = update(&mut state, Message::ChartLargeur("12cm".to_string()));
    if let Some(dialogue) = state.chart.as_mut() {
        dialogue.csv = iced::widget::text_editor::Content::with_text("A,1\nB,2\n");
    }
    let _ = update(&mut state, Message::ChartInserer);
    assert!(state.chart.is_none(), "le panneau graphique se referme");
    let contenu = state.editor.content();
    assert!(
        contenu.contains("{{ch bar 12cm×6cm"),
        "le réglage devient une balise compacte : {contenu}"
    );
    assert!(
        !contenu.contains("cetz"),
        "primaviz a remplacé cetz : {contenu}"
    );

    // Annuler n'écrit rien.
    let _ = update(&mut state, Message::ChartOuvrir);
    let _ = update(&mut state, Message::ChartFermer);
    assert_eq!(state.editor.content(), contenu, "rien de plus");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_panneau_du_graphique_insere_une_balise_chart() {
    let mut state = etat_isole();

    let _ = update(&mut state, Message::ChartOuvrir);
    assert!(state.chart.is_some(), "le panneau s'ouvre");

    let _ = update(&mut state, Message::ChartType("pie".to_string()));
    let _ = update(&mut state, Message::ChartTitre("Répartition".to_string()));
    if let Some(dialogue) = state.chart.as_mut() {
        dialogue.csv =
            iced::widget::text_editor::Content::with_text("region,ventes\nNord,30\nSud,70\n");
    }

    let _ = update(&mut state, Message::ChartInserer);
    assert!(state.chart.is_none(), "le panneau se referme");
    let contenu = state.editor.content();
    assert!(
        contenu.contains("{{ch pie \"Répartition\"}}"),
        "la balise compacte et le type sont posés : {contenu}"
    );
    assert!(
        contenu.contains("Nord,30"),
        "les données restent du CSV : {contenu}"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_panneau_du_graphique_refuse_un_csv_fautif_sans_rien_ecrire() {
    let mut state = etat_isole();
    let avant = state.editor.content();

    let _ = update(&mut state, Message::ChartOuvrir);
    if let Some(dialogue) = state.chart.as_mut() {
        dialogue.csv = iced::widget::text_editor::Content::with_text("region,ventes\nNord\n");
    }
    let _ = update(&mut state, Message::ChartInserer);

    assert!(state.chart.is_some(), "le panneau reste ouvert");
    assert_eq!(state.editor.content(), avant, "rien n'est écrit");
    assert!(
        state
            .note
            .as_ref()
            .is_some_and(|note| note.texte.contains("ligne 2")),
        "la note dit la ligne fautive : {:?}",
        state.note
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_panneau_du_callout_encadre_la_citation_sous_le_curseur() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("> Une citation.".into())),
    );
    let avant = state.editor.cursor_offset();

    let _ = update(&mut state, Message::CalloutOuvrir);
    let dialogue = state.callout.as_ref().expect("le panneau s'ouvre");
    assert!(dialogue.sur_citation, "le curseur est dans une citation");
    let _ = update(&mut state, Message::CalloutType("attention".to_string()));
    let _ = update(&mut state, Message::CalloutTitre("Vigilance".to_string()));
    let _ = update(&mut state, Message::CalloutInserer);

    assert!(state.callout.is_none(), "le panneau se referme");
    assert_eq!(
        state.editor.content(),
        "{{callout attention \"Vigilance\"}}\n> Une citation.",
        "la citation existante est encadrée, sans être recopiée"
    );
    assert_eq!(
        state.editor.cursor_offset(),
        avant + "{{callout attention \"Vigilance\"}}\n".len(),
        "le curseur reste dans la citation, après la balise"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_panneau_du_callout_insere_un_bloc_vide_quand_le_curseur_n_est_pas_dans_une_citation() {
    let mut state = etat_isole();
    let _ = update(&mut state, Message::CalloutOuvrir);
    let _ = update(&mut state, Message::CalloutType("note".to_string()));
    let _ = update(&mut state, Message::CalloutInserer);

    assert_eq!(
        state.editor.content(),
        "{{callout note}}\n> ",
        "le bloc et son curseur sont posés d'un seul geste"
    );
}

/// Le glossaire se gère du panneau gauche : une entrée s'écrit, se
/// corrige, se supprime — et sa référence s'insère au curseur dans le
/// dialecte du tampon (bug-report-8 : l'écrivain ne tape jamais le code).
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_glossaire_se_gere_du_panneau() {
    let mut state = etat_isole();

    // Une entrée neuve : la fiche s'ouvre, la clé se choisit.
    let _ = update(&mut state, Message::GlossaireCreer);
    assert!(
        state.plugins.glossaire.edition.is_some(),
        "la fiche s'ouvre"
    );

    let _ = update(
        &mut state,
        Message::EditionGlossaireChamp("cle".into(), "sdo".into()),
    );
    let _ = update(
        &mut state,
        Message::EditionGlossaireChamp("court".into(), "sdo".into()),
    );
    let _ = update(
        &mut state,
        Message::EditionGlossaireChamp("long".into(), "docteur scolastique".into()),
    );
    let _ = update(&mut state, Message::EditionGlossaireEnregistrer);

    assert!(
        state.plugins.glossaire.edition.is_none(),
        "la fiche se referme"
    );
    assert_eq!(state.plugins.glossaire.entrees.len(), 1, "le terme est là");
    assert_eq!(state.plugins.glossaire.entrees[0].key, "sdo");

    // Le fichier porte tout — la persistance est au projet.
    let relu = crate::plugins::glossaire::Glossaire::charger(&state.project.dir);
    assert_eq!(relu.entrees.len(), 1, "le fichier est écrit");
    assert_eq!(relu.entrees[0].long.as_deref(), Some("docteur scolastique"));

    // Un clic insère la référence, dans le dialecte du tampon (`.tw`).
    let _ = update(&mut state, Message::GlossaireInserer("sdo".into()));
    assert!(
        state.editor.content().contains("{{g sdo}}"),
        "la balise est insérée : {}",
        state.editor.content()
    );

    // Une clé fausse se refuse — la fiche reste ouverte, rien ne s'écrit.
    let _ = update(&mut state, Message::GlossaireCreer);
    let _ = update(
        &mut state,
        Message::EditionGlossaireChamp("cle".into(), "deux mots".into()),
    );
    let _ = update(&mut state, Message::EditionGlossaireEnregistrer);
    assert!(
        state.plugins.glossaire.edition.is_some(),
        "la fiche reste ouverte"
    );
    assert!(
        state.note.as_ref().is_some_and(|n| n.erreur),
        "le refus se dit"
    );
    assert_eq!(
        state.plugins.glossaire.entrees.len(),
        1,
        "rien n'a été écrit"
    );

    // La correction se fait en place.
    let _ = update(&mut state, Message::EditionGlossaireFermer);
    let _ = update(&mut state, Message::GlossaireModifier("sdo".into()));
    let _ = update(
        &mut state,
        Message::EditionGlossaireChamp("long".into(), "docteur de l'École".into()),
    );
    let _ = update(&mut state, Message::EditionGlossaireEnregistrer);
    assert_eq!(state.plugins.glossaire.entrees.len(), 1, "pas de doublon");
    assert_eq!(
        state.plugins.glossaire.entrees[0].long.as_deref(),
        Some("docteur de l'École"),
        "le terme est corrigé en place"
    );

    // Et la suppression part pour de bon — après confirmation.
    let _ = update(&mut state, Message::GlossaireSupprimer("sdo".into()));
    assert_eq!(
        state.plugins.glossaire.entrees.len(),
        1,
        "la suppression demande d'abord confirmation"
    );
    assert!(state.confirmation.is_some(), "la question est posée");

    let _ = update(&mut state, Message::ConfirmationConfirmer);
    assert!(
        state.plugins.glossaire.entrees.is_empty(),
        "le terme est parti"
    );
    let relu = crate::plugins::glossaire::Glossaire::charger(&state.project.dir);
    assert!(relu.entrees.is_empty(), "le fichier suit");
}

/// Les normes ouvertes prennent les mains : le clavier n'arrive plus à
/// l'éditeur, et une couleur rapide de la roue va au réglage visé —
/// jamais au texte (bug-report-9, T1.1).
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_normes_prennent_les_mains() {
    use crate::mise_en_page::modele::Champ;

    let mut state = etat_isole();

    // L'écriture en cours : un vrai clic donne le clavier à l'éditeur
    // (`has_canvas_focus`) — sans cette main, le test ci-dessous passerait
    // sans le correctif.
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::MouseClick(
            iced::Point::new(4.0, 4.0),
            0,
        )),
    );
    let avant = state.editor.content().to_string();

    // Les normes ouvertes : le clavier ne va plus au document.
    let _ = update(&mut state, Message::MiseEnPageOuvrir);
    assert!(state.mise_en_page.is_some(), "le panneau s'ouvre");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::CharacterInput('x')),
    );
    assert_eq!(
        state.editor.content(),
        avant,
        "le clavier n'arrive plus au document"
    );

    // Une couleur rapide de la roue **montre** la couleur ; « Appliquer »
    // l'écrit dans le réglage visé — jamais dans le texte.
    let _ = update(
        &mut state,
        Message::PickerCouleurPourReglage(Champ::CouleurTexte),
    );
    let _ = update(&mut state, Message::PickerCouleurRapide("#112233".into()));
    let _ = update(&mut state, Message::PickerCouleurAppliquer);
    let dialogue = state.mise_en_page.as_ref().expect("le panneau");
    assert_eq!(
        dialogue.reglages.valeur(Champ::CouleurTexte),
        "#112233",
        "« Appliquer » écrit la couleur rapide dans le réglage visé"
    );
    assert_eq!(state.editor.content(), avant, "le texte ne bouge pas");

    // Et les mains reviennent à l'écriture à la fermeture.
    let _ = update(&mut state, Message::MiseEnPageFermer);
    assert!(state.editor.editor.is_focused(), "l'écriture reprend");
}

/// Bug-report-9 : la bascule éditeur → rendu régénère systématiquement le
/// PDF, et l'aperçu se refait depuis ce fichier livré.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_bascule_vers_le_rendu_genere_le_pdf() {
    let mut state = etat_isole();

    // Le geste : passer à la vue rendu.
    let _ = update(&mut state, Message::ModeBasculer);
    assert!(
        state.mode == crate::app::state::ModeVue::Rendu,
        "la bascule ouvre la vue rendu"
    );
    assert!(
        state.render.export_en_cours,
        "la bascule demande systématiquement la génération du PDF"
    );

    // La réponse de la tâche, telle que la boucle de messages la livre.
    let dir = state.document_dir();
    let (entry, overrides) = state.compilation_unit();
    let octets = crate::typst::render::render_pdf(&dir, &entry, &overrides).expect("PDF généré");
    let _ = update(&mut state, Message::PdfApercu(Ok(octets)));

    assert!(
        state.render.lecteur.is_some(),
        "le lecteur affiche le PDF généré"
    );
    assert!(!state.render.export_en_cours, "la génération est close");
}

/// Bug-report-9 : un geste de zoom (dix crans de molette) ne déclenche
/// qu'**un** rendu net, lancé quand le geste s'arrête — jamais un rendu
/// par cran.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_geste_de_zoom_ne_declenche_qu_un_rendu() {
    let mut state = etat_isole();

    // Le rendu est en place (la bascule l'a demandé) — la réponse, telle
    // que la boucle la livre.
    let _ = update(&mut state, Message::ModeBasculer);
    let dir = state.document_dir();
    let (entry, overrides) = state.compilation_unit();
    let octets = crate::typst::render::render_pdf(&dir, &entry, &overrides).expect("PDF");
    let _ = update(&mut state, Message::PdfApercu(Ok(octets)));

    // La compilation, telle que la tâche la livrerait : l'aperçu a
    // besoin du document pour savoir quoi rasteriser.
    let outcome = crate::typst::render::compile(&dir, &entry, &overrides);
    let _ = update(&mut state, Message::RenderDone(outcome));

    // Dix crans de molette, sans pause.
    let avant = state.render.requested;
    for _ in 0..10 {
        let _ = update(&mut state, Message::PreviewZoomStep(1));
    }
    assert!(state.render.zoom_depuis.is_some(), "le geste est suivi");
    assert_eq!(
        state.render.requested, avant,
        "aucun rendu ne part pendant le geste"
    );

    // Le geste s'arrête : le tic suivant lance le rendu net — une fois.
    std::thread::sleep(std::time::Duration::from_millis(250));
    let _ = update(&mut state, Message::RenderTick);
    assert!(
        state.render.requested > avant,
        "le rendu net part après le geste"
    );
    assert!(state.render.zoom_depuis.is_none(), "le geste est clos");

    let apres = state.render.requested;
    let _ = update(&mut state, Message::RenderTick);
    assert_eq!(state.render.requested, apres, "aucun second rendu ne part");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_norme_associee_reste_chargee_apres_une_retouche() {
    use crate::mise_en_page::modele::Champ;

    let mut state = etat_isole();
    let nom = "Norme associée au document";
    let norme = crate::mise_en_page::modele::MiseEnPage::default();
    crate::project::enregistrer_norme(nom, &norme).expect("norme dans la bibliothèque");

    let _ = update(
        &mut state,
        Message::NormesAppliquerAuDocument(nom.to_string()),
    );
    assert_eq!(
        crate::project::norme_du_document(&state.project.dir).as_deref(),
        Some(nom),
        "appliquer une norme l'associe au document"
    );

    // Une retouche du document ne doit pas lui faire perdre son fichier de
    // normes : c'est le cas où la comparaison exacte échouait.
    let _ = update(&mut state, Message::MiseEnPageOuvrir);
    let _ = update(
        &mut state,
        Message::MiseEnPageChamp(Champ::MargeHaut, "13cm".to_string()),
    );
    let _ = update(&mut state, Message::MiseEnPageAppliquer);
    assert_eq!(
        crate::project::norme_du_document(&state.project.dir).as_deref(),
        Some(nom),
        "la retouche conserve l'association"
    );

    let _ = update(&mut state, Message::MiseEnPageFermer);
    let _ = update(&mut state, Message::MiseEnPageOuvrir);
    let dialogue = state.mise_en_page.as_ref().expect("panneau ouvert");
    assert_eq!(
        dialogue.norme_originale, nom,
        "le fichier présenté reste celui du document, même retouché"
    );

    // Le redémarrage relit l'association du projet, pas une égalité exacte.
    drop(state);
    let state = State::new();
    assert_eq!(
        state.norme_document, nom,
        "la norme associée survit au redémarrage"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_projet_cree_avec_une_norme_garde_son_association() {
    let mut state = etat_isole();
    let norme = crate::project::noms_de_normes()
        .into_iter()
        .next()
        .expect("la bibliothèque est semée");

    let _ = update(&mut state, Message::ProjetCreer);
    let _ = update(&mut state, Message::ProjetNom("projet-associe".to_string()));
    let _ = update(&mut state, Message::ProjetNorme(norme.clone()));
    let _ = update(&mut state, Message::ProjetValider);

    assert_eq!(
        crate::project::norme_du_document(&state.project.dir).as_deref(),
        Some(norme.as_str()),
        "le projet né d'une norme la présente dès l'ouverture"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_panneau_des_normes_connait_la_norme_du_document() {
    use crate::mise_en_page::modele::Champ;

    let mut state = etat_isole();

    let _ = update(&mut state, Message::MiseEnPageOuvrir);
    let dialogue = state.mise_en_page.as_ref().unwrap();
    assert_eq!(
        dialogue.norme_originale,
        crate::project::norme_qui_correspond(&dialogue.reglages).unwrap_or_default(),
        "la norme chargée est exactement celle du document — sinon « Normes personnalisées »"
    );
    assert!(!dialogue.modifie, "rien n'est modifié au premier regard");

    // Une édition : la norme en cours de modification se signale.
    let _ = update(
        &mut state,
        Message::MiseEnPageChamp(Champ::MargeHaut, "13cm".to_string()),
    );
    let dialogue = state.mise_en_page.as_ref().unwrap();
    assert!(dialogue.modifie, "l'édition marque la norme modifiée");
    assert!(
        crate::project::norme_qui_correspond(&dialogue.reglages).is_none(),
        "des réglages modifiés ne sont plus aucune norme connue"
    );

    // L'enregistrement refuse le nom d'une autre norme qui existe déjà.
    let existante_avant = dialogue.norme_originale.clone();
    let existant = crate::project::noms_de_normes()
        .into_iter()
        .find(|n| n != &existante_avant)
        .expect("la bibliothèque contient au moins deux normes");
    let _ = update(&mut state, Message::NormesEnregistrer(existant.clone()));
    let dialogue = state.mise_en_page.as_ref().unwrap();
    assert!(
        dialogue.norme_originale != existant,
        "la copie ne vole pas un nom existant"
    );
    assert!(dialogue.modifie, "la copie refusée laisse la modification");

    // La copie sous un nom neuf devient la norme chargée.
    let _ = update(
        &mut state,
        Message::NormesEnregistrer("une copie".to_string()),
    );
    let dialogue = state.mise_en_page.as_ref().unwrap();
    assert_eq!(
        dialogue.norme_originale, "une copie",
        "la copie est chargée"
    );
    assert!(!dialogue.modifie, "enregistrer retire la modification");

    // Écraser la norme chargée : la bibliothèque la porte à jour.
    let _ = update(
        &mut state,
        Message::MiseEnPageChamp(Champ::MargeBas, "5cm".to_string()),
    );
    assert!(state.mise_en_page.as_ref().unwrap().modifie, "retouchée");
    let _ = update(&mut state, Message::NormesEcraser);
    assert!(
        state.confirmation.is_some(),
        "écraser une norme demande confirmation"
    );
    let _ = update(&mut state, Message::ConfirmationConfirmer);
    let attendu = state.mise_en_page.as_ref().unwrap().reglages.clone();
    assert_eq!(
        crate::project::norme("une copie"),
        Some(attendu),
        "écraser met la bibliothèque à jour"
    );
    assert!(
        !state.mise_en_page.as_ref().unwrap().modifie,
        "écraser retire la modification"
    );

    // Le document porte maintenant la norme : l'appliquer, puis rouvrir.
    let _ = update(&mut state, Message::MiseEnPageAppliquer);
    let _ = update(&mut state, Message::MiseEnPageFermer);
    let _ = update(&mut state, Message::MiseEnPageOuvrir);
    let dialogue = state.mise_en_page.as_ref().unwrap();
    assert_eq!(
        dialogue.norme_originale, "une copie",
        "la bibliothèque reconnaît la norme à l'ouverture"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn au_demarrage_les_fenetres_de_rendu_se_remplissent() {
    let mut state = etat_isole();
    state.mode = crate::app::state::ModeVue::Rendu;

    // La fenêtre de rendu du démarrage reçoit l'ordre de montrer son
    // document — elle n'attend pas une bascule de mode (bug-report-9).
    assert!(
        crate::app::rendre_les_fenetres_de_rendu(&mut state).is_some(),
        "la fenêtre de rendu du démarrage est servie"
    );

    // Une compilation lancée n'est pas relancée.
    state.render.pending = true;
    assert!(
        crate::app::rendre_les_fenetres_de_rendu(&mut state).is_none(),
        "rien ne se lance deux fois"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_couleur_sur_une_selection_ne_perd_pas_le_texte() {
    let mut state = etat_isole();

    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("Un passage.".into())),
    );
    let _ = state.editor.selectionner_plage(0, "Un passage.".len());

    let _ = update(&mut state, Message::PickerCouleurOuvrir);
    let _ = update(&mut state, Message::PickerCouleurHex("#e74c3c".into()));
    let _ = update(&mut state, Message::PickerCouleurAppliquer);

    assert_eq!(
        state.editor.content(),
        "{{c #e74c3c|Un passage.}}",
        "la sélection est teintée, jamais remplacée par du vide"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_panneau_prend_les_champs_sans_cliquer_ajouter() {
    let mut state = etat_isole();
    let _ = update(&mut state, Message::ReferenceBibliqueInserer);

    let livres = crate::plugins::bible::livres(crate::plugins::bible::Traduction::Lsg);
    let genese = livres
        .iter()
        .position(|livre| livre.osis == "Gen")
        .expect("Genèse est dans la liste");
    let _ = update(&mut state, Message::BiblePanneauLivre(genese));
    let _ = update(&mut state, Message::BiblePanneauChapitre("3".into()));
    let _ = update(&mut state, Message::BiblePanneauVersets("16".into()));

    // Aucun « Ajouter » : l'insertion prend les champs tels quels.
    let _ = update(&mut state, Message::BiblePanneauInserer);

    assert_eq!(state.editor.content(), "{{Gn 3.16}}");
    let (references, _) =
        crate::langage::references::lire_groupe("Gn 3.16").expect("la balise se relit");
    assert_eq!(references.len(), 1);
    assert_eq!(references[0].livre, "Gen");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_panneau_prend_un_nom_tape_sans_selection() {
    let mut state = etat_isole();
    let _ = update(&mut state, Message::ReferenceBibliqueInserer);
    let _ = update(&mut state, Message::BiblePanneauRecherche("Genèse".into()));
    let _ = update(&mut state, Message::BiblePanneauChapitre("1".into()));
    let _ = update(&mut state, Message::BiblePanneauInserer);

    assert!(
        state.editor.content().starts_with("{{Gn 1"),
        "le nom tapé doit devenir le livre : {:?}",
        state.editor.content()
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_panneau_biblique_construit_une_seule_balise() {
    let mut state = etat_isole();

    // Le bouton de la barre ouvre le panneau de construction, pas une liste
    // de complétion : le geste est explicite et l'éditeur rend le clavier.
    let _ = update(&mut state, Message::ReferenceBibliqueInserer);
    assert!(
        state.plugins.bible.panneau.is_some(),
        "le bouton ouvre le panneau de construction"
    );
    assert!(
        state.completion.is_none(),
        "la complétion du serveur n'a rien à voir ici"
    );
    assert!(
        !state.editor.editor.is_focused(),
        "l'éditeur rend le focus : la frappe ne part pas dans le document"
    );

    let livres = crate::plugins::bible::livres(crate::plugins::bible::Traduction::Lsg);
    let genese = livres
        .iter()
        .position(|livre| livre.osis == "Gen")
        .expect("Genèse est dans la liste");
    let marc = livres
        .iter()
        .position(|livre| livre.osis == "Mark")
        .expect("Marc est dans la liste");
    let jean = livres
        .iter()
        .position(|livre| livre.osis == "John")
        .expect("Jean est dans la liste");

    // Trois références de trois livres, ajoutées une à une au même panneau.
    for (livre, chapitre, verset) in [(genese, "3", "15"), (marc, "2", "8"), (jean, "3", "16")] {
        let _ = update(&mut state, Message::BiblePanneauLivre(livre));
        let _ = update(&mut state, Message::BiblePanneauChapitre(chapitre.into()));
        let _ = update(&mut state, Message::BiblePanneauVersets(verset.into()));
        let _ = update(&mut state, Message::BiblePanneauAjouter);
    }

    let panneau = state
        .plugins
        .bible
        .panneau
        .as_ref()
        .expect("le panneau reste ouvert pendant la construction");
    assert_eq!(
        panneau.references.len(),
        3,
        "les trois références sont retenues"
    );

    let _ = update(&mut state, Message::BiblePanneauInserer);

    let contenu = state.editor.content();
    assert!(
        contenu.starts_with("{{") && contenu.ends_with("}}"),
        "{contenu:?}"
    );
    assert_eq!(
        contenu.matches("{{").count(),
        1,
        "une seule balise, jamais trois : {contenu:?}"
    );
    let interieur = &contenu[2..contenu.len() - 2];
    let (references, forme) =
        crate::langage::references::lire_groupe(interieur).expect("la balise se relit");
    assert_eq!(
        references.len(),
        3,
        "les trois versets tiennent dans la balise"
    );
    assert_eq!(forme, None, "la forme héritée n'écrit aucun suffixe");
    assert_eq!(
        state.editor.cursor_offset(),
        contenu.len() - 2,
        "le curseur attend entre les accolades fermantes"
    );
    assert!(
        state.plugins.bible.panneau.is_none(),
        "le panneau se referme après l'insertion"
    );

    // Une seconde validation ne doit rien insérer : le panneau est déjà pris.
    let _ = update(&mut state, Message::BiblePanneauInserer);
    assert_eq!(
        state.editor.content(),
        contenu,
        "l'insertion est idempotente"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_panneau_insere_des_chapitres_entiers_et_un_texte_libre() {
    let mut state = etat_isole();
    let _ = update(&mut state, Message::ReferenceBibliqueInserer);
    let livres = crate::plugins::bible::livres(crate::plugins::bible::Traduction::Lsg);
    let genese = livres
        .iter()
        .position(|livre| livre.osis == "Gen")
        .expect("Genèse est dans la liste");
    let _ = update(&mut state, Message::BiblePanneauLivre(genese));
    let _ = update(&mut state, Message::BiblePanneauChapitre("1-11".into()));
    let _ = update(&mut state, Message::BiblePanneauAjouter);
    let _ = update(&mut state, Message::BiblePanneauTexte("cf. aussi".into()));
    let _ = update(&mut state, Message::BiblePanneauInserer);

    assert_eq!(
        state.editor.content(),
        "{{Gn 1 à 11 ; \"cf. aussi\"}}",
        "les chapitres entiers et le texte libre tiennent dans une balise"
    );
    let (elements, _) =
        crate::langage::references::lire_groupe_complet("Gn 1 à 11 ; \"cf. aussi\"")
            .expect("la balise se relit");
    assert_eq!(elements.len(), 2);
    assert_eq!(
        elements[0].reference(),
        Some(&crate::plugins::bible::Reference::chapitres("Gen", 1, 11))
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_panneau_respecte_la_forme_choisie_sans_toucher_aux_normes() {
    let mut state = etat_isole();
    let normes_avant = state.reglages.references.clone();

    let _ = update(&mut state, Message::ReferenceBibliqueInserer);
    let livres = crate::plugins::bible::livres(crate::plugins::bible::Traduction::Lsg);
    let genese = livres
        .iter()
        .position(|livre| livre.osis == "Gen")
        .expect("Genèse est dans la liste");
    let _ = update(&mut state, Message::BiblePanneauLivre(genese));
    let _ = update(&mut state, Message::BiblePanneauChapitre("3".into()));
    let _ = update(&mut state, Message::BiblePanneauVersets("15".into()));
    let _ = update(&mut state, Message::BiblePanneauAjouter);
    let _ = update(
        &mut state,
        Message::BiblePanneauForme(Some(crate::plugins::bible::FormeLivre::FrancaiseLongue)),
    );
    let _ = update(&mut state, Message::BiblePanneauInserer);

    let attendu = format!(
        "{{{{{}|long}}}}",
        crate::plugins::bible::afficher_groupe_forme(
            &[crate::plugins::bible::Reference::verset("Gen", 3, 15)],
            &normes_avant,
            Some(crate::plugins::bible::FormeLivre::FrancaiseLongue),
        )
    );
    assert_eq!(state.editor.content(), attendu);
    assert_eq!(
        state.reglages.references, normes_avant,
        "la forme ponctuelle ne modifie pas les normes du document"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn cliquer_une_reference_des_statistiques_y_place_le_curseur() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "{{Jn 3:16}}\n\n{{Gn 1:1}}".to_string(),
        )),
    );

    let _ = update(&mut state, Message::BibleAllerReference("Gn 1:1".into()));

    let contenu = state.editor.content();
    let debut = contenu
        .rfind("{{Gn 1:1}}")
        .expect("la seconde balise est là");
    assert_eq!(
        state.editor.cursor_offset(),
        debut + "{{Gn 1:1}}".len(),
        "le curseur est placé dans la citation cliquée, pas au début du document"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn changer_de_projet_recharge_les_addons_du_panneau() {
    let mut state = etat_isole();
    let premier = state.project.dir.clone();
    assert!(
        state.reglages.fonctionnalites.references_bibliques,
        "le projet de départ a le plugin biblique"
    );

    let _ = update(&mut state, Message::ProjetCreer);
    let _ = update(&mut state, Message::ProjetNom("sans-bible".to_string()));
    let _ = update(
        &mut state,
        Message::ProjetFonctionnalite(
            crate::base::valeurs::CLE_REFERENCES_BIBLIQUES.to_string(),
            false,
        ),
    );
    let _ = update(&mut state, Message::ProjetValider);
    let second = state.project.dir.clone();
    assert!(
        !state.reglages.fonctionnalites.references_bibliques,
        "le second projet est créé sans le plugin biblique"
    );

    let _ = update(&mut state, Message::OpenProject(premier));
    assert!(
        state.reglages.fonctionnalites.references_bibliques,
        "revenir au premier projet rend ses add-ons au panneau"
    );

    let _ = update(&mut state, Message::OpenProject(second));
    assert!(
        !state.reglages.fonctionnalites.references_bibliques,
        "revenir au second les retire : le panneau suit le projet affiché"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_traduction_choisie_change_l_extrait_de_la_reference() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("{{Jn 3:16}}".to_string())),
    );
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::MouseClick(
            iced::Point::ORIGIN,
            4,
        )),
    );
    let segond = state
        .plugins
        .bible
        .reference_cliquee
        .as_ref()
        .expect("le clic ouvre la consultation")
        .extrait
        .clone();

    let _ = update(
        &mut state,
        Message::BibleTraduction(crate::plugins::bible::Traduction::Darby),
    );
    let darby = &state
        .plugins
        .bible
        .reference_cliquee
        .as_ref()
        .expect("la consultation reste ouverte")
        .extrait;
    assert_ne!(
        &segond, darby,
        "les deux traductions ne disent pas la même chose"
    );
    assert_eq!(
        state.plugins.bible.traduction,
        crate::plugins::bible::Traduction::Darby,
        "le choix de traduction est retenu"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn modifier_une_reference_depuis_la_consultation_reécrit_la_balise() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "{{Jn 3.16 ; Gn 1.1}}".to_string(),
        )),
    );
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::MouseClick(
            iced::Point::ORIGIN,
            4,
        )),
    );
    let cliquee = state
        .plugins
        .bible
        .reference_cliquee
        .as_ref()
        .expect("le clic ouvre la consultation");
    assert_eq!(
        cliquee.elements.len(),
        2,
        "les deux citations sont séparées"
    );
    assert_eq!(cliquee.references.len(), 2);

    // La première référence se modifie depuis le panneau unifié.
    let _ = update(&mut state, Message::BibleReferenceModifier(0));
    let edition = state
        .plugins
        .bible
        .panneau
        .as_ref()
        .expect("le panneau biblique unifié est ouvert");
    assert!(edition.edition_entree.is_some());
    assert_eq!(edition.chapitre, "3");
    assert_eq!(edition.versets, "16");

    let _ = update(&mut state, Message::BiblePanneauChapitre("4".into()));
    let _ = update(&mut state, Message::BiblePanneauVersets("2".into()));
    let _ = update(&mut state, Message::BiblePanneauInserer);

    assert_eq!(
        state.editor.content(),
        "{{Jn 4.2 ; Gn 1.1}}",
        "la référence est remplacée dans la même balise"
    );
    assert!(
        state.plugins.bible.panneau.is_none(),
        "le panneau se referme après l'enregistrement"
    );
    assert!(
        state
            .plugins
            .bible
            .reference_cliquee
            .as_ref()
            .is_some_and(|cliquee| cliquee.intervalle.0 == 0
                && cliquee.intervalle.1 == state.editor.content().len()),
        "l'intervalle de la consultation suit la nouvelle balise"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn modifier_une_reference_conserve_le_texte_libre() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "{{Jn 3.16 ; \"cf. aussi\" ; Gn 1.1}}".to_string(),
        )),
    );
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::MouseClick(
            iced::Point::ORIGIN,
            4,
        )),
    );
    assert_eq!(
        state
            .plugins
            .bible
            .reference_cliquee
            .as_ref()
            .expect("la consultation est ouverte")
            .elements
            .len(),
        3,
        "la consultation sépare deux références et le texte libre"
    );

    let _ = update(&mut state, Message::BibleReferenceModifier(0));
    let _ = update(&mut state, Message::BiblePanneauChapitre("4".into()));
    let _ = update(&mut state, Message::BiblePanneauVersets("2".into()));
    let _ = update(&mut state, Message::BiblePanneauInserer);

    assert_eq!(
        state.editor.content(),
        "{{Jn 4.2 ; \"cf. aussi\" ; Gn 1.1}}",
        "le texte libre garde ses guillemets et sa place"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn modifier_une_reference_conserve_sa_traduction() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "{{Jn 3.16|darby}}".to_string(),
        )),
    );
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::MouseClick(
            iced::Point::ORIGIN,
            4,
        )),
    );

    let _ = update(&mut state, Message::BibleReferenceModifier(0));
    assert_eq!(
        state
            .plugins
            .bible
            .panneau
            .as_ref()
            .and_then(|p| p.edition_entree.as_ref())
            .expect("l'édition d'entrée dans le panneau unifié")
            .traduction,
        Some(crate::plugins::bible::Traduction::Darby),
        "la fiche reprend la traduction de la référence"
    );
    let _ = update(&mut state, Message::BiblePanneauChapitre("4".into()));
    let _ = update(&mut state, Message::BiblePanneauInserer);

    assert_eq!(
        state.editor.content(),
        "{{Jn 4.16|darby}}",
        "la traduction reste attachée à la référence réécrite"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_choix_de_couleur_n_insere_rien() {
    let mut state = etat_isole();

    // Le sélecteur s'ouvre, et une couleur personnalisée s'y choisit.
    let _ = update(&mut state, Message::PickerCouleurOuvrir);
    let _ = update(&mut state, Message::PickerCouleurHex("#123456".to_string()));
    let avant = state.editor.content();

    // Le choix : la couleur s'enregistre — le texte ne bouge pas, et le
    // sélecteur reste ouvert pour appliquer si on le souhaite.
    let _ = update(&mut state, Message::PickerCouleurEnregistrer);
    assert_eq!(
        state.derniere_couleur.as_deref(),
        Some("#123456"),
        "le choix enregistre la couleur"
    );
    assert_eq!(
        state.editor.content(),
        avant,
        "le choix n'insère rien dans le texte"
    );
    assert!(
        state.picker_couleur.is_some(),
        "le sélecteur reste ouvert après le choix"
    );

    // L'application : là, la balise va au texte.
    let _ = update(&mut state, Message::PickerCouleurAppliquer);
    let apres = state.editor.content();
    assert!(apres != avant, "l'appliquée touche le texte");
    assert!(
        state.picker_couleur.is_none(),
        "l'application ferme le sélecteur"
    );

    // Une seconde validation ne doit rien ajouter : le sélecteur est fermé,
    // la touche Entrée ne peut pas produire une deuxième balise.
    let _ = update(&mut state, Message::PickerCouleurAppliquer);
    assert_eq!(
        state.editor.content(),
        apres,
        "aucune seconde insertion après la fermeture"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_fenetre_du_glossaire_s_ouvre_et_se_ferme() {
    let mut state = etat_isole();

    let _ = update(&mut state, Message::GlossaireFenetreOuvrir);
    assert!(state.plugins.glossaire.fenetre, "la fenêtre s'ouvre");

    // La recherche vit dans la fenêtre.
    let _ = update(&mut state, Message::GlossaireFiltrer("un".to_string()));
    assert_eq!(state.plugins.glossaire.filtre, "un", "la recherche y vit");

    let _ = update(&mut state, Message::GlossaireFenetreFermer);
    assert!(!state.plugins.glossaire.fenetre, "la fenêtre se ferme");
    assert!(
        state.plugins.glossaire.filtre.is_empty(),
        "la recherche ne sert plus à rien"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_creation_d_un_terme_remplace_la_liste_du_glossaire() {
    let mut state = etat_isole();

    let _ = update(&mut state, Message::GlossaireFenetreOuvrir);
    let _ = update(&mut state, Message::GlossaireCreer);

    assert!(
        !state.plugins.glossaire.fenetre,
        "la liste s'efface devant la fiche de création"
    );
    assert!(
        state
            .plugins
            .glossaire
            .edition
            .as_ref()
            .is_some_and(|edition| edition.creation),
        "la fiche de création est au premier plan"
    );

    let _ = update(&mut state, Message::GlossaireFenetreOuvrir);
    assert!(
        state.plugins.glossaire.edition.is_none(),
        "ouvrir la liste referme la fiche"
    );
    assert!(state.plugins.glossaire.fenetre);
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_sections_du_panneau_se_replient_independamment() {
    let mut state = etat_isole();

    let _ = update(&mut state, Message::SommaireReplier);
    let _ = update(&mut state, Message::ProjetsSectionReplier);

    assert!(state.sommaire_replie, "le sommaire se replie");
    assert!(
        state.projets_section_replie,
        "les projets se replient indépendamment"
    );

    let _ = update(&mut state, Message::SommaireReplier);
    assert!(!state.sommaire_replie, "le sommaire se déplie");
    assert!(
        state.projets_section_replie,
        "l'autre section garde son état"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_completion_ecrit_la_forme_et_pas_le_libelle() {
    let mut state = etat_isole();

    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("Avant {Gen".into())),
    );
    let contenu = state.editor.content();

    state.completion = Some(crate::editor::completion::Completion {
        items: vec![crate::editor::completion::Element {
            label: "Genèse — Gn".to_string(),
            insert: Some("Genèse ".to_string()),
            filtre: None,
        }],
        shown: vec![0],
        selected: 0,
        typed: "Gen".to_string(),
        trigger: '{',
        cursor_offset: contenu.len(),
    });

    let _ = update(&mut state, Message::CompletionAccept);
    let contenu = state.editor.content();

    assert_eq!(
        contenu, "Avant {Genèse ",
        "le libellé d'affichage n'entre pas dans le document"
    );
    assert!(
        !contenu.contains('—'),
        "la forme insérée est celle d'insertion, pas le libellé de liste"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_tab_sur_une_citation_ouverte_ouvre_le_menu_sans_manger_le_texte() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("Voir @dup".into())),
    );
    state.reglages.fonctionnalites.bibliographie = true;
    let avant = state.editor.content();

    let _ = update(&mut state, Message::Editor(iced_code_editor::Message::Tab));

    assert_eq!(
        state.editor.content(),
        avant,
        "Tab ne doit ni remplacer ni compléter le texte déjà tapé"
    );
    let composeur = state.composeur.as_ref().expect("le menu contextuel");
    assert_eq!(composeur.etape, crate::app::composeur::Etape::Reference);
    assert_eq!(
        composeur.ancre,
        avant.find('@').expect("la citation est là"),
        "le menu s'ouvre sur la citation, pas ailleurs"
    );
    assert!(
        composeur.edition.is_some(),
        "la fermeture remplacera la citation en place"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_tab_hors_d_une_citation_garde_le_geste_de_l_editeur() {
    let mut state = etat_isole();
    state.reglages.fonctionnalites.bibliographie = true;
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("Un texte".into())),
    );

    let _ = update(&mut state, Message::Editor(iced_code_editor::Message::Tab));

    assert!(
        state.composeur.is_none(),
        "Tab ne doit pas ouvrir de menu sans citation sous le curseur"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_tab_dans_un_code_ne_ouvre_pas_le_menu_de_citation() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("`@dup`".into())),
    );
    state.reglages.fonctionnalites.bibliographie = true;

    let _ = update(&mut state, Message::Editor(iced_code_editor::Message::Tab));

    assert!(
        state.composeur.is_none(),
        "le contenu d'une bande de code n'est pas une citation"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_tab_dans_une_note_ouvre_le_menu_de_sa_citation() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("Texte^[Voir @dup".into())),
    );
    state.reglages.fonctionnalites.bibliographie = true;
    let avant = state.editor.content();

    let _ = update(&mut state, Message::Editor(iced_code_editor::Message::Tab));

    assert_eq!(state.editor.content(), avant, "la note reste intacte");
    let composeur = state.composeur.as_ref().expect("le menu de la citation");
    assert_eq!(
        composeur.ancre,
        avant.find('@').expect("la citation de la note"),
        "le menu s'ouvre sur la citation, dans la note"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_tab_sur_un_arrobase_seul_ouvre_aussi_le_menu() {
    let mut state = etat_isole();
    state.reglages.fonctionnalites.bibliographie = true;
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("@".into())),
    );

    let _ = update(&mut state, Message::Editor(iced_code_editor::Message::Tab));

    assert_eq!(
        state.editor.content(),
        "@",
        "l'arrobase reste dans la source"
    );
    let composeur = state.composeur.as_ref().expect("le menu contextuel");
    assert!(composeur.saisie.is_empty(), "le champ part vide");
    assert_eq!(composeur.edition, Some(1), "la plage remplacera l'arrobase");
}

fn palette_des_sources() -> State {
    let mut state = etat_isole();
    state.reglages.fonctionnalites.bibliographie = true;
    state.bibliography = crate::project::parse_bibliography_text(
        "@book{a,author={Dupont, Rémi},title={Théologie ancienne},year={2020}}
         @book{b,author={Dupont, Rémi and Martin, Léa},title={Théologie moderne},year={2021},publisher={Cerf},address={Paris}}",
    );
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("À lire : ".into())),
    );
    let _ = update(
        &mut state,
        Message::PaletteOuvrir(crate::app::palette::ModePalette::Systeme),
    );
    state
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_sources_de_la_palette_se_consultent_sans_ecrire() {
    let mut state = palette_des_sources();
    let position = state.editor.cursor_offset();
    let _ = update(&mut state, Message::PaletteRecherche("@theo dupont".into()));
    let _ = update(&mut state, Message::PaletteDeplacer(1));
    let fiche = state
        .palette
        .as_ref()
        .unwrap()
        .selectionne(&state)
        .expect("seconde notice");
    assert_eq!(fiche.titre, "Théologie moderne");
    for detail in ["Rémi Dupont", "Léa Martin", "2021", "Paris", "Cerf", "@b"] {
        assert!(fiche.description.contains(detail), "{}", fiche.description);
    }
    let _ = update(
        &mut state,
        Message::PaletteRecherche("@2020 remi theo".into()),
    );
    assert_eq!(
        state
            .palette
            .as_ref()
            .unwrap()
            .selectionne(&state)
            .unwrap()
            .titre,
        "Théologie ancienne"
    );
    let _ = update(&mut state, Message::PaletteFermer);
    assert_eq!(state.editor.content(), "À lire : ");
    assert_eq!(state.editor.cursor_offset(), position);
    assert!(state.editor.editor.is_focused());
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_sources_de_la_palette_preparent_la_page_sans_perdre_le_choix() {
    let mut state = palette_des_sources();
    let _ = update(&mut state, Message::PaletteRecherche("@dupont".into()));
    let _ = update(&mut state, Message::PaletteDeplacer(1));
    let _ = update(&mut state, Message::PaletteExecuter);
    let composeur = state
        .composeur
        .as_ref()
        .expect("la page de la seconde source");
    assert_eq!(composeur.brouillon.cle, "b");
    assert_eq!(state.editor.content(), "À lire : ");
    let _ = update(&mut state, Message::ComposeurSaisie("42".into()));
    let _ = update(
        &mut state,
        Message::RawKey(
            iced::keyboard::Key::Named(iced::keyboard::key::Named::Tab),
            iced::keyboard::Modifiers::SHIFT,
        ),
    );
    let composeur = state.composeur.as_ref().unwrap();
    assert_eq!(composeur.saisie, "dupont");
    assert_eq!(composeur.choisie(), Some("b"));
    let _ = update(&mut state, Message::ComposeurAvancer);
    let _ = update(&mut state, Message::ComposeurTerminer);
    assert_eq!(state.editor.content(), "À lire : @b[42]");
    assert!(state.editor.editor.is_focused());
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_sources_de_la_palette_restent_en_lecture_seule_sans_verrou_ou_en_rendu() {
    let mut state = palette_des_sources();
    let _ = update(&mut state, Message::PaletteRecherche("@2021".into()));
    state.mode = ModeVue::Rendu;
    let _ = update(&mut state, Message::PaletteExecuter);
    assert!(state.composeur.is_none());
    assert_eq!(
        state
            .palette
            .as_ref()
            .unwrap()
            .selectionne(&state)
            .unwrap()
            .titre,
        "Théologie moderne"
    );
    state.mode = ModeVue::Edition;
    drop(state.verrou.take());
    state.espace.verrous.clear();
    let _ = update(&mut state, Message::PaletteConfigurer);
    assert!(state.composeur.is_none());
    assert!(state.palette.is_some());
    assert_eq!(state.editor.content(), "À lire : ");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_sources_de_la_palette_ne_citent_pas_un_resultat_perime_ou_absent() {
    let mut state = palette_des_sources();
    let _ = update(&mut state, Message::PaletteRecherche("@2021".into()));
    state.bibliography.swap(0, 1);
    let _ = update(&mut state, Message::PaletteExecuter);
    assert!(state.composeur.is_none());
    let _ = update(&mut state, Message::PaletteRecherche("@inconnue".into()));
    let _ = update(&mut state, Message::PaletteExecuter);
    assert!(
        state
            .palette
            .as_ref()
            .unwrap()
            .selectionne(&state)
            .is_none()
    );
    state.reglages.fonctionnalites.bibliographie = false;
    let _ = update(&mut state, Message::PaletteRecherche("@dupont".into()));
    assert!(state.palette.as_ref().unwrap().lecture.is_none());
    assert_eq!(state.editor.content(), "À lire : ");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_sources_de_la_palette_ne_soudent_pas_la_cle_au_mot_precedent() {
    let mut state = palette_des_sources();
    let _ = update(&mut state, Message::PaletteFermer);
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("étude".into())),
    );
    let _ = update(
        &mut state,
        Message::PaletteOuvrir(crate::app::palette::ModePalette::Systeme),
    );
    let _ = update(&mut state, Message::PaletteRecherche("@2021".into()));
    let _ = update(&mut state, Message::PaletteExecuter);
    let _ = update(&mut state, Message::ComposeurFermer);
    assert_eq!(state.editor.content(), "À lire : étude");
    let _ = update(
        &mut state,
        Message::PaletteOuvrir(crate::app::palette::ModePalette::Systeme),
    );
    let _ = update(&mut state, Message::PaletteRecherche("@2021".into()));
    let _ = update(&mut state, Message::PaletteExecuter);
    let _ = update(&mut state, Message::ComposeurTerminer);
    assert_eq!(state.editor.content(), "À lire : étude @b");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_clic_sur_une_source_separe_la_cle_du_mot_precedent() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("étude".into())),
    );
    let _ = update(&mut state, Message::InsertCitation("dupont".into()));
    assert_eq!(state.editor.content(), "étude @dupont");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_sources_de_la_palette_proposent_un_import_seulement_si_la_bibliotheque_est_vide() {
    let mut state = palette_des_sources();
    let _ = update(&mut state, Message::PaletteRecherche("@inconnue".into()));
    let _ = update(&mut state, Message::PaletteConfigurer);
    assert!(
        state.palette.is_some(),
        "un filtre infructueux reste corrigeable"
    );
    state.bibliography.clear();
    let _ = update(&mut state, Message::PaletteRecherche("@".into()));
    // Le sélecteur natif est une tâche ; on vérifie sa mise en route sans l'exécuter.
    let _ = update(&mut state, Message::PaletteConfigurer);
    assert!(state.palette.is_none(), "Tab cède la place à l'import");
    assert_eq!(state.editor.content(), "À lire : ");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_sources_de_la_palette_parcourent_un_grand_catalogue_sans_tronquer() {
    let mut state = palette_des_sources();
    state.bibliography = (1..=5000)
        .map(|i| crate::project::BibliographyEntry {
            key: format!("etude{i}"),
            auteurs: vec![("Dupont".into(), "Rémi".into())],
            titre: format!("Théologie et exégèse, volume {i}"),
            ..Default::default()
        })
        .collect();
    let debut = std::time::Instant::now();
    let _ = update(&mut state, Message::PaletteRecherche("@".into()));
    let indexation = debut.elapsed();
    let _ = update(&mut state, Message::PaletteDeplacer(-1));
    assert_eq!(
        state
            .palette
            .as_ref()
            .unwrap()
            .selectionne(&state)
            .unwrap()
            .titre,
        "Théologie et exégèse, volume 5000"
    );
    let debut = std::time::Instant::now();
    let requete = "@remi theo 4999";
    for i in 2..=requete.len() {
        let _ = update(&mut state, Message::PaletteRecherche(requete[..i].into()));
        assert!(
            state
                .palette
                .as_ref()
                .unwrap()
                .selectionne(&state)
                .is_some()
        );
    }
    eprintln!(
        "5000 notices : index {indexation:?}, {} filtres et fiches : {:?}",
        requete.len() - 1,
        debut.elapsed()
    );
    let _ = update(&mut state, Message::PaletteExecuter);
    assert_eq!(state.composeur.as_ref().unwrap().brouillon.cle, "etude4999");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn ouvrir_la_palette_au_clavier_ne_mange_pas_le_texte_existant() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("voir /article".into())),
    );
    let _ = update(&mut state, Message::PaletteFermer);
    let _ = update(
        &mut state,
        Message::PaletteOuvrir(crate::app::palette::ModePalette::Systeme),
    );
    let _ = update(&mut state, Message::PaletteRecherche("Rm 8,28".into()));
    let _ = update(&mut state, Message::PaletteExecuter);
    assert_eq!(state.editor.content(), "voir /article{{Rm 8.28}}");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_verset_de_la_palette_ne_modifie_pas_une_vue_de_lecture() {
    let mut state = etat_isole();
    let avant = state.editor.content();
    state.mode = ModeVue::Rendu;
    let _ = update(
        &mut state,
        Message::PaletteOuvrir(crate::app::palette::ModePalette::Systeme),
    );
    let _ = update(&mut state, Message::PaletteRecherche("Jn 3.16".into()));
    let _ = update(&mut state, Message::PaletteExecuter);
    assert_eq!(state.editor.content(), avant);
    assert_eq!(state.mode, ModeVue::Rendu);
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_session_rend_le_clavier_au_document_restaure() {
    drop(etat_isole());
    let state = etat_isole_avec_accueil();
    assert!(state.accueil.is_none());
    assert!(state.editor.editor.is_focused());
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_palette_permet_de_verifier_un_verset_sans_ecrire() {
    let mut state = etat_isole();
    let avant = state.editor.content();
    let _ = update(
        &mut state,
        Message::PaletteOuvrir(crate::app::palette::ModePalette::Systeme),
    );
    let _ = update(&mut state, Message::PaletteRecherche("Jn 3.16".into()));
    let resultat = state
        .palette
        .as_ref()
        .unwrap()
        .selectionne(&state)
        .expect("Jean 3.16");
    assert!(
        resultat.description.contains("aimé"),
        "{}",
        resultat.description
    );
    let _ = update(&mut state, Message::PaletteFermer);
    assert_eq!(state.editor.content(), avant);
    state.reglages.fonctionnalites.references_bibliques = false;
    let _ = update(
        &mut state,
        Message::PaletteOuvrir(crate::app::palette::ModePalette::Systeme),
    );
    let _ = update(&mut state, Message::PaletteRecherche("Jn 3.16".into()));
    assert!(
        state
            .palette
            .as_ref()
            .unwrap()
            .selectionne(&state)
            .is_none()
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_clavier_etendu_conserve_les_anciens_choix_et_ouvre_la_note_et_la_bible() {
    use crate::app::atelier::{Geste, Raccourcis};
    use iced::keyboard::{Key, Modifiers};
    let mut state = etat_isole();
    state.raccourcis = serde_json::from_str::<Raccourcis>(
        r#"["Ctrl+Maj+J","F5","F6","F7","F8","F9","F4","Ctrl+Maj+M","Ctrl+Maj+Espace"]"#,
    )
    .unwrap();
    assert_eq!(state.raccourcis.touche(Geste::Citer), "F4");
    let touche = |c: &'static str| {
        Message::RawKey(Key::Character(c.into()), Modifiers::CTRL | Modifiers::SHIFT)
    };
    let _ = update(&mut state, touche("N"));
    assert!(state.note_dialogue.is_some(), "ouvrir la note");
    let _ = update(&mut state, touche("B"));
    assert!(
        state.plugins.bible.panneau.is_none(),
        "ne pas traverser la note"
    );
    let _ = update(&mut state, Message::NoteAnnuler);
    state.reglages.fonctionnalites.references_bibliques = true;
    let _ = update(&mut state, touche("b"));
    assert!(
        state.plugins.bible.panneau.is_some(),
        "ouvrir le panneau biblique"
    );
    assert_eq!(state.editor.content(), "");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn personnaliser_le_clavier_depuis_la_palette_annonce_et_applique_un_seul_echange() {
    use crate::app::atelier::{Geste, gestes};
    use crate::app::palette::{ItemAction, ModePalette};
    use iced::keyboard::{Key, Modifiers};

    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("Travail".into())),
    );

    // La palette des gestes, puis la liste des touches de Note.
    let _ = update(&mut state, Message::PaletteOuvrir(ModePalette::Systeme));
    let _ = update(&mut state, Message::PaletteRecherche("raccourcis".into()));
    let _ = update(&mut state, Message::PaletteExecuter);
    assert!(state.palette.is_some(), "palette des gestes");
    let _ = update(&mut state, Message::PaletteRecherche("note".into()));
    let _ = update(&mut state, Message::PaletteExecuter);
    assert!(state.palette.is_some(), "palette des touches de Note");

    // L'annonce : Ctrl+E est la touche que Note reçoit, et l'échange
    // porte sur Rendu, qui avait cette touche.
    let _ = update(&mut state, Message::PaletteRecherche("ctrl e".into()));
    let choix = state.palette.as_ref().unwrap().selectionne(&state).unwrap();
    assert_eq!(choix.titre, "Ctrl+E");
    assert!(matches!(
        choix.action,
        ItemAction::Affecter(Geste::Note, "Ctrl+E")
    ));

    let avant = state.raccourcis.clone();
    let _ = update(&mut state, Message::PaletteExecuter);
    assert_eq!(state.raccourcis.touche(Geste::Note), "Ctrl+E");
    assert_eq!(state.raccourcis.touche(Geste::Rendu), "Ctrl+Maj+N");
    assert_ne!(avant.touche(Geste::Note), "Ctrl+E");
    // Un seul échange : les autres gestes ne changent pas de touche.
    for geste in gestes() {
        if geste != Geste::Note && geste != Geste::Rendu {
            assert_eq!(
                state.raccourcis.touche(geste),
                avant.touche(geste),
                "{geste:?} a changé sans être échangé"
            );
        }
    }
    assert!(state.palette.is_none(), "l'échange referme la palette");

    // La palette affiche les touches nouvellement assignées.
    let _ = update(&mut state, Message::PaletteOuvrir(ModePalette::Systeme));
    for (nom, touche) in [
        ("rendu", "Ctrl+Maj+N"),
        ("note de bas de page", "Ctrl+E"),
        ("référence biblique", "Ctrl+Maj+B"),
    ] {
        let _ = update(&mut state, Message::PaletteRecherche(nom.into()));
        assert_eq!(
            state
                .palette
                .as_ref()
                .unwrap()
                .selectionne(&state)
                .unwrap()
                .raccourci,
            Some(touche),
            "{nom}"
        );
    }

    // La palette se referme avant les frappes tests.
    let _ = update(&mut state, Message::PaletteFermer);

    // AltGr, logo et Maj ne déclenchent pas l'insertion.
    for mods in [
        Modifiers::ALT | Modifiers::CTRL,
        Modifiers::LOGO | Modifiers::CTRL,
        Modifiers::SHIFT,
    ] {
        let _ = update(
            &mut state,
            Message::RawKey(Key::Character("e".into()), mods),
        );
        assert!(state.note_dialogue.is_none());
        assert_eq!(state.mode, ModeVue::Edition);
    }
    assert!(state.palette.is_none() && state.editor.editor.is_focused());

    // Ctrl+E ouvre la note, Ctrl+Maj+N bascule le rendu, sans toucher le
    // texte. Les touches restent valides après le changement.
    let _ = update(
        &mut state,
        Message::RawKey(Key::Character("e".into()), Modifiers::CTRL),
    );
    assert!(state.note_dialogue.is_some());
    let _ = update(&mut state, Message::NoteAnnuler);
    for mode in [ModeVue::Rendu, ModeVue::Edition] {
        let _ = update(
            &mut state,
            Message::RawKey(
                Key::Character("n".into()),
                Modifiers::CTRL | Modifiers::SHIFT,
            ),
        );
        assert_eq!(state.mode, mode);
    }
    assert_eq!(state.editor.content(), "Travail");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_clavier_biblique_insere_le_groupe_entier_et_reprend_apres_la_balise() {
    let mut state = etat_isole();
    let _ = update(&mut state, Message::ReferenceBibliqueInserer);
    let _ = update(
        &mut state,
        Message::BiblePanneauDirect("Jn 3.16 ; inconnu".into()),
    );
    let _ = update(&mut state, Message::BiblePanneauInserer);
    assert!(state.plugins.bible.panneau.is_some());
    assert_eq!(state.editor.content(), "");
    let _ = update(
        &mut state,
        Message::BiblePanneauDirect("Jn 3.16 ; Rm 8,28".into()),
    );
    let _ = update(&mut state, Message::BiblePanneauInserer);
    assert!(state.plugins.bible.panneau.is_none());
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::CharacterInput('.')),
    );
    let contenu = state.editor.content();
    let corps = contenu
        .strip_prefix("{{")
        .unwrap()
        .strip_suffix("}}.")
        .expect("reprise après la balise");
    let (refs, _) = crate::langage::references::lire_groupe(corps).unwrap();
    assert_eq!(refs.len(), 2);
    assert_eq!((refs[0].chapitre, refs[0].verset_debut), (3, 16));
    assert_eq!((refs[1].chapitre, refs[1].verset_debut), (8, 28));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_clavier_biblique_inactif_ne_detourne_ni_le_texte_ni_la_palette() {
    use iced::keyboard::{Key, Modifiers};
    let mut state = etat_isole();
    state.reglages.fonctionnalites.references_bibliques = false;
    let _ = update(
        &mut state,
        Message::RawKey(
            Key::Character("b".into()),
            Modifiers::CTRL | Modifiers::SHIFT,
        ),
    );
    assert!(state.plugins.bible.panneau.is_none());
    assert_eq!(state.editor.content(), "");
    let _ = update(
        &mut state,
        Message::PaletteOuvrir(crate::app::palette::ModePalette::Systeme),
    );
    let _ = update(
        &mut state,
        Message::PaletteRecherche("référence biblique".into()),
    );
    assert!(
        !state
            .palette
            .as_ref()
            .unwrap()
            .resultats(&state)
            .iter()
            .any(|item| item.titre.starts_with("Référence biblique"))
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_raccourcis_s_echangent_sans_collision_et_survivent_a_la_reouverture() {
    use crate::app::atelier::{Atelier, Geste};
    let mut state = etat_isole();
    let _ = update(&mut state, Message::AtelierChoisir(Atelier::Recherche));
    let _ = update(&mut state, Message::RaccourciAffecter(Geste::Citer, "F4"));
    drop(state);
    let mut state = etat_isole();
    assert_eq!(state.atelier, Atelier::Recherche);
    assert_eq!(state.raccourcis.touche(Geste::Citer), "F4");
    assert_eq!(
        state.raccourcis.touche(Geste::Bureau(Atelier::Redaction)),
        "Ctrl+Maj+J"
    );
    let _ = update(&mut state, Message::RaccourcisRetablir);
    assert_eq!(state.raccourcis, Default::default());
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_ateliers_changent_les_outils_sans_changer_le_document() {
    use iced::keyboard::{Key, Modifiers, key::Named};
    let mut state = etat_isole();
    let texte = state.editor.content();
    let mode = state.mode;
    let curseur = state.editor.cursor_offset();
    for (touche, panneau) in [
        (Named::F4, false),
        (Named::F5, true),
        (Named::F6, true),
        (Named::F7, true),
        (Named::F8, true),
        (Named::F9, true),
    ] {
        let _ = update(
            &mut state,
            Message::RawKey(Key::Named(touche), Modifiers::empty()),
        );
        assert_eq!(state.layout.sidebar_visible, panneau, "{touche:?}");
        assert_eq!(state.mode, mode);
        assert_eq!(state.editor.content(), texte);
        assert_eq!(state.editor.cursor_offset(), curseur);
    }
    let _ = update(
        &mut state,
        Message::PaletteOuvrir(crate::app::palette::ModePalette::Systeme),
    );
    let _ = update(
        &mut state,
        Message::PaletteRecherche("publication atelier".into()),
    );
    let item = state.palette.as_ref().unwrap().selectionne(&state).unwrap();
    assert_eq!(item.raccourci, Some("F8"));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_insertions_clavier_respectent_les_fenetres() {
    use iced::keyboard::{Key, Modifiers, key::Named};
    let mut state = etat_isole();
    let touche = |key| Message::RawKey(key, Modifiers::CTRL | Modifiers::SHIFT);
    let avant = state.editor.content();
    let _ = update(&mut state, touche(Key::Character("m".into())));
    assert!(state.tableau.is_some());
    let _ = update(&mut state, touche(Key::Named(Named::Space)));
    assert_eq!(state.editor.content(), avant);
    let _ = update(&mut state, Message::TableauAnnuler);
    let _ = update(&mut state, touche(Key::Named(Named::Space)));
    assert!(state.editor.content().contains('\u{a0}'));
    let _ = update(&mut state, touche(Key::Character("j".into())));
    assert!(state.composeur.is_some());
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_polices_du_menu_ne_retardent_pas_la_premiere_frappe() {
    let state = etat_isole();
    assert!(state.police_combo.options().is_empty());
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_grille_au_clavier_revient_a_la_premiere_cellule() {
    let mut state = etat_isole();
    let _ = update(&mut state, Message::TableauOuvrir);
    let _ = update(&mut state, Message::TableauTitre("Épîtres".into()));
    let _ = update(&mut state, Message::TableauColonnes("0".into()));
    let _ = update(&mut state, Message::TableauInserer);
    assert!(
        state.tableau.is_some(),
        "corriger le nombre sans perdre le titre"
    );
    let _ = update(&mut state, Message::TableauColonnes("2".into()));
    let _ = update(&mut state, Message::TableauInserer);
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("Lettre".into())),
    );
    assert!(
        state
            .editor
            .content()
            .contains("{{t \"Épîtres\"}}\n| Lettre"),
        "{}",
        state.editor.content()
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn mesure_demarrage_atelier() {
    let debut = std::time::Instant::now();
    let state = etat_isole_avec_accueil();
    eprintln!(
        "Ouverture de {} projet(s) : {:?}",
        state.projects.len(),
        debut.elapsed()
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_commande_citation_est_proposee_par_la_palette() {
    let mut state = etat_isole();
    state.reglages.fonctionnalites.bibliographie = true;
    let _ = update(
        &mut state,
        Message::PaletteOuvrir(crate::app::palette::ModePalette::Systeme),
    );
    if let Some(palette) = state.palette.as_mut() {
        palette.requete = "citation".to_string();
        palette.selection = 0;
    }
    let items = state
        .palette
        .as_ref()
        .map(|palette| palette.resultats(&state))
        .unwrap_or_default();
    assert!(
        items.iter().any(|item| matches!(
            item.action,
            crate::app::palette::ItemAction::Commande(crate::app::palette::CommandeId::Citation)
        )),
        "la commande « Insérer une citation » est proposée"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_palette_rend_le_curseur_a_l_editeur_apres_insertion() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(",,".into())),
    );

    assert!(state.palette.is_some(), "`,,` ouvre la palette");
    let _ = update(&mut state, Message::PaletteExecuter);

    assert!(state.palette.is_none(), "la palette se referme");
    assert_eq!(state.editor.content(), "{{c red|}}");
    assert!(
        state.editor.editor.is_focused(),
        "le curseur revient dans l'éditeur après l'insertion"
    );
    assert_eq!(
        state.editor.cursor_offset(),
        8,
        "le curseur est dans la balise"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_palette_balises_insere_sur_entree_et_ouvre_l_utilitaire_sur_tab() {
    use crate::app::palette::ModePalette;

    let mut state = etat_isole();
    state.reglages.fonctionnalites.personnes = true;
    state.reglages.fonctionnalites.references_bibliques = true;
    state.reglages.fonctionnalites.graphiques = true;
    state.reglages.fonctionnalites.callouts = true;

    // 1. Entrée sur Personne insère directement `{{p }}` (curseur dedans) sans ouvrir le panneau.
    let _ = update(&mut state, Message::PaletteOuvrir(ModePalette::Balises));
    let _ = update(
        &mut state,
        Message::PaletteRecherche("personne citee".into()),
    );
    let _ = update(&mut state, Message::PaletteExecuter);
    assert_eq!(state.editor.content(), "{{p }}");
    assert_eq!(state.editor.cursor_offset(), 4);
    assert!(state.plugins.personnes.panneau.is_none());
    assert!(state.editor.editor.is_focused());

    // Tab sur Personne ouvre l'utilitaire de création sans écrire dans le texte.
    let _ = update(&mut state, Message::PaletteOuvrir(ModePalette::Balises));
    let _ = update(
        &mut state,
        Message::PaletteRecherche("personne citee".into()),
    );
    let _ = update(&mut state, Message::PaletteConfigurer);
    assert!(state.plugins.personnes.panneau.is_some());
    assert_eq!(state.editor.content(), "{{p }}");
    assert!(!state.editor.editor.is_focused());
    let _ = update(&mut state, Message::PersonnePanneauFermer);

    // 2. Entrée sur Bible insère directement `{{b }}` ; Tab ouvre le panneau biblique.
    let _ = update(&mut state, Message::PaletteOuvrir(ModePalette::Balises));
    let _ = update(
        &mut state,
        Message::PaletteRecherche("reference biblique".into()),
    );
    let _ = update(&mut state, Message::PaletteExecuter);
    assert!(state.editor.content().contains("{{b }}"));
    assert!(state.plugins.bible.panneau.is_none());

    let _ = update(&mut state, Message::PaletteOuvrir(ModePalette::Balises));
    let _ = update(
        &mut state,
        Message::PaletteRecherche("reference biblique".into()),
    );
    let _ = update(&mut state, Message::PaletteConfigurer);
    assert!(state.plugins.bible.panneau.is_some());
    state.plugins.bible.panneau = None;

    // 3. Entrée sur Note insère directement `^[]` ; Tab ouvre le dialogue de note.
    let _ = update(&mut state, Message::PaletteOuvrir(ModePalette::Balises));
    let _ = update(
        &mut state,
        Message::PaletteRecherche("note de bas de page".into()),
    );
    let _ = update(&mut state, Message::PaletteExecuter);
    assert!(state.editor.content().contains("^[]"));
    assert!(state.note_dialogue.is_none());

    let _ = update(&mut state, Message::PaletteOuvrir(ModePalette::Balises));
    let _ = update(
        &mut state,
        Message::PaletteRecherche("note de bas de page".into()),
    );
    let _ = update(&mut state, Message::PaletteConfigurer);
    assert!(state.note_dialogue.is_some());
    let _ = update(&mut state, Message::NoteAnnuler);

    // 4. Entrée sur Tableau insère directement une grille ; Tab ouvre le dialogue Tableau.
    let _ = update(&mut state, Message::PaletteOuvrir(ModePalette::Balises));
    let _ = update(&mut state, Message::PaletteRecherche("tableau".into()));
    let _ = update(&mut state, Message::PaletteExecuter);
    assert!(state.editor.content().contains("{{t}}\n| "));
    assert!(state.tableau.is_none());

    let _ = update(&mut state, Message::PaletteOuvrir(ModePalette::Balises));
    let _ = update(&mut state, Message::PaletteRecherche("tableau".into()));
    let _ = update(&mut state, Message::PaletteConfigurer);
    assert!(state.tableau.is_some());
    let _ = update(&mut state, Message::TableauAnnuler);

    // 5. Entrée sur Graphique insère directement `{{ch ...}}` ; Tab ouvre le dialogue Graphique.
    let _ = update(&mut state, Message::PaletteOuvrir(ModePalette::Balises));
    let _ = update(&mut state, Message::PaletteRecherche("graphique".into()));
    let _ = update(&mut state, Message::PaletteExecuter);
    assert!(state.editor.content().contains("{{ch bar"));
    assert!(state.chart.is_none());

    let _ = update(&mut state, Message::PaletteOuvrir(ModePalette::Balises));
    let _ = update(&mut state, Message::PaletteRecherche("graphique".into()));
    let _ = update(&mut state, Message::PaletteConfigurer);
    assert!(state.chart.is_some());
    let _ = update(&mut state, Message::ChartFermer);

    // 6. Tab sur Bloc placé ouvre BaliseDialogue(Place) ; Entrée insère directement.
    let _ = update(&mut state, Message::PaletteOuvrir(ModePalette::Balises));
    let _ = update(&mut state, Message::PaletteRecherche("bloc place".into()));
    let _ = update(&mut state, Message::PaletteConfigurer);
    assert_eq!(
        state.balise_dialogue.as_ref().map(|d| d.tag),
        Some(crate::app::palette::TagId::Place)
    );
    let _ = update(&mut state, Message::BaliseAnnuler);

    // 7. Depuis la palette de commandes (Ctrl+K / Systeme), même comportement !
    let _ = update(&mut state, Message::PaletteOuvrir(ModePalette::Systeme));
    let _ = update(&mut state, Message::PaletteRecherche("couleur".into()));
    let _ = update(&mut state, Message::PaletteConfigurer);
    assert_eq!(
        state.balise_dialogue.as_ref().map(|d| d.tag),
        Some(crate::app::palette::TagId::Couleur)
    );
    let _ = update(&mut state, Message::BaliseAnnuler);
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_declencheur_est_retire_du_document_a_l_ouverture() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("Texte /fig".into())),
    );

    let palette = state
        .palette
        .as_ref()
        .expect("le déclencheur ouvre la palette");
    assert_eq!(palette.requete, "fig");
    assert_eq!(palette.remplacement, Some((6, 9)));
    assert_eq!(state.editor.content(), "Texte fig", "le `/` a disparu");

    let _ = update(&mut state, Message::PaletteFermer);
    assert_eq!(
        state.editor.content(),
        "Texte /fig",
        "annuler la palette restitue le `/` pour ne pas tronquer la prose"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_declencheur_de_balise_est_retire_du_document_a_l_ouverture() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("Texte,,".into())),
    );

    let palette = state.palette.as_ref().expect("`,,` ouvre la palette");
    assert!(palette.requete.is_empty());
    assert_eq!(palette.remplacement, Some((5, 5)));
    assert_eq!(state.editor.content(), "Texte");

    let _ = update(&mut state, Message::PaletteFermer);
    assert_eq!(state.editor.content(), "Texte");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_double_crochet_ouvre_les_liens_et_insere_l_ancre() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "# Introduction\n\n[[".to_string(),
        )),
    );

    assert!(
        state
            .palette
            .as_ref()
            .is_some_and(|palette| palette.mode == crate::app::palette::ModePalette::Liens),
        "`[[` ouvre les liens internes"
    );
    let items = state
        .palette
        .as_ref()
        .map(|palette| palette.resultats(&state))
        .unwrap_or_default();
    assert!(
        items.iter().any(|item| matches!(
            item.action,
            crate::app::palette::ItemAction::LienInterne { .. }
        )),
        "le titre est proposé : {items:?}"
    );

    let _ = update(&mut state, Message::PaletteExecuter);
    assert!(
        state.editor.content().contains("[[titre-introduction|]]"),
        "l'ancre du titre est insérée : {}",
        state.editor.content()
    );
    assert!(state.editor.editor.is_focused(), "le clavier revient");
    assert!(
        state.editor.cursor_offset() == state.editor.content().len() - 2,
        "le curseur attend le texte du lien"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_arrobase_tape_ouvre_le_composeur() {
    let mut state = etat_isole();
    state.reglages.fonctionnalites.bibliographie = true;
    state.editor.editor.request_focus();
    let _ = state
        .editor
        .update(iced_code_editor::Message::CanvasFocusGained);
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::CharacterInput('@')),
    );

    assert!(
        state.composeur.is_some(),
        "le `@` tapé ouvre le composeur de citation"
    );
    assert_eq!(state.editor.content(), "@", "le texte tapé est intact");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_geste_explicite_ouvre_le_composeur_sans_manger_le_texte() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("Avant ".into())),
    );
    // Le bouton citation n'existe que si l'add-on bibliographie est actif ;
    // l'épreuve l'active pour reproduire le geste réel de la barre.
    state.reglages.fonctionnalites.bibliographie = true;

    let _ = update(&mut state, Message::CitationOuvrir);

    assert!(
        state.composeur.is_some(),
        "le bouton de citation ouvre le composeur"
    );
    assert_eq!(
        state.editor.content(),
        "Avant ",
        "le document n'est pas touché avant la validation"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_confirmation_non_destructrice_ne_laisse_pas_le_drapeau_arme() {
    let mut state = etat_isole();
    state.confirmation = Some(crate::app::state::Confirmation {
        question: "Question de test ?".to_string(),
        action: Message::Rien,
    });

    let _ = update(&mut state, Message::ConfirmationConfirmer);

    assert!(
        state.confirmation.is_none(),
        "la confirmation est consommée"
    );
    assert!(
        !state.geste_confirme,
        "le drapeau à usage unique retombe après le rejeu"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_projet_cree_porte_les_addons_choisis() {
    let mut state = etat_isole();

    let _ = update(&mut state, Message::ProjetCreer);
    let _ = update(&mut state, Message::ProjetNom("sans-bible".to_string()));
    let _ = update(
        &mut state,
        Message::ProjetFonctionnalite(
            crate::base::valeurs::CLE_REFERENCES_BIBLIQUES.to_string(),
            false,
        ),
    );
    let _ = update(&mut state, Message::ProjetValider);

    let reglages = crate::mise_en_page::charger(&state.project.dir);
    assert!(
        !reglages.fonctionnalites.references_bibliques,
        "le choix fait à la création survit dans les normes du projet"
    );
    assert!(
        reglages.fonctionnalites.glossaire,
        "les autres add-ons restent à leur valeur par défaut"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn l_index_des_citations_reprend_les_references_du_document() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "{{Jn 3:16}}\n\n{{Jn 3:16 ; Gn 1:1}}".to_string(),
        )),
    );

    let _ = update(&mut state, Message::BibleIndexInserer);

    let contenu = state.editor.content();
    assert!(
        contenu.contains("{{idx}}"),
        "l index est un bloc recalculé au rendu : {contenu}"
    );

    let document = crate::langage::parse::parse(&contenu);
    let typst = crate::langage::generer::generer(&document);
    assert!(
        typst.contains("= Index des citations"),
        "l index a son titre : contenu={contenu:?}\ntypst={typst}"
    );
    assert!(
        typst.contains("- Jn 3.16 (2 citations)"),
        "le verset cité deux fois est compté : {typst}"
    );
    assert!(
        typst.contains("- Gn 1.1"),
        "la seconde référence est reprise : {typst}"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn l_apercu_du_verset_s_affiche_apres_un_repos_sans_ctrl() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "{{Jn 3:16, 17}}".to_string(),
        )),
    );

    let contenu = state.editor.content();
    let offset = contenu.find("17").expect("le second verset est là");
    let point = iced::Point::new(20.0, 20.0);

    // Sans Ctrl, le survol n'ouvre aucune bulle de prévisualisation.
    state.controle_tenu = false;
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::MouseHover(point, offset)),
    );
    assert!(
        state.plugins.bible.survol.is_none() && state.plugins.bible.survol_candidat.is_none(),
        "sans Ctrl, la prévisualisation ne se déclenche pas"
    );

    // Avec Ctrl maintenu, le survol retient la référence puis ouvre la bulle.
    state.controle_tenu = true;
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::MouseHover(point, offset)),
    );
    assert!(
        state.plugins.bible.survol.is_none(),
        "une bulle instantanée clignoterait au passage de la souris"
    );
    assert!(
        state.plugins.bible.survol_candidat.is_some(),
        "le survol est retenu pour devenir une bulle"
    );

    // Après le repos, la bulle dit le verset exactement sous la souris.
    std::thread::sleep(std::time::Duration::from_millis(500));
    let _ = update(&mut state, Message::RenderTick);
    let (_, reference) = state
        .plugins
        .bible
        .survol
        .as_ref()
        .expect("le repos avec Ctrl ouvre l'aperçu");
    assert_eq!(
        reference,
        &crate::plugins::bible::Reference::verset("John", 3, 17),
        "c est le verset sous la souris, pas le premier de la liste"
    );
    // Vérifier aussi la troncature à 5 versets maximum.
    let long = crate::plugins::bible::domaine::extrait_limite(
        &[crate::plugins::bible::Reference::chapitres("John", 3, 3)],
        state.plugins.bible.traduction,
        Some(5),
    );
    assert!(
        long.contains("(1)") && long.contains("(5)") && !long.contains("(6)") && long.contains('…'),
        "l'aperçu doit être borné aux 5 premiers versets : {long}"
    );
    // Relâcher Ctrl referme aussitôt la prévisualisation.
    let _ = update(
        &mut state,
        Message::ModificateursTenus {
            controle: false,
            maj: false,
        },
    );
    assert!(
        state.plugins.bible.survol.is_none() && state.plugins.bible.survol_candidat.is_none(),
        "relâcher Ctrl referme la bulle"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_parametres_des_plugins_sont_un_panneau_distinct_des_normes() {
    let mut state = etat_isole();

    let _ = update(&mut state, Message::PluginsOuvrir);
    let panneau = state.mise_en_page.as_ref().expect("le panneau est ouvert");
    assert!(panneau.plugins, "c est le panneau des plugins");
    assert_eq!(
        panneau.panneau_plugins, 0,
        "il s ouvre sur la bibliographie"
    );

    let _ = update(&mut state, Message::MiseEnPageOuvrir);
    let panneau = state.mise_en_page.as_ref().expect("le panneau est ouvert");
    assert!(!panneau.plugins, "les normes ne sont pas les plugins");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn basculer_normes_et_plugins_garde_la_copie_de_travail() {
    let mut state = etat_isole();

    let _ = update(&mut state, Message::MiseEnPageOuvrir);
    let _ = update(&mut state, Message::MiseEnPagePanneau(11));
    let _ = update(
        &mut state,
        Message::MiseEnPageChamp(
            crate::mise_en_page::modele::Champ::BibliqueTri,
            "canonique".to_string(),
        ),
    );

    let _ = update(&mut state, Message::ReglagesBasculerPlugins(true));
    let dialogue = state
        .mise_en_page
        .as_ref()
        .expect("le panneau reste ouvert");
    assert!(dialogue.plugins, "le panneau des plugins est montré");
    assert!(
        dialogue.modifie,
        "la modification n'est pas perdue en basculant"
    );
    // « Fichiers » est le dernier onglet du rail depuis que les notes ont le
    // leur : l'onglet demandé est retenu tel quel.
    assert_eq!(dialogue.panneau, 11, "l'onglet des normes est retenu");
    assert_eq!(
        dialogue.panneau_plugins, 0,
        "les plugins s'ouvrent sur leur premier onglet"
    );
    assert_eq!(
        dialogue.reglages.parametres_plugins.biblique.tri, "canonique",
        "la copie de travail survit à la bascule"
    );

    let _ = update(&mut state, Message::MiseEnPagePanneauPlugins(3));
    let _ = update(&mut state, Message::ReglagesBasculerPlugins(false));
    let dialogue = state
        .mise_en_page
        .as_ref()
        .expect("le panneau reste ouvert");
    assert!(!dialogue.plugins, "le panneau des normes est revenu");
    assert_eq!(dialogue.panneau, 11, "le dernier onglet des normes revient");
    assert_eq!(
        dialogue.reglages.parametres_plugins.biblique.tri, "canonique",
        "revenir aux normes ne recharge pas le fichier"
    );

    let _ = update(&mut state, Message::ReglagesBasculerPlugins(true));
    let dialogue = state
        .mise_en_page
        .as_ref()
        .expect("le panneau reste ouvert");
    assert_eq!(
        dialogue.panneau_plugins, 3,
        "le dernier onglet des plugins revient aussi"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn ecraser_une_norme_depuis_les_plugins_met_la_bibliotheque_a_jour() {
    let mut state = etat_isole();
    let nom = "Norme des plugins à écraser";
    let mut norme = crate::mise_en_page::modele::MiseEnPage::default();
    norme.parametres_plugins.biblique.tri = "apparition".to_string();
    crate::project::enregistrer_norme(nom, &norme).expect("norme dans la bibliothèque");
    let _ = update(
        &mut state,
        Message::NormesAppliquerAuDocument(nom.to_string()),
    );

    let _ = update(&mut state, Message::PluginsOuvrir);
    let dialogue = state.mise_en_page.as_ref().expect("panneau ouvert");
    assert_eq!(dialogue.norme_originale, nom);
    assert!(!dialogue.modifie);

    let _ = update(
        &mut state,
        Message::MiseEnPageChamp(
            crate::mise_en_page::modele::Champ::BibliqueTri,
            "canonique".to_string(),
        ),
    );
    let dialogue = state.mise_en_page.as_ref().expect("panneau ouvert");
    assert!(dialogue.modifie, "le réglage de plugin marque la norme");

    // Le pied des plugins propose ce geste ; le message est le même que
    // celui du panneau des normes, demande confirmation, puis écrit la bibliothèque.
    let _ = update(&mut state, Message::NormesEcraser);
    assert!(
        state.confirmation.is_some(),
        "écraser une norme depuis les plugins demande confirmation"
    );
    let _ = update(&mut state, Message::ConfirmationConfirmer);
    let relue = crate::project::norme(nom).expect("la norme existe toujours");
    assert_eq!(
        relue.parametres_plugins.biblique.tri, "canonique",
        "le paramètre de plugin modifié est dans la norme écrasée"
    );
    assert!(
        !state.mise_en_page.as_ref().expect("panneau ouvert").modifie,
        "écraser retire la marque de modification"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn tab_circule_dans_les_cellules_du_tableau() {
    let mut state = etat_isole();
    let source = "{{t \"Taux\"}}\n| A | B |\n| --- | --- |\n| x | y |\n";
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(source.to_string())),
    );

    let a = state.editor.content().find("A").expect("la cellule A");
    let _ = state.editor.set_cursor_offset(a);
    let _ = crate::app::saisie::update(&mut state, Message::Editor(iced_code_editor::Message::Tab));

    assert_eq!(
        state.editor.cursor_offset(),
        state.editor.content().find("B").expect("la cellule B"),
        "Tab passe à la cellule suivante sans quitter l'éditeur"
    );
    assert!(
        state.editor.content().contains("| A    | B    |"),
        "le tableau est aligné pendant la navigation : {}",
        state.editor.content()
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn tab_et_maj_tab_changent_le_niveau_dune_liste_dans_lediteur() {
    let mut state = etat_isole();
    let source = "1. premier\n2. second\n";
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(source.to_string())),
    );

    let offset = state
        .editor
        .content()
        .find("2. second")
        .expect("la seconde ligne")
        + 3;
    let _ = state.editor.set_cursor_offset(offset);

    // L'éditeur capte Tab ; l'application doit néanmoins prendre le geste
    // pour la liste, et non insérer des espaces.
    let _ = update(&mut state, Message::Editor(iced_code_editor::Message::Tab));
    assert_eq!(
        state.editor.content(),
        "1. premier\n  2. second\n",
        "Tab donne un niveau à la ligne numérotée"
    );
    assert_eq!(
        state.editor.cursor_offset(),
        offset + 2,
        "le curseur suit le décalage de sa ligne"
    );

    // Maj+Tab est le message `FocusNavigationShiftTab` de l'éditeur : même
    // porte, sens inverse.
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::FocusNavigationShiftTab),
    );
    assert_eq!(
        state.editor.content(),
        source,
        "Maj+Tab rend son niveau initial"
    );
    assert_eq!(
        state.editor.cursor_offset(),
        offset,
        "le curseur revient à sa place"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn ctrl_entree_ajoute_une_ligne_et_ctrl_tab_une_colonne() {
    let mut state = etat_isole();
    let table = "| A | B |\n| --- | --- |\n| x | y |\n";
    let _ = state.editor.remplacer_contenu(table);
    let x = state.editor.content().find('x').unwrap();
    let _ = state.editor.set_cursor_offset(x);
    state.controle_tenu = true;
    let _ = crate::app::saisie::update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Enter),
    );
    state.controle_tenu = false;
    assert!(
        state
            .editor
            .content()
            .contains("| x    | y    |\n|      |      |\n"),
        "Ctrl+Entrée ajoute une ligne sous x : {}",
        state.editor.content()
    );

    let _ = state.editor.remplacer_contenu(table);
    let a = state.editor.content().find('A').unwrap();
    let _ = state.editor.set_cursor_offset(a);
    assert!(state.editor.is_intermediate(), "l'éditeur est un .tw");
    let commande = crate::app::commande_tableau(
        &state,
        &iced::keyboard::Key::Named(iced::keyboard::key::Named::Tab),
        iced::keyboard::Modifiers::CTRL,
    )
    .expect("Ctrl+Tab insère une colonne");
    assert!(matches!(commande, Message::TableauInsererColonne));
    let _ = crate::app::routeur::tableaux::traiter(&mut state, commande);
    assert!(
        state.editor.content().contains("| A    |      | B    |"),
        "Ctrl+Tab ajoute une colonne à droite : {}",
        state.editor.content()
    );

    // Le widget envoie `ArrowKey` pour Ctrl+Maj+flèches ; l'application doit
    // intercepter ce message pour déplacer la rangée au lieu de déplacer le
    // curseur dans la cellule.
    let table = "| A | B |\n| --- | --- |\n| x | y |\n| z | w |\n";
    let _ = state.editor.remplacer_contenu(table);
    let z = state.editor.content().find('z').unwrap();
    let _ = state.editor.set_cursor_offset(z);
    state.controle_tenu = true;
    let _ = crate::app::saisie::update(
        &mut state,
        Message::Editor(iced_code_editor::Message::ArrowKey(
            iced_code_editor::ArrowDirection::Up,
            true,
        )),
    );
    state.controle_tenu = false;
    assert!(
        state
            .editor
            .content()
            .contains("| z    | w    |\n| x    | y    |"),
        "Ctrl+Maj+Haut déplace la rangée z : {}",
        state.editor.content()
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_ouvrant_tape_encadre_la_selection_dans_l_application() {
    let mut state = etat_isole();
    let _ = state.editor.remplacer_contenu("Un mot ici");
    state.editor.editor.selectionner((0, 3), (0, 6));
    let _ = crate::app::saisie::update(
        &mut state,
        Message::Editor(iced_code_editor::Message::CharacterInput('(')),
    );
    assert_eq!(state.editor.content(), "Un (mot) ici");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn ctrl_suppr_enleve_le_mot_et_les_actions_tableau_suppriment_ligne_ou_colonne() {
    let mut state = etat_isole();
    let table = "| A | B |\n| --- | --- |\n| x | y |\n| z | w |\n";
    let _ = state.editor.remplacer_contenu(table);
    let x = state.editor.content().find('x').unwrap();
    let _ = state.editor.set_cursor_offset(x);
    state.controle_tenu = true;
    let _ = crate::app::saisie::update(
        &mut state,
        Message::Editor(iced_code_editor::Message::DeleteWord),
    );
    state.controle_tenu = false;
    assert!(
        state.editor.content().contains("| z | w |"),
        "Ctrl+Suppr n'efface que le mot sans supprimer la rangée : {}",
        state.editor.content()
    );
    assert!(
        state.editor.content().contains("|  | y |"),
        "le mot sous le curseur a bien été supprimé : {}",
        state.editor.content()
    );

    let _ = crate::app::routeur::tableaux::traiter(&mut state, Message::TableauSupprimerLigne);
    assert!(
        !state.editor.content().contains("| y"),
        "l'action explicite supprime la ligne courante : {}",
        state.editor.content()
    );

    let _ = state.editor.remplacer_contenu(table);
    let b = state.editor.content().find('B').unwrap();
    let _ = state.editor.set_cursor_offset(b);
    let _ = crate::app::routeur::tableaux::traiter(&mut state, Message::TableauSupprimerColonne);
    assert!(
        state
            .editor
            .content()
            .contains("| A    |\n| :--- |\n| x    |\n| z    |"),
        "l'action explicite supprime la colonne B : {}",
        state.editor.content()
    );
    assert!(
        !state.editor.content().contains("| B"),
        "la colonne B a disparu"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_reference_biblique_ouverte_se_remplace_au_lieu_de_s_ajouter() {
    let mut state = etat_isole();
    let source = "Avant {{b Gen 1:1}} après";
    let _ = state.editor.remplacer_contenu(source);
    let offset = source.find("Gen").unwrap();
    let (debut, fin, references) = crate::plugins::bible::reference_au(source, offset)
        .expect("la référence est sous le curseur");
    crate::app::routeur::bible::ouvrir_le_panneau_sur(&mut state, debut..fin, references);
    assert_eq!(
        state
            .plugins
            .bible
            .panneau
            .as_ref()
            .and_then(|panneau| panneau.remplacement.clone()),
        Some(debut..fin)
    );

    let _ = crate::app::routeur::bible::traiter(&mut state, Message::BiblePanneauInserer);

    assert_eq!(
        state.editor.content(),
        "Avant {{Gn 1.1}} après",
        "la référence biblique est remplacée, pas dupliquée"
    );
    assert!(state.plugins.bible.panneau.is_none());
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_balise_ouverte_se_remplace_au_lieu_de_s_ajouter() {
    let mut state = etat_isole();
    let source = "Avant {{c red|un mot}} après";
    let _ = state.editor.remplacer_contenu(source);
    let balise = crate::langage::balise::balise_au(source, source.find("mot").unwrap())
        .expect("la balise est sous le curseur");
    let dialogue = crate::app::palette::BaliseDialogue::depuis_balise(&balise)
        .expect("le panneau de la balise");
    state.balise_dialogue = Some(dialogue);

    let _ = crate::app::palette::traiter(&mut state, &Message::BaliseInserer);

    assert_eq!(
        state.editor.content(),
        "Avant {{c red|un mot}} après",
        "la balise n'est pas dupliquée"
    );
    assert!(state.balise_dialogue.is_none());
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn tab_et_entree_naviguent_et_formattent_un_tableau() {
    let mut state = etat_isole();
    let table = "| A | B |\n| --- | --- |\n| x | y |\n\nAprès\n";
    let _ = state.editor.remplacer_contenu(table);
    let a = table.find('A').unwrap();
    let _ = state.editor.set_cursor_offset(a);

    let _ = crate::app::saisie::update(&mut state, Message::Editor(iced_code_editor::Message::Tab));

    assert_eq!(
        state.editor.content(),
        "| A    | B    |\n| :--- | :--- |\n| x    | y    |\n\nAprès\n",
        "Tab aligne le tableau et laisse la suite intacte"
    );
    assert!(
        state.editor.content()[state.editor.cursor_offset()..].starts_with('B'),
        "Tab avance vers la cellule B"
    );

    let _ = state.editor.remplacer_contenu(table);
    let a = table.find('A').unwrap();
    let _ = state.editor.set_cursor_offset(a);
    let _ = crate::app::saisie::update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Enter),
    );

    assert_eq!(
        state.editor.content(),
        "| A    | B    |\n| :--- | :--- |\n| x    | y    |\n\nAprès\n",
        "Entrée aligne le tableau"
    );
    assert!(
        state.editor.content()[state.editor.cursor_offset()..].starts_with('x'),
        "Entrée descend dans la même colonne"
    );

    // Maj+Entrée remonte dans la même colonne.
    let _ = state
        .editor
        .remplacer_contenu("| A | B |\n| --- | --- |\n| x | y |\n");
    let x = state.editor.content().find('x').unwrap();
    let _ = state.editor.set_cursor_offset(x);
    state.maj_tenu = true;
    let _ = crate::app::saisie::update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Enter),
    );
    state.maj_tenu = false;
    assert!(
        state.editor.content()[state.editor.cursor_offset()..].starts_with('A'),
        "Maj+Entrée remonte dans la même colonne"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_etagere_creee_existe_meme_vide_et_se_range() {
    let mut state = etat_isole();
    let projets_avant = state.projects.len();

    let _ = update(&mut state, Message::EtagereBrouillon("cours".to_string()));
    let _ = update(&mut state, Message::EtagereCreer);
    assert!(
        state.etageres_ordre.iter().any(|nom| nom == "cours"),
        "l'étagère vide est dans l'ordre"
    );
    assert_eq!(
        state.projects.len(),
        projets_avant,
        "créer une étagère ne crée pas un projet"
    );

    let _ = update(
        &mut state,
        Message::EtagereBrouillon("articles".to_string()),
    );
    let _ = update(&mut state, Message::EtagereCreer);
    let avant = state.etageres_ordre.clone();
    let _ = update(&mut state, Message::EtagereMonter("articles".to_string()));
    let apres = state.etageres_ordre.clone();
    assert_eq!(
        apres.len(),
        avant.len(),
        "monter une étagère n'en perd aucune"
    );
    assert_ne!(apres, avant, "l'ordre a changé");
    assert_eq!(
        apres.iter().position(|nom| nom == "articles"),
        avant
            .iter()
            .position(|nom| nom == "articles")
            .map(|p| p.saturating_sub(1)),
        "l'étagère a gagné un rang"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn ctrl_clic_selectionne_sans_ouvrir_et_maj_clic_prend_la_plage() {
    let mut state = etat_isole();
    let premier = state.project.dir.clone();
    let second = crate::project::create("autre-document").expect("second projet");
    state.projects = crate::project::list_projects();
    let avant = state.project.dir.clone();

    state.controle_tenu = true;
    let _ = update(&mut state, Message::ProjetCliquer(second.clone()));
    state.controle_tenu = false;
    assert!(
        state.selection_projets.contains(&second),
        "Ctrl+clic sélectionne le document"
    );
    assert_eq!(
        state.project.dir, avant,
        "la sélection n'ouvre pas le document"
    );

    state.maj_tenu = true;
    let _ = update(&mut state, Message::ProjetCliquer(premier.clone()));
    state.maj_tenu = false;
    assert_eq!(
        state.selection_projets.len(),
        2,
        "Maj+clic prend toute la plage"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_normes_se_changent_pour_tous_les_documents_selectionnes() {
    let mut state = etat_isole();
    let premier = state.project.dir.clone();
    let second = crate::project::create("second-document").expect("second projet");
    state.projects = crate::project::list_projects();

    state.selection_projets.insert(premier.clone());
    state.selection_projets.insert(second.clone());
    let _ = update(&mut state, Message::SelectionNormes);
    let lot = state.normes_lot.as_ref().expect("la fenêtre de normes");
    assert_eq!(lot.cibles.len(), 2, "les deux documents sont visés");

    let _ = update(
        &mut state,
        Message::NormesLotChoisir("Classique".to_string()),
    );
    let _ = update(&mut state, Message::NormesLotAppliquer);
    assert!(state.normes_lot.is_none(), "la fenêtre se referme");
    for dir in [&premier, &second] {
        assert!(
            dir.join(crate::mise_en_page::REGLAGES).is_file(),
            "les normes sont écrites dans {}",
            dir.display()
        );
    }
}

/// Le fichier de normes d'un projet porte le paramétrage des plugins : à
/// l'ouverture, la traduction et l'ordre bibliques de la vue suivent.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn ouvrir_un_projet_norme_configure_les_plugins() {
    let mut state = etat_isole();
    let mut norme = crate::mise_en_page::modele::MiseEnPage::default();
    norme.parametres_plugins.biblique.traduction = "darby".to_string();
    norme.parametres_plugins.biblique.tri = "canonique".to_string();
    std::fs::write(
        state.project.dir.join(crate::mise_en_page::REGLAGES),
        norme.ecrire().expect("les normes s'écrivent"),
    )
    .expect("le fichier de normes est posé");

    state.refresh_context();

    assert_eq!(
        state.plugins.bible.traduction,
        crate::plugins::bible::Traduction::Darby,
        "la traduction vient du fichier de normes"
    );
    assert_eq!(
        state.plugins.bible.tri,
        crate::plugins::bible::TriReferences::Canonique,
        "l'ordre vient du fichier de normes"
    );
}

/// Le même contrat par le geste réel d'ouverture d'un projet : les normes du
/// document ouvert configurent l'interface, l'éditeur et les plugins.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn ouvrir_un_projet_par_le_geste_configure_les_plugins() {
    let mut state = etat_isole();
    let second = crate::project::create("projet-norme").expect("second projet");
    let mut norme = crate::mise_en_page::modele::MiseEnPage::default();
    norme.parametres_plugins.biblique.traduction = "darby".to_string();
    norme.parametres_plugins.biblique.tri = "canonique".to_string();
    norme.fonctionnalites.bibliographie = false;
    std::fs::write(
        second.join(crate::mise_en_page::REGLAGES),
        norme.ecrire().expect("les normes s'écrivent"),
    )
    .expect("le fichier de normes est posé");
    state.plugins.bibliographie.edition = Some(
        crate::plugins::bibliographie::EditionReference::nouvelle(true),
    );

    let _ = update(&mut state, Message::OpenProject(second.clone()));

    assert_eq!(state.project.dir, second, "le projet a bien été ouvert");
    assert_eq!(
        state.plugins.bible.traduction,
        crate::plugins::bible::Traduction::Darby,
        "le plugin biblique suit les normes du projet ouvert"
    );
    assert_eq!(
        state.plugins.bible.tri,
        crate::plugins::bible::TriReferences::Canonique
    );
    assert!(
        !state.reglages.fonctionnalites.bibliographie,
        "l'interface lit l'activation du projet ouvert"
    );
    assert!(
        state.plugins.bibliographie.edition.is_none(),
        "une fenêtre du plugin débranché se referme à l'ouverture"
    );
}

/// Le panneau de gestion des fichiers s'ouvre dans la fenêtre des normes et
/// laisse le document intact tant qu'on n'a pas appliqué.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_panneau_des_fichiers_de_normes_souvre_sans_toucher_au_document() {
    let mut state = etat_isole();
    let avant = std::fs::read_to_string(state.project.dir.join(crate::mise_en_page::REGLAGES))
        .unwrap_or_default();

    let _ = update(&mut state, Message::MiseEnPageOuvrir);
    let _ = update(&mut state, Message::MiseEnPagePanneau(11));

    // « Fichiers » est le dernier onglet du rail — les notes ont le leur.
    assert_eq!(
        state.mise_en_page.as_ref().map(|dialogue| dialogue.panneau),
        Some(11),
        "le panneau des fichiers est celui qui est montré"
    );
    let apres = std::fs::read_to_string(state.project.dir.join(crate::mise_en_page::REGLAGES))
        .unwrap_or_default();
    assert_eq!(avant, apres, "ouvrir un panneau n'écrit aucune norme");
}

/// Appliquer une norme depuis la bibliothèque écrit son fichier et configure
/// les plugins dans le même geste.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn appliquer_une_norme_de_la_bibliotheque_configure_les_plugins() {
    let mut state = etat_isole();
    let mut norme = crate::mise_en_page::modele::MiseEnPage::default();
    norme.parametres_plugins.biblique.traduction = "darby".to_string();
    norme.parametres_plugins.biblique.tri = "canonique".to_string();
    crate::project::enregistrer_norme("Norme plugins", &norme).expect("norme dans la bibliothèque");

    let _ = update(
        &mut state,
        Message::NormesAppliquerAuDocument("Norme plugins".to_string()),
    );

    let texte = std::fs::read_to_string(state.project.dir.join(crate::mise_en_page::REGLAGES))
        .expect("le fichier de normes est écrit");
    assert!(
        texte.contains("parametres_plugins"),
        "le paramétrage des plugins voyage avec la norme :\n{texte}"
    );
    assert_eq!(
        state.plugins.bible.traduction,
        crate::plugins::bible::Traduction::Darby
    );
    assert_eq!(
        state.plugins.bible.tri,
        crate::plugins::bible::TriReferences::Canonique
    );
    assert_eq!(
        state.norme_document, "Norme plugins",
        "la barre d'état sait quelle norme le document porte"
    );
}

/// Retirer une norme demande son mot : la bibliothèque ne perd pas une
/// entrée sur un clic malheureux, et un document qui utilisait la norme garde
/// son propre fichier.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn supprimer_une_norme_demande_son_mot() {
    let mut state = etat_isole();
    let _ = update(&mut state, Message::MiseEnPageOuvrir);
    assert!(
        crate::project::norme("Classique").is_some(),
        "la norme livrée est là avant le geste"
    );

    let _ = update(
        &mut state,
        Message::NormesSupprimerDemande("Classique".to_string()),
    );
    assert!(state.confirmation.is_some(), "le geste attend une réponse");
    assert!(
        crate::project::norme("Classique").is_some(),
        "rien n'est retiré avant la réponse"
    );

    let _ = update(&mut state, Message::ConfirmationConfirmer);
    assert!(
        crate::project::norme("Classique").is_none(),
        "la norme part après le mot"
    );
    assert!(state.confirmation.is_none(), "la question est consommée");
}

/// Un fichier importé entre dans la bibliothèque sous un nom distinct, et la
/// fenêtre montre ce fichier comme la norme courante.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_fichier_de_normes_importe_entre_dans_la_bibliotheque() {
    let mut state = etat_isole();
    let _ = update(&mut state, Message::MiseEnPageOuvrir);

    let norme = crate::mise_en_page::modele::MiseEnPage {
        page_de_titre: true,
        parametres_plugins: crate::mise_en_page::modele::ParametresPlugins {
            biblique: crate::mise_en_page::modele::ParametresBiblique {
                traduction: "darby".to_string(),
                tri: "canonique".to_string(),
            },
            callouts: Default::default(),
        },
        ..Default::default()
    };
    let chemin = state.project.dir.join("norme-importee.toml");
    std::fs::write(&chemin, norme.ecrire().expect("norme sérialisée")).expect("fichier source");

    let _ = update(&mut state, Message::NormesFichierImporte(Some(chemin)));

    assert!(
        crate::project::noms_de_normes()
            .iter()
            .any(|nom| nom == "norme-importee"),
        "le fichier importé est une entrée de la bibliothèque"
    );
    let dialogue = state
        .mise_en_page
        .as_ref()
        .expect("la fenêtre reste ouverte");
    assert_eq!(dialogue.norme_originale, "norme-importee");
    assert!(dialogue.reglages.page_de_titre);
    let importee =
        crate::project::norme("norme-importee").expect("la norme est dans la bibliothèque");
    assert_eq!(importee.parametres_plugins.biblique.traduction, "darby");
    assert_eq!(importee.parametres_plugins.biblique.tri, "canonique");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_entree_de_corbeille_se_restaure_a_son_origine() {
    let _state = etat_isole();
    let dossier = std::env::temp_dir().join(format!("tw-corbeille-origine-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dossier);
    std::fs::create_dir_all(&dossier).expect("dossier");
    let fichier = dossier.join("document.tw");
    std::fs::write(&fichier, "LE TEXTE À RETROUVER").expect("fichier");

    let dans_la_corbeille =
        crate::services::stockage::vers_la_corbeille(&fichier).expect("corbeille");
    assert_eq!(
        crate::services::stockage::origine_de(&dans_la_corbeille),
        Some(fichier.clone()),
        "la fiche dit d'où vient l'entrée"
    );
    assert!(
        crate::app::corbeille::ouvrir()
            .expect("lecture")
            .entrees
            .iter()
            .any(|entree| entree.chemin == dans_la_corbeille
                && entree.origine == Some(fichier.clone()))
    );

    // Rien ne s'écrase : l'emplacement occupé fait échouer le retour et
    // laisse l'entrée dans la corbeille.
    std::fs::write(&fichier, "OCCUPÉ").expect("occupation");
    let echec = crate::services::stockage::restaurer_depuis_la_corbeille(&dans_la_corbeille);
    assert!(
        echec.is_err(),
        "un fichier existant doit arrêter la restauration"
    );
    assert_eq!(
        std::fs::read_to_string(&fichier).expect("occupant"),
        "OCCUPÉ"
    );
    assert!(
        dans_la_corbeille.exists(),
        "l'entrée reste dans la corbeille"
    );
    std::fs::remove_file(&fichier).expect("libération");

    let retour = crate::services::stockage::restaurer_depuis_la_corbeille(&dans_la_corbeille)
        .expect("restauration");
    assert_eq!(retour, fichier);
    assert_eq!(
        std::fs::read_to_string(&fichier).expect("fichier restauré"),
        "LE TEXTE À RETROUVER"
    );
    assert!(
        !dans_la_corbeille.exists(),
        "l'entrée a quitté la corbeille"
    );

    let _ = std::fs::remove_dir_all(&dossier);
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn restaurer_une_version_recharge_le_document_ouvert() {
    let mut state = etat_isole();
    creer_un_projet(&mut state, "restauration");

    let cible = state.editor.path.clone().expect("document ouvert");
    assert_eq!(
        std::fs::read_to_string(&cible).expect("document sur disque"),
        state.editor.content()
    );

    let sauvegardes = crate::project::sauvegardes_dir(&state.project.dir);
    std::fs::create_dir_all(&sauvegardes).expect("dossier des sauvegardes");
    std::fs::write(
        sauvegardes.join(format!(
            "{}.100",
            cible.file_name().unwrap().to_string_lossy()
        )),
        "VERSION ANCIENNE\n",
    )
    .expect("copie antérieure");

    let _ = update(&mut state, Message::RestaurationOuvrir);
    assert!(state.restauration.is_some(), "l'écran s'ouvre");

    let _ = update(&mut state, Message::RestaurationRestaurer);
    assert!(state.confirmation.is_some(), "la restauration se demande");
    let _ = update(&mut state, Message::ConfirmationConfirmer);

    assert_eq!(
        state.editor.content(),
        "VERSION ANCIENNE\n",
        "le tampon montre la copie restaurée, pas seulement le disque"
    );
    assert_eq!(
        std::fs::read_to_string(&cible).expect("document restauré"),
        "VERSION ANCIENNE\n"
    );
    assert!(state.restauration.is_none(), "l'écran se referme");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_recherche_du_document_n_ouvre_pas_celle_de_l_editeur() {
    let mut state = etat_isole();
    creer_un_projet(&mut state, "recherche-un-seul-panneau");
    state.editor = crate::editor::EditorState::new_file(
        state.project.document.clone().unwrap(),
        "Un chat et un autre chat.\n".to_string(),
    );

    let _ = update(&mut state, Message::RechercheOuvrir);
    assert!(
        !state.editor.editor.is_search_open(),
        "la boîte de recherche du crate ne double pas la nôtre"
    );
    let _ = update(&mut state, Message::RechercheMotif("chat".to_string()));
    assert_eq!(
        state
            .recherche
            .as_ref()
            .expect("recherche ouverte")
            .occurrences
            .len(),
        2
    );
    assert!(
        state.editor.editor.recherche_surlignee(),
        "les occurrences sont surlignées sans ouvrir la boîte du crate"
    );

    let _ = update(&mut state, Message::RechercheSuivant);
    let attendu = "Un chat et un autre chat.\n"
        .rfind("chat")
        .expect("seconde occurrence")
        + "chat".len();
    assert_eq!(
        state.editor.cursor_offset(),
        attendu,
        "« suivant » amène bien le curseur sur l'occurrence suivante"
    );

    let _ = update(&mut state, Message::RechercheFermer);
    assert!(!state.editor.editor.recherche_surlignee());
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_numeros_de_ligne_se_basculent_et_se_conservent() {
    let mut state = etat_isole();
    creer_un_projet(&mut state, "numeros-de-ligne");

    assert!(!state.numeros_de_ligne, "masqués par défaut en prose");
    assert!(!state.editor.editor.line_numbers_enabled());

    let _ = update(&mut state, Message::NumerosDeLigneBascule);
    assert!(state.numeros_de_ligne);
    assert!(state.editor.editor.line_numbers_enabled());

    let session = crate::project::load_session();
    assert!(
        session.line_numbers,
        "le choix est retenu dans la session, pas seulement à l'écran"
    );

    let _ = update(&mut state, Message::NumerosDeLigneBascule);
    assert!(!state.numeros_de_ligne);
    assert!(!state.editor.editor.line_numbers_enabled());
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_tableau_insere_porte_son_titre() {
    let mut state = etat_isole();
    creer_un_projet(&mut state, "tableau-titre");

    let _ = update(&mut state, Message::TableauOuvrir);
    let _ = update(&mut state, Message::TableauTitre("Taux".to_string()));
    let _ = update(&mut state, Message::TableauRangs("2".to_string()));
    let _ = update(&mut state, Message::TableauColonnes("2".to_string()));
    let _ = update(&mut state, Message::TableauInserer);

    let contenu = state.editor.content();
    assert!(contenu.contains("{{t \"Taux\"}}"), "{contenu}");
    let document = crate::langage::parse(&contenu);
    let Some(crate::langage::schema::Bloc::Canonique(inner)) = document.blocs.first() else {
        panic!("le tableau canonique est attendu : {contenu}");
    };
    assert!(
        matches!(
            inner.as_ref(),
            crate::langage::schema::Bloc::Tableau { titre, .. } if titre == "Taux"
        ),
        "le titre entre dans l'AST : {inner:?}"
    );
}

/// Un rendu tiny-skia, sans initialiser wgpu : les épreuves de géométrie
/// n'ont pas besoin de GPU ni d'un serveur X avec OpenGL.
fn rendu_sans_wgpu() -> iced::Renderer {
    iced::Renderer::Secondary(iced_tiny_skia::Renderer::new(
        iced::Font::default(),
        iced::Pixels(16.0),
    ))
}

fn geometrie_barre(state: &State, rendu: &iced::Renderer) -> Vec<iced::Rectangle> {
    use iced::advanced::{layout::Limits, widget::Tree};
    let mut barre = crate::ui::toolbar::view(state);
    let mut arbre = Tree::new(&barre);
    let contraintes = Limits::new(iced::Size::ZERO, state.window_size);
    let cadre = barre
        .as_widget_mut()
        .layout(&mut arbre, rendu, &contraintes);
    let conteneur = &cadre.children()[0];
    let ligne = &conteneur.children()[0];
    ligne
        .children()
        .iter()
        .map(|noeud| {
            let mut boite = noeud.bounds();
            boite.x += conteneur.bounds().x + ligne.bounds().x;
            boite.y += conteneur.bounds().y + ligne.bounds().y;
            boite
        })
        .collect()
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_barre_reste_sobre_et_reagit_a_la_selection_sans_lire_le_texte() {
    let mut state = etat_isole();
    state.window_size = iced::Size::new(1180.0, 780.0);
    let _ = state
        .editor
        .replace_span(0, state.editor.content().len(), "");
    let _ = state.editor.set_cursor_offset(0);
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("Une phrase".into())),
    );
    let rendu = rendu_sans_wgpu();
    let mesurer = |etat: &State| {
        let rects = geometrie_barre(etat, &rendu);
        let commandes = rects
            .iter()
            .filter(|r| r.width > 1.0 && r.height > 1.0)
            .count();
        eprintln!(
            "{commandes} groupes : {:?}",
            rects
                .iter()
                .map(|r| (r.x.round(), r.width.round(), r.height.round()))
                .collect::<Vec<_>>()
        );
        commandes
    };
    let repos = mesurer(&state);
    let debut = std::time::Instant::now();
    for _ in 0..200 {
        std::hint::black_box(crate::ui::toolbar::view(&state));
    }
    eprintln!("200 constructions de barre : {:?}", debut.elapsed());
    let _ = state.editor.selectionner_plage(0, 3);
    let selection = mesurer(&state);
    assert!(
        repos <= 22,
        "la barre au repos déborde de commandes : {repos}"
    );
    assert_eq!(
        selection, repos,
        "la mise en forme reste accessible même sans sélection"
    );
    assert_eq!(state.editor.editor.selected_text().as_deref(), Some("Une"));
    state.outils_mise_en_page = false;
    let masquee = mesurer(&state);
    assert!(
        masquee < repos,
        "le choix de masquer la mise en forme retire son menu"
    );
    let _ = state.editor.set_cursor_offset(0);
    assert_eq!(
        mesurer(&state),
        masquee,
        "le choix de masquer la mise en forme prime"
    );

    let _ = state.editor.selectionner_plage(0, 3);
    state.outils_mise_en_page = true;
    assert_eq!(
        mesurer(&state),
        selection,
        "réactiver la mise en forme restaure le menu"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_barre_ouvre_les_formats_sans_perdre_la_selection() {
    use crate::app::palette::ModePalette;
    let mut state = etat_isole();
    let _ = state
        .editor
        .replace_span(0, state.editor.content().len(), "");
    let _ = state.editor.set_cursor_offset(0);
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("Un mot choisi".into())),
    );
    let _ = state.editor.selectionner_plage(3, 6);
    let _ = update(&mut state, Message::PaletteOuvrir(ModePalette::Systeme));
    let rechercher = |state: &mut State, requete: &str| {
        let _ = update(state, Message::PaletteRecherche(requete.to_string()));
        state
            .palette
            .as_ref()
            .expect("la palette reste ouverte")
            .resultats(state)
    };

    for (requete, titre) in [
        ("gras", "Gras"),
        ("titre 6", "Titre de niveau 6"),
        ("liste numerotee", "Liste numérotée"),
        ("citation bloc", "Citation de bloc"),
        ("couleur", "Choisir une couleur…"),
    ] {
        let items = rechercher(&mut state, requete);
        assert!(
            items.iter().any(|item| item.titre == titre),
            "{requete} n'a pas renvoyé {titre}"
        );
    }

    let _ = update(&mut state, Message::PaletteRecherche("italique".into()));
    let choix = state.palette.as_ref().unwrap().selectionne(&state).unwrap();
    assert_eq!(choix.titre, "Italique");
    let _ = update(&mut state, Message::PaletteFermer);
    assert_eq!(state.editor.content(), "Un mot choisi");
    assert_eq!(state.editor.editor.selected_text().as_deref(), Some("mot"));
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_barre_tient_dans_la_fenetre_de_chaque_atelier() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "Une phrase\nUne autre".into(),
        )),
    );
    let rendu = rendu_sans_wgpu();
    for largeur in [820., 960., 1180., 1440.] {
        state.window_size = iced::Size::new(largeur, 540.);
        for atelier in crate::app::atelier::Atelier::TOUS {
            state.atelier = atelier;
            for mode in [ModeVue::Edition, ModeVue::Rendu, ModeVue::Typst] {
                state.mode = mode;
                for fin in [0, 3, 15] {
                    let _ = state.editor.selectionner_plage(0, fin);
                    let rects = geometrie_barre(&state, &rendu);
                    for r in &rects {
                        assert!(
                            r.x >= 0.
                                && r.x + r.width <= largeur
                                && r.y >= 0.
                                && r.y + r.height <= crate::ui::toolbar::BAR_HEIGHT,
                            "{atelier:?} {mode:?} {largeur} : {r:?}"
                        );
                    }
                    assert!(
                        rects.last().unwrap().width >= 28.,
                        "dernière commande comprimée {atelier:?} {mode:?} {largeur}"
                    );
                }
            }
        }
    }
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_page_parametres_regle_les_outils_de_la_barre() {
    let mut state = etat_isole();
    creer_un_projet(&mut state, "parametres-barre");

    let _ = update(&mut state, Message::ParametresOuvrir);
    assert!(state.parametres_vue, "la page s'ouvre");
    assert!(!state.projets_vue, "elle remplace la bibliothèque");

    let _ = update(
        &mut state,
        Message::ParametresPanneau(crate::app::state::ParametresPanneau::Apparence),
    );
    assert_eq!(
        state.parametres_panneau,
        crate::app::state::ParametresPanneau::Apparence
    );

    let _ = update(&mut state, Message::ParametresBasculeOutilsMiseEnPage);
    let _ = update(&mut state, Message::ParametresBasculeOutilsInsertion);
    assert!(!state.outils_mise_en_page);
    assert!(!state.outils_insertion);

    let session = crate::project::load_session();
    assert!(!session.outils_mise_en_page, "le masquage est retenu");
    assert!(!session.outils_insertion, "le menu fermé est retenu");

    let _ = update(&mut state, Message::ParametresFermer);
    assert!(!state.parametres_vue, "la page se referme");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn l_ancre_d_edition_revient_au_pixel_pres() {
    let mut state = etat_isole();
    creer_un_projet(&mut state, "ancre-edition");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "Une ligne de texte.\nDeuxième ligne.\n".repeat(80),
        )),
    );

    let _ = state.editor.editor.defiler_vers_offset(240.0);
    state.editor.memoriser_defilement();
    let _ = state.editor.editor.defiler_vers_offset(0.0);

    let _ = state.editor.restaurer_defilement();

    assert!(
        (state.editor.editor.viewport_scroll() - 240.0).abs() < 0.5,
        "la vue d'édition retrouve son décalage, pas le début du document"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn changer_de_mode_ferme_la_recherche_de_l_autre_mode() {
    let mut state = etat_isole();
    creer_un_projet(&mut state, "recherche-et-mode");

    let _ = update(&mut state, Message::RechercheOuvrir);
    assert!(state.recherche.is_some());
    let _ = update(&mut state, Message::ModeBasculer);
    assert!(
        state.recherche.is_none(),
        "en rendu, seule la recherche du PDF reste ouverte"
    );
    assert!(!state.editor.editor.recherche_surlignee());
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn l_aller_retour_de_mode_restaure_le_defilement_d_edition() {
    let mut state = etat_isole();
    creer_un_projet(&mut state, "ancre-aller-retour");
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "Une ligne de texte.\nDeuxième ligne.\n".repeat(80),
        )),
    );

    let _ = state.editor.editor.defiler_vers_offset(240.0);
    let _ = update(&mut state, Message::ModeBasculer);
    assert_eq!(state.mode, crate::app::state::ModeVue::Rendu);

    let _ = update(&mut state, Message::ModeBasculer);
    assert_eq!(state.mode, crate::app::state::ModeVue::Edition);
    assert!(
        state.editor.reprise_en_attente(),
        "le retour en édition demande une reprise au premier affichage"
    );

    let tache = update(
        &mut state,
        Message::EditeurViewport(iced::Size::new(420.0, 180.0)),
    );

    assert!(
        (state.editor.editor.viewport_scroll() - 240.0).abs() < 0.5,
        "le retour en édition ne repart pas du début du document : {}",
        state.editor.editor.viewport_scroll()
    );
    assert!(
        tache.units() > 0,
        "le scrollable reconstruit reçoit l'ordre de défiler"
    );
}

/// Une commande de plugin est un vrai geste : elle est écrite dans les normes,
/// pas seulement affichée dans l'état courant.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn une_commande_active_ou_desactive_un_plugin() {
    let mut state = etat_isole();
    creer_un_projet(&mut state, "commande-plugin");

    assert!(state.reglages.fonctionnalites.bibliographie);
    let _ = update(
        &mut state,
        Message::BasculerFonctionnalite("bibliographie".to_string()),
    );
    assert!(!state.reglages.fonctionnalites.bibliographie);

    let normes = crate::mise_en_page::charger(&state.project.dir);
    assert!(
        !normes.fonctionnalites.bibliographie,
        "la bascule du plugin est écrite dans les normes du projet"
    );

    let _ = update(
        &mut state,
        Message::BasculerFonctionnalite("bibliographie".to_string()),
    );
    assert!(state.reglages.fonctionnalites.bibliographie);
}

/// La dernière couleur est une commande de texte, et elle applique bien la
/// couleur mémorisée à la sélection.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_derniere_couleur_est_une_commande_de_texte() {
    let mut state = etat_isole();
    creer_un_projet(&mut state, "commande-couleur");
    state.editor = crate::editor::EditorState::new_file(
        state.project.dir.join("document.tw"),
        "mot".to_string(),
    );
    state.derniere_couleur = Some("orange".to_string());

    let _ = state.editor.update(iced_code_editor::Message::SelectAll);
    let _ = update(&mut state, Message::FormatDerniereCouleur);

    assert_eq!(state.editor.content(), "{{c orange|mot}}");
}

/// La palette exposed les thèmes et les normes comme de vraies commandes,
/// pas seulement les commandes statiques du catalogue.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_palette_liste_les_themes_et_les_normes() {
    let mut state = etat_isole();
    creer_un_projet(&mut state, "palette-listes");

    let _ = update(
        &mut state,
        Message::PaletteOuvrir(crate::app::palette::ModePalette::Systeme),
    );
    let palette = state
        .palette
        .as_ref()
        .expect("la palette est ouverte")
        .clone();

    let mut themes = palette.clone();
    themes.requete = "theme".to_string();
    assert!(
        themes
            .resultats(&state)
            .iter()
            .any(|item| item.titre.starts_with("Thème ·")),
        "un thème est une commande"
    );

    let mut normes = palette;
    normes.requete = "norme".to_string();
    assert!(
        normes
            .resultats(&state)
            .iter()
            .any(|item| item.titre.starts_with("Norme ·")),
        "une norme de la bibliothèque est une commande"
    );
}

/// Le plugin des personnes : créer une entrée, l'écrire, l'insérer et
/// demander l'index. Le registre est un fichier du projet, jamais un état
/// seulement en mémoire.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_registre_de_personnes_s_ecrit_et_s_insere() {
    let mut state = etat_isole();

    let _ = update(&mut state, Message::PersonnesCreer);
    assert!(
        state.plugins.personnes.edition.is_some(),
        "la fiche de création s'ouvre"
    );

    for (champ, valeur) in [
        ("cle", "augustin"),
        ("nom", "Augustin d'Hippone"),
        ("tri", "Augustin"),
        ("dates", "354-430"),
        ("qualite", "évêque d'Hippone"),
    ] {
        let _ = update(
            &mut state,
            Message::EditionPersonneChamp(champ.to_string(), valeur.to_string()),
        );
    }

    let _ = update(&mut state, Message::EditionPersonneEnregistrer);

    assert!(
        state.plugins.personnes.edition.is_none(),
        "la fiche se referme après l'enregistrement"
    );
    let registre = crate::project::personnes::Personnes::charger(&state.project.dir);
    assert_eq!(registre.entrees.len(), 1);
    assert_eq!(registre.entrees[0].nom, "Augustin d'Hippone");
    assert_eq!(registre.entrees[0].dates.as_deref(), Some("354-430"));

    let _ = update(
        &mut state,
        Message::PersonnesInserer("augustin".to_string()),
    );
    assert!(
        state.editor.content().contains("{{p augustin}}"),
        "la balise est posée au curseur : {:?}",
        state.editor.content()
    );

    let _ = update(&mut state, Message::PersonnesIndexInserer);
    assert!(
        state.editor.content().contains("{{ip}}"),
        "l'index est posé au curseur : {:?}",
        state.editor.content()
    );
}

/// L'élan du défilement de l'aperçu naît du geste, et de lui seul.
///
/// Le pavé tactile livre son défilement par rafales : deux déplacements
/// rapprochés doivent laisser une vitesse derrière eux, tandis qu'une pause,
/// un saut ou un déplacement demandé par l'application n'en laissent aucune.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn l_elan_de_l_apercu_nait_du_geste() {
    let mut state = etat_isole();
    let debut = std::time::Instant::now();

    crate::app::rendu::amorcer_l_elan(&mut state, 480.0, debut);
    assert!(
        state.render.glisse.is_none(),
        "un premier mouvement ne dit pas encore la vitesse"
    );

    crate::app::rendu::amorcer_l_elan(
        &mut state,
        500.0,
        debut + std::time::Duration::from_millis(16),
    );
    let glisse = state
        .render
        .glisse
        .expect("l'élan est amorcé par la rafale");
    assert!(
        (glisse.vitesse - 1250.0).abs() < 1.0,
        "20 px en 16 ms font 1250 px/s : {}",
        glisse.vitesse
    );

    // Notre propre déplacement (la glisse en cours) ne se relance pas.
    let avant = state.render.glisse.unwrap();
    crate::app::rendu::amorcer_l_elan(
        &mut state,
        520.0,
        debut + std::time::Duration::from_millis(32),
    );
    assert_eq!(
        state.render.glisse.map(|glisse| glisse.vitesse),
        Some(avant.vitesse),
        "un pas de la glisse ne change pas la vitesse"
    );

    // Une pause de plus d'un dixième de seconde : plus de geste, plus d'élan.
    crate::app::rendu::amorcer_l_elan(
        &mut state,
        560.0,
        debut + std::time::Duration::from_millis(400),
    );
    assert!(
        state.render.glisse.is_none(),
        "après une pause, un mouvement isolé n'est pas un geste"
    );

    // Un saut de page ne laisse pas d'élan non plus : le pas dépasse ce
    // qu'un geste peut parcourir entre deux événements.
    state.render.glisse = None;
    state.render.dernier_defilement = None;
    crate::app::rendu::amorcer_l_elan(
        &mut state,
        700.0,
        debut + std::time::Duration::from_millis(416),
    );
    crate::app::rendu::amorcer_l_elan(
        &mut state,
        1800.0,
        debut + std::time::Duration::from_millis(432),
    );
    assert!(
        state.render.glisse.is_none(),
        "700 px d'un coup, ce n'est pas un geste"
    );
}

/// Un aller-retour par le rendu rend l'édition **exactement** où elle était.
///
/// La position est celle du défilement, au pixel près — pas un titre déduit
/// de la page lue, qui ne désignerait qu'une ligne. C'est la valeur retenue
/// en quittant l'édition qui est reprise : elle seule sait où l'œil en était.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn l_aller_retour_par_le_rendu_rend_l_edition_a_son_defilement() {
    let mut state = etat_isole();
    state.editor = crate::editor::EditorState::new_file(
        std::path::PathBuf::from("chapitre.tw"),
        "Une ligne de texte.\nDeuxième ligne.\n".repeat(200),
    );
    state.editor.editor.set_viewport_size(420.0, 180.0);

    let _ = state.editor.editor.defiler_vers_offset(240.0);

    // Édition → rendu → édition, par le vrai geste de basculement.
    let _ = update(&mut state, Message::ModeBasculer);
    assert_eq!(state.mode, crate::app::state::ModeVue::Rendu);
    let _ = update(&mut state, Message::ModeBasculer);
    assert_eq!(state.mode, crate::app::state::ModeVue::Edition);

    // Le scrollable reconstruit part de zéro : c'est la reprise qui doit le
    // remettre à l'ancre retenue.
    let _ = state.editor.editor.defiler_vers_offset(0.0);
    let _ = state.editor.afficher(iced::Size::new(420.0, 180.0));

    assert!(
        (state.editor.editor.viewport_scroll() - 240.0).abs() < 0.5,
        "l'édition reprend son défilement exact : {}",
        state.editor.editor.viewport_scroll()
    );
}

/// L'éditeur de thème montre la couleur qu'on vient de choisir.
///
/// La copie de travail n'est pas le fichier : l'aperçu doit pourtant la
/// suivre, sinon on choisit une teinte sans jamais la voir. Le champ est
/// nommé par son rôle — `syntax.heading` — pour que l'écran et le fichier
/// parlent la même langue.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn l_editeur_de_theme_montre_la_couleur_choisie() {
    let mut state = etat_isole();

    crate::app::themes::refresh_themes(&mut state);
    let _ = update(&mut state, Message::ThemeEditeurOuvrir);

    if state.editeur_theme.is_none() {
        eprintln!("aucun thème à fichier — épreuve sautée");
        return;
    }

    let _ = update(
        &mut state,
        Message::ThemeEditeurChamp("syntax.heading", "#123456".to_string()),
    );

    let look = state
        .resolved
        .editor
        .as_ref()
        .expect("un thème de fichier donne sa palette");
    let regle = look
        .syntax
        .rules
        .iter()
        .find(|regle| regle.selector == "markup.heading")
        .expect("la règle des titres existe");

    let attendu = crate::theming::HexColor::parse("#123456")
        .expect("couleur valide")
        .0;

    assert!(
        (regle.color.r - attendu.r).abs() < 0.01
            && (regle.color.g - attendu.g).abs() < 0.01
            && (regle.color.b - attendu.b).abs() < 0.01,
        "le titre prend la couleur choisie sans enregistrer : {:?}",
        regle.color
    );

    let _ = update(&mut state, Message::ThemeEditeurFermer);
}

/// « Restaurer les thèmes livrés » réécrit les onze fichiers.
///
/// Les thèmes semés au premier lancement ne sont jamais écrasés dans le dos
/// de l'utilisateur : une mise à jour doit pouvoir livrer de nouveaux rôles
/// sans effacer ses couleurs. Le geste nommé, lui, réinstalle la référence —
/// après avoir demandé son mot.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn restaurer_les_themes_livres_reecrit_les_fichiers() {
    let mut state = etat_isole();
    crate::app::themes::refresh_themes(&mut state);

    let dossier = crate::theming::themes_dir();
    let chemin = dossier.join("everforest.toml");

    assert!(chemin.exists(), "le thème livré est semé au premier besoin");

    let retouche = "# retouché à la main\n[meta]\nname = \"Everforest\"\nappearance = \"light\"\n";
    std::fs::write(&chemin, retouche).expect("la retouche s'écrit");

    let _ = update(&mut state, Message::ThemesLivresRestaurer);
    assert!(
        state.confirmation.is_some(),
        "la restauration demande son mot avant d'écraser"
    );
    let _ = update(&mut state, Message::ConfirmationConfirmer);

    let contenu = std::fs::read_to_string(&chemin).expect("le thème se relit");

    assert!(
        contenu.contains("[syntax]") && contenu.contains("note = \"#"),
        "le thème livré est réinstallé : {contenu}"
    );
    assert!(
        !contenu.contains("# retouché"),
        "la version livrée remplace la retouche"
    );
}

/// Les modules du panneau se déplacent, et l'ordre survit au redémarrage.
///
/// Le déplacement est un geste : on saisit un titre, on le pose sur un autre.
/// L'ordre s'écrit dans la session — c'est un réglage de travail, pas une
/// donnée du document.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn l_ordre_des_modules_se_deplace_et_se_retient() {
    let mut state = etat_isole();

    // Le glossaire prend la place du sommaire.
    let _ = update(&mut state, Message::PanneauSaisir("glossaire"));
    let _ = update(&mut state, Message::PanneauSurvol("sommaire"));
    assert_eq!(state.panneau_survol, Some("sommaire"));
    // Le relâchement est global : il pose sur le module survolé.
    let _ = update(&mut state, Message::PanneauPoser);

    assert_eq!(
        state.panneau_ordre.first().map(String::as_str),
        Some("glossaire"),
        "le module saisi passe devant celui qu'il survole : {:?}",
        state.panneau_ordre
    );
    assert!(
        state.panneau_glisse.is_none() && state.panneau_survol.is_none(),
        "le geste se termine sans rien laisser armé"
    );

    // La session écrite porte l'ordre : un redémarrage le retrouve.
    let session = crate::project::load_session();
    assert_eq!(
        session.panneau_ordre.first().map(String::as_str),
        Some("glossaire"),
        "l'ordre est retenu dans la session : {:?}",
        session.panneau_ordre
    );
}

/// Le sommaire du panneau existe sans aperçu compilé : les titres écrits
/// suffisent. Sans cela, l'onglet restait vide tant qu'aucune composition
/// n'avait eu lieu — cas d'une session ouverte en écriture seule.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_sommaire_du_panneau_ne_depend_pas_de_l_apercu() {
    let mut state = etat_isole();

    assert!(state.render.outline.is_empty(), "aucun aperçu compilé");

    let texte =
        "# Pourquoi Dieu permet-il le Mal ?\n\nDu texte.\n\n## Mise en situation\n\nEncore.\n";
    let fichier = std::env::temp_dir().join(format!("sommaire-seul-{}.tw", std::process::id()));
    std::fs::write(&fichier, texte).expect("fichier");

    state.editor = crate::editor::EditorState::new_file(fichier, texte.to_string());

    let sommaire = crate::ui::sidebar::sommaire_du_panneau(&state);

    assert!(
        !sommaire.pagine,
        "sans composition, aucune page n'est connue"
    );
    assert_eq!(
        sommaire.titres.len(),
        2,
        "les deux titres écrits sont listés"
    );
    assert_eq!(sommaire.titres[0].text, "Pourquoi Dieu permet-il le Mal ?");
    assert_eq!(sommaire.titres[0].level, 1);
    assert_eq!(sommaire.titres[0].line, 1);
    assert_eq!(sommaire.titres[1].level, 2);
}

/// Un clic dans le sommaire mène le curseur à la ligne du titre — même sans
/// composition, donc sans page.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_sommaire_mene_le_curseur_a_la_ligne_du_titre() {
    let mut state = etat_isole();

    let texte = "# Premier\n\nDu texte.\n\n## Deuxième\n\nEncore.\n";
    let fichier = std::env::temp_dir().join(format!("sommaire-clic-{}.tw", std::process::id()));
    std::fs::write(&fichier, texte).expect("fichier");

    state.editor = crate::editor::EditorState::new_file(fichier, texte.to_string());

    // Le titre « Deuxième » est à la ligne 5 (1-based).
    let _ = update(
        &mut state,
        Message::SommaireAller {
            ligne: 5,
            page: None,
        },
    );

    let attendu: usize = texte
        .lines()
        .take(4)
        .map(|ligne| ligne.chars().count() + 1)
        .sum();

    assert_eq!(
        state.editor.cursor_offset(),
        attendu,
        "le curseur se pose au début du titre"
    );
    assert_eq!(
        state.render.followed_page, None,
        "sans composition, aucune page n'est visée"
    );
}

/// La page d'un titre est retenue quand la composition la connaît.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_sommaire_retient_la_page_du_titre() {
    let mut state = etat_isole();
    let texte = "# Premier\n\nDu texte.\n";
    let fichier = std::env::temp_dir().join(format!("sommaire-page-{}.tw", std::process::id()));
    std::fs::write(&fichier, texte).expect("fichier");
    state.editor = crate::editor::EditorState::new_file(fichier, texte.to_string());

    let _ = update(
        &mut state,
        Message::SommaireAller {
            ligne: 1,
            page: Some(4),
        },
    );

    assert_eq!(state.render.followed_page, Some(4));
}

/// Depuis la vue rendu, cliquer un titre amène l'aperçu à sa page et laisse
/// le mode tel quel : le sommaire ne ramène jamais de force à l'éditeur.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_sommaire_ne_quitte_pas_le_rendu() {
    let mut state = etat_isole();
    let texte = "# Premier\n\nDu texte.\n";
    let fichier = std::env::temp_dir().join(format!("sommaire-mode-{}.tw", std::process::id()));
    std::fs::write(&fichier, texte).expect("fichier");
    state.editor = crate::editor::EditorState::new_file(fichier, texte.to_string());
    state.mode = crate::app::state::ModeVue::Rendu;

    let _ = update(
        &mut state,
        Message::SommaireAller {
            ligne: 1,
            page: Some(3),
        },
    );

    assert_eq!(
        state.mode,
        crate::app::state::ModeVue::Rendu,
        "le mode ne change pas : on reste dans le PDF"
    );
    assert_eq!(state.render.followed_page, Some(3), "la page est visée");
}

/// Quand la composition a donné les pages, le panneau les porte — la première
/// page du PDF compte zéro dans le moteur.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_sommaire_porte_les_pages_de_la_composition() {
    let mut state = etat_isole();
    let texte = "# Premier\n\nDu texte.\n";
    let fichier = std::env::temp_dir().join(format!("sommaire-pages-{}.tw", std::process::id()));
    std::fs::write(&fichier, texte).expect("fichier");
    state.editor = crate::editor::EditorState::new_file(fichier.clone(), texte.to_string());

    state.render.outline = vec![crate::typst::render::OutlineEntry {
        level: 1,
        text: "Premier".to_string(),
        file: Some(fichier),
        line: 1,
        page: 0,
    }];

    let sommaire = crate::ui::sidebar::sommaire_du_panneau(&state);

    assert!(sommaire.pagine, "une composition a donné les pages");
    assert_eq!(sommaire.titres.len(), 1);
    assert_eq!(sommaire.titres[0].page, 0, "la première page du moteur");
}

/// Un titre venu d'un autre fichier — la page de garde, par exemple — n'a pas
/// de ligne dans le document ouvert : le panneau ne le garde pas, sinon le clic
/// sauterait à un endroit qui n'est pas lui.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_sommaire_ecarte_les_titres_des_autres_fichiers() {
    let mut state = etat_isole();
    let texte = "# Premier\n\nDu texte.\n";
    let fichier = std::env::temp_dir().join(format!("sommaire-ailleurs-{}.tw", std::process::id()));
    std::fs::write(&fichier, texte).expect("fichier");
    state.editor = crate::editor::EditorState::new_file(fichier.clone(), texte.to_string());

    state.render.outline = vec![
        crate::typst::render::OutlineEntry {
            level: 1,
            text: "Devoir d'apologétique".to_string(),
            file: Some(std::env::temp_dir().join("document.garde.typ")),
            line: 5,
            page: 0,
        },
        crate::typst::render::OutlineEntry {
            level: 1,
            text: "Premier".to_string(),
            file: Some(fichier.clone()),
            line: 1,
            page: 0,
        },
    ];

    let sommaire = crate::ui::sidebar::sommaire_du_panneau(&state);

    assert_eq!(sommaire.titres.len(), 1, "seul le titre du document reste");
    assert_eq!(sommaire.titres[0].text, "Premier");
    assert!(
        sommaire.pagine,
        "les pages restent celles de la composition"
    );
}

/// Si la composition ne nomme que d'autres fichiers, on garde la liste entière
/// plutôt que de vider le sommaire.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn un_sommaire_sans_titre_du_document_garde_la_composition() {
    let mut state = etat_isole();
    let texte = "# Premier\n\nDu texte.\n";
    let fichier =
        std::env::temp_dir().join(format!("sommaire-ailleurs2-{}.tw", std::process::id()));
    std::fs::write(&fichier, texte).expect("fichier");
    state.editor = crate::editor::EditorState::new_file(fichier, texte.to_string());

    state.render.outline = vec![crate::typst::render::OutlineEntry {
        level: 1,
        text: "Titre de garde".to_string(),
        file: Some(std::env::temp_dir().join("document.garde.typ")),
        line: 5,
        page: 0,
    }];

    let sommaire = crate::ui::sidebar::sommaire_du_panneau(&state);

    assert_eq!(sommaire.titres.len(), 1, "mieux vaut une liste imparfaite");
}

/// Sans aperçu, le panneau ouvert fait composer une fois : c'est la seule
/// source des pages du sommaire.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_panneau_ouvert_fait_composer_pour_les_pages() {
    let mut state = etat_isole();
    let fichier = std::env::temp_dir().join(format!("pages-{}.tw", std::process::id()));
    state.editor =
        crate::editor::EditorState::new_file(fichier, "# Un titre\n\nDu texte.\n".to_string());
    state.mode = crate::app::state::ModeVue::Edition;
    state.layout.sidebar_visible = true;
    state.sommaire_replie = false;

    // Le premier tic date le repos ; le second, après le délai, demande la
    // composition.
    let _ = update(&mut state, Message::RenderTick);
    std::thread::sleep(std::time::Duration::from_millis(
        crate::app::state::IDLE_DELAY_MS + 60,
    ));
    let _ = update(&mut state, Message::RenderTick);

    assert!(
        state.render.pending,
        "une composition est demandée pour les pages du sommaire"
    );
}

/// Panneau replié, l'écriture seule ne compile pas : le sommaire ne coûte rien.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_panneau_replie_ne_fait_pas_composer() {
    let mut state = etat_isole();
    let fichier = std::env::temp_dir().join(format!("pages-2-{}.tw", std::process::id()));
    state.editor =
        crate::editor::EditorState::new_file(fichier, "# Un titre\n\nDu texte.\n".to_string());
    state.mode = crate::app::state::ModeVue::Edition;
    state.layout.sidebar_visible = true;
    state.sommaire_replie = true;

    let _ = update(&mut state, Message::RenderTick);
    std::thread::sleep(std::time::Duration::from_millis(
        crate::app::state::IDLE_DELAY_MS + 60,
    ));
    let _ = update(&mut state, Message::RenderTick);

    assert!(
        !state.render.pending,
        "replié, le sommaire ne demande aucune composition"
    );
}

/// Cliquer un titre fait défiler l'éditeur jusqu'à lui.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_sommaire_fait_defiler_l_editeur_jusqu_au_titre() {
    let mut state = etat_isole();

    let mut texte = String::new();
    for index in 0..300 {
        texte.push_str(&format!("Ligne {index}.\n"));
    }
    texte.push_str("# Le titre visé\n\nAprès.\n");

    let fichier = std::env::temp_dir().join(format!("defile-{}.tw", std::process::id()));
    state.editor = crate::editor::EditorState::new_file(fichier, texte);
    state.editor.editor.set_viewport_size(420.0, 180.0);

    assert_eq!(state.editor.editor.viewport_scroll(), 0.0);

    let _ = update(
        &mut state,
        Message::SommaireAller {
            ligne: 301,
            page: None,
        },
    );

    assert!(
        state.editor.editor.viewport_scroll() > 0.0,
        "la vue suit le titre : défilement {}",
        state.editor.editor.viewport_scroll()
    );
}

/// Même sans taille de vue connue — le cas d'un saut demandé avant que
/// l'éditeur n'ait été dessiné — le saut ne ramène pas la vue en haut.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_sommaire_defile_meme_sans_taille_de_vue() {
    let mut state = etat_isole();

    let mut texte = String::new();
    for index in 0..300 {
        texte.push_str(&format!("Ligne {index}.\n"));
    }
    texte.push_str("# Le titre visé\n\nAprès.\n");

    let fichier =
        std::env::temp_dir().join(format!("defile-sans-taille-{}.tw", std::process::id()));
    state.editor = crate::editor::EditorState::new_file(fichier, texte);

    let _ = update(
        &mut state,
        Message::SommaireAller {
            ligne: 301,
            page: None,
        },
    );

    assert!(
        state.editor.editor.viewport_scroll() > 1000.0,
        "le saut vise la ligne du titre, pas le haut du document : {}",
        state.editor.editor.viewport_scroll()
    );
}

/// Le saut devient l'ancre : un réaffichage de l'éditeur (changement de mode,
/// vue reconstruite) restaure le défilement du saut, jamais le haut du
/// document.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_saut_devient_l_ancre_de_la_vue() {
    let mut state = etat_isole();

    let mut texte = String::new();
    for index in 0..300 {
        texte.push_str(&format!("Ligne {index}.\n"));
    }
    texte.push_str("# Le titre visé\n\nAprès.\n");

    let fichier = std::env::temp_dir().join(format!("ancre-{}.tw", std::process::id()));
    state.editor = crate::editor::EditorState::new_file(fichier, texte);
    state.editor.editor.set_viewport_size(420.0, 180.0);

    let _ = update(
        &mut state,
        Message::SommaireAller {
            ligne: 301,
            page: None,
        },
    );

    let cible = state.editor.editor.viewport_scroll();
    assert!(cible > 1000.0, "le saut a visé la ligne : {cible}");

    // La vue est reconstruite (retour en édition) : elle repart de zéro, puis
    // la reprise la ramène à l'ancre.
    let _ = state.editor.editor.defiler_vers_offset(0.0);
    state.editor.demander_la_reprise();
    let _ = state.editor.afficher(iced::Size::new(420.0, 180.0));

    assert!(
        (state.editor.editor.viewport_scroll() - cible).abs() < 1.0,
        "la reprise rend le défilement du saut : {} au lieu de {cible}",
        state.editor.editor.viewport_scroll()
    );
}

/// La bibliothèque retravaillée : création, renommage et suppression sûre
/// d'étagère, sélection directe, classement en lot, recherche/tri/affichage,
/// et fermeture par Échap des dialogues ouverts par-dessus.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn la_bibliotheque_retravaillee_gere_etageres_selection_et_echap() {
    let mut state = etat_isole();
    let second = crate::project::create("article-revue").expect("second projet");
    state.projects = crate::project::list_projects();

    // Ouvrir la bibliothèque.
    let _ = update(&mut state, Message::ProjetsVue);
    assert!(state.projets_vue);

    // Créer une étagère, y ranger la sélection en lot.
    let _ = update(&mut state, Message::EtagereBrouillon("Thèse".to_string()));
    let _ = update(&mut state, Message::EtagereCreer);
    assert!(state.etageres_ordre.iter().any(|n| n == "Thèse"));

    let _ = update(
        &mut state,
        Message::BibliothequeSelectionBasculer(second.clone()),
    );
    assert!(state.selection_projets.contains(&second));
    let _ = update(&mut state, Message::SelectionEtagere("Thèse".to_string()));
    assert_eq!(
        state.etageres.get("article-revue").map(String::as_str),
        Some("Thèse")
    );

    // Filtrer sur cette étagère, puis la renommer : le filtre suit le nouveau nom.
    let _ = update(
        &mut state,
        Message::BibliothequeFiltre(Some("Thèse".to_string())),
    );
    let _ = update(
        &mut state,
        Message::EtagereRenommerDebut("Thèse".to_string()),
    );
    let _ = update(
        &mut state,
        Message::EtagereRenommerChamp("Doctorat".to_string()),
    );
    let _ = update(&mut state, Message::EtagereRenommerValider);
    assert_eq!(
        state.etageres.get("article-revue").map(String::as_str),
        Some("Doctorat")
    );
    assert_eq!(state.bibliotheque_filtre.as_deref(), Some("Doctorat"));

    // Supprimer l'étagère : demande confirmation, puis conserve le projet intact.
    let _ = update(
        &mut state,
        Message::EtagereSupprimer("Doctorat".to_string()),
    );
    assert!(state.confirmation.is_some());

    // Échap ferme la confirmation sans fermer la bibliothèque dessous.
    let _ = update(
        &mut state,
        Message::RawKey(
            iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
            iced::keyboard::Modifiers::empty(),
        ),
    );
    assert!(state.confirmation.is_none(), "la confirmation s'est fermée");
    assert!(state.projets_vue, "la bibliothèque reste ouverte dessous");

    // Confirmer la suppression : l'étagère disparaît mais le projet reste dans la bibliothèque.
    let _ = update(
        &mut state,
        Message::EtagereSupprimer("Doctorat".to_string()),
    );
    let _ = update(&mut state, Message::ConfirmationConfirmer);
    assert!(!state.etageres_ordre.iter().any(|n| n == "Doctorat"));
    assert!(state.projects.iter().any(|p| p.name == "article-revue"));
    assert!(!state.etageres.contains_key("article-revue"));
    assert_eq!(state.bibliotheque_filtre, None);

    // Recherche, tri, mode d'affichage et tout sélectionner.
    let _ = update(&mut state, Message::SelectionVider);
    let _ = update(
        &mut state,
        Message::BibliothequeRecherche("article".to_string()),
    );
    let _ = update(&mut state, Message::BibliothequeToutSelectionner);
    assert_eq!(state.selection_projets.len(), 1);
    assert!(state.selection_projets.contains(&second));

    let _ = update(
        &mut state,
        Message::BibliothequeTri(crate::app::state::TriBibliotheque::Nom),
    );
    let _ = update(
        &mut state,
        Message::BibliothequeAffichage(crate::app::state::AffichageBibliotheque::Liste),
    );
    assert_eq!(
        state.bibliotheque_tri,
        crate::app::state::TriBibliotheque::Nom
    );
    assert_eq!(
        state.bibliotheque_affichage,
        crate::app::state::AffichageBibliotheque::Liste
    );

    // Vérification réelle de mise en page (tiny-skia) aux trois largeurs clés,
    // en grille, en liste, avec sélection, déplacement et recherche vide.
    let rendu = rendu_sans_wgpu();
    fn trouver_noeud_de_taille(
        noeud: &iced::advanced::layout::Node,
        predicat: &impl Fn(iced::Size) -> bool,
    ) -> bool {
        if predicat(noeud.bounds().size()) {
            return true;
        }
        noeud
            .children()
            .iter()
            .any(|enfant| trouver_noeud_de_taille(enfant, predicat))
    }
    let verifier_layout = |etat: &State, attendre_cartes_grille: bool| {
        use iced::advanced::{layout::Limits, widget::Tree};
        let mut vue = crate::ui::projets::view(etat);
        let mut arbre = Tree::new(&vue);
        let limites = Limits::new(iced::Size::ZERO, etat.window_size);
        let noeud = vue.as_widget_mut().layout(&mut arbre, &rendu, &limites);
        let b = noeud.bounds();
        assert!(
            b.width > 0.0 && b.width <= etat.window_size.width + 0.5,
            "largeur cohérente : {b:?} pour {:?}",
            etat.window_size
        );
        assert!(
            b.height > 0.0 && b.height <= etat.window_size.height + 0.5,
            "hauteur cohérente : {b:?} pour {:?}",
            etat.window_size
        );
        if attendre_cartes_grille {
            // Chaque carte de projet en vue grille fait 212 px de large pour ~300 px de haut.
            assert!(
                trouver_noeud_de_taille(&noeud, &|s| {
                    (s.width - 212.0).abs() < 2.0 && s.height >= 260.0 && s.height <= 420.0
                }),
                "les cartes de projet doivent avoir une taille visible (212×~310) pour {:?}",
                etat.window_size
            );
        }
    };

    for taille in [
        iced::Size::new(640.0, 480.0),
        iced::Size::new(1024.0, 700.0),
        iced::Size::new(1600.0, 960.0),
    ] {
        state.window_size = taille;
        state.bibliotheque_recherche.clear();
        state.bibliotheque_affichage = crate::app::state::AffichageBibliotheque::Grille;
        verifier_layout(&state, true);

        state.bibliotheque_affichage = crate::app::state::AffichageBibliotheque::Liste;
        verifier_layout(&state, false);

        state.bibliotheque_recherche = "introuvable-xyz".to_string();
        verifier_layout(&state, false);
    }
}

/// Le compteur de mots personnalisable : options par catégorie, méthode de
/// découpage, persistance en session, sélection de texte et rendu du panneau.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_compteur_de_mots_se_personnalise_et_compte_la_selection() {
    use crate::app::message::{OptionComptage, PrereglageComptage};
    use crate::langage::volume::ModeComptage;

    let mut state = etat_isole();
    let texte = "# Mon titre\n\nL'homme dit « un deux trois » en 2026.\n\n> Quatre cinq.\n\nFin^[note courte].\n";
    let chemin = state
        .editor
        .path
        .clone()
        .unwrap_or_else(|| state.project.dir.join("document.tw"));
    state.editor = crate::editor::EditorState::new_file(chemin, texte.to_string());
    state.actualiser_le_volume(texte);

    // Par défaut (Standard, hors notes) :
    // titres=2 (Mon titre), prose=5 (L'homme dit en 2026 Fin), guillemets=3 (un deux trois), bloc=2 (Quatre cinq), notes=2 (note courte)
    assert_eq!(state.word_count(), 12);

    // Ouvrir le panneau en cliquant sur le compteur.
    let _ = update(&mut state, Message::CompteurBasculer);
    assert!(state.compteur_ouvert);

    // Inclure les notes de bas de page.
    let _ = update(&mut state, Message::CompteurOption(OptionComptage::Notes));
    assert_eq!(state.word_count(), 14);

    // Exclure les citations en bloc et les citations entre guillemets.
    let _ = update(
        &mut state,
        Message::CompteurOption(OptionComptage::CitationsBloc),
    );
    let _ = update(
        &mut state,
        Message::CompteurOption(OptionComptage::CitationsGuillemets),
    );
    assert_eq!(state.word_count(), 9);

    // Préréglage « Prose seule » (exclut notes, citations bloc et guillemets).
    let _ = update(
        &mut state,
        Message::CompteurPrereglage(PrereglageComptage::ProseAuteur),
    );
    assert_eq!(state.word_count(), 7);

    // Passer en mode « Élisions & tirets » : L'homme devient 2 mots -> +1.
    let _ = update(&mut state, Message::CompteurMode(ModeComptage::Decompose));
    assert_eq!(state.word_count(), 8);

    // Passer en mode « Sans nombres » : 2026 ignoré -> 6 mots.
    let _ = update(&mut state, Message::CompteurMode(ModeComptage::SansNombres));
    assert_eq!(state.word_count(), 6);

    // La préférence est bien persistée dans la session.
    let session = crate::project::load_session();
    assert_eq!(session.comptage, state.comptage);

    // Sélectionner un passage dans l'éditeur : le compteur de sélection suit les règles.
    let debut = texte.find("L'homme").unwrap();
    let fin = texte.find("2026.").unwrap() + 5;
    let _ = state.editor.selectionner_plage(debut, fin);
    // Passage : `L'homme dit « un deux trois » en 2026.`
    // Avec ProseAuteur + SansNombres : guillemets exclus, 2026 exclu -> `L'homme`, `dit`, `en` = 3 mots.
    assert_eq!(state.selection_word_count(), Some(3));

    // Préréglage « Tout compter » en mode Standard : 7 mots dans cette sélection.
    let _ = update(&mut state, Message::CompteurMode(ModeComptage::Standard));
    let _ = update(
        &mut state,
        Message::CompteurPrereglage(PrereglageComptage::Tout),
    );
    assert_eq!(state.selection_word_count(), Some(7));

    // Vérification de mise en page tiny-skia du panneau et de la barre d'état.
    let rendu = rendu_sans_wgpu();
    state.window_size = iced::Size::new(1180.0, 780.0);
    {
        use iced::advanced::{layout::Limits, widget::Tree};
        let mut panneau = crate::ui::compteur::view(&state);
        let mut arbre = Tree::new(&panneau);
        let noeud = panneau.as_widget_mut().layout(
            &mut arbre,
            &rendu,
            &Limits::new(iced::Size::ZERO, state.window_size),
        );
        assert!(noeud.bounds().width > 0.0 && noeud.bounds().height > 0.0);

        let mut barre = crate::ui::status_bar::view(&state);
        let mut arbre_b = Tree::new(&barre);
        let noeud_b = barre.as_widget_mut().layout(
            &mut arbre_b,
            &rendu,
            &Limits::new(iced::Size::ZERO, state.window_size),
        );
        assert!(noeud_b.bounds().width > 0.0 && noeud_b.bounds().height > 0.0);
    }

    // Échap referme le panneau du compteur.
    let _ = update(
        &mut state,
        Message::RawKey(
            iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
            iced::keyboard::Modifiers::empty(),
        ),
    );
    assert!(!state.compteur_ouvert);
}

/// Ergonomie des tableaux Markdown : Tab en fin de grille ajoute une ligne,
/// Entrée sur une dernière ligne vide sort proprement du tableau, et le menu
/// contextuel au clic droit pilote alignement, tri, lignes, colonnes et suppression.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn l_ergonomie_et_le_menu_contextuel_des_tableaux_fonctionnent() {
    use crate::app::message::ActionTableau;
    use crate::langage::tableau::Alignement;

    let mut state = etat_isole();
    let table = "{{t \"Scores\"}}\n| Nom | Points |\n| --- | ---: |\n| Zoé | 10 |\n| Abel | 2 |\n";
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(table.to_string())),
    );

    // 1. Tab sur la toute dernière cellule (« 2 ») ajoute une nouvelle ligne.
    let deux = state.editor.content().rfind('2').unwrap();
    let _ = state.editor.set_cursor_offset(deux);
    let _ = update(&mut state, Message::Editor(iced_code_editor::Message::Tab));
    assert!(
        state.editor.content().ends_with("|      |        |\n"),
        "Tab sur la dernière cellule ajoute une ligne vide : {}",
        state.editor.content()
    );

    // 2. Entrée sur cette dernière ligne vide la retire et sort sous le tableau.
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Enter),
    );
    assert!(
        state.editor.content().ends_with("| Abel |      2 |\n\n"),
        "Entrée sur une dernière ligne vide sort du tableau : {:?}",
        state.editor.content()
    );

    // 3. Menu contextuel sur une cellule de tableau : rendu tiny-skia, Échap et actions.
    let zoe = state.editor.content().find("Zoé").unwrap();
    state.menu_contextuel = Some(crate::app::state::MenuContextuel {
        position: iced::Point::new(120.0, 120.0),
        cible_tableau: Some(zoe),
        cible_orthographe: None,
        mot_sous_curseur: None,
    });
    let rendu = rendu_sans_wgpu();
    {
        use iced::advanced::{layout::Limits, widget::Tree};
        let mut carte = crate::ui::menu_contextuel::carte(&state).expect("carte tableau");
        let mut arbre = Tree::new(&carte);
        let noeud = carte.as_widget_mut().layout(
            &mut arbre,
            &rendu,
            &Limits::new(iced::Size::ZERO, iced::Size::new(1180.0, 780.0)),
        );
        assert!(noeud.bounds().width > 200.0 && noeud.bounds().height > 200.0);
    }

    // Échap ferme le menu contextuel sans toucher au reste.
    let _ = update(
        &mut state,
        Message::RawKey(
            iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
            iced::keyboard::Modifiers::empty(),
        ),
    );
    assert!(
        state.menu_contextuel.is_none(),
        "Échap ferme le menu contextuel"
    );

    // Réouverture et alignement centré sur la colonne Nom depuis une ligne de données.
    state.menu_contextuel = Some(crate::app::state::MenuContextuel {
        position: iced::Point::new(120.0, 120.0),
        cible_tableau: Some(zoe),
        cible_orthographe: None,
        mot_sous_curseur: None,
    });
    let _ = update(
        &mut state,
        Message::TableauAction {
            offset: Some(zoe),
            action: ActionTableau::AlignerColonne(Alignement::Centre),
        },
    );
    assert!(state.menu_contextuel.is_none(), "l'action ferme le menu");
    assert!(
        state.editor.content().contains("| :--: | -----: |"),
        "colonne centrée : {}",
        state.editor.content()
    );

    // Tri numérique croissant sur la colonne Points (2 avant 10).
    let dix = state.editor.content().find("10").unwrap();
    let _ = update(
        &mut state,
        Message::TableauAction {
            offset: Some(dix),
            action: ActionTableau::TrierColonneCroissant,
        },
    );
    let contenu = state.editor.content();
    assert!(
        contenu.find("Abel").unwrap() < contenu.find("Zoé").unwrap(),
        "tri numérique croissant : {contenu}"
    );

    // Format rapide dans la boîte de création.
    let _ = update(&mut state, Message::TableauOuvrir);
    let _ = update(&mut state, Message::TableauTailleRapide(4, 5));
    let dlg = state.tableau.as_ref().expect("boîte ouverte");
    assert_eq!(dlg.rangs, "4");
    assert_eq!(dlg.colonnes, "5");
    let _ = update(&mut state, Message::TableauAnnuler);

    // Suppression complète du tableau (balise {{t ...}} incluse).
    let abel = state.editor.content().find("Abel").unwrap();
    let _ = update(
        &mut state,
        Message::TableauAction {
            offset: Some(abel),
            action: ActionTableau::SupprimerTableau,
        },
    );
    assert!(
        state.editor.content().trim().is_empty(),
        "le tableau et son titre sont retirés : {:?}",
        state.editor.content()
    );
}

/// Le sommaire hiérarchique et le plafonnement des panneaux de gauche :
/// même avec 40 titres imbriqués, la section Sommaire ne dépasse pas sa
/// hauteur maximale et se rend sans panique sous tiny-skia.
#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn les_panneaux_de_gauche_sont_bornes_et_le_sommaire_est_hierarchique() {
    let mut state = etat_isole();
    let mut source = String::new();
    for i in 1..=10 {
        source.push_str(&format!("# Chapitre {i}\n\nTexte.\n\n"));
        source.push_str(&format!("## Section {i}.1\n\n"));
        source.push_str(&format!("### Sous-section {i}.1.1\n\n"));
        source.push_str(&format!("## Section {i}.2\n\n"));
    }
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(source)),
    );
    state.layout.sidebar_visible = true;
    state.sommaire_replie = false;

    // Le redimensionnement du panneau gauche est plafonné à MAX_SIDEBAR_WIDTH.
    let _ = update(
        &mut state,
        Message::MouseMoved(iced::Point::new(260.0, 200.0)),
    );
    let _ = update(
        &mut state,
        Message::SplitterPressed(crate::app::state::Splitter::Sidebar),
    );
    let _ = update(
        &mut state,
        Message::MouseMoved(iced::Point::new(980.0, 200.0)),
    );
    let _ = update(&mut state, Message::SplitterReleased);
    assert_eq!(
        state.layout.sidebar_width,
        crate::app::state::LayoutState::MAX_SIDEBAR_WIDTH
    );

    // Rendu tiny-skia du panneau latéral complet : les listes longues sont
    // bornées (aucun conteneur de liste ne dépasse 340 px de haut).
    let rendu = rendu_sans_wgpu();
    use iced::advanced::{layout::Limits, widget::Tree};
    let mut vue = crate::ui::sidebar::view(&state);
    let mut arbre = Tree::new(&vue);
    let noeud = vue.as_widget_mut().layout(
        &mut arbre,
        &rendu,
        &Limits::new(
            iced::Size::ZERO,
            iced::Size::new(state.layout.sidebar_width, 780.0),
        ),
    );
    assert!(
        (noeud.bounds().width - state.layout.sidebar_width).abs() < 1.0,
        "largeur bornée : {:?}",
        noeud.bounds()
    );

    // Vérifier qu'au moins un enfant scrollable interne est borné à ~340 px
    // (le sommaire de 40 titres ferait sinon > 1100 px).
    fn existe_borne_sommaire(n: &iced::advanced::layout::Node) -> bool {
        let h = n.bounds().height;
        if (h - 340.0).abs() < 2.0 {
            return true;
        }
        n.children().iter().any(existe_borne_sommaire)
    }
    assert!(
        existe_borne_sommaire(&noeud),
        "le sommaire de 40 titres doit être plafonné à 340 px"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn le_glisser_deposer_deplace_un_projet_et_le_clic_simple_l_ouvre() {
    let mut state = etat_isole();
    let dir = crate::project::create("Memoire-Drag").expect("création du projet");
    let nom = dir
        .file_name()
        .and_then(|n| n.to_str())
        .expect("nom du projet")
        .to_string();
    let _ = crate::project::creer_etagere("Théologie");
    let _ = update(&mut state, Message::ProjetsVue);
    assert!(state.projets_vue);

    // 1. Glisser-déposer réel (>= 6 px) sur l'étagère « Théologie ».
    let _ = update(
        &mut state,
        Message::MouseMoved(iced::Point::new(100.0, 100.0)),
    );
    let _ = update(&mut state, Message::DragCommencer(nom.clone()));
    assert!(!state.drag_projet_actif, "pas encore actif avant le seuil");
    let _ = update(
        &mut state,
        Message::MouseMoved(iced::Point::new(130.0, 100.0)),
    );
    assert!(
        state.drag_projet_actif,
        "actif dès que la souris dépasse 6 px"
    );
    let _ = update(&mut state, Message::DragSurvol("Théologie".into()));
    let _ = update(&mut state, Message::SplitterReleased);

    assert!(state.drag_projet.is_none());
    assert_eq!(
        state.etageres.get(&nom).map(String::as_str),
        Some("Théologie"),
        "le projet a été déposé dans l'étagère Théologie"
    );

    // 2. Glisser puis sortir d'une étagère et relâcher dans le vide annule sans déplacer.
    let _ = update(
        &mut state,
        Message::MouseMoved(iced::Point::new(100.0, 100.0)),
    );
    let _ = update(&mut state, Message::DragCommencer(nom.clone()));
    let _ = update(
        &mut state,
        Message::MouseMoved(iced::Point::new(140.0, 100.0)),
    );
    let _ = update(&mut state, Message::DragSurvol(String::new()));
    let _ = update(&mut state, Message::DragSortir(String::new()));
    let _ = update(&mut state, Message::SplitterReleased);
    assert_eq!(
        state.etageres.get(&nom).map(String::as_str),
        Some("Théologie"),
        "le dépôt annulé conserve l'étagère d'origine"
    );

    // 3. Clic simple (< 6 px) ouvre le projet.
    let _ = update(
        &mut state,
        Message::MouseMoved(iced::Point::new(200.0, 200.0)),
    );
    let _ = update(&mut state, Message::DragCommencer(nom.clone()));
    let _ = update(
        &mut state,
        Message::MouseMoved(iced::Point::new(202.0, 201.0)),
    );
    let _ = update(&mut state, Message::SplitterReleased);
    assert_eq!(state.project.name, nom);
    assert!(!state.projets_vue, "le clic simple ouvre le projet");
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn l_autocompletion_en_ligne_des_personnes_insere_et_enregistre_la_fiche() {
    let mut state = etat_isole();
    state.reglages.fonctionnalites.personnes = true;
    state.editor.editor.request_focus();
    let _ = state
        .editor
        .update(iced_code_editor::Message::CanvasFocusGained);

    for ch in "Selon {{p barth".chars() {
        let _ = update(
            &mut state,
            Message::Editor(iced_code_editor::Message::CharacterInput(ch)),
        );
    }

    let completion = state
        .plugins
        .personnes
        .completion
        .as_ref()
        .expect("la bulle d'autocomplétion personne doit s'ouvrir");
    assert_eq!(completion.contexte.requete, "barth");
    assert_eq!(completion.choisie().unwrap().entree.cle, "karl-barth");

    // Accepter via Tab insère `{{p karl-barth}}` et persiste la fiche dans personnes.toml.
    let _ = update(&mut state, Message::Editor(iced_code_editor::Message::Tab));
    assert!(state.plugins.personnes.completion.is_none());
    assert_eq!(state.editor.content(), "Selon {{p karl-barth}}");
    assert!(
        state
            .plugins
            .personnes
            .entrees
            .iter()
            .any(|e| e.cle == "karl-barth" && e.naissance.as_deref() == Some("1886")),
        "la fiche complète de Karl Barth est enregistrée dans le projet"
    );

    // Échap ferme la bulle sans toucher au texte.
    for ch in " et {{p aug".chars() {
        let _ = update(
            &mut state,
            Message::Editor(iced_code_editor::Message::CharacterInput(ch)),
        );
    }
    assert!(state.plugins.personnes.completion.is_some());
    let _ = update(
        &mut state,
        Message::RawKey(
            iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
            iced::keyboard::Modifiers::default(),
        ),
    );
    assert!(state.plugins.personnes.completion.is_none());
    assert_eq!(
        state.editor.content(),
        "Selon {{p karl-barth}} et {{p aug}}"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn l_autocompletion_bibliographique_prefiltre_le_prefixe_et_ne_perd_pas_la_frappe_rapide() {
    let mut state = etat_isole();
    state.reglages.fonctionnalites.bibliographie = true;
    state.bibliography = crate::project::parse_bibliography_text(
        "@book{vosgeerhardus1971biblical,author={Vos, Geerhardus},title={Biblical Theology},year={1971}}
         @book{scobie2003ways,author={Scobie, Charles},title={The Ways of Our God},year={2003}}",
    );
    state.editor.editor.request_focus();
    let _ = state
        .editor
        .update(iced_code_editor::Message::CanvasFocusGained);

    // 1. `@` via ImeCommit ouvre aussi le composeur, et une frappe rapide avant
    // que le champ text_input ait pris le focus filtre sans perdre de lettre.
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::ImeCommit("@".into())),
    );
    assert!(state.composeur.is_some());
    let _ = update(
        &mut state,
        Message::RawKey(
            iced::keyboard::Key::Character("v".into()),
            iced::keyboard::Modifiers::default(),
        ),
    );
    let _ = update(
        &mut state,
        Message::RawKey(
            iced::keyboard::Key::Character("o".into()),
            iced::keyboard::Modifiers::default(),
        ),
    );
    let _ = update(
        &mut state,
        Message::RawKey(
            iced::keyboard::Key::Character("s".into()),
            iced::keyboard::Modifiers::default(),
        ),
    );
    let comp = state.composeur.as_ref().unwrap();
    assert_eq!(comp.saisie, "vos");
    assert_eq!(comp.choisie(), Some("vosgeerhardus1971biblical"));
    let _ = update(&mut state, Message::ComposeurTerminer);
    assert_eq!(state.editor.content(), "@vosgeerhardus1971biblical");

    // 2. Tab sur `@scob` pré-remplit la recherche sans polluer `references`.
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(" et @scob".into())),
    );
    let _ = update(&mut state, Message::Editor(iced_code_editor::Message::Tab));
    let comp2 = state
        .composeur
        .as_ref()
        .expect("composeur ouvert sur @scob");
    assert_eq!(comp2.saisie, "scob");
    assert!(
        comp2.references.is_empty(),
        "un préfixe inconnu ne doit pas être chargé comme référence validée"
    );
    assert_eq!(comp2.choisie(), Some("scobie2003ways"));
    let _ = update(&mut state, Message::ComposeurTerminer);
    assert_eq!(
        state.editor.content(),
        "@vosgeerhardus1971biblical et @scobie2003ways"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn ctrl_s_dans_l_editeur_enregistre_et_confirme() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste("Texte modifié".into())),
    );
    assert!(state.editor.is_modified());

    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::WriteRequested),
    );
    assert!(!state.editor.is_modified(), "Ctrl+S sauvegarde sur disque");
    assert!(
        state
            .note
            .as_ref()
            .is_some_and(|n| !n.erreur && n.texte == "Enregistré."),
        "confirmation visuelle attendue : {:?}",
        state.note.as_ref().map(|n| &n.texte)
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn recherche_exacte_et_surlignement_non_bloquant() {
    let mut state = etat_isole();
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "a.b axb chat Chat chaton".into(),
        )),
    );

    // Pré-remplissage depuis sélection et non-blocage des clics éditeur.
    let _ = state.editor.selectionner_plage(0, 3);
    let _ = update(&mut state, Message::RechercheOuvrir);
    assert!(!crate::app::pointeur_bloque(&state));
    assert_eq!(
        state.recherche.as_ref().map(|r| r.motif.as_str()),
        Some("a.b")
    );
    assert_eq!(
        state.recherche.as_ref().map(|r| r.occurrences.len()),
        Some(1),
        "recherche littérale de a.b ne doit pas matcher axb"
    );
    assert_eq!(
        state.editor.editor.search_highlight_state().0,
        1,
        "le surlignement du canevas suit exactement l'occurrence littérale"
    );

    // Respecter la casse (`Aa`) et mot entier (`Mot`).
    let _ = update(&mut state, Message::RechercheMotif("Chat".into()));
    assert_eq!(
        state.recherche.as_ref().map(|r| r.occurrences.len()),
        Some(3)
    );
    let _ = update(&mut state, Message::RechercheBasculerCasse);
    assert_eq!(
        state.recherche.as_ref().map(|r| r.occurrences.len()),
        Some(1),
        "casse respectée : seul Chat correspond"
    );
    let _ = update(&mut state, Message::RechercheBasculerCasse);
    let _ = update(&mut state, Message::RechercheBasculerMotEntier);
    assert_eq!(
        state.recherche.as_ref().map(|r| r.occurrences.len()),
        Some(2),
        "mot entier : chaton exclu"
    );
    assert_eq!(
        state.editor.editor.search_highlight_state(),
        (2, Some(0)),
        "le canevas surligne exactement les 2 occurrences mot entier"
    );
    let _ = update(&mut state, Message::RechercheSuivant);
    assert_eq!(state.editor.editor.search_highlight_state(), (2, Some(1)),);
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn normes_recherche_live_et_saut_sont_routes() {
    let mut state = etat_isole();
    let _ = update(&mut state, Message::MiseEnPageOuvrir);
    let _ = update(&mut state, Message::MiseEnPageRecherche("marges".into()));
    assert_eq!(
        state.mise_en_page.as_ref().map(|d| d.recherche.as_str()),
        Some("marges")
    );

    let _ = update(
        &mut state,
        Message::MiseEnPageAller {
            plugins: true,
            panneau: 2,
        },
    );
    let d = state.mise_en_page.as_ref().expect("dialogue ouvert");
    assert!(d.plugins);
    assert_eq!(d.panneau_plugins, 2);
    assert!(d.recherche.is_empty());

    let _ = update(&mut state, Message::MiseEnPageRecherche("pied".into()));
    let _ = update(
        &mut state,
        Message::MiseEnPageAller {
            plugins: false,
            panneau: 1,
        },
    );
    let d = state.mise_en_page.as_ref().expect("dialogue ouvert");
    assert!(!d.plugins);
    assert_eq!(d.panneau, 1);
    assert!(d.recherche.is_empty());
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn fermer_le_dernier_onglet_ouvre_la_bibliotheque() {
    let mut state = etat_isole();
    let id = state.espace.active;
    let _ = update(&mut state, Message::VueFermer(id));
    assert!(
        state.projets_vue,
        "fermer le dernier onglet ramène à la bibliothèque"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn deposer_une_image_ou_un_pdf_reagit_proprement() {
    let mut state = etat_isole();
    let base = std::env::temp_dir().join(format!("tw-drop-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let img = base.join("mon_schema.png");
    std::fs::write(&img, b"\x89PNG\r\n\x1a\n").unwrap();

    let _ = update(&mut state, Message::OuvrirLeFichier(img));
    assert!(
        state.editor.content().contains("![mon schema](images/"),
        "l'image déposée s'insère sous images/ : {}",
        state.editor.content()
    );

    let pdf = base.join("document.pdf");
    std::fs::write(&pdf, b"%PDF-1.4\n\x80\xff").unwrap();
    let _ = update(&mut state, Message::OuvrirLeFichier(pdf));
    assert!(
        state
            .note
            .as_ref()
            .is_some_and(|n| n.erreur && n.texte.contains(".pdf")),
        "un format non pris en charge explique pourquoi : {:?}",
        state.note.as_ref().map(|n| &n.texte)
    );
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn ctrl_h_ouvre_remplacer_et_action_barre_ferme_menu_contextuel() {
    let mut state = etat_isole();
    let _ = update(&mut state, Message::RechercheOuvrirRemplacer);
    assert!(
        state.recherche.as_ref().is_some_and(|r| r.remplacer_ouvert),
        "Ctrl+H ouvre directement le champ de remplacement"
    );

    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::ContextMenuRequested(
            iced::Point::new(20.0, 20.0),
        )),
    );
    assert!(state.menu_contextuel.is_some());
    let _ = update(&mut state, Message::ToggleSidebar);
    assert!(
        state.menu_contextuel.is_none(),
        "cliquer ailleurs dans l'interface ferme le menu contextuel"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn image_personne_fiche_et_telechargement_sur_appel_explicite() {
    let mut state = etat_isole();
    creer_un_projet(&mut state, "personnes-images-epreuve");

    // 1. Ajout d'une image par fichier sur la fiche -> copiée sous images/personnes/.
    let source_externe =
        std::env::temp_dir().join(format!("tw-ext-portrait-{}.png", std::process::id()));
    std::fs::write(&source_externe, b"\x89PNG\r\n\x1a\n").unwrap();

    let _ = update(&mut state, Message::PersonnesCreer);
    let _ = update(
        &mut state,
        Message::EditionPersonneChamp("cle".into(), "portrait-local".into()),
    );
    let _ = update(
        &mut state,
        Message::EditionPersonneChamp("nom".into(), "Portrait Local".into()),
    );
    let _ = update(
        &mut state,
        Message::EditionPersonneImageChoisie(Some(source_externe.clone())),
    );
    let image_fiche = state
        .plugins
        .personnes
        .edition
        .as_ref()
        .expect("fiche ouverte")
        .image
        .clone();
    assert!(
        image_fiche.starts_with("images/personnes/"),
        "l'image choisie par fichier entre dans images/personnes/ : {image_fiche}"
    );
    assert!(state.project.dir.join(&image_fiche).is_file());
    let _ = update(&mut state, Message::EditionPersonneEnregistrer);
    let _ = std::fs::remove_file(&source_externe);

    // 2. Une personne avec URL mais appelée seulement en texte ({{p url-test}})
    // ne déclenche PAS de téléchargement.
    let url = "http://127.0.0.1:9/portrait.png".to_string();
    let _ = update(&mut state, Message::PersonnePanneauOuvrir);
    let _ = update(&mut state, Message::PersonnePanneauNouvelle);
    let _ = update(
        &mut state,
        Message::PersonnePanneauChamp("cle".into(), "url-test".into()),
    );
    let _ = update(
        &mut state,
        Message::PersonnePanneauChamp("nom".into(), "Test Distant".into()),
    );
    let _ = update(
        &mut state,
        Message::PersonnePanneauChamp("image".into(), url.clone()),
    );
    let _ = update(&mut state, Message::PersonnePanneauInserer);
    assert!(
        state.plugins.personnes.telechargements_en_cours.is_empty(),
        "une simple mention textuelle ne télécharge rien"
    );

    // 3. Appel explicite {{p url-test|image}} -> marque le téléchargement en cours.
    let _ = update(&mut state, Message::PersonnePanneauOuvrir);
    let _ = update(
        &mut state,
        Message::PersonnePanneauChoisir("url-test".into()),
    );
    let _ = update(
        &mut state,
        Message::PersonnePanneauExpression("image".into()),
    );
    let _ = update(&mut state, Message::PersonnePanneauInserer);
    assert!(
        state.editor.content().contains("{{p url-test|image}}"),
        "{}",
        state.editor.content()
    );
    assert!(
        state
            .plugins
            .personnes
            .telechargements_en_cours
            .contains(&(state.project.dir.clone(), "url-test".to_string())),
        "l'appel explicite |image lance le téléchargement"
    );

    // 4. Retour de téléchargement réussi -> met à jour le registre et arrête le suivi.
    let projet = state.project.dir.clone();
    let _ = update(
        &mut state,
        Message::PersonneImageTelechargee {
            projet,
            cle: "url-test".into(),
            url,
            resultat: Ok("images/personnes/url-test.png".into()),
        },
    );
    assert!(state.plugins.personnes.telechargements_en_cours.is_empty());
    let entree = state
        .plugins
        .personnes
        .entrees
        .iter()
        .find(|e| e.cle == "url-test")
        .expect("entrée dans le registre");
    assert_eq!(
        entree.image.as_deref(),
        Some("images/personnes/url-test.png")
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn bascule_vers_rendu_apres_modification_ne_reste_pas_bloque_sur_l_ancien_pdf() {
    let mut state = etat_isole();
    creer_un_projet(&mut state, "bascule-dernier-pdf");
    let cle = state.cle_document().expect("document du projet");

    // 1. Premier cycle complet : v1 compilée, PDF v1 installé.
    let (entree_v1, corr_v1, _) = state.compilation_unit_avec_diagnostics();
    let rendu_v1 = crate::typst::render::compile(&state.document_dir(), &entree_v1, &corr_v1);
    assert!(rendu_v1.errors.is_empty(), "{:?}", rendu_v1.errors);
    let empreinte_v1 = rendu_v1.content.clone();
    let doc_v1 = rendu_v1.document.clone().expect("doc v1");
    let pdf_v1 = crate::typst::render::pdf_du_document(&doc_v1).expect("pdf v1");

    let _ = update(&mut state, Message::ModeBasculer);
    assert_eq!(state.mode, crate::app::state::ModeVue::Rendu);
    let _ = update(
        &mut state,
        Message::RetourDocument(cle.clone(), Box::new(Message::RenderDone(rendu_v1))),
    );
    let _ = update(
        &mut state,
        Message::PdfDocumentPret(empreinte_v1.clone(), Ok(pdf_v1)),
    );
    // Tant que l'image de la page visible n'a pas été déposée dans `page_cache`,
    // l'aperçu NE DOIT PAS se déclarer « À jour ».
    assert_eq!(
        state.render.statut_live(),
        crate::app::state::StatutRenduLive::RenduPagesEnCours
    );
    let image_v1 = crate::typst::render::PageImage {
        width: 100,
        height: 140,
        pixels: vec![255; 100 * 140 * 4],
        hash: 111,
    };
    let rev_v1 = state.render.revision;
    let _ = update(
        &mut state,
        Message::PageRendered(rev_v1, 0, Some(image_v1), (0.0, 0.0, 1.0, 1.0), false),
    );
    assert_eq!(
        state.render.lecteur_empreinte.as_deref(),
        Some(empreinte_v1.as_str())
    );
    assert_eq!(
        state.render.statut_live(),
        crate::app::state::StatutRenduLive::AJour
    );

    // 2. Retour en édition et modification du texte (v2).
    let _ = update(&mut state, Message::ModeBasculer);
    assert_eq!(state.mode, crate::app::state::ModeVue::Edition);
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::MouseClick(
            iced::Point::ORIGIN,
            0,
        )),
    );
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "\n\nDeuxieme paragraphe apres bascule.\n".into(),
        )),
    );
    assert!(
        state
            .editor
            .content()
            .contains("Deuxieme paragraphe apres bascule")
    );
    let (entree_v2, corr_v2, _) = state.compilation_unit_avec_diagnostics();
    let rendu_v2 = crate::typst::render::compile(&state.document_dir(), &entree_v2, &corr_v2);
    assert!(rendu_v2.errors.is_empty(), "{:?}", rendu_v2.errors);
    let empreinte_v2 = rendu_v2.content.clone();
    assert_ne!(empreinte_v2, empreinte_v1);
    let doc_v2 = rendu_v2.document.clone().expect("doc v2");
    let pdf_v2 = crate::typst::render::pdf_du_document(&doc_v2).expect("pdf v2");

    // 3. Bascule vers le rendu : ne doit PAS lancer d'export de l'ancien doc v1,
    // mais bien compiler v2 et ensuite exporter v2.
    let _ = update(&mut state, Message::ModeBasculer);
    assert_eq!(state.mode, crate::app::state::ModeVue::Rendu);
    assert!(
        state.render.pending,
        "la compilation de v2 doit être lancée"
    );
    assert_eq!(
        state.render.derniere_demande.as_deref(),
        Some(empreinte_v2.as_str())
    );
    assert!(
        !state.render.export_en_cours,
        "l'ancien PDF v1 ne doit pas bloquer `export_en_cours` pendant la compilation de v2"
    );
    // Un `ViewportChanged` avant l'arrivée de v2 ne doit NI geler ni lancer la
    // rasterisation avec l'ancien PDF v1.
    let _ = update(
        &mut state,
        Message::ViewportChanged(
            0,
            0,
            iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(800.0, 900.0)),
            None,
        ),
    );
    assert!(
        state.render.rendering.is_empty(),
        "aucune rasterisation ne doit partir tant que v2 n'est pas compilée et exportée"
    );

    let _ = update(
        &mut state,
        Message::RetourDocument(cle, Box::new(Message::RenderDone(rendu_v2))),
    );
    assert_eq!(state.render.content, empreinte_v2);
    assert!(
        state.render.export_en_cours,
        "l'export PDF de v2 démarre sitôt v2 compilée"
    );
    assert_eq!(
        state.render.statut_live(),
        crate::app::state::StatutRenduLive::RenduPagesEnCours
    );

    let _ = update(
        &mut state,
        Message::PdfDocumentPret(empreinte_v2.clone(), Ok(pdf_v2)),
    );
    // Tant que la page définitive v2 n'a pas atterri dans `page_cache`, elle
    // affiche encore les pixels de v1 : le marqueur doit rester en cours.
    assert!(
        !state.render.rendering.is_empty(),
        "la rasterisation définitive de v2 doit avoir démarré sans manipulation"
    );
    assert_eq!(
        state.render.statut_live(),
        crate::app::state::StatutRenduLive::RenduPagesEnCours
    );

    let image_v2 = crate::typst::render::PageImage {
        width: 100,
        height: 140,
        pixels: vec![200; 100 * 140 * 4],
        hash: 222,
    };
    let rev_v2 = state.render.revision;
    let _ = update(
        &mut state,
        Message::PageRendered(rev_v2, 0, Some(image_v2), (0.0, 0.0, 1.0, 1.0), false),
    );
    assert_eq!(
        state.render.lecteur_empreinte.as_deref(),
        Some(empreinte_v2.as_str()),
        "le PDF affiché correspond finalement à v2"
    );
    assert_eq!(
        state.render.statut_live(),
        crate::app::state::StatutRenduLive::AJour
    );
    assert_eq!(
        state
            .render
            .page_cache
            .get(&0)
            .and_then(|t| t.empreinte.as_deref()),
        Some(empreinte_v2.as_str())
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn bascule_pendant_une_compilation_anterieure_reprend_aussitot_la_derniere_version() {
    let mut state = etat_isole();
    creer_un_projet(&mut state, "bascule-en-vol");
    let cle = state.cle_document().expect("document du projet");

    let (entree_v1, corr_v1, _) = state.compilation_unit_avec_diagnostics();
    let rendu_v1 = crate::typst::render::compile(&state.document_dir(), &entree_v1, &corr_v1);
    let empreinte_v1 = rendu_v1.content.clone();

    // Une compilation v1 est déjà en vol quand l'utilisateur tape v2 et bascule.
    state.render.pending = true;
    state.render.derniere_demande = Some(empreinte_v1.clone());
    state.espace.compilations.insert(cle.clone());

    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::MouseClick(
            iced::Point::ORIGIN,
            0,
        )),
    );
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "\n\nFrappe pendant compilation.\n".into(),
        )),
    );
    assert!(
        state
            .editor
            .content()
            .contains("Frappe pendant compilation")
    );
    let empreinte_v2 = state.compilation_fingerprint();
    assert_ne!(empreinte_v2, empreinte_v1);

    let _ = update(&mut state, Message::ModeBasculer);
    assert_eq!(state.mode, crate::app::state::ModeVue::Rendu);
    assert!(state.render.pending);
    assert!(
        state.render.compilation_immediate,
        "v1 étant périmée, le retour de v1 devra aussitôt enchaîner sur v2"
    );

    // Le retour tardif de v1 est écarté et relance immédiatement v2.
    let _ = update(
        &mut state,
        Message::RetourDocument(cle, Box::new(Message::RenderDone(rendu_v1))),
    );
    assert!(state.render.pending);
    assert!(!state.render.compilation_immediate);
    assert_eq!(
        state.render.derniere_demande.as_deref(),
        Some(empreinte_v2.as_str())
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn pdf_perime_termine_tardivement_relance_l_export_du_nouveau_document() {
    let mut state = etat_isole();
    creer_un_projet(&mut state, "pdf-tardif");
    let cle = state.cle_document().expect("document du projet");

    let _ = update(&mut state, Message::ModeBasculer);
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::MouseClick(
            iced::Point::ORIGIN,
            0,
        )),
    );
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "\n\nNouveau texte v2.\n".into(),
        )),
    );
    let (entree_v2, corr_v2, _) = state.compilation_unit_avec_diagnostics();
    let rendu_v2 = crate::typst::render::compile(&state.document_dir(), &entree_v2, &corr_v2);
    let empreinte_v2 = rendu_v2.content.clone();
    let pdf_v2 = crate::typst::render::pdf_du_document(rendu_v2.document.as_ref().expect("doc v2"))
        .expect("pdf v2");

    // Un ancien export v1 occupe `export_en_cours` quand v2 termine sa compilation.
    state.render.export_en_cours = true;
    state.render.export_empreinte = Some("v1-obsolete".into());
    let _ = update(
        &mut state,
        Message::RetourDocument(cle, Box::new(Message::RenderDone(rendu_v2))),
    );
    assert_eq!(state.render.content, empreinte_v2);
    assert_ne!(
        state.render.lecteur_empreinte.as_deref(),
        Some(empreinte_v2.as_str())
    );

    // Quand le vieux PDF v1 arrive enfin, il est refusé et relance aussitôt l'export de v2.
    let _ = update(
        &mut state,
        Message::PdfDocumentPret("v1-obsolete".into(), Ok(pdf_v2.clone())),
    );
    assert!(
        state.render.export_en_cours,
        "le PDF de v2 doit partir sans attendre dès la libération de `export_en_cours`"
    );
    assert_ne!(
        state.render.lecteur_empreinte.as_deref(),
        Some("v1-obsolete")
    );

    let _ = update(
        &mut state,
        Message::PdfDocumentPret(empreinte_v2.clone(), Ok(pdf_v2)),
    );
    assert!(!state.render.export_en_cours);
    assert_eq!(
        state.render.lecteur_empreinte.as_deref(),
        Some(empreinte_v2.as_str())
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn fenetre_live_scindee_signale_les_modifications_puis_redevient_a_jour() {
    let mut state = etat_isole();
    creer_un_projet(&mut state, "live-scindee");
    let cle = state.cle_document().expect("document du projet");
    let id_edition = state.espace.active;

    // Scinder pour avoir une fenêtre d'édition et une fenêtre de rendu « en live ».
    let _ = update(
        &mut state,
        Message::Scinder(iced::widget::pane_grid::Edge::Right),
    );
    let id_live = state.espace.active;
    assert_ne!(id_edition, id_live);
    let _ = update(&mut state, Message::ModeBasculer);
    assert_eq!(state.mode, crate::app::state::ModeVue::Rendu);

    let (entree_v1, corr_v1, _) = state.compilation_unit_avec_diagnostics();
    let rendu_v1 = crate::typst::render::compile(&state.document_dir(), &entree_v1, &corr_v1);
    let empreinte_v1 = rendu_v1.content.clone();
    let pdf_v1 = crate::typst::render::pdf_du_document(rendu_v1.document.as_ref().expect("doc v1"))
        .expect("pdf v1");

    // Même si un `ViewportChanged(0, 0, ..)` arrive avant la compilation,
    // il ne doit pas figer la plage visible à `(0, 0)`.
    let _ = update(
        &mut state,
        Message::RetourVue(
            id_live,
            Box::new(Message::ViewportChanged(
                0,
                0,
                iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(600.0, 900.0)),
                None,
            )),
        ),
    );
    assert!(state.render.visible.is_none());

    let _ = update(
        &mut state,
        Message::RetourDocument(cle.clone(), Box::new(Message::RenderDone(rendu_v1))),
    );
    let _ = update(
        &mut state,
        Message::RetourVue(
            id_live,
            Box::new(Message::PdfDocumentPret(empreinte_v1.clone(), Ok(pdf_v1))),
        ),
    );
    let image_v1 = crate::typst::render::PageImage {
        width: 100,
        height: 140,
        pixels: vec![255; 100 * 140 * 4],
        hash: 311,
    };
    let rev_v1 = state.render.revision;
    let _ = update(
        &mut state,
        Message::RetourVue(
            id_live,
            Box::new(Message::PageRendered(
                rev_v1,
                0,
                Some(image_v1),
                (0.0, 0.0, 1.0, 1.0),
                false,
            )),
        ),
    );
    assert_eq!(
        state.render.statut_live(),
        crate::app::state::StatutRenduLive::AJour
    );

    // On revient écrire dans le panneau d'édition : la fenêtre live passe en
    // « Non à jour » avant même le prochain tic de compilation.
    let _ = update(&mut state, Message::VueChoisir(id_edition));
    assert_eq!(state.mode, crate::app::state::ModeVue::Edition);
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::MouseClick(
            iced::Point::ORIGIN,
            0,
        )),
    );
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "\n\nParagraphe tape en direct.\n".into(),
        )),
    );
    assert!(state.editor.content().contains("Paragraphe tape en direct"));
    assert_eq!(
        state.espace.vues[&id_live].render.statut_live(),
        crate::app::state::StatutRenduLive::EnAttenteCompilation,
        "la fenêtre live doit immédiatement indiquer qu'elle n'est plus à jour"
    );

    // Le tic de rendu détecte le saut de ligne dans la fenêtre live et lance la compilation.
    let _ = update(&mut state, Message::RenderTick);
    assert_eq!(
        state.espace.vues[&id_live].render.statut_live(),
        crate::app::state::StatutRenduLive::CompilationEnCours
    );

    let (entree_v2, corr_v2, _) = state.compilation_unit_avec_diagnostics();
    let rendu_v2 = crate::typst::render::compile(&state.document_dir(), &entree_v2, &corr_v2);
    let empreinte_v2 = rendu_v2.content.clone();
    let pdf_v2 = crate::typst::render::pdf_du_document(rendu_v2.document.as_ref().expect("doc v2"))
        .expect("pdf v2");

    let _ = update(
        &mut state,
        Message::RetourDocument(cle, Box::new(Message::RenderDone(rendu_v2))),
    );
    assert_eq!(
        state.espace.vues[&id_live].render.statut_live(),
        crate::app::state::StatutRenduLive::RenduPagesEnCours
    );

    let _ = update(
        &mut state,
        Message::RetourVue(
            id_live,
            Box::new(Message::PdfDocumentPret(empreinte_v2.clone(), Ok(pdf_v2))),
        ),
    );
    assert_eq!(
        state.espace.vues[&id_live].render.statut_live(),
        crate::app::state::StatutRenduLive::RenduPagesEnCours,
        "la fenêtre live ne doit pas afficher « À jour » avant l'image définitive"
    );
    let image_v2 = crate::typst::render::PageImage {
        width: 100,
        height: 140,
        pixels: vec![200; 100 * 140 * 4],
        hash: 322,
    };
    let rev_v2 = state.espace.vues[&id_live].render.revision;
    let _ = update(
        &mut state,
        Message::RetourVue(
            id_live,
            Box::new(Message::PageRendered(
                rev_v2,
                0,
                Some(image_v2),
                (0.0, 0.0, 1.0, 1.0),
                false,
            )),
        ),
    );
    assert_eq!(
        state.espace.vues[&id_live]
            .render
            .lecteur_empreinte
            .as_deref(),
        Some(empreinte_v2.as_str())
    );
    assert_eq!(
        state.espace.vues[&id_live].render.statut_live(),
        crate::app::state::StatutRenduLive::AJour
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn bascule_vers_rendu_multi_pages_synchronise_la_plage_et_attend_les_images() {
    let mut state = etat_isole();
    creer_un_projet(&mut state, "multi-pages-synchronise");
    let cle = state.cle_document().expect("document du projet");

    // Produire un document de plusieurs pages (deux sauts de page explicites -> 3 pages).
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::MouseClick(
            iced::Point::ORIGIN,
            0,
        )),
    );
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "# Introduction\n\nPremiere page.\n\n===\n\n# Deuxieme\n\nDeuxieme page.\n\n===\n\n# Troisieme\n\nTroisieme page.\n".into(),
        )),
    );

    let (entree, corr, _) = state.compilation_unit_avec_diagnostics();
    let rendu = crate::typst::render::compile(&state.document_dir(), &entree, &corr);
    assert!(rendu.errors.is_empty(), "{:?}", rendu.errors);
    let empreinte = rendu.content.clone();
    let doc = rendu.document.clone().expect("doc 3 pages");
    let total = crate::typst::render::page_count(&doc);
    assert!(
        total >= 3,
        "le document doit compter au moins 3 pages (ici {total})"
    );
    let pdf = crate::typst::render::pdf_du_document(&doc).expect("pdf 3 pages");

    // Basculer en rendu et simuler un `ViewportChanged(0, 0)` pré-compilation.
    let _ = update(&mut state, Message::ModeBasculer);
    let _ = update(
        &mut state,
        Message::ViewportChanged(
            0,
            0,
            iced::Rectangle::new(iced::Point::ORIGIN, iced::Size::new(500.0, 900.0)),
            None,
        ),
    );
    assert!(
        state.render.visible.is_none(),
        "un événement de taille avant compilation ne fige pas `visible` à (0, 0)"
    );

    let _ = update(
        &mut state,
        Message::RetourDocument(cle, Box::new(Message::RenderDone(rendu))),
    );
    let _ = update(
        &mut state,
        Message::PdfDocumentPret(empreinte.clone(), Ok(pdf)),
    );
    let visible = state.render.visible.expect("plage visible calculée");
    assert!(
        visible.1 >= 1,
        "la plage visible réelle couvre plus que la seule page 0 : {visible:?}"
    );
    assert_eq!(
        state.render.statut_live(),
        crate::app::state::StatutRenduLive::RenduPagesEnCours
    );

    // Sauter programmatiquement à la page 3 : `scroll`, `visible`, `visible_exact`
    // et la file de rasterisation doivent suivre immédiatement sans défilement manuel.
    let _ = crate::app::scroll_preview_to_page(&mut state, 2);
    let visible_apres_saut = state.render.visible.expect("plage après saut");
    assert!(
        state.render.scroll.1 > 0.0 && visible_apres_saut.0 <= 2 && visible_apres_saut.1 >= 2,
        "le saut de page doit mettre à jour le défilement et la plage visible : {:?}",
        visible_apres_saut
    );

    // Tant que la page 2 affichée est vide dans `page_cache`, le marqueur
    // ne doit jamais afficher « À jour ».
    assert_eq!(
        state.render.statut_live(),
        crate::app::state::StatutRenduLive::RenduPagesEnCours
    );

    // Rasteriser chaque page de la plage visible actuelle et livrer `PageRendered`.
    let rev = state.render.revision;
    let debut = visible_apres_saut.0;
    let fin = visible_apres_saut.1.min(total - 1);
    for idx in debut..=fin {
        let img = crate::typst::render::PageImage {
            width: 100,
            height: 140,
            pixels: vec![240; 100 * 140 * 4],
            hash: 500 + idx as u64,
        };
        let _ = update(
            &mut state,
            Message::PageRendered(rev, idx, Some(img), (0.0, 0.0, 1.0, 1.0), false),
        );
    }
    assert_eq!(
        state.render.statut_live(),
        crate::app::state::StatutRenduLive::AJour,
        "une fois toutes les pages visibles affichées, le marqueur passe à « À jour »"
    );
}

#[test]
#[ignore = "HOME jetable et TYPST_WRITER_TEST_ESPACE=1 exigés"]
fn edition_sans_retour_a_la_ligne_compile_toujours_le_contenu_exact() {
    let mut state = etat_isole();
    creer_un_projet(&mut state, "compile-sans-retour");
    let cle = state.cle_document().expect("document du projet");

    // 1. Saisie d'une amorce de balise personne sans saut de ligne, suivie
    // d'une acceptation de complétion (`replace_span`), puis bascule immédiate
    // en vue rendu sans jamais appuyer sur Entrée.
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::MouseClick(
            iced::Point::ORIGIN,
            0,
        )),
    );
    let _ = update(
        &mut state,
        Message::Editor(iced_code_editor::Message::Paste(
            "Texte avec {{p aug".into(),
        )),
    );
    let premier = state.espace.active;
    let suggestion = state
        .plugins
        .personnes
        .completion
        .as_ref()
        .and_then(|c| c.suggestions.first().map(|s| s.entree.cle.clone()))
        .expect("une suggestion de personne doit exister pour `{{p aug`");
    let avant_acceptation = state.compilation_fingerprint();

    let _ = update(&mut state, Message::PersonneCompletionAccepter(0));
    let texte_editeur = state.editor.content();
    assert!(
        texte_editeur.contains(&format!("{{{{p {suggestion}}}}}")),
        "l'éditeur doit contenir la balise complète : {texte_editeur:?}"
    );
    assert!(
        !texte_editeur.contains('\n'),
        "le test ne doit comporter aucun retour à la ligne : {texte_editeur:?}"
    );

    let apres_acceptation = state.compilation_fingerprint();
    assert_ne!(
        apres_acceptation, avant_acceptation,
        "l'empreinte de compilation doit refléter `replace_span` sans retour à la ligne"
    );
    let (entree_tag, corr_tag, _) = state.compilation_unit_avec_diagnostics();
    let nom_attendu = state
        .plugins
        .personnes
        .entrees
        .iter()
        .find(|e| e.cle == suggestion)
        .expect("entrée personne")
        .nom
        .clone();
    assert!(
        corr_tag.iter().any(|(_, c)| c.contains(&nom_attendu)) || entree_tag.contains(&nom_attendu),
        "le Typst compilé doit contenir « {nom_attendu} » dès l'insertion sans appuyer sur Entrée"
    );

    // Bascule directe vers le rendu : doit compiler cette version exacte.
    let _ = update(&mut state, Message::ModeBasculer);
    assert!(state.render.pending);
    let rendu_tag = crate::typst::render::compile(&state.document_dir(), &entree_tag, &corr_tag);
    assert!(rendu_tag.errors.is_empty(), "{:?}", rendu_tag.errors);
    assert_eq!(rendu_tag.content, apres_acceptation);
    let doc_tag = rendu_tag.document.clone().expect("doc rendu");
    let pdf_tag = crate::typst::render::pdf_du_document(&doc_tag).expect("pdf rendu");
    let _ = update(
        &mut state,
        Message::RetourDocument(cle.clone(), Box::new(Message::RenderDone(rendu_tag))),
    );
    let _ = update(
        &mut state,
        Message::PdfDocumentPret(apres_acceptation.clone(), Ok(pdf_tag)),
    );
    let img1 = crate::typst::render::PageImage {
        width: 100,
        height: 140,
        pixels: vec![210; 100 * 140 * 4],
        hash: 701,
    };
    let rev1 = state.render.revision;
    let _ = update(
        &mut state,
        Message::PageRendered(rev1, 0, Some(img1), (0.0, 0.0, 1.0, 1.0), false),
    );
    assert_eq!(
        state.render.statut_live(),
        crate::app::state::StatutRenduLive::AJour
    );

    // 2. En fenêtre scindée (live preview), la frappe caractère par caractère
    // sans aucun retour à la ligne (`\n`) doit faire passer le live en attente
    // puis compiler le texte exact après le délai de repos (`IDLE_DELAY_MS`).
    let _ = update(&mut state, Message::ModeBasculer);
    let _ = update(
        &mut state,
        Message::Scinder(iced::widget::pane_grid::Edge::Right),
    );
    let id_live = state.espace.active;
    let _ = update(&mut state, Message::ModeBasculer);
    let _ = update(&mut state, Message::VueChoisir(premier));
    assert_eq!(state.mode, crate::app::state::ModeVue::Edition);
    assert_eq!(state.espace.vues[&id_live].mode, ModeVue::Rendu);

    // Stabiliser le rendu live sur `apres_acceptation`.
    let rev_live1 = state.espace.vues[&id_live].render.revision;
    let _ = update(
        &mut state,
        Message::RetourVue(
            id_live,
            Box::new(Message::PageRendered(
                rev_live1,
                0,
                Some(crate::typst::render::PageImage {
                    width: 100,
                    height: 140,
                    pixels: vec![210; 100 * 140 * 4],
                    hash: 702,
                }),
                (0.0, 0.0, 1.0, 1.0),
                false,
            )),
        ),
    );
    assert_eq!(
        state.espace.vues[&id_live].render.statut_live(),
        crate::app::state::StatutRenduLive::AJour
    );

    for ch in " suite sans entree".chars() {
        let _ = update(
            &mut state,
            Message::Editor(iced_code_editor::Message::CharacterInput(ch)),
        );
    }
    assert!(
        !state.editor.content().contains('\n'),
        "toujours aucun retour à la ligne dans l'éditeur"
    );
    assert_eq!(
        state.espace.vues[&id_live].render.statut_live(),
        crate::app::state::StatutRenduLive::EnAttenteCompilation
    );

    // Déclencher les ticks jusqu'à expiration d'IDLE_DELAY_MS sans toucher Entrée.
    let _ = update(&mut state, Message::RenderTick);
    std::thread::sleep(std::time::Duration::from_millis(
        crate::app::state::IDLE_DELAY_MS + 60,
    ));
    let _ = update(&mut state, Message::RenderTick);
    assert!(
        state.espace.vues[&id_live].render.pending,
        "la compilation live doit démarrer sans retour à la ligne"
    );

    let _ = update(&mut state, Message::VueChoisir(id_live));
    let empreinte_v2 = state.compilation_fingerprint();
    let (entree_v2, corr_v2, _) = state.compilation_unit_avec_diagnostics();
    assert!(
        corr_v2.iter().any(|(_, c)| c.contains("suite sans entree"))
            || entree_v2.contains("suite sans entree"),
        "l'unité compilée live doit contenir la frappe sans Entrée"
    );
    let rendu_v2 = crate::typst::render::compile(&state.document_dir(), &entree_v2, &corr_v2);
    assert_eq!(rendu_v2.content, empreinte_v2);
    let doc_v2 = rendu_v2.document.clone().expect("doc v2");
    let pdf_v2 = crate::typst::render::pdf_du_document(&doc_v2).expect("pdf v2");
    let _ = update(&mut state, Message::VueChoisir(premier));
    let _ = update(
        &mut state,
        Message::RetourVue(id_live, Box::new(Message::RenderDone(rendu_v2))),
    );
    let _ = update(
        &mut state,
        Message::RetourVue(
            id_live,
            Box::new(Message::PdfDocumentPret(empreinte_v2.clone(), Ok(pdf_v2))),
        ),
    );
    let rev_live2 = state.espace.vues[&id_live].render.revision;
    let _ = update(
        &mut state,
        Message::RetourVue(
            id_live,
            Box::new(Message::PageRendered(
                rev_live2,
                0,
                Some(crate::typst::render::PageImage {
                    width: 100,
                    height: 140,
                    pixels: vec![220; 100 * 140 * 4],
                    hash: 703,
                }),
                (0.0, 0.0, 1.0, 1.0),
                false,
            )),
        ),
    );
    assert_eq!(
        state.espace.vues[&id_live].render.statut_live(),
        crate::app::state::StatutRenduLive::AJour
    );
}
