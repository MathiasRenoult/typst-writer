//! La traduction des réglages en en-tête Typst.
//!
//! C'est **le** métier de ce dossier : prendre ce qu'un humain a choisi dans
//! une fenêtre — une police, des marges, une numérotation — et l'écrire en un
//! gabarit que Typst comprend et applique au document entier.
//!
//! Deux vérités mesurées dans le compilateur décident de la forme :
//!
//! - un `#include` n'apporte **pas** ses règles au reste du document — ses
//!   `#set` sont sans effet après lui ; seul un gabarit, appliqué par
//!   `#show:`, enveloppe réellement le document ;
//! - c'est donc une fonction que produit ce fichier, et `main.typ` n'en
//!   reçoit que les deux lignes d'accroche.
//!
//! Une valeur invalide n'atteint jamais le document : elle est **omise**, et
//! c'est la mise en page elle-même qui dit le problème, champ par champ.

use super::modele::MiseEnPage;

/// Le fichier qui porte l'en-tête.
pub const FICHIER: &str = "mise-en-page.typ";

/// La fonction gabarit qu'il définit.
pub const FONCTION: &str = "mise-en-page";

/// La marge propre des pages liminaires (page de titre et pages de garde).
/// Elle ne suit pas les marges du corps : une couverture se compose à part.
pub const MARGE_PAGE_DE_GARDE: &str = "2cm";

/// Les deux lignes d'accroche, à placer en tête de `main.typ`.
pub fn accroche() -> String {
    format!("#import \"{FICHIER}\": {FONCTION}\n#show: {FONCTION}\n")
}

/// Traduit une mise en page en en-tête Typst.
pub fn generer(mise_en_page: &MiseEnPage) -> String {
    let mut out = String::new();

    out.push_str("// Généré par Typst Writer — la mise en page du document.\n");
    out.push_str("// Elle se règle dans l'application : ce fichier n'en est que la\n");
    out.push_str("// traduction, et se réécrit tout entier à chaque changement.\n\n");

    out.push_str(&format!("#let {FONCTION}(doc) = {{\n"));

    // Les guillemets sont ceux des normes : Typst ne retransforme pas ce
    // que la typographie a composé. En `lang: "fr"`, sa propre conversion
    // changerait tout — même les paires anglaises — en guillemets français.
    out.push_str("  set smartquote(enabled: false)\n");

    out.push_str(&page(mise_en_page));
    out.push_str(&texte(mise_en_page));
    out.push_str(&citations(mise_en_page));
    out.push_str(&notes(mise_en_page));
    out.push_str(&paragraphes(mise_en_page));
    out.push_str(&titres(mise_en_page));
    out.push_str(&figures(mise_en_page));
    out.push_str(&liens(mise_en_page));
    out.push_str(&scripts(mise_en_page));

    // La page de titre : une norme, née des métadonnées du document —
    // jamais du Typst caché dans `main.typ` (bug-report-7, point 8).
    if mise_en_page.page_de_titre {
        // Une page de titre sans aucune métadonnée ne doit pas laisser une
        // page blanche : c'est le cas d'un projet neuf, et l'auteur voit
        // alors la garde ou le sommaire comme première page utile.
        out.push_str(
            "  // La page de titre : les métadonnées du document.\n\
  let tw_titre = sys.inputs.at(\"titre\", default: \"\")\n\
  let tw_matiere = sys.inputs.at(\"matiere\", default: \"\")\n\
  let tw_auteur = sys.inputs.at(\"auteur\", default: \"\")\n\
  let tw_date = sys.inputs.at(\"date\", default: \"\")\n\
  if tw_titre != \"\" or tw_matiere != \"\" or tw_auteur != \"\" or tw_date != \"\" {\n\
    page(margin: 2cm, numbering: none, header: none, footer: none)[\n\
      #v(1fr)\n\
      #text(size: 1.5em, weight: \"bold\")[#tw_titre]\n\
      #v(0.5cm)\n\
      #text(size: 1.1em)[#tw_matiere]\n\
      #v(2cm)\n\
      #tw_auteur\n\
      #linebreak()\n\
      #tw_date\n\
      #v(1fr)\n\
    ]\n\
    pagebreak()\n\
    counter(page).update(1)\n\
  }\n",
        );
    }

    // Le sommaire : une norme comme le reste (bug-report-7, point 8).
    if mise_en_page.sommaire {
        out.push_str("  outline()\n  pagebreak()\n");
    }

    out.push_str("  doc\n}\n");
    out
}

/// La liste bibliographique : l'écart de ses notices, leur interligne, leur
/// taille et leur justification — en règles Typst, posées en tête du document.
///
/// Elle ne vit pas dans le gabarit : celui d'un projet ancien reste tel qu'il
/// était jusqu'à ce que l'auteur applique des normes. En tête de l'assemblage
/// compilé, la règle suit les normes à chaque rendu.
///
/// Typst espace ses notices comme des blocs entiers — la liste paraît trouée.
/// L'écart de `0.6em` sépare sans disperser. Il vaut aussi pour les styles
/// numérotés, dont les notices passent par une grille dont l'écart vient de
/// `par` : les deux sélecteurs sont posés, sinon la moitié des styles garde
/// le trou. Un champ vide (taille, interligne) n'émet aucune règle : la
/// notice suit alors le texte courant, comme avant.
pub fn regles_bibliographie(bibliographie: &super::modele::Bibliographie) -> String {
    let mesure = |valeur: &str| {
        let valeur = valeur.trim();
        super::modele::longueur_valide(valeur).then(|| valeur.to_string())
    };

    let mut regles = String::new();

    if let Some(ecart) = mesure(&bibliographie.espacement_entrees) {
        regles.push_str(&format!(
            "#show bibliography: set block(above: {ecart}, below: {ecart})\n#show bibliography: set par(spacing: {ecart})\n"
        ));
    }

    if let Some(interligne) = mesure(&bibliographie.interligne_entrees) {
        regles.push_str(&format!(
            "#show bibliography: set par(leading: {interligne})\n"
        ));
    }

    if let Some(taille) = mesure(&bibliographie.taille_entrees) {
        regles.push_str(&format!("#show bibliography: set text(size: {taille})\n"));
    }

    if !bibliographie.justifie_entrees {
        regles.push_str("#show bibliography: set par(justify: false)\n");
    }

    if regles.is_empty() {
        return String::new();
    }

    format!("// La liste bibliographique : ses notices.\n{regles}")
}

/// La page : son papier, ses marges, ses numéros.
fn page(mise_en_page: &MiseEnPage) -> String {
    let mut lignes = vec!["  set page(".to_string()];

    // Un format inconnu n'est pas écrit : Typst refuserait la page entière.
    match papier_typst(&mise_en_page.papier.format) {
        Some(papier) => lignes.push(format!("    paper: {papier},")),
        None => lignes.push("    paper: auto,".to_string()),
    }

    if mise_en_page.papier.orientation == "paysage" {
        lignes.push("    flipped: true,".to_string());
    }

    let marges = [
        ("top", &mise_en_page.marges.haut),
        ("bottom", &mise_en_page.marges.bas),
        ("left", &mise_en_page.marges.gauche),
        ("right", &mise_en_page.marges.droite),
    ];

    let marges: Vec<String> = marges
        .iter()
        .filter(|(_, valeur)| super::modele::longueur_valide(valeur))
        .map(|(cote, valeur)| format!("{cote}: {valeur}"))
        .collect();

    if !marges.is_empty() {
        lignes.push(format!("    margin: ({}),", marges.join(", ")));
    }

    // La distance du texte de l'en-tête et du pied de page dans la marge.
    // `header-ascent` et `footer-descent` sont exactement cela : la part
    // de la marge où le texte se rapproche (ou s'éloigne) du bord.
    for (champ, valeur) in [
        ("header-ascent", &mise_en_page.entete_pied.espace_entete),
        ("footer-descent", &mise_en_page.entete_pied.espace_pied),
    ] {
        if super::modele::longueur_valide(valeur) {
            lignes.push(format!("    {champ}: {valeur},"));
        }
    }

    if super::modele::couleur_valide(&mise_en_page.couleurs.fond) {
        lignes.push(format!(
            "    fill: rgb(\"{}\"),",
            mise_en_page.couleurs.fond
        ));
    }

    // L'en-tête et le pied de page rédigés : leurs trois places, et le
    // numéro qu'ils portent. S'ils ne disent rien, la numérotation de
    // toujours continue de parler.
    let entete_pied = entete_pied(mise_en_page);

    if !entete_pied.is_empty() {
        for ligne in entete_pied.lines() {
            lignes.push(ligne.to_string());
        }
    }

    // Le pied rédigé porte déjà son numéro : la numérotation de la page
    // ne se répéterait pas.
    let pied_redige = !mise_en_page.entete_pied.pied.est_vide();

    if mise_en_page.numerotation.actif && !pied_redige {
        lignes.push(format!(
            "    numbering: \"{}\",",
            forme_numerotation(&mise_en_page.numerotation.forme)
        ));
        lignes.push(format!(
            "    number-align: {},",
            alignement_numero(
                &mise_en_page.numerotation.alignement,
                &mise_en_page.numerotation.position
            )
        ));
    } else {
        lignes.push("    numbering: none,".to_string());
    }

    lignes.push("  )\n".to_string());
    lignes.join("\n")
}

/// Le texte courant : police, corps, langue, couleur.
fn texte(mise_en_page: &MiseEnPage) -> String {
    let mut proprietes = Vec::new();

    if let Some(police) = police_typst(&mise_en_page.texte.police) {
        proprietes.push(format!("    font: {police},"));
    }

    if super::modele::longueur_valide(&mise_en_page.texte.taille) {
        proprietes.push(format!("    size: {},", mise_en_page.texte.taille));
    }

    if !mise_en_page.texte.langue.is_empty() {
        proprietes.push(format!(
            "    lang: \"{}\",",
            echapper(&mise_en_page.texte.langue)
        ));
    }

    proprietes.push(format!(
        "    hyphenate: {},",
        if mise_en_page.texte.coupure {
            "true"
        } else {
            "false"
        }
    ));

    if super::modele::couleur_valide(&mise_en_page.couleurs.texte) {
        proprietes.push(format!(
            "    fill: rgb(\"{}\"),",
            mise_en_page.couleurs.texte
        ));
    }

    // La même typographie, posée deux fois et pour deux raisons.
    //
    // Le `set text` simple se lit à la portée d'élément : le moteur y
    // puise la langue de ses propres chaînes — le sommaire, la
    // bibliographie — que la portée de trame ne leur rend pas (elles
    // revenaient en anglais : bug-report-9, T1.2).
    //
    // Le `show text: set text` se lit sur les trames : c'est la seule
    // place qui l'emporte sur un `#set text` de l'assemblage (le
    // gabarit d'origine en portait un, la police ne changeait
    // jamais : bug-report-9, T1.4).
    //
    // Il ne reprend **pas** la couleur de base : un `#text(fill: …)` écrit
    // dans le document serait écrasé par cette règle, et les passages
    // colorés reviendraient noirs (BUG-004). La couleur du corps reste sur
    // le `set text` de portée d'élément, qui laisse l'explicite gagner.
    let proprietes_show = proprietes
        .iter()
        .filter(|propriete| !propriete.trim_start().starts_with("fill:"))
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    let proprietes = proprietes.join("\n");

    format!("  set text(\n{proprietes}\n  )\n  show text: set text(\n{proprietes_show}\n  )\n",)
}

/// Les paragraphes : justification, interligne, espacement, retrait.
fn paragraphes(mise_en_page: &MiseEnPage) -> String {
    let mut lignes = vec!["  set par(".to_string()];

    lignes.push(format!(
        "    justify: {},",
        if mise_en_page.texte.justification {
            "true"
        } else {
            "false"
        }
    ));

    // Les deux réglages nouveaux remplacent l'espacement historique : dès
    // qu'un côté est nommé, l'écart entre deux paragraphes est porté par le
    // bloc du paragraphe, pas par `par.spacing` — sinon les deux s'ajoutent.
    let avant = (!mise_en_page.texte.espacement_avant.trim().is_empty())
        .then_some(mise_en_page.texte.espacement_avant.as_str())
        .filter(|valeur| super::modele::longueur_valide(valeur))
        .or(Some(mise_en_page.texte.espacement.as_str())
            .filter(|valeur| super::modele::longueur_valide(valeur)));
    let apres = (!mise_en_page.texte.espacement_apres.trim().is_empty())
        .then_some(mise_en_page.texte.espacement_apres.as_str())
        .filter(|valeur| super::modele::longueur_valide(valeur))
        .or(Some(mise_en_page.texte.espacement.as_str())
            .filter(|valeur| super::modele::longueur_valide(valeur)));
    let espacement_par_bloc = !mise_en_page.texte.espacement_avant.trim().is_empty()
        || !mise_en_page.texte.espacement_apres.trim().is_empty();

    for (champ, valeur) in [
        ("leading", mise_en_page.texte.interligne.as_str()),
        (
            "spacing",
            if espacement_par_bloc {
                "0pt"
            } else {
                mise_en_page.texte.espacement.as_str()
            },
        ),
        ("first-line-indent", mise_en_page.texte.retrait.as_str()),
    ] {
        if super::modele::longueur_valide(valeur) {
            lignes.push(format!("    {champ}: {valeur},"));
        }
    }

    lignes.push("  )\n".to_string());

    // L'interligne des listes est un réglage propre : le texte courant garde
    // son interligne, les puces et les numéros prennent le leur. `list` et
    // `enum` sont deux éléments distincts dans Typst.
    if super::modele::longueur_valide(&mise_en_page.texte.interligne_listes) {
        let interligne = mise_en_page.texte.interligne_listes.as_str();
        lignes.push(format!("  show list: set par(leading: {interligne})\n"));
        lignes.push(format!("  show enum: set par(leading: {interligne})\n"));
    }

    // Une liste est un bloc : sans cette règle, Typst ne met aucun écart
    // au-dessus ni au-dessous, et deux paragraphes se retrouvent collés à
    // une liste numérotée. Par défaut, on reprend l'espace des paragraphes ;
    // les deux champs propres aux listes permettent de l'ajuster sans
    // toucher aux paragraphes.
    let listes_avant = (!mise_en_page.texte.espacement_listes_avant.trim().is_empty())
        .then_some(mise_en_page.texte.espacement_listes_avant.as_str())
        .filter(|valeur| super::modele::longueur_valide(valeur))
        .or(avant);
    let listes_apres = (!mise_en_page.texte.espacement_listes_apres.trim().is_empty())
        .then_some(mise_en_page.texte.espacement_listes_apres.as_str())
        .filter(|valeur| super::modele::longueur_valide(valeur))
        .or(apres);

    if listes_avant.is_some() || listes_apres.is_some() {
        let mut regles = Vec::new();
        if let Some(valeur) = listes_avant {
            regles.push(format!("above: {valeur}"));
        }
        if let Some(valeur) = listes_apres {
            regles.push(format!("below: {valeur}"));
        }
        let regles = regles.join(", ");
        lignes.push(format!("  show list: set block({regles})\n"));
        lignes.push(format!("  show enum: set block({regles})\n"));
    }

    if espacement_par_bloc {
        let avant = avant.unwrap_or("0pt");
        let apres = apres.unwrap_or("0pt");
        // Un paragraphe n'est plus un bloc dans Typst : `set block` sur
        // `par` n'a aucun effet. On l'enveloppe donc explicitement, et le
        // couple avant/après porte réellement l'écart demandé.
        lignes.push(format!(
            "  show par: it => block(above: {avant}, below: {apres}, it)\n"
        ));
    }

    lignes.join("\n")
}

/// L'apparence des blocs de citation.
///
/// Typst les compose par défaut avec un retrait de `1em` et le texte courant.
/// Une norme peut choisir la famille, la taille, la couleur, le retrait à
/// gauche et l'italique ; chaque champ vide laisse le défaut intact.
/// Les notes de bas de page : leur repère, leur texte, leur filet.
///
/// Le repère n'est écrit que si le motif est **lisible par le moteur** — un
/// motif refusé casserait la compilation entière, alors qu'un repère par
/// défaut ne casse rien. Les autres champs suivent la même règle : vide, ou
/// invalide, aucune règle n'est émise.
fn notes(mise_en_page: &MiseEnPage) -> String {
    let notes = &mise_en_page.notes;
    let mesure = |valeur: &str| {
        let valeur = valeur.trim();
        super::modele::longueur_valide(valeur).then(|| valeur.to_string())
    };

    let mut out = String::new();

    let repere = notes.numerotation.trim();
    if !repere.is_empty() && repere.parse::<typst::model::NumberingPattern>().is_ok() {
        out.push_str(&format!(
            "  set footnote(numbering: \"{}\")\n",
            echapper(repere)
        ));
    }

    // La note elle-même : son filet, sa distance au corps, son retrait.
    let mut reglages = Vec::new();

    let filet = notes.separateur.trim();
    if filet == "aucun" {
        reglages.push("separator: none".to_string());
    } else if let Some(filet) = mesure(filet) {
        reglages.push(format!("separator: line(length: {filet})"));
    }

    if let Some(espace) = mesure(&notes.espace_avant) {
        reglages.push(format!("clearance: {espace}"));
    }

    if let Some(retrait) = mesure(&notes.retrait) {
        reglages.push(format!("indent: {retrait}"));
    }

    if !reglages.is_empty() {
        out.push_str(&format!("  set footnote.entry({})\n", reglages.join(", ")));
    }

    // La taille et l'interligne se posent **dans** la note, pas sur son
    // élément : le `show text: set text` du corps, écrit par `fn texte`,
    // s'applique aux trames et écraserait un simple `set` sur l'entrée.
    let mut interieur = Vec::new();

    if let Some(taille) = mesure(&notes.taille) {
        interieur.push(format!("show text: set text(size: {taille})"));
    }

    if let Some(interligne) = mesure(&notes.interligne) {
        interieur.push(format!("show par: set par(leading: {interligne})"));
    }

    if !interieur.is_empty() {
        out.push_str(&format!(
            "  show footnote.entry: it => {{\n    {}\n    it\n  }}\n",
            interieur.join("\n    ")
        ));
    }

    out
}

/// L'apparence des blocs de citation.
///
/// Typst les compose par défaut avec un retrait de `1em` et le texte courant.
/// Une norme peut choisir la famille, la taille, la couleur, le retrait à
/// gauche et l'italique ; chaque champ vide laisse le défaut intact.
fn citations(mise_en_page: &MiseEnPage) -> String {
    let citations = &mise_en_page.citations;
    let mut out = String::new();
    let mut proprietes = Vec::new();

    if let Some(police) = police_typst(&citations.police) {
        proprietes.push(format!("font: {police}"));
    }
    if super::modele::longueur_valide(&citations.taille) {
        proprietes.push(format!("size: {}", citations.taille));
    }
    if super::modele::couleur_valide(&citations.couleur) {
        proprietes.push(format!("fill: rgb(\"{}\")", citations.couleur));
    }
    if citations.italique {
        proprietes.push("style: \"italic\"".to_string());
    }

    if !proprietes.is_empty() {
        out.push_str(&format!(
            "  show quote.where(block: true): set text({})\n",
            proprietes.join(", ")
        ));
    }

    if super::modele::longueur_valide(&citations.decalage) {
        out.push_str(&format!(
            "  show quote.where(block: true): set pad(left: {})\n",
            citations.decalage
        ));
    }

    if super::modele::longueur_valide(&citations.interligne) {
        out.push_str(&format!(
            "  show quote.where(block: true): set par(leading: {})\n",
            citations.interligne
        ));
    }

    let avant = (!citations.espacement_avant.trim().is_empty())
        .then_some(citations.espacement_avant.as_str())
        .filter(|valeur| super::modele::longueur_valide(valeur));
    let apres = (!citations.espacement_apres.trim().is_empty())
        .then_some(citations.espacement_apres.as_str())
        .filter(|valeur| super::modele::longueur_valide(valeur));

    if avant.is_some() || apres.is_some() {
        let mut regles = Vec::new();
        if let Some(avant) = avant {
            regles.push(format!("above: {avant}"));
        }
        if let Some(apres) = apres {
            regles.push(format!("below: {apres}"));
        }
        out.push_str(&format!(
            "  show quote.where(block: true): set block({})\n",
            regles.join(", ")
        ));
    }

    out
}

/// Les polices prioritaires par script.
///
/// Typst choisit ses glyphes dans la liste de la police, mais une famille
/// latine peut aussi porter quelques caractères grecs et l'hébreu tomber
/// dans le mauvais visage. Deux règles de script rendent le choix explicite :
/// elles ne touchent qu'aux caractères du script visé, et seulement quand une
/// famille est nommée dans les normes.
fn scripts(mise_en_page: &MiseEnPage) -> String {
    let mut out = String::new();

    for (nom, police, motif) in [
        (
            "hébreu",
            mise_en_page.texte.police_hebreu.as_str(),
            "[\\p{Hebrew}]",
        ),
        (
            "grec",
            mise_en_page.texte.police_grecque.as_str(),
            "[\\p{Greek}]",
        ),
    ] {
        if let Some(police) = police_typst(police) {
            out.push_str(&format!(
                "  // Police prioritaire pour le script {nom}.\n  show regex(\"{motif}\"): set text(font: {police})\n"
            ));
        }
    }

    out
}

/// Les figures : le libellé de la légende, sa numérotation, son style.
///
/// C'est la demande 23 de `bug-report-7.md` : « fig., Figure, ou autre
/// chose », le type de numérotation, gras ou italique. Vide partout =
/// les défauts de Typst, rien ne bouge pour qui ne règle rien.
fn figures(mise_en_page: &MiseEnPage) -> String {
    let mut out = String::new();
    let mut regles = Vec::new();

    if !mise_en_page.numerotation_figures.trim().is_empty() {
        regles.push(format!(
            "numbering: \"{}\"",
            echapper(mise_en_page.numerotation_figures.trim())
        ));
    }
    if !mise_en_page.legende_prefixe.trim().is_empty() {
        regles.push(format!(
            "supplement: [{}]",
            mise_en_page.legende_prefixe.trim()
        ));
    }
    if !regles.is_empty() {
        out.push_str(&format!("  set figure({})\n", regles.join(", ")));
    }

    match mise_en_page.legende_style.trim() {
        "gras" => out.push_str("  show figure.caption: set text(weight: \"bold\")\n"),
        "italique" => out.push_str("  show figure.caption: set text(style: \"italic\")\n"),
        _ => {}
    }

    out
}

/// Les titres : numérotation, casse, corps par niveau, police, gras.
fn titres(mise_en_page: &MiseEnPage) -> String {
    let mut out = String::new();
    let titres = &mise_en_page.titres;

    if titres.numerotation.trim().is_empty() {
        out.push_str("  set heading(numbering: none)\n");
    } else {
        out.push_str(&format!(
            "  set heading(numbering: \"{}\")\n",
            echapper(titres.numerotation.trim())
        ));
    }

    // Les deux nouveaux réglages globaux, avec l'ancien `espacement` comme
    // repli : un côté vide ne fait pas disparaître l'autre.
    let global_avant_nouveau = (!titres.espacement_avant.trim().is_empty())
        .then_some(titres.espacement_avant.as_str())
        .filter(|valeur| super::modele::longueur_valide(valeur));
    let global_apres_nouveau = (!titres.espacement_apres.trim().is_empty())
        .then_some(titres.espacement_apres.as_str())
        .filter(|valeur| super::modele::longueur_valide(valeur));
    let ancien_global =
        Some(titres.espacement.as_str()).filter(|valeur| super::modele::longueur_valide(valeur));
    let global_avant = global_avant_nouveau.or(ancien_global);
    let global_apres = global_apres_nouveau.or(ancien_global);

    if global_avant.is_some() || global_apres.is_some() {
        // L'espacement d'un titre n'est pas un réglage de `heading` mais de
        // son bloc : c'est le compilateur qui le dit, et il a raison.
        out.push_str(&format!(
            "  show heading: set block(above: {}, below: {})\n",
            global_avant.unwrap_or("0pt"),
            global_apres.unwrap_or("0pt")
        ));
    }

    // NORMS-04-02 : chaque niveau porte ses réglages, s'ils existent.
    for (niveau, taille) in [
        (1, &titres.taille_1),
        (2, &titres.taille_2),
        (3, &titres.taille_3),
        (4, &titres.taille_4),
        (5, &titres.taille_5),
        (6, &titres.taille_6),
    ] {
        let mut regles = Vec::new();

        if super::modele::longueur_valide(taille) {
            regles.push(format!("size: {taille}"));
        }

        // La graisse par niveau gagne sur le réglage global.
        let gras_niveau = match niveau {
            1 => titres.gras_1,
            2 => titres.gras_2,
            3 => titres.gras_3,
            4 => titres.gras_4,
            5 => titres.gras_5,
            _ => titres.gras_6,
        };
        // Le gras s'écrit **dans les deux sens** : sans `weight:
        // "regular"`, le gras par défaut des titres Typst survit à sa
        // désactivation (bug-report-9, T1.2).
        let gras = gras_niveau.unwrap_or(titres.gras);
        regles.push(format!(
            "weight: \"{}\"",
            if gras { "bold" } else { "regular" }
        ));

        // L'italique et le souligné par niveau.
        let italique_niveau = match niveau {
            1 => titres.italique_1,
            2 => titres.italique_2,
            3 => titres.italique_3,
            4 => titres.italique_4,
            5 => titres.italique_5,
            _ => titres.italique_6,
        };
        if italique_niveau.unwrap_or(false) {
            regles.push("style: \"italic\"".to_string());
        }
        let souligne_niveau = match niveau {
            1 => titres.souligne_1,
            2 => titres.souligne_2,
            3 => titres.souligne_3,
            4 => titres.souligne_4,
            5 => titres.souligne_5,
            _ => titres.souligne_6,
        };
        if souligne_niveau.unwrap_or(false) {
            out.push_str(&format!(
                "  show heading.where(level: {niveau}): it => underline(it)\n"
            ));
        }

        // La couleur par niveau gagne sur la couleur globale de titres.
        let couleur_niveau = match niveau {
            1 => titres.couleur_1.as_deref(),
            2 => titres.couleur_2.as_deref(),
            3 => titres.couleur_3.as_deref(),
            4 => titres.couleur_4.as_deref(),
            5 => titres.couleur_5.as_deref(),
            _ => titres.couleur_6.as_deref(),
        };
        let couleur = couleur_niveau
            .filter(|c| super::modele::couleur_valide(c))
            .unwrap_or(&mise_en_page.couleurs.titres);
        if super::modele::couleur_valide(couleur) {
            regles.push(format!("fill: rgb(\"{}\")", couleur));
        }

        if !regles.is_empty() {
            // Le réglage se pose **sur les trames de texte** du titre, en
            // dedans de la typographie générale : c'est la seule place qui
            // l'emporte — la taille comme la couleur, sans quoi la
            // typographie du texte les écrasait (bug-report-9, T1.2).
            out.push_str(&format!(
                "  show heading.where(level: {niveau}): it => {{\n    show text: set text({})\n    it\n  }}\n",
                regles.join(", ")
            ));
        }

        // L'espacement par niveau : les deux réglages nouveaux, puis
        // l'ancien espacement du niveau, puis les réglages globaux.
        let espacement_niveau = match niveau {
            1 => titres.espacement_1.as_deref(),
            2 => titres.espacement_2.as_deref(),
            3 => titres.espacement_3.as_deref(),
            4 => titres.espacement_4.as_deref(),
            5 => titres.espacement_5.as_deref(),
            _ => titres.espacement_6.as_deref(),
        };
        let avant_niveau = match niveau {
            1 => titres.espacement_avant_1.as_deref(),
            2 => titres.espacement_avant_2.as_deref(),
            3 => titres.espacement_avant_3.as_deref(),
            4 => titres.espacement_avant_4.as_deref(),
            5 => titres.espacement_avant_5.as_deref(),
            _ => titres.espacement_avant_6.as_deref(),
        };
        let apres_niveau = match niveau {
            1 => titres.espacement_apres_1.as_deref(),
            2 => titres.espacement_apres_2.as_deref(),
            3 => titres.espacement_apres_3.as_deref(),
            4 => titres.espacement_apres_4.as_deref(),
            5 => titres.espacement_apres_5.as_deref(),
            _ => titres.espacement_apres_6.as_deref(),
        };
        // L'ancien espacement par niveau ne sert que de repli : les champs
        // nouveaux, par niveau ou globaux, priment dès qu'ils sont remplis.
        let ancien_niveau = espacement_niveau.filter(|e| super::modele::longueur_valide(e));
        // Un réglage **nouveau** explicite gagne sur l'ancien : sinon une
        // norme qui porte déjà `espacement_1 = "6pt"` (le cas des documents
        // existants) continuerait d'imposer 6pt à tous les niveaux et le
        // champ global nouvellement rempli resterait sans effet.
        let avant = avant_niveau
            .filter(|e| super::modele::longueur_valide(e))
            .or(global_avant_nouveau)
            .or(ancien_niveau)
            .or(ancien_global);
        let apres = apres_niveau
            .filter(|e| super::modele::longueur_valide(e))
            .or(global_apres_nouveau)
            .or(ancien_niveau)
            .or(ancien_global);
        if avant.is_some() || apres.is_some() {
            out.push_str(&format!(
                "  show heading.where(level: {niveau}): set block(above: {}, below: {})\n",
                avant.unwrap_or("0pt"),
                apres.unwrap_or("0pt")
            ));
        }

        // La casse par niveau gagne sur la casse globale.
        let casse_niveau = match niveau {
            1 => titres.casse_1.as_deref(),
            2 => titres.casse_2.as_deref(),
            3 => titres.casse_3.as_deref(),
            4 => titres.casse_4.as_deref(),
            5 => titres.casse_5.as_deref(),
            _ => titres.casse_6.as_deref(),
        };
        let casse = casse_niveau.unwrap_or(&titres.casse);
        match casse {
            "majuscules" => out.push_str(&format!(
                "  show heading.where(level: {niveau}): it => upper(it)\n"
            )),
            "minuscules" => out.push_str(&format!(
                "  show heading.where(level: {niveau}): it => lower(it)\n"
            )),
            "petites-majuscules" => out.push_str(&format!(
                "  show heading.where(level: {niveau}): it => smallcaps(it)\n"
            )),
            _ => {}
        }
    }

    // La casse globale s'applique aux niveaux sans casse propre.
    if titres.casse_1.is_none()
        && titres.casse_2.is_none()
        && titres.casse_3.is_none()
        && titres.casse_4.is_none()
        && titres.casse_5.is_none()
        && titres.casse_6.is_none()
    {
        match titres.casse.as_str() {
            "majuscules" => out.push_str("  show heading: it => upper(it)\n"),
            "minuscules" => out.push_str("  show heading: it => lower(it)\n"),
            "petites-majuscules" => out.push_str("  show heading: it => smallcaps(it)\n"),
            _ => {}
        }
    }

    out.push('\n');
    out
}

/// L'en-tête et le pied de page : leurs trois places, et la forme du
/// numéro.
///
/// `{page}` devient le numéro courant, `{pages}` le nombre de pages —
/// tous deux dans la forme choisie (`1`, `a`, `A`, `i`, `I`, `α`, `א`,
/// celles que Typst sait composer). Le texte du voisinage est du texte :
/// « p. {page} » donne « p. 3 », « page {page} sur {pages} » donne
/// « page 3 sur 12 ».
/// Les images d'un lieu : `![…](chemin)` sort en marqueurs, et les
/// chemins sont gardés à part — l'échappement les défigurerait.
fn extraire_images(texte: &str, images: &mut Vec<String>) -> String {
    let mut out = String::new();
    let mut reste = texte;
    while let Some(ouvrante) = reste.find("![") {
        out.push_str(&reste[..ouvrante]);
        reste = &reste[ouvrante + 2..];
        let Some(fermante) = reste.find("](") else {
            out.push_str("![");
            continue;
        };
        let legende = &reste[..fermante].to_string();
        reste = &reste[fermante + 2..];
        let Some(fin) = reste.find(')') else {
            out.push_str("![");
            out.push_str(legende);
            out.push_str("](");
            continue;
        };
        let chemin = reste[..fin].trim().to_string();
        reste = &reste[fin + 1..];
        // Un chemin vide n'est rien : pas de marqueur, pas d'image — et
        // surtout pas un `#image("")` qui casserait tout le document.
        if chemin.is_empty() {
            continue;
        }
        let rang = images.len();
        images.push(chemin);
        out.push_str(&format!("\u{5}{rang}\u{5}"));
    }
    out.push_str(reste);
    out
}

/// Les clés de quick parts qui restent — `{directeur}`, `{matiere}` —
/// deviennent des lectures `sys.inputs` (bug-report-8, T4.1) : toute
/// métadonnée de l'auteur se rend, pas seulement les quelques noms que la
/// maison connaissait par cœur.
fn traduire_les_cles(texte: &str) -> String {
    let mut out = String::new();
    let mut reste = texte;

    while let Some(debut) = reste.find('{') {
        let apres = &reste[debut + 1..];
        let Some(fin) = apres.find('}') else {
            break;
        };
        let cle = &apres[..fin];

        // Une clé tient en un mot : autre chose est du texte, qui garde
        // ses accolades.
        if cle.is_empty() || cle.contains(['{', ' ', '\n', '\t']) {
            out.push_str(&reste[..debut + 1]);
            reste = apres;
            continue;
        }

        let echappee = cle.replace('\\', "\\\\").replace('"', "\\\"");
        out.push_str(&reste[..debut]);
        out.push_str(&format!("#sys.inputs.at(\"{echappee}\", default: \"\")"));
        reste = &apres[fin + 1..];
    }

    out.push_str(reste);
    out
}

fn entete_pied(mise_en_page: &MiseEnPage) -> String {
    let entete_pied = &mise_en_page.entete_pied;

    // Le repère des notes qui repart à un sur chaque page : le compteur se
    // remet à zéro au début de chaque en-tête — c'est la voie que Typst
    // documente pour une relance par page. Même sans en-tête rédigé, il faut
    // alors une en-tête pour porter ce geste.
    let relance = if mise_en_page.notes.relance_par_page {
        "context { counter(footnote).update(0) }"
    } else {
        ""
    };

    if entete_pied.entete.est_vide() && entete_pied.pied.est_vide() && relance.is_empty() {
        return String::new();
    }

    let forme = entete_pied.numerotation.trim();
    let forme = if forme.is_empty() { "1" } else { forme };

    // La hauteur des images, en % de la zone : bornée pour qu'une image
    // ne déborde jamais de sa place (bug-report-8, T4.4).
    let hauteur = entete_pied
        .images_hauteur
        .trim()
        .trim_end_matches('%')
        .parse::<u32>()
        .ok()
        .map(|n| n.clamp(1, 100))
        .unwrap_or(80);

    /// Un lieu — gauche, centre, droite — composé : `{page}` et `{pages}`
    /// prennent leur place dans le texte, le reste est du texte.
    fn lieu(texte: &str, forme: &str, hauteur: u32) -> String {
        /// Le texte d'un lieu est du texte : les caractères qui signifient
        /// quelque chose pour Typst s'échappent, le reste ne bouge pas.
        fn echapper(texte: &str) -> String {
            let mut out = String::new();

            for caractere in texte.chars() {
                if matches!(caractere, '\\' | '[' | ']' | '#' | '$' | '_' | '*') {
                    out.push('\\');
                }

                out.push(caractere);
            }

            out
        }

        let mut out = String::new();

        for (rang, morceau) in texte.split("{page}").enumerate() {
            if rang > 0 {
                out.push_str(&format!("#context counter(page).display(\"{forme}\")"));
            }

            let morceau = morceau.replace("{pages}", "\\x00");
            // Les Quick Parts — NORMS-11 : des marqueurs que l'échappement
            // ne touche pas, remplacés après coup par du code Typst.
            let morceau = morceau.replace("{document}", "\u{1}");
            let morceau = morceau.replace("{date}", "\u{2}");
            let morceau = morceau.replace("{auteur}", "\u{3}");
            let morceau = morceau.replace("{projet}", "\u{4}");
            let morceau = morceau.replace("{titre}", "\u{7}");

            // Les images de l'en-tête — `![…](chemin)`, à l'échelle d'un
            // logo. Le chemin est tiré AVANT l'échappement, qui le
            // défigurerait.
            let mut images = Vec::new();
            let morceau = extraire_images(&morceau, &mut images);

            for (rang, morceau) in morceau.split("\\x00").enumerate() {
                if rang > 0 {
                    out.push_str(&format!(
                        "#context numbering(\"{forme}\", ..counter(page).final())"
                    ));
                }

                // On échappe le texte, puis on replace les marqueurs par
                // leur code Typst — non échappé, c'est du code. Chaque
                // quick part lit `sys.inputs` : les clés de métadonnées de
                // l'auteur rendent comme les nôtres (bug-report-8, T4.1).
                let texte_echappe = echapper(morceau);
                let texte_echappe =
                    texte_echappe.replace("\u{1}", "#sys.inputs.at(\"document\", default: \"\")");
                let texte_echappe = texte_echappe.replace(
                    "\u{2}",
                    "#sys.inputs.at(\"date\", default: datetime.today().display())",
                );
                let texte_echappe =
                    texte_echappe.replace("\u{3}", "#sys.inputs.at(\"auteur\", default: \"\")");
                let texte_echappe =
                    texte_echappe.replace("\u{4}", "#sys.inputs.at(\"projet\", default: \"\")");
                let texte_echappe = texte_echappe.replace(
                    "\u{7}",
                    "#context { let t = sys.inputs.at(\"titre\", default: none); \
                     if t != none { t } else { \
                     let q = query(heading.where(level: 1)); \
                     if q.len() > 0 { q.first().body } } }",
                );
                let texte_echappe = traduire_les_cles(&texte_echappe);
                let mut texte_echappe = texte_echappe;
                for (rang, chemin) in images.iter().enumerate() {
                    texte_echappe = texte_echappe.replace(
                        &format!("\u{5}{rang}\u{5}"),
                        &format!(
                            "#image(\"{}\", height: {hauteur}%)",
                            chemin.replace('\\', "\\\\").replace('"', "\\\"")
                        ),
                    );
                }

                out.push_str(&texte_echappe);
            }
        }

        out
    }

    let grille = |empl: &crate::mise_en_page::modele::Emplacement| -> String {
        format!(
            "grid(columns: (1fr, 1fr, 1fr), align: (left, center, right), [{gauche}], [{centre}], [{droite}])",
            gauche = lieu(&empl.gauche, forme, hauteur),
            centre = lieu(&empl.centre, forme, hauteur),
            droite = lieu(&empl.droite, forme, hauteur),
        )
    };

    let mut out = String::new();

    if !entete_pied.entete.est_vide() || !relance.is_empty() {
        let contenu = match (entete_pied.entete.est_vide(), relance.is_empty()) {
            (false, true) => grille(&entete_pied.entete),
            (true, false) => format!("{{ {relance} }}"),
            (false, false) => format!("{{ {}; {relance} }}", grille(&entete_pied.entete)),
            (true, true) => unreachable!("aucun en-tête à poser"),
        };
        out.push_str(&format!("    header: align(center, {contenu}),\n"));
    }

    if !entete_pied.pied.est_vide() {
        out.push_str(&format!(
            "    footer: align(center, {}),\n",
            grille(&entete_pied.pied)
        ));
    }

    out
}

/// Les liens : leur couleur. Le gras et l'italique, quand ils ont la leur.
fn liens(mise_en_page: &MiseEnPage) -> String {
    let mut out = String::new();

    // Le gras, l'italique et les liens ont leur couleur quand elle est
    // dite ; vides, ils gardent celle du texte.
    //
    // Les règles sont **imbriquées** dans le contenu, comme les styles de
    // titres : un `show text: set` intérieur l'emporte sur celui du corps,
    // posé par `fn texte` — à plat, la couleur du texte écrasait la leur
    // et les couleurs de style ne changeaient rien au rendu.
    for (selecteur, couleur) in [
        ("strong", &mise_en_page.couleurs.gras),
        ("emph", &mise_en_page.couleurs.italique),
        ("link", &mise_en_page.couleurs.liens),
    ] {
        if super::modele::couleur_valide(couleur) {
            out.push_str(&format!(
                "  show {selecteur}: it => {{ show text: set text(fill: rgb(\"{couleur}\")); it }}\n"
            ));
        }
    }

    out
}

/// Le papier, dans les mots de Typst.
fn papier_typst(format: &str) -> Option<String> {
    match format.trim().to_lowercase().as_str() {
        "a3" | "a4" | "a5" | "a6" | "b4" | "b5" | "letter" | "legal" | "business-card" => {
            Some(format!("\"{format}\""))
        }
        _ => None,
    }
}

/// La forme de numérotation, dans les mots de Typst.
fn forme_numerotation(forme: &str) -> String {
    // Un schéma libre se passe tel quel — « 1 », « I », « 1.1 », « 1) » —
    // c'est Typst qui compose (bug-report-9 : la liste blanche écrasait
    // tout schéma libre en « 1 »).
    let forme = forme.trim();

    if forme.is_empty() {
        "1".to_string()
    } else {
        forme.to_string()
    }
}

/// L'alignement d'un numéro de page : `center + bottom` et pareils.
fn alignement_numero(alignement: &str, position: &str) -> String {
    let horizontal = match alignement {
        "gauche" => "left",
        "droite" => "right",
        _ => "center",
    };

    let vertical = if position == "haut" { "top" } else { "bottom" };

    format!("{horizontal} + {vertical}")
}

/// Une police, ou plusieurs, dans les mots de Typst.
///
/// Plusieurs se séparent par des virgues : la seconde sert à ce que la
/// première ne sait pas écrire — un grec dans un texte latin, par exemple.
fn police_typst(polices: &str) -> Option<String> {
    let polices: Vec<&str> = polices
        .split(',')
        .map(str::trim)
        .filter(|police| !police.is_empty())
        .collect();

    match polices.len() {
        0 => None,
        1 => Some(format!("\"{}\"", echapper(polices[0]))),
        _ => Some(format!(
            "({})",
            polices
                .iter()
                .map(|police| format!("\"{}\"", echapper(police)))
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// Les guillemets et antislashs d'une chaîne, échappés pour Typst.
fn echapper(texte: &str) -> String {
    texte.replace('\\', "\\\\").replace('"', "\\\"")
}

#[cfg(test)]
mod tests {

    use super::*;
    use crate::typst::render::compile;
    use std::path::PathBuf;
    use std::sync::Arc;
    use typst::layout::{Frame, FrameItem};
    use typst_layout::PagedDocument;

    /// Compile un document qui accroche un en-tête, et renvoie le document.
    fn documenter(mise_en_page: &MiseEnPage, corps: &str) -> Arc<PagedDocument> {
        let root = PathBuf::from("/projet");
        let entry = format!("{}{corps}", accroche());
        let overrides = vec![(root.join(FICHIER), generer(mise_en_page))];

        let outcome = compile(&root, &entry, &overrides);

        assert!(
            outcome.errors.is_empty(),
            "l'en-tête ne compile pas : {:?}",
            outcome
                .errors
                .iter()
                .map(|erreur| erreur.message.clone())
                .collect::<Vec<_>>()
        );

        outcome.document.expect("un document")
    }

    /// Le texte réellement composé, avec la couleur de chaque trait.
    fn composer(document: &PagedDocument) -> Vec<(String, String)> {
        fn marcher(frame: &Frame, out: &mut Vec<(String, String)>) {
            for (_, item) in frame.items() {
                match item {
                    FrameItem::Text(text) => {
                        out.push((text.text.to_string(), format!("{:?}", text.fill)));
                    }
                    FrameItem::Group(group) => marcher(&group.frame, out),
                    _ => {}
                }
            }
        }

        let mut out = Vec::new();

        for page in document.pages() {
            marcher(&page.frame, &mut out);
        }

        out
    }

    /// Les positions verticales du texte réellement composé — pour vérifier
    /// qu'un espacement de titre déplace bien le corps, pas seulement la
    /// chaîne Typst générée.
    fn positions_du_texte(document: &PagedDocument) -> Vec<(String, f64)> {
        fn marcher(frame: &Frame, offset: typst::layout::Point, out: &mut Vec<(String, f64)>) {
            for (point, item) in frame.items() {
                let position = typst::layout::Point::new(offset.x + point.x, offset.y + point.y);
                match item {
                    FrameItem::Text(text) => {
                        out.push((text.text.to_string(), position.y.to_pt()));
                    }
                    FrameItem::Group(group) => marcher(&group.frame, position, out),
                    _ => {}
                }
            }
        }

        let mut out = Vec::new();
        for page in document.pages() {
            marcher(&page.frame, typst::layout::Point::zero(), &mut out);
        }
        out
    }

    #[test]
    fn les_espacements_de_titres_deplacent_vraiment_le_corps() {
        let mut serre = MiseEnPage::default();
        serre.titres.espacement = String::new();
        serre.titres.espacement_avant = "0.1em".to_string();
        serre.titres.espacement_apres = "0.1em".to_string();

        let mut aere = serre.clone();
        aere.titres.espacement_avant = "4em".to_string();
        aere.titres.espacement_apres = "4em".to_string();

        let positions = |normes: &MiseEnPage| {
            let document = documenter(normes, "= Titre\n\nTexte.\n");
            let positions = positions_du_texte(&document);
            let y = |mot: &str| {
                positions
                    .iter()
                    .find(|(texte, _)| texte == mot)
                    .map(|(_, y)| *y)
                    .unwrap_or_else(|| panic!("« {mot} » introuvable : {positions:?}"))
            };
            y("Texte.") - y("Titre")
        };

        let serre = positions(&serre);
        let aere = positions(&aere);
        assert!(
            aere > serre + 20.0,
            "l'espacement des titres ne déplace pas le corps : serré {serre:.1} pt, aéré {aere:.1} pt"
        );
    }

    #[test]
    fn les_polices_de_script_ne_touchent_qu_a_leur_script() {
        let mise_en_page = MiseEnPage {
            texte: super::super::modele::Texte {
                police_hebreu: "Ezra SIL SR".to_string(),
                police_grecque: "Galatia SIL".to_string(),
                ..Default::default()
            },
            ..Default::default()
        };

        let gabarit = generer(&mise_en_page);

        assert!(
            gabarit.contains("show regex(\"[\\p{Hebrew}]\"): set text(font: \"Ezra SIL SR\")"),
            "l'hébreu reçoit Ezra SIL : {gabarit}"
        );
        assert!(
            gabarit.contains("show regex(\"[\\p{Greek}]\"): set text(font: \"Galatia SIL\")"),
            "le grec reçoit Galatia SIL : {gabarit}"
        );
    }

    #[test]
    fn les_citations_prennent_leur_apparence_des_normes() {
        let mise_en_page = MiseEnPage {
            citations: super::super::modele::Citations {
                police: "Galatia SIL".to_string(),
                taille: "10pt".to_string(),
                couleur: "#336699".to_string(),
                decalage: "2em".to_string(),
                italique: true,
                ..Default::default()
            },
            ..Default::default()
        };

        let gabarit = generer(&mise_en_page);

        assert!(
            gabarit.contains(
                "show quote.where(block: true): set text(font: \"Galatia SIL\", size: 10pt, fill: rgb(\"#336699\"), style: \"italic\")"
            ),
            "la citation reçoit son apparence : {gabarit}"
        );
        assert!(
            gabarit.contains("show quote.where(block: true): set pad(left: 2em)"),
            "le décalage est appliqué : {gabarit}"
        );
    }

    #[test]
    fn les_espacements_avant_et_apres_sont_generes() {
        let mut mise_en_page = MiseEnPage::default();
        mise_en_page.texte.espacement_avant = "2em".to_string();
        mise_en_page.texte.espacement_apres = "1em".to_string();
        mise_en_page.citations.espacement_avant = "1.5em".to_string();
        mise_en_page.citations.espacement_apres = "2.5em".to_string();
        mise_en_page.citations.interligne = "1.1em".to_string();
        mise_en_page.titres.espacement_avant = "1.8em".to_string();
        mise_en_page.titres.espacement_apres = "0.9em".to_string();
        mise_en_page.titres.espacement_avant_1 = Some("2.4em".to_string());
        mise_en_page.titres.espacement_apres_1 = Some("0.6em".to_string());
        mise_en_page.entete_pied.espace_entete = "1cm".to_string();
        mise_en_page.entete_pied.espace_pied = "1.25cm".to_string();

        let gabarit = generer(&mise_en_page);

        assert!(
            gabarit.contains("show par: it => block(above: 2em, below: 1em, it)"),
            "les paragraphes ont leur avant et leur après : {gabarit}"
        );
        assert!(
            gabarit.contains("spacing: 0pt,"),
            "par.spacing ne double pas l'espace des blocs : {gabarit}"
        );
        assert!(
            gabarit.contains("show quote.where(block: true): set par(leading: 1.1em)"),
            "l'interligne des citations est transmis : {gabarit}"
        );
        assert!(
            gabarit
                .contains("show quote.where(block: true): set block(above: 1.5em, below: 2.5em)"),
            "les citations ont leur avant et leur après : {gabarit}"
        );
        assert!(
            gabarit.contains("show heading: set block(above: 1.8em, below: 0.9em)"),
            "les titres ont leur avant et leur après : {gabarit}"
        );
        assert!(
            gabarit.contains("show heading.where(level: 1): set block(above: 2.4em, below: 0.6em)"),
            "le niveau 1 garde ses valeurs propres : {gabarit}"
        );
        assert!(
            gabarit.contains("header-ascent: 1cm,"),
            "l'en-tête a sa distance dans la marge : {gabarit}"
        );
        assert!(
            gabarit.contains("footer-descent: 1.25cm,"),
            "le pied a sa distance dans la marge : {gabarit}"
        );
    }

    /// Les documents existants portent `espacement_1..6` : ces anciennes
    /// valeurs ne doivent pas empêcher un nouveau réglage global de titres
    /// de prendre effet.
    #[test]
    fn un_espacement_global_nouveau_prime_sur_l_ancien_par_niveau() {
        let mut mise_en_page = MiseEnPage::default();
        mise_en_page.titres.espacement_1 = Some("6pt".to_string());
        mise_en_page.titres.espacement_2 = Some("7pt".to_string());
        mise_en_page.titres.espacement = "1.2em".to_string();
        mise_en_page.titres.espacement_avant = "2em".to_string();
        mise_en_page.titres.espacement_apres = "1em".to_string();

        let gabarit = generer(&mise_en_page);

        assert!(
            gabarit.contains("show heading.where(level: 1): set block(above: 2em, below: 1em)"),
            "le global nouveau doit passer devant l'ancien niveau 1 : {gabarit}"
        );
        assert!(
            gabarit.contains("show heading.where(level: 2): set block(above: 2em, below: 1em)"),
            "le global nouveau doit passer devant l'ancien niveau 2 : {gabarit}"
        );
    }

    #[test]
    fn les_espacements_se_composent_vraiment() {
        let mut mise_en_page = MiseEnPage::default();
        mise_en_page.texte.espacement_avant = "1.5em".to_string();
        mise_en_page.texte.espacement_apres = "2em".to_string();
        mise_en_page.citations.espacement_avant = "1em".to_string();
        mise_en_page.citations.espacement_apres = "1.5em".to_string();
        mise_en_page.citations.interligne = "1.2em".to_string();
        mise_en_page.titres.espacement_avant = "2em".to_string();
        mise_en_page.titres.espacement_apres = "1em".to_string();
        mise_en_page.titres.espacement_avant_1 = Some("2.5em".to_string());
        mise_en_page.titres.espacement_apres_1 = Some("0.8em".to_string());
        mise_en_page.entete_pied.espace_entete = "1cm".to_string();
        mise_en_page.entete_pied.espace_pied = "1cm".to_string();

        let document = documenter(
            &mise_en_page,
            "= Un titre\n\nUn paragraphe.\n\nUn autre paragraphe.\n\n#quote(block: true)[Une citation.]\n",
        );

        assert!(!document.pages().is_empty(), "le document se compose");
    }

    #[test]
    fn les_listes_ont_leur_propre_interligne() {
        let mut mise_en_page = MiseEnPage::default();
        mise_en_page.texte.interligne_listes = "1.4em".to_string();

        let gabarit = generer(&mise_en_page);
        assert!(
            gabarit.contains("show list: set par(leading: 1.4em)"),
            "l'interligne des puces est transmis : {gabarit}"
        );
        assert!(
            gabarit.contains("show enum: set par(leading: 1.4em)"),
            "l'interligne des listes numérotées est transmis : {gabarit}"
        );
        // Même sans réglage propre aux listes, les listes reprennent
        // l'espace des paragraphes : elles ne sont plus collées au texte.
        assert!(
            gabarit.contains("show list: set block(above: 1.2em, below: 1.2em)"),
            "l'espace des listes à puces manque : {gabarit}"
        );
        assert!(
            gabarit.contains("show enum: set block(above: 1.2em, below: 1.2em)"),
            "l'espace des listes numérotées manque : {gabarit}"
        );

        let document = documenter(
            &mise_en_page,
            "- Une puce assez longue pour occuper plusieurs lignes dans la largeur de la page.\n- Une autre puce.\n\n+ Un numéro assez long pour occuper plusieurs lignes dans la largeur de la page.\n+ Un autre numéro.\n",
        );
        assert!(!document.pages().is_empty(), "les listes se composent");
    }

    /// L'espace des listes est réellement composé : une liste numérotée ne
    /// reste plus collée au paragraphe qui la précède.
    #[test]
    fn les_espacements_de_listes_deplacent_vraiment_le_corps() {
        let serre = MiseEnPage::default();

        let mut aere = serre.clone();
        aere.texte.espacement_listes_avant = "3em".to_string();
        aere.texte.espacement_listes_apres = "3em".to_string();

        let ecart = |normes: &MiseEnPage| {
            let document = documenter(normes, "Avant.\n\n+ Un\n+ Deux\n\nAprès.\n");
            let positions = positions_du_texte(&document);
            let y = |mot: &str| {
                positions
                    .iter()
                    .find(|(texte, _)| texte == mot)
                    .map(|(_, y)| *y)
                    .unwrap_or_else(|| panic!("« {mot} » introuvable : {positions:?}"))
            };
            y("Un") - y("Avant.")
        };

        let serre = ecart(&serre);
        let aere = ecart(&aere);

        assert!(
            aere > serre + 10.0,
            "l'espace de la liste ne déplace pas le premier item : serré {serre:.1} pt, aéré {aere:.1} pt"
        );
    }

    /// Les deux champs propres aux listes prennent le pas sur l'espace des
    /// paragraphes, sans changer les paragraphes eux-mêmes.
    #[test]
    fn les_listes_ont_leur_propre_espace_avant_et_apres() {
        let mut mise_en_page = MiseEnPage::default();
        mise_en_page.texte.espacement_listes_avant = "2.5em".to_string();
        mise_en_page.texte.espacement_listes_apres = "0.5em".to_string();

        let gabarit = generer(&mise_en_page);
        assert!(
            gabarit.contains("show list: set block(above: 2.5em, below: 0.5em)"),
            "l'espace propre aux puces manque : {gabarit}"
        );
        assert!(
            gabarit.contains("show enum: set block(above: 2.5em, below: 0.5em)"),
            "l'espace propre aux numéros manque : {gabarit}"
        );
    }

    #[test]
    fn les_espacements_se_relisent_dans_les_normes() {
        let mut normes = MiseEnPage::default();
        normes.texte.espacement_avant = "2em".to_string();
        normes.texte.espacement_apres = "1em".to_string();
        normes.citations.espacement_avant = "1.5em".to_string();
        normes.citations.espacement_apres = "2.5em".to_string();
        normes.citations.interligne = "1.1em".to_string();
        normes.texte.interligne_listes = "1.4em".to_string();
        normes.titres.espacement_avant_1 = Some("2.4em".to_string());
        normes.titres.espacement_apres_6 = Some("0.4em".to_string());
        normes.entete_pied.espace_entete = "1cm".to_string();
        normes.entete_pied.espace_pied = "1.25cm".to_string();

        let relu = MiseEnPage::lire(&normes.ecrire().expect("norme écrite")).expect("norme relue");

        assert_eq!(relu.texte.espacement_avant, "2em");
        assert_eq!(relu.texte.espacement_apres, "1em");
        assert_eq!(relu.citations.espacement_avant, "1.5em");
        assert_eq!(relu.citations.espacement_apres, "2.5em");
        assert_eq!(relu.citations.interligne, "1.1em");
        assert_eq!(relu.texte.interligne_listes, "1.4em");
        assert_eq!(relu.titres.espacement_avant_1.as_deref(), Some("2.4em"));
        assert_eq!(relu.titres.espacement_apres_6.as_deref(), Some("0.4em"));
        assert_eq!(relu.entete_pied.espace_entete, "1cm");
        assert_eq!(relu.entete_pied.espace_pied, "1.25cm");
    }

    #[test]
    fn les_polices_de_script_composent_les_glyphes() {
        if !crate::typst::fonts::familles_systeme()
            .iter()
            .any(|famille| famille == "Ezra SIL SR")
        {
            eprintln!("Ezra SIL SR absente — épreuve de composition sautée");
            return;
        }
        if !crate::typst::fonts::familles_systeme()
            .iter()
            .any(|famille| famille == "Galatia SIL")
        {
            eprintln!("Galatia SIL absente — épreuve de composition sautée");
            return;
        }

        let mise_en_page = MiseEnPage {
            texte: super::super::modele::Texte {
                police_hebreu: "Ezra SIL SR".to_string(),
                police_grecque: "Galatia SIL".to_string(),
                ..Default::default()
            },
            ..Default::default()
        };
        let document = documenter(&mise_en_page, "Latin. אבג αβγ\n");
        let mut familles = Vec::new();
        fn marcher(frame: &Frame, familles: &mut Vec<String>) {
            for (_, item) in frame.items() {
                match item {
                    FrameItem::Text(text) => {
                        familles.push(text.font.info().family.to_string());
                    }
                    FrameItem::Group(group) => marcher(&group.frame, familles),
                    _ => {}
                }
            }
        }
        for page in document.pages() {
            marcher(&page.frame, &mut familles);
        }

        assert!(
            familles.iter().any(|famille| famille == "Ezra SIL SR"),
            "l'hébreu est composé avec Ezra SIL : {familles:?}"
        );
        assert!(
            familles.iter().any(|famille| famille == "Galatia SIL"),
            "le grec est composé avec Galatia SIL : {familles:?}"
        );
    }

    /// Un champ vidé n'émet aucune règle : la notice suit le texte courant,
    /// comme avant l'ajout des critères.
    #[test]
    fn un_champ_vide_n_emet_aucune_regle() {
        let mut bibliographie = super::super::modele::Bibliographie::default();
        bibliographie.espacement_entrees.clear();

        assert_eq!(regles_bibliographie(&bibliographie), "");

        bibliographie.espacement_entrees = "0.6em".to_string();
        let regles = regles_bibliographie(&bibliographie);
        assert!(
            regles.contains("#show bibliography: set block(above: 0.6em, below: 0.6em)"),
            "{regles}"
        );
        assert!(
            !regles.contains("justify: false") && !regles.contains("size:"),
            "aucune règle que l'auteur n'a pas demandée : {regles}"
        );
    }

    /// L'écart réglé entre les notices déplace réellement la liste — mesuré
    /// sur la composition, pas sur la chaîne Typst.
    #[test]
    fn l_ecart_entre_les_notices_se_compose() {
        const BIB: &str = "@book{alpha, title = {Premier ouvrage}, author = {Alpha, Anne}, year = {2001}}\n@book{beta, title = {Second ouvrage}, author = {Beta, Bruno}, year = {2002}}\n";

        let composer = |ecart: &str| {
            let mut normes = MiseEnPage::default();
            normes.bibliographie.espacement_entrees = ecart.to_string();

            let root = PathBuf::from("/projet");
            let entry = format!(
                "{}{}#bibliography(\"references.bib\", full: true, style: \"chicago-notes\")\n",
                regles_bibliographie(&normes.bibliographie),
                accroche()
            );
            let overrides = vec![
                (root.join(FICHIER), generer(&normes)),
                (root.join("references.bib"), BIB.to_string()),
            ];
            let outcome = compile(&root, &entry, &overrides);

            assert!(
                outcome.errors.is_empty(),
                "la liste ne compile pas : {:?}",
                outcome
                    .errors
                    .iter()
                    .map(|erreur| erreur.message.clone())
                    .collect::<Vec<_>>()
            );

            let document = outcome.document.expect("document");
            let positions = positions_du_texte(&document);
            let y = |debut: &str| {
                positions
                    .iter()
                    .find(|(texte, _)| texte.starts_with(debut))
                    .map(|(_, y)| *y)
                    .unwrap_or_else(|| panic!("« {debut} » absent de la liste : {positions:?}"))
            };

            y("Beta") - y("Alpha")
        };

        let serre = composer("0.2em");
        let large = composer("1.2em");

        assert!(
            large > serre + 6.0,
            "un écart plus large éloigne les notices : serré {serre:.1}pt, large {large:.1}pt"
        );
    }

    /// Les notes : repère, relance par page, taille — mesurés sur la
    /// composition, pas sur la chaîne Typst.
    #[test]
    fn les_notes_se_composent_selon_les_normes() {
        let mut normes = MiseEnPage::default();
        normes.notes.numerotation = "a".to_string();
        normes.notes.relance_par_page = true;
        normes.notes.taille = "8pt".to_string();

        let document = documenter(
            &normes,
            "Premier#footnote[Une note.]\n#pagebreak()\nSecond#footnote[Une autre note.]\n",
        );

        // Le repère : « a » sur les deux pages, puisque la relance est là.
        // Il paraît deux fois par note — dans le corps et dans la liste.
        let marques: Vec<String> = composer(&document)
            .into_iter()
            .map(|(texte, _)| texte)
            .filter(|texte| texte == "a" || texte == "b")
            .collect();
        assert!(
            !marques.is_empty(),
            "les repères sont composés : {marques:?}"
        );
        assert!(
            marques.iter().all(|marque| marque == "a"),
            "le repère repart à un sur chaque page : {marques:?}"
        );

        // La taille des notes : 8 pt, quand le corps reste à 11 pt.
        let mut tailles = Vec::new();
        fn marcher(frame: &Frame, out: &mut Vec<(String, f32)>) {
            for (_, item) in frame.items() {
                match item {
                    FrameItem::Text(texte) => {
                        out.push((texte.text.to_string(), texte.size.to_pt() as f32))
                    }
                    FrameItem::Group(groupe) => marcher(&groupe.frame, out),
                    _ => {}
                }
            }
        }
        for page in document.pages() {
            marcher(&page.frame, &mut tailles);
        }
        let taille = |debut: &str| {
            tailles
                .iter()
                .find(|(texte, _)| texte.starts_with(debut))
                .map(|(_, taille)| *taille)
                .unwrap_or_else(|| panic!("« {debut} » absent : {tailles:?}"))
        };
        assert_eq!(taille("Une"), 8.0, "la note prend la taille réglée");
        assert_eq!(taille("Premier"), 11.0, "le corps garde la sienne");
    }

    /// Sans relance, le repère court d'un bout à l'autre du document.
    #[test]
    fn sans_relance_le_repere_court_sur_tout_le_document() {
        let mut normes = MiseEnPage::default();
        normes.notes.numerotation = "a".to_string();

        let document = documenter(
            &normes,
            "Premier#footnote[Une note.]\n#pagebreak()\nSecond#footnote[Une autre note.]\n",
        );

        let marques: Vec<String> = composer(&document)
            .into_iter()
            .map(|(texte, _)| texte)
            .filter(|texte| texte == "a" || texte == "b")
            .collect();
        let premier_a = marques.iter().position(|marque| marque == "a");
        let premier_b = marques.iter().position(|marque| marque == "b");

        assert!(
            premier_a.is_some() && premier_b.is_some() && premier_a < premier_b,
            "la première note est a, la seconde b : {marques:?}"
        );
    }

    /// Le filet, l'espace et le retrait des notes se traduisent ; un motif
    /// illisible n'est jamais écrit.
    #[test]
    fn le_filet_des_notes_se_traduit_et_un_motif_illisible_s_ecarte() {
        let mut normes = MiseEnPage::default();
        normes.notes.separateur = "5cm".to_string();
        normes.notes.espace_avant = "0.8em".to_string();
        normes.notes.retrait = "0em".to_string();

        let gabarit = generer(&normes);
        assert!(
            gabarit.contains(
                "set footnote.entry(separator: line(length: 5cm), clearance: 0.8em, indent: 0em)"
            ),
            "{gabarit}"
        );

        normes.notes.separateur = "aucun".to_string();
        assert!(generer(&normes).contains("separator: none"));

        // Et le document se compose vraiment sans filet.
        let document = documenter(&normes, "Texte#footnote[Une note.]\n");
        assert!(
            composer(&document)
                .iter()
                .any(|(texte, _)| texte.contains("Une")),
            "la note reste composée"
        );

        // Un motif refusé par le moteur ne casse pas la compilation : il
        // n'est pas écrit du tout.
        let mut fautif = MiseEnPage::default();
        fautif.notes.numerotation = "q".to_string();
        assert!(
            !generer(&fautif).contains("set footnote(numbering:"),
            "un motif illisible n'est jamais écrit"
        );
    }

    /// L'en-tête par défaut est un gabarit qui s'applique au document entier.
    #[test]
    fn the_default_header_applies_to_the_whole_document() {
        let document = documenter(&MiseEnPage::default(), "= Chapitre\n\nDu texte.\n");

        let largeur = document
            .pages()
            .first()
            .expect("une page")
            .frame
            .size()
            .x
            .to_pt();

        assert!(
            (largeur - 595.28).abs() < 0.01,
            "A4 par défaut — vu : {largeur}"
        );
    }

    /// Le papier et l'orientation suivent les réglages — c'est la preuve que
    /// les règles du gabarit atteignent bien le document.
    #[test]
    fn the_geometry_follows_the_config() {
        let mut mise_en_page = MiseEnPage::default();
        mise_en_page.papier.format = "a5".to_string();
        mise_en_page.papier.orientation = "paysage".to_string();

        let document = documenter(&mise_en_page, "= Chapitre\n\nDu texte.\n");
        let page = document.pages().first().expect("une page");

        let (largeur, hauteur) = (page.frame.size().x.to_pt(), page.frame.size().y.to_pt());

        assert!(
            (largeur - 595.28).abs() < 0.01,
            "A5 à l'horizontale : la hauteur devient la largeur — vu : {largeur}"
        );
        assert!((hauteur - 419.53).abs() < 0.01, "vu : {hauteur}");
    }

    /// La casse et la couleur des titres sont celles qu'on a demandées.
    #[test]
    fn the_heading_case_and_colour_are_the_ones_asked_for() {
        let mut mise_en_page = MiseEnPage::default();
        mise_en_page.titres.casse = "majuscules".to_string();
        mise_en_page.couleurs.titres = "#1e1e2e".to_string();

        let document = documenter(&mise_en_page, "= Chapitre\n\nDu texte.\n");
        let traits = composer(&document);

        let (texte, couleur) = traits
            .iter()
            .find(|(texte, _)| texte.contains("CHAPITRE"))
            .expect("le titre en majuscules");

        assert_eq!(texte, "CHAPITRE");
        // #1e1e2e, en flottants normalisés : 30/255, 30/255, 46/255.
        let attendu = format!(
            "Rgb({}, {}, {}, 1)",
            30f32 / 255f32,
            30f32 / 255f32,
            46f32 / 255f32
        );

        assert_eq!(couleur, &attendu, "la couleur du titre est #1e1e2e");
    }

    /// Une valeur invalide n'atteint pas le document : elle est omise, et le
    /// document compile quand même.
    #[test]
    fn an_invalid_value_never_reaches_the_document() {
        let mut mise_en_page = MiseEnPage::default();
        mise_en_page.marges.gauche = "beaucoup".to_string();
        mise_en_page.texte.taille = "".to_string();

        let document = documenter(&mise_en_page, "= Chapitre\n\nDu texte.\n");

        assert_eq!(document.pages().len(), 1);
    }

    /// L'accroche tient en deux lignes, et elles disent ce qu'elles font.
    #[test]
    fn the_hook_is_two_lines() {
        assert_eq!(
            accroche(),
            "#import \"mise-en-page.typ\": mise-en-page\n#show: mise-en-page\n"
        );
    }
}

/// Le pied de page rédigé se compose : ses trois places, et le numéro
/// qu'il porte, dans la forme choisie.
#[test]
fn un_pied_redige_porte_son_numero() {
    let mut mise = MiseEnPage::default();
    mise.entete_pied.pied.droite = "p. {page}".to_string();
    mise.entete_pied.numerotation = "a".to_string();

    let sortie = generer(&mise);
    assert!(
        sortie.contains("footer: align(center, grid("),
        "le pied se compose : {sortie}"
    );
    assert!(
        sortie.contains("context counter(page).display(\"a\")"),
        "le numéro est dans la forme choisie : {sortie}"
    );
    assert!(
        sortie.contains("p. "),
        "le texte du pied s'y trouve : {sortie}"
    );

    // Le total, lui, se prend par {pages}.
    let mut mise = MiseEnPage::default();
    mise.entete_pied.pied.centre = "page {page} sur {pages}".to_string();

    let sortie = generer(&mise);
    assert!(
        sortie.contains("counter(page).final()"),
        "le total s'y trouve : {sortie}"
    );
}

/// **Un document ne compile jamais mal.** La preuve se donne au vrai
/// compilateur : le gabarit, pied et en-tête rédigés, forme grecque et
/// tout, se compile. C'est la règle absolue du rapport 2.
#[test]
fn un_document_ne_compile_jamais_mal() {
    if std::process::Command::new("typst")
        .arg("--version")
        .output()
        .is_err()
    {
        println!("typst n'est pas installé : test sauté");
        return;
    }
    let mut mise = MiseEnPage::default();
    mise.entete_pied.entete.gauche = "Ma thèse".to_string();
    mise.entete_pied.pied.droite = "p. {page}".to_string();
    mise.entete_pied.pied.centre = "page {page} sur {pages}".to_string();
    mise.entete_pied.numerotation = "α".to_string();

    let gabarit = generer(&mise);
    let dossier = std::env::temp_dir().join("typst-writer-epreuve-compile");
    let _ = std::fs::create_dir_all(&dossier);
    let chemin = dossier.join("document.typ");

    let document = format!("{gabarit}\nUn texte d'épreuve.\n");
    std::fs::write(&chemin, &document).expect("le document s'écrit");

    let sortie = std::process::Command::new("typst")
        .args(["compile", chemin.to_str().unwrap()])
        .output()
        .expect("typst s'exécute");

    assert!(
        sortie.status.success(),
        "le document compile toujours : {}",
        String::from_utf8_lossy(&sortie.stderr)
    );
}

#[cfg(test)]
/// **Toutes** les quick parts se traduisent en code Typst — les nôtres
/// comme les clés de métadonnées de l'auteur — et aucune accolade nue ne
/// survit (bug-report-8, T4.1).
#[test]
fn les_quick_parts_se_traduisent_toutes() {
    let mut mise = MiseEnPage::default();
    mise.entete_pied.entete.gauche =
        "{document}|{date}|{auteur}|{projet}|{titre}|{directeur}".to_string();

    let sortie = generer(&mise);
    assert!(
        sortie.contains("#sys.inputs.at(\"document\", default: \"\")"),
        "document se lit dans sys.inputs : {sortie}"
    );
    assert!(
        sortie.contains("#sys.inputs.at(\"date\", default: datetime.today().display())"),
        "date : la valeur du jour ou celle des entrées : {sortie}"
    );
    assert!(
        sortie.contains("#sys.inputs.at(\"auteur\", default: \"\")"),
        "auteur : {sortie}"
    );
    assert!(
        sortie.contains("#sys.inputs.at(\"projet\", default: \"\")"),
        "projet : {sortie}"
    );
    assert!(
        sortie.contains("query(heading.where(level: 1))"),
        "titre : le premier titre de niveau 1 : {sortie}"
    );
    assert!(
        sortie.contains("#sys.inputs.at(\"directeur\", default: \"\")"),
        "une clé de métadonnée quelconque passe comme les autres : {sortie}"
    );
    assert!(
        !sortie.contains("{directeur}") && !sortie.contains("{auteur}"),
        "aucune quick part nue ne survit : {sortie}"
    );
}

/// Les styles des titres se transmettent au moteur (bug-report-8,
/// T8.3) : gras, italique, souligné — par niveau.
#[test]
fn les_styles_des_titres_se_transmettent() {
    let mut mise = MiseEnPage::default();
    mise.titres.gras_1 = Some(false);
    mise.titres.italique_2 = Some(true);
    mise.titres.souligne_3 = Some(true);

    let sortie = generer(&mise);
    assert!(
        !sortie.contains("heading.where(level: 1): set text(size: 16pt, weight: \"bold\""),
        "le niveau 1 n'est plus gras : {sortie}"
    );
    assert!(
        sortie.contains("style: \"italic\""),
        "le niveau 2 est en italique : {sortie}"
    );
    assert!(
        sortie.contains("heading.where(level: 3): it => underline(it)"),
        "le niveau 3 est souligné : {sortie}"
    );
}

/// Les images : un chemin vide n'est rien — surtout pas un `#image("")`
/// qui casserait le document entier (bug-report-8, T4.1).
#[test]
fn une_image_sans_chemin_ne_casse_rien() {
    let mut mise = MiseEnPage::default();
    mise.entete_pied.entete.gauche = "Avant ![logo]() après".to_string();

    let sortie = generer(&mise);
    assert!(
        !sortie.contains("#image(\"\""),
        "pas d'image sans chemin : {sortie}"
    );
    assert!(sortie.contains("Avant"), "le texte reste : {sortie}");
    assert!(sortie.contains("après"), "le texte reste : {sortie}");
}

/// **Le rendu réel** : les quick parts montrent les valeurs des entrées —
/// éprouvé au vrai Typst, texte extrait du PDF. Saute si `typst` ou
/// `pdftotext` manquent de la machine (bug-report-8, T4.1).
#[test]
fn les_quick_parts_rendent_leurs_valeurs() {
    for binaire in ["typst", "pdftotext"] {
        if std::process::Command::new(binaire)
            .arg("--version")
            .output()
            .is_err()
        {
            println!("{binaire} n'est pas installé : test sauté");
            return;
        }
    }

    let mut mise = MiseEnPage::default();
    mise.entete_pied.pied.gauche = "{auteur} / {projet} / {document} / {directeur}".to_string();

    let gabarit = generer(&mise);
    let dossier = std::env::temp_dir().join("typst-writer-epreuve-quick-parts");
    let _ = std::fs::create_dir_all(&dossier);
    let chemin = dossier.join("le-document.typ");
    std::fs::write(
        &chemin,
        format!("{gabarit}\n#show: mise-en-page\nUn texte.\n"),
    )
    .expect("le document s'écrit");

    let sortie = std::process::Command::new("typst")
        .args([
            "compile",
            chemin.to_str().unwrap(),
            "--input",
            "auteur=Alice",
            "--input",
            "directeur=M. X",
            "--input",
            "document=le-document",
        ])
        .output()
        .expect("typst s'exécute");
    assert!(
        sortie.status.success(),
        "le document compile : {}",
        String::from_utf8_lossy(&sortie.stderr)
    );

    let texte = std::process::Command::new("pdftotext")
        .arg(dossier.join("le-document.pdf"))
        .arg("-")
        .output()
        .expect("pdftotext s'exécute");
    let texte = String::from_utf8_lossy(&texte.stdout).to_string();

    assert!(texte.contains("Alice"), "l'auteur se rend : {texte}");
    assert!(
        texte.contains("M. X"),
        "la clé de métadonnée se rend : {texte}"
    );
    assert!(
        texte.contains("le-document"),
        "le nom du document se rend : {texte}"
    );
}

#[cfg(test)]
mod tests_couleur_du_texte {
    use super::super::modele::MiseEnPage;

    /// BUG-004 : le `show text` du gabarit ne doit pas réappliquer la
    /// couleur du corps, sinon il écrase les `#text(fill: …)` du document.
    #[test]
    fn la_couleur_explicite_n_est_pas_ecrasee_par_le_gabarit() {
        let mut page = MiseEnPage::default();
        page.couleurs.texte = "#112233".to_string();

        let gabarit = super::generer(&page);
        let apres_show = gabarit
            .split("show text: set text(")
            .nth(1)
            .expect("la règle show text existe");

        assert!(
            !apres_show.contains("fill: rgb(\"#112233\")"),
            "le show text ne fixe pas la couleur : {gabarit}"
        );
        let bloc_set = gabarit
            .split("set text(")
            .nth(1)
            .expect("le set text existe");
        assert!(
            bloc_set.contains("fill: rgb(\"#112233\")"),
            "la couleur de base reste sur le set text : {gabarit}"
        );
    }
}

#[cfg(test)]
mod tests_legendes {
    use super::super::modele::MiseEnPage;

    /// La demande 23 : le libellé, la numérotation et le style de la
    /// légende se règlent, et rien ne bouge pour qui ne règle rien.
    #[test]
    fn la_legende_se_regle_et_se_genere() {
        let mut page = MiseEnPage::default();

        // Rien de réglé : aucune règle de figure — les défauts de Typst.
        let gabarit = super::generer(&page);
        assert!(
            !gabarit.contains("set figure("),
            "rien de réglé, rien de forcé : {gabarit}"
        );

        page.legende_prefixe = "Figure".to_string();
        page.numerotation_figures = "A".to_string();
        page.legende_style = "italique".to_string();
        let gabarit = super::generer(&page);
        assert!(
            gabarit.contains("set figure(numbering: \"A\", supplement: [Figure])"),
            "le libellé et la numérotation viennent : {gabarit}"
        );
        assert!(
            gabarit.contains("show figure.caption: set text(style: \"italic\")"),
            "le style vient : {gabarit}"
        );

        // Le gras suit aussi.
        page.legende_style = "gras".to_string();
        let gabarit = super::generer(&page);
        assert!(
            gabarit.contains("show figure.caption: set text(weight: \"bold\")"),
            "le gras vient : {gabarit}"
        );
    }
}
