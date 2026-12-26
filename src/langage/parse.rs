//! Le parseur : texte (notre syntaxe) → Document structuré.
//!
//! La syntaxe est markdown-like, taillée pour la rédaction :
//!
//! ```text
//! # Titre de niveau 1
//! ## Titre de niveau 2
//!
//! Un paragraphe avec du **gras**, de l'*italique*, du `code`, une citation
//! @dupont2023, un [lien](https://exemple.fr) et du texte {{c rouge|...}}.
//!
//! Chaque ligne est un paragraphe ; une ligne vide entre deux paragraphes
//! est une respiration, et `===` seul sur une ligne produit un saut de page.
//!
//! > Une citation de bloc.
//!
//! - une puce
//! - une autre
//!
//! 1. un élément numéroté
//! 2. un autre
//!
//! ```typst
//! #figure(...)
//! ```
//! ```
//!
//! Le parseur est **déterministe** : le même texte donne toujours le même
//! Document. C'est la moitié du round-trip — l'autre est le sérialiseur, qui
//! doit produire exactement le texte que ce parseur lit.
//!
//! Trois règles rendent ce round-trip possible :
//!
//! - **L'échappement.** Une barre oblique rend littéral le caractère qui la
//!   suit : `\*` est une étoile, pas un italique. Le sérialiseur s'en sert pour
//!   tout texte qui ressemble à du balisage, et le parseur la retire.
//! - **Les délimiteurs d'emphase collent au texte.** `l'**Église**` est du gras
//!   — l'apostrophe n'a pas à être une espace. Seule une espace *intérieure*
//!   empêche l'emphase (`2 * 3` reste une multiplication).
//! - **Une ligne qui commence par une barre oblique est du texte**, jamais un
//!   bloc : c'est ainsi qu'un paragraphe peut commencer par `-` ou `#`.

use super::schema::{Bloc, Document, ElementListe, Inline, Reference};

/// Analyse un texte en Document structuré.
///
/// Ne renvoie jamais d'erreur : un texte malformé donne un Document qui
/// contient ce qui a pu être lu, et le reste en texte brut. C'est la même
/// tolérance que le reste de l'application — un fichier abîmé ne doit pas
/// empêcher d'ouvrir le projet.
pub fn parse(texte: &str) -> Document {
    let lignes: Vec<&str> = texte.lines().collect();
    let mut blocs = Vec::new();
    let mut en_attente = Vec::new();
    let mut index = 0;

    while index < lignes.len() {
        let ligne = lignes[index];

        // Les lignes vides ne sont pas un paragraphe : elles marquent une
        // simple respiration entre deux paragraphes. Seul `===` produit un
        // saut de page explicite.
        if ligne.trim().is_empty() {
            while index < lignes.len() && lignes[index].trim().is_empty() {
                index += 1;
            }

            let suivant_est_paragraphe = index < lignes.len()
                && lignes[index].trim() != "==="
                && !ouvre_un_bloc(lignes[index]);
            let precedent_est_paragraphe = blocs.last().is_some_and(est_paragraphe);

            if precedent_est_paragraphe
                && suivant_est_paragraphe
                && !matches!(blocs.last(), Some(Bloc::LigneVide))
            {
                blocs.push(Bloc::LigneVide);
            }

            continue;
        }

        // Une ligne échappée est du texte, quel que soit ce qu'elle annonce.
        let echappee = ligne.trim_start().starts_with('\\');

        // `===` seul est une autre écriture du saut de page (demande de
        // l'auteur) : la ligne entière, sans autre contenu.
        if !echappee && ligne.trim() == "===" {
            if !matches!(blocs.last(), Some(Bloc::SautDePage)) {
                blocs.push(habiller(Bloc::SautDePage, &mut en_attente));
            }
            index += 1;
            continue;
        }

        // Une page de garde : `{{garde}}` … `{{/garde}}`. Son contenu est
        // composé avant le sommaire et reste hors de la table des matières.
        if !echappee
            && ligne.trim() == "{{garde}}"
            && let Some((contenu, suivant)) = lire_garde(&lignes, index)
        {
            // Une garde n'est jamais décorée : elle est extraite du corps
            // avant la composition, et un décor n'aurait pas de cible.
            blocs.push(Bloc::Garde(contenu));
            index = suivant;
            continue;
        }

        // Un groupe placé : `{{place …}}` … `{{/place}}`.
        if !echappee
            && (ligne.trim() == "{{place}}" || ligne.trim_start().starts_with("{{place "))
            && let Some((place, suivant)) = lire_place(&lignes, index)
        {
            blocs.push(habiller(place, &mut en_attente));
            index = suivant;
            continue;
        }

        // Un bloc brut Typst : tout jusqu'au délimiteur fermant.
        if !echappee && ligne.trim_start().starts_with("```") {
            let (brut, suivant) = lire_brut(&lignes, index);
            blocs.push(habiller(Bloc::Brut(brut), &mut en_attente));
            index = suivant;
            continue;
        }

        // Un titre.
        if !echappee && let Some(niveau) = niveau_titre(ligne) {
            let contenu = parse_inline(ligne.trim_start()[niveau as usize..].trim());
            blocs.push(habiller(Bloc::Titre { niveau, contenu }, &mut en_attente));
            index += 1;
            continue;
        }

        // Une citation de bloc.
        if !echappee && ligne.trim_start().starts_with('>') {
            let contenu = parse_inline(ligne.trim_start()[1..].trim());
            blocs.push(habiller(Bloc::Citation(contenu), &mut en_attente));
            index += 1;
            continue;
        }

        // Une liste à puces.
        if !echappee && ligne.trim_start().starts_with("- ") {
            let (items, suivant) = lire_liste(&lignes, index, "- ");
            blocs.push(habiller(Bloc::ListePuce(items), &mut en_attente));
            index = suivant;
            continue;
        }

        // Une liste numérotée.
        if !echappee && est_numero(ligne) {
            let (items, suivant) = lire_liste(&lignes, index, "");
            blocs.push(habiller(Bloc::ListeNumero(items), &mut en_attente));
            index = suivant;
            continue;
        }

        // Un graphique primaviz : `{{ch …}}` puis un CSV.
        // Un bloc dans la forme canonique unifiée.
        if !echappee && let Some((bloc, suivant)) = lire_bloc_canonique(&lignes, index) {
            blocs.push(habiller(bloc, &mut en_attente));
            index = suivant;
            continue;
        }

        // Une ligne d'attributs habille le bloc qui suit. Un doute, et ce
        // n'en est pas une : la ligne redevient du texte.
        if !echappee
            && let Some(proprietes) = lire_proprietes_ligne(ligne)
            && un_bloc_suit(&lignes, index)
        {
            en_attente.push(proprietes);
            index += 1;
            continue;
        }

        // Une formule à part : `$$` sur sa ligne, ou en une seule.
        if !echappee && ligne.trim_start().starts_with("$$") {
            let (formule, suivant) = lire_formule(&lignes, index);
            blocs.push(habiller(Bloc::Formule(formule), &mut en_attente));
            index = suivant;
            continue;
        }

        // Un séparateur horizontal : `---` seul sur sa ligne.
        if !echappee && ligne.trim() == "---" {
            blocs.push(habiller(Bloc::Separateur, &mut en_attente));
            index += 1;
            continue;
        }

        // Un commentaire : `// texte`. Conservé dans le .tw, ignoré au rendu.
        if !echappee && ligne.trim_start().starts_with("//") {
            let texte = ligne
                .trim_start()
                .trim_start_matches("//")
                .trim()
                .to_string();
            blocs.push(habiller(Bloc::Commentaire(texte), &mut en_attente));
            index += 1;
            continue;
        }

        // Un tableau : son en-tête, sa ligne de séparation, ses lignes.
        // Sans séparation, ce n'en est pas un — la ligne reste du texte.
        if !echappee
            && ligne.trim_start().starts_with('|')
            && let Some((tableau, suivant)) = lire_tableau(&lignes, index)
        {
            blocs.push(habiller(tableau, &mut en_attente));
            index = suivant;
            continue;
        }

        // Une image : `![légende](chemin)`.
        if !echappee
            && ligne.trim_start().starts_with("![")
            && let Some((légende, cible)) = lire_image(ligne)
        {
            blocs.push(habiller(Bloc::Image { légende, cible }, &mut en_attente));
            index += 1;
            continue;
        }

        // Un paragraphe : tout ce qui n'est pas un autre bloc, jusqu'à une
        // ligne vide ou un nouveau bloc.
        let (paragraphe, suivant) = lire_paragraphe(&lignes, index);
        // Un paragraphe de blancs n'en est pas un : la forme canonique
        // n'admet pas un paragraphe vide (feuille de route, point 2.2).
        if !paragraphe.trim().is_empty() {
            blocs.push(habiller(
                Bloc::Paragraphe(parse_inline(&paragraphe)),
                &mut en_attente,
            ));
        }
        index = suivant;
    }

    Document { blocs }
}

/// Position source d'un titre du document intermédiaire.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceHeading {
    /// Niveau du titre, de 1 à 6.
    pub level: u8,
    /// Texte visible, sans balisage inline.
    pub text: String,
    /// Numéro de ligne à partir de un.
    pub line: usize,
}

/// Associe les titres de l'AST aux lignes où ils sont écrits.
///
/// Le balayage exclut les blocs Typst bruts et les titres échappés, car ils ne
/// sont pas des blocs `Titre` du document structuré.
#[cfg(test)]
pub fn titres_source(texte: &str, document: &Document) -> Vec<SourceHeading> {
    let mut positions = Vec::new();
    let mut fence_ouverte = None;
    let mut garde_ouverte = false;

    for (index, ligne) in texte.lines().enumerate() {
        if let Some(longueur) = fence_ouverte {
            if ferme_fence(ligne, longueur) {
                fence_ouverte = None;
            }
            continue;
        }

        if garde_ouverte {
            if ligne.trim() == "{{/garde}}" {
                garde_ouverte = false;
            }
            continue;
        }

        if ligne.trim_start().starts_with('\\') {
            continue;
        }

        if ligne.trim() == "{{garde}}"
            && texte
                .lines()
                .skip(index + 1)
                .any(|suivante| suivante.trim() == "{{/garde}}")
        {
            garde_ouverte = true;
            continue;
        }

        let longueur = longueur_fence(ligne);
        if longueur >= 3 {
            fence_ouverte = Some(longueur);
            continue;
        }

        if ligne.trim_start().starts_with('\\') {
            continue;
        }

        if let Some(level) = niveau_titre(ligne) {
            positions.push((level, index + 1));
        }
    }

    document
        .blocs
        .iter()
        .filter_map(|bloc| match bloc {
            Bloc::Titre { niveau, contenu } => Some((*niveau, contenu)),
            _ => None,
        })
        .zip(positions)
        .filter(|((level, _), (source_level, _))| level == source_level)
        .map(|((level, contenu), (_, line))| SourceHeading {
            level,
            text: super::schema::inline_texte_nu(contenu),
            line,
        })
        .collect()
}

/// Les titres écrits dans le texte, sans passer par l'AST.
///
/// `titres_source` a besoin de l'AST pour vérifier qu'une ligne `=` est bien un
/// titre et non du texte échappé ou un exemple dans un bloc de code. Quand
/// l'AST n'est pas à jour — gros document dont l'analyse est différée, panneau
/// lu avant toute analyse — il ne rend plus rien. Cette lecture-ci se contente
/// du texte : elle peut se tromper sur un cas exotique, mais elle ne se tait
/// jamais sur un document qui a des titres.
pub fn titres_du_texte(texte: &str) -> Vec<SourceHeading> {
    let mut titres = Vec::new();
    let mut fence_ouverte = None;
    let mut garde_ouverte = false;

    for (index, ligne) in texte.lines().enumerate() {
        if let Some(longueur) = fence_ouverte {
            if ferme_fence(ligne, longueur) {
                fence_ouverte = None;
            }
            continue;
        }

        if garde_ouverte {
            if ligne.trim() == "{{/garde}}" {
                garde_ouverte = false;
            }
            continue;
        }

        if ligne.trim() == "{{garde}}"
            && texte
                .lines()
                .skip(index + 1)
                .any(|suivante| suivante.trim() == "{{/garde}}")
        {
            garde_ouverte = true;
            continue;
        }

        let longueur = longueur_fence(ligne);
        if longueur >= 3 {
            fence_ouverte = Some(longueur);
            continue;
        }

        if ligne.trim_start().starts_with('\\') {
            continue;
        }

        if let Some(level) = niveau_titre(ligne) {
            let brut = ligne.trim_start().trim_start_matches('#').trim();
            let text = match brut.rfind('<') {
                Some(position) if brut.ends_with('>') => brut[..position].trim_end().to_string(),
                _ => brut.to_string(),
            };

            if !text.is_empty() {
                titres.push(SourceHeading {
                    level,
                    text,
                    line: index + 1,
                });
            }
        }
    }

    titres
}

/// Un bloc est-il un paragraphe, même habillé d'un décor ?
fn est_paragraphe(bloc: &Bloc) -> bool {
    match bloc {
        Bloc::Paragraphe(_) => true,
        Bloc::Décor { bloc, .. } | Bloc::Canonique(bloc) => est_paragraphe(bloc),
        _ => false,
    }
}

/// La ligne commence-t-elle un bloc, dans le corps d'un paragraphe ?
fn ouvre_un_bloc(ligne: &str) -> bool {
    let debut = ligne.trim_start();

    // Une ligne échappée est du texte : elle n'interrompt pas le paragraphe.
    !debut.starts_with('\\')
        && (niveau_titre(ligne).is_some()
            || debut.starts_with('>')
            || debut.starts_with("- ")
            || est_numero(ligne)
            || debut.starts_with("```")
            // L'image est un bloc de ligne : `![…](…)`, formé ou pas.
            || lire_image(ligne).is_some()
            // Une ligne de tableau — mais sans séparation, ce n'en est
            // pas une : le parseur sait le reste.
            || (debut.starts_with('|') && cellules(ligne).is_some())
            // Une formule à part.
            || debut.starts_with("$$")
            // L'index des citations : une balise de bloc, jamais avalée par
            // le paragraphe qui la précède.
            || ligne.trim() == "{{idx}}"
            // Une page de garde et un groupe placé commencent et finissent
            // un bloc.
            || ligne.trim() == "==="
            || ligne.trim() == "{{garde}}"
            || ligne.trim() == "{{/garde}}"
            || ligne.trim() == "{{place}}"
            || ligne.trim_start().starts_with("{{place ")
            || ligne.trim() == "{{/place}}"
            // Les blocs de fin : une ligne vide devant eux n'est pas une
            // respiration entre paragraphes.
            || matches!(
                ligne.trim(),
                "{{s}}" | "{{bib}}" | "{{idx}}" | "{{ip}}" | "{{gs}}" | "{{gs tout}}" | "---"
            )
            || ligne.trim_start().starts_with("{{e ")
            || ligne.trim_start().starts_with("{{gr ")
            || ligne.trim_start().starts_with("{{ch ")
            // Une ligne d'attributs trouvée — mais elle flotte jusqu'à son
            // bloc, et le parseur sait le reste.
            || crate::langage::parse::lire_proprietes_ligne(ligne).is_some()
            // Une ouverture de tableau canonique, titrée ou non.
            || titre_de_tableau(debut).is_some())
}

/// Le niveau d'un titre, si la ligne en est un.
///
/// `#` à `######` : un à six dièses, suivis d'une espace. Un `#` sans espace
/// n'est pas un titre — c'est du texte.
pub fn niveau_titre(ligne: &str) -> Option<u8> {
    let debut = ligne.trim_start();
    let dièses = debut.chars().take_while(|c| *c == '#').count();

    if dièses == 0 || dièses > 6 {
        return None;
    }

    // Le dièse doit être suivi d'une espace, sinon ce n'est pas un titre.
    debut[dièses..].starts_with(' ').then_some(dièses as u8)
}

/// Une ligne est-elle le début d'une liste numérotée ?
pub fn est_numero(ligne: &str) -> bool {
    let debut = ligne.trim_start();
    let chiffres = debut.chars().take_while(|c| c.is_ascii_digit()).count();

    chiffres > 0 && debut[chiffres..].starts_with(". ")
}

/// Nombre de backticks consécutifs au début de la ligne, après indentation.
pub fn longueur_fence(ligne: &str) -> usize {
    ligne
        .trim_start()
        .chars()
        .take_while(|caractere| *caractere == '`')
        .count()
}

/// Une clôture doit avoir au moins la longueur d'ouverture, sans suffixe.
pub fn ferme_fence(ligne: &str, longueur_ouverture: usize) -> bool {
    let debut = ligne.trim_start();
    let longueur = longueur_fence(ligne);

    longueur >= longueur_ouverture && debut[longueur..].trim().is_empty()
}

/// Habille un bloc des attributs en attente — les manteaux les plus
/// éloignés d'abord, pour que la lecture donne la lecture.
fn habiller(bloc: Bloc, en_attente: &mut Vec<crate::langage::schema::Proprietes>) -> Bloc {
    let mut habille = bloc;

    while let Some(proprietes) = en_attente.pop() {
        habille = Bloc::Décor {
            proprietes,
            bloc: Box::new(habille),
        };
    }

    habille
}

/// Un bloc suit-il, pour qu'un attribut trouve à s'appliquer ?
///
/// Les lignes vides ne comptent pas : un attribut flotte jusqu'à son bloc.
/// Une autre ligne d'attributs n'est pas un bloc — elle se fond avec lui.
fn un_bloc_suit(lignes: &[&str], index: usize) -> bool {
    lignes[index + 1..]
        .iter()
        .any(|ligne| !ligne.trim().is_empty() && lire_proprietes_ligne(ligne).is_none())
}

/// Lit la forme concise d'un callout : `{{callout note "Titre"}}` ou
/// `{{callout note "Titre" bordure=#3b6ea5 rupture=false}}`.
///
/// Une clé de style inconnue est conservée : c'est le générateur qui décide
/// de ce qu'il sait appliquer.
fn lire_callout_compact(corps: &str) -> Option<crate::langage::schema::Proprietes> {
    let reste = corps.trim();
    let (premier, reste) = mot_au_debut(reste)?;

    if premier.cite || premier.texte != "callout" {
        return None;
    }

    let mut proprietes = crate::langage::schema::Proprietes::vide();
    proprietes.noms.push("callout".to_string());

    let reste = reste.trim_start();
    if reste.is_empty() {
        return Some(proprietes);
    }

    let (type_, reste) = mot_au_debut(reste)?;
    if type_.cite
        || type_.texte.contains('=')
        || type_.texte.is_empty()
        || !type_
            .texte
            .chars()
            .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
    {
        return None;
    }
    proprietes.noms.push(type_.texte.clone());

    // Le titre éventuel est le seul mot entre guillemets juste après le
    // type. Le reste, s'il y en a, ne peut être qu'une suite `clé=valeur`.
    let mut reste = reste.trim_start();
    if reste.starts_with('"') {
        let (titre, apres) = mot_au_debut(reste)?;
        if !titre.cite {
            return None;
        }
        if !titre.texte.is_empty() {
            proprietes.poser("titre", titre.texte);
        }
        reste = apres.trim_start();
    }

    if !reste.is_empty() {
        // `attributs` tolère les mots sans `=` ; ici, un mot sans `=` serait
        // une forme que la grammaire n'a pas prévue, et la ligne reste du
        // texte plutôt que d'être à moitié comprise.
        for (cle, valeur) in attributs(reste) {
            if cle.is_empty() || valeur.is_empty() {
                return None;
            }
            proprietes.poser(cle, valeur);
        }
        if proprietes.paires.iter().any(|(cle, _)| cle == "type") {
            return None;
        }
    }

    Some(proprietes)
}

/// Un mot au début d'une chaîne, guillemets compris, et ce qui suit.
fn mot_au_debut(texte: &str) -> Option<(Mot, &str)> {
    let texte = texte.trim_start();
    if texte.is_empty() {
        return None;
    }

    if texte.starts_with('"') {
        let mut fin = None;
        let mut echappe = false;
        for (position, caractere) in texte.char_indices().skip(1) {
            if echappe {
                echappe = false;
                continue;
            }
            if caractere == '\\' {
                echappe = true;
                continue;
            }
            if caractere == '"' {
                fin = Some(position + 1);
                break;
            }
        }
        let fin = fin?;
        let mut mot = Mot {
            texte: String::new(),
            cite: true,
        };
        let mut echappe = false;
        for caractere in texte[1..fin - 1].chars() {
            if echappe {
                mot.texte.push(caractere);
                echappe = false;
            } else if caractere == '\\' {
                echappe = true;
            } else {
                mot.texte.push(caractere);
            }
        }
        return Some((mot, &texte[fin..]));
    }

    let fin = texte.find(char::is_whitespace).unwrap_or(texte.len());
    Some((
        Mot {
            texte: texte[..fin].to_string(),
            cite: false,
        },
        &texte[fin..],
    ))
}

/// Lit une ligne d'attributs : `{clé=valeur clé2={valeur à espace}}`.
///
/// `None` si la ligne n'est pas une ligne d'attributs — c'est la grammaire
/// des propriétés qui tranche, jamais l'apparence : `{{c rouge|texte}}` n'en
/// est pas une, et reste ce qu'il est.
pub fn lire_proprietes_ligne(ligne: &str) -> Option<crate::langage::schema::Proprietes> {
    // Une seule enveloppe canonique : `{{clé=valeur …}}`. Une balise inline
    // connue (`{{c …}}`, `{{p …}}`, `{{b …}}`) n'est jamais une propriété.
    let corps = ligne.trim().strip_prefix("{{")?.strip_suffix("}}")?;
    if balise_canonique(corps).is_some() {
        return None;
    }

    if let Some(proprietes) = lire_callout_compact(corps) {
        return Some(proprietes);
    }

    let mut proprietes = crate::langage::schema::Proprietes::vide();
    let mut reste = corps.trim();

    while !reste.is_empty() {
        let fin_mot = reste.find(' ').unwrap_or(reste.len());
        let jeton = &reste[..fin_mot];

        if !jeton.contains('=') {
            // Seuls les noms de préréglage de mise en page connus sont acceptés nus.
            if matches!(
                jeton,
                "encadré"
                    | "encadre"
                    | "plein"
                    | "insécable"
                    | "insecable"
                    | "non-secable"
                    | "collant"
                    | "rogné"
                    | "rogne"
                    | "ombre"
                    | "centré"
                    | "centre"
                    | "droite"
                    | "gauche"
                    | "justifié"
                    | "justifie"
                    | "italique"
                    | "gras"
            ) {
                proprietes.noms.push(jeton.to_string());
                reste = reste[fin_mot..].trim_start();
                continue;
            }
            return None;
        }

        let egal = jeton.find('=')?;
        let cle = reste[..egal].trim();

        if cle.is_empty()
            || cle == "position"
            || !cle
                .chars()
                .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
        {
            return None;
        }

        reste = reste[egal + 1..].trim_start();
        let valeur;
        if reste.starts_with('{') {
            let fin = reste.find('}')?;
            valeur = reste[1..fin].to_string();
            reste = reste[fin + 1..].trim_start();
        } else if reste.starts_with('"') {
            let mut lu = String::new();
            let mut chars = reste[1..].char_indices();
            let mut fin = None;
            while let Some((idx, ch)) = chars.next() {
                if ch == '\\' {
                    if let Some((_, echappe)) = chars.next() {
                        lu.push(echappe);
                    } else {
                        lu.push('\\');
                    }
                } else if ch == '"' {
                    fin = Some(1 + idx + 1);
                    break;
                } else {
                    lu.push(ch);
                }
            }
            let fin = fin?;
            valeur = lu;
            reste = reste[fin..].trim_start();
        } else {
            let fin = reste.find(' ').unwrap_or(reste.len());
            valeur = reste[..fin].to_string();
            reste = reste[fin..].trim_start();
        }

        if valeur.is_empty() || valeur != valeur.trim() {
            return None;
        }

        proprietes.poser(cle, valeur);
    }

    (!proprietes.est_vide()).then_some(proprietes)
}

/// Lit une formule à part : `$$ … $$`, en une ou plusieurs lignes.
///
/// Comme un bloc brut : jamais fermée, elle va jusqu'à la fin du
/// document. Rien n'est jamais une erreur — ce qui ne se lit pas comme
/// une construction se lit comme du texte.
fn lire_formule(lignes: &[&str], index: usize) -> (String, usize) {
    let ligne = lignes[index].trim();

    // En une seule ligne : `$$x^2$$`.
    if ligne.len() > 4 && ligne.ends_with("$$") {
        return (ligne[2..ligne.len() - 2].to_string(), index + 1);
    }

    // Sur ses lignes : le contenu va jusqu'au `$$` fermant.
    let mut contenu = Vec::new();
    let mut suivant = index + 1;

    while suivant < lignes.len() {
        let ligne = lignes[suivant].trim();

        if ligne == "$$" {
            suivant += 1;
            break;
        }

        contenu.push(lignes[suivant]);
        suivant += 1;
    }

    (contenu.join("\n"), suivant)
}

/// La ligne d'ouverture d'un tableau canonique : `{{t}}`, ou sa forme
/// titrée `{{t "Tableau des taux"}}`.
///
/// `None` quand la ligne n'est pas une ouverture de tableau ; `Some("")`
/// quand elle l'est sans titre. Le titre est du texte, entre guillemets,
/// avec les échappements habituels du langage.
fn titre_de_tableau(ligne: &str) -> Option<String> {
    let corps = ligne.trim();
    let corps = corps.strip_prefix("{{")?.strip_suffix("}}")?;
    let (mot, reste) = mot_au_debut(corps)?;

    if mot.cite || mot.texte != "t" {
        return None;
    }

    let reste = reste.trim();
    if reste.is_empty() {
        return Some(String::new());
    }

    let (titre, apres) = mot_au_debut(reste)?;
    if !titre.cite || !apres.trim().is_empty() {
        return None;
    }

    Some(titre.texte)
}

/// Lit un tableau : en-tête, ligne de séparation, lignes.
///
/// La forme est celle du markdown — `| A | B |`, `| --- | :-: |` — et
/// sans la ligne de séparation, ce n'est rien : la ligne est du texte,
/// comme tout ce qui ne se lit pas.
fn lire_tableau(lignes: &[&str], index: usize) -> Option<(crate::langage::schema::Bloc, usize)> {
    // Une balise de tableau peut être seule dans la sélection : l'index peut
    // désigner la fin du texte, et une sélection ne doit jamais faire tomber
    // le parseur.
    let entete = cellules(lignes.get(index)?)?;

    if entete.is_empty() {
        return None;
    }

    // La ligne de séparation est la suivante, sans ligne vide entre deux.
    let alignements = alignements(lignes.get(index + 1)?)?;

    if alignements.len() != entete.len() {
        return None;
    }

    let mut corps = Vec::new();
    let mut suivant = index + 2;
    let mut nb_colonnes = entete.len();

    while let Some(ligne) = lignes.get(suivant) {
        if !ligne.trim_start().starts_with('|') {
            break;
        }

        let Some(cellules) = cellules(ligne) else {
            break;
        };

        // EDITOR-05 : les lignes du corps ont le même nombre de colonnes.
        // Une cellule en plus **élargit** le tableau — jamais de troncature :
        // comble les trous, garde tout le reste.
        nb_colonnes = nb_colonnes.max(cellules.len());

        corps.push(cellules);
        suivant += 1;
    }

    // L'en-tête et les alignements suivent la plus large des lignes.
    let mut entete = entete;
    entete.resize(nb_colonnes, "");
    let mut alignements = alignements;
    alignements.resize(nb_colonnes, crate::langage::schema::Alignement::Gauche);
    for ligne in &mut corps {
        ligne.resize(nb_colonnes, "");
    }

    let entete = entete.into_iter().map(parse_inline).collect();
    let lignes = corps
        .into_iter()
        .map(|ligne| ligne.into_iter().map(parse_inline).collect())
        .collect();

    Some((
        crate::langage::schema::Bloc::Tableau {
            entete,
            lignes,
            alignements,
            titre: String::new(),
        },
        suivant,
    ))
}

/// Les cellules d'une ligne de tableau : entre les barres, les barres
/// échappées restent du contenu.
fn cellules(ligne: &str) -> Option<Vec<&str>> {
    let corps = ligne.trim();

    // La ligne commence et finit par sa barre : c'est elle qui borne.
    let corps = corps.strip_prefix('|')?.strip_suffix('|')?;

    let mut cellules = Vec::new();
    let mut courant = 0usize;
    let mut caracteres = corps.char_indices();

    while let Some((position, caractere)) = caracteres.next() {
        match caractere {
            '\\' => {
                // Le caractère échappé ne fait jamais signe.
                caracteres.next();
            }
            '|' => {
                cellules.push(corps[courant..position].trim());
                courant = position + 1;
            }
            _ => {}
        }
    }

    cellules.push(corps[courant..].trim());
    Some(cellules)
}

/// Les alignements de la ligne de séparation : `---`, `:-:`, `---:`.
fn alignements(ligne: &str) -> Option<Vec<crate::langage::schema::Alignement>> {
    use crate::langage::schema::Alignement;

    let cellules = cellules(ligne)?;
    let mut alignements = Vec::new();

    for cellule in &cellules {
        let trait_ = cellule.trim();

        if trait_.is_empty() {
            return None;
        }

        let gauche = trait_.starts_with(':');
        let droite = trait_.ends_with(':');
        let tirets = trait_.trim_matches(':');

        if tirets.is_empty() || !tirets.chars().all(|c| c == '-') {
            return None;
        }

        alignements.push(match (gauche, droite) {
            (true, true) => Alignement::Centre,
            (false, true) => Alignement::Droite,
            _ => Alignement::Gauche,
        });
    }

    Some(alignements)
}

/// Lit un bloc `{{ch …}` : ses paramètres inline, puis son CSV.
///
/// Le CSV s'arrête à la première ligne vide. Une donnée invalide n'entre pas
/// dans le document : la balise reste alors du texte, comme toute autre
/// syntaxe non reconnue.
pub fn lire_chart(lignes: &[&str], index: usize) -> Option<(crate::langage::schema::Chart, usize)> {
    let ligne = lignes.get(index)?;
    let corps = ligne.trim().strip_prefix("{{ch")?.trim();
    let corps = corps.strip_suffix("}}").unwrap_or(corps).trim();

    let mut chart = crate::langage::schema::Chart::default();
    let attributs = attributs(corps);
    let mut type_vu = false;
    for (cle, valeur) in attributs.iter() {
        match cle.as_str() {
            "type" => {
                chart.type_ = crate::langage::chart::normaliser_type(valeur).to_string();
                type_vu = true;
            }
            "titre" | "title" => chart.titre = valeur.clone(),
            "sous-titre" | "subtitle" => chart.sous_titre = valeur.clone(),
            "x-label" | "axe-x" | "x" => chart.x_label = valeur.clone(),
            "y-label" | "axe-y" | "y" => chart.y_label = valeur.clone(),
            "largeur" | "width" => chart.largeur = valeur.clone(),
            "hauteur" | "height" => chart.hauteur = valeur.clone(),
            "placement" | "position" => {
                chart.placement = placement_compact(valeur).unwrap_or("centre").to_string()
            }
            "legende" | "legend" => chart.legende = oui(valeur),
            "valeurs" | "values" => chart.valeurs = oui(valeur),
            "grille" | "grid" => chart.grille = oui(valeur),
            "graduations" | "ticks" => chart.graduations = oui(valeur),
            "points" => chart.points = oui(valeur),
            "aire" | "area" => chart.aire = oui(valeur),
            "courbe" | "curve" => chart.courbe = valeur.clone(),
            "donut" => chart.donut = oui(valeur),
            "anneau" => {
                let v = valeur.trim();
                if v.ends_with('%') || v.parse::<f32>().is_ok() {
                    chart.donut = true;
                    chart.anneau = v.to_string();
                } else {
                    chart.donut = oui(v);
                }
            }
            "horizontal" | "barres-horizontales" => chart.horizontal = oui(valeur),
            _ => {}
        }
    }

    // La forme concise : `{{ch pie "Titre" 10cm×6cm gauche}}` (mixable avec `clé=valeur`).
    if debut_compact(corps) || attributs.is_empty() {
        for mot in positionnels(corps) {
            let minuscule = mot.texte.to_lowercase();
            if !type_vu && crate::langage::chart::type_connu(&minuscule) {
                chart.type_ = crate::langage::chart::normaliser_type(&minuscule).to_string();
                type_vu = true;
            } else if mot.cite && chart.titre.is_empty() {
                chart.titre = mot.texte;
            } else if let Some((largeur, hauteur)) = taille_compact(&minuscule) {
                chart.largeur = largeur;
                chart.hauteur = hauteur;
            } else if let Some(placement) = placement_compact(&minuscule) {
                chart.placement = placement.to_string();
            } else if minuscule == "sans-legende" || minuscule == "sans-légende" {
                chart.legende = false;
            } else if minuscule == "sans-valeurs" {
                chart.valeurs = false;
            } else if minuscule == "legende" || minuscule == "légende" {
                chart.legende = true;
            } else if minuscule == "valeurs" {
                chart.valeurs = true;
            } else if minuscule == "grille" || minuscule == "avec-grille" {
                chart.grille = true;
            } else if minuscule == "sans-grille" {
                chart.grille = false;
            } else if minuscule == "graduations" || minuscule == "avec-graduations" {
                chart.graduations = true;
            } else if minuscule == "sans-graduations" {
                chart.graduations = false;
            } else if minuscule == "points" || minuscule == "avec-points" {
                chart.points = true;
            } else if minuscule == "sans-points" {
                chart.points = false;
            } else if minuscule == "aire" || minuscule == "remplie" {
                chart.aire = true;
            } else if minuscule == "donut" || minuscule == "anneau" {
                chart.donut = true;
            } else if minuscule == "horizontal" || minuscule == "barres-horizontales" {
                chart.horizontal = true;
            } else if chart.titre.is_empty() {
                chart.titre = mot.texte;
            }
        }
    }

    let mut donnees = String::new();
    let mut suivant = index + 1;
    while let Some(ligne) = lignes.get(suivant) {
        if ligne.trim().is_empty() {
            break;
        }
        if !donnees.is_empty() {
            donnees.push('\n');
        }
        donnees.push_str(ligne);
        suivant += 1;
    }

    if donnees.trim().is_empty() {
        return None;
    }
    chart.donnees = donnees;
    if crate::langage::chart::valider(&chart).is_err() {
        return None;
    }

    Some((chart, suivant))
}

/// La ligne commence-t-elle par la forme concise plutôt que par des
/// `clé=valeur` ?
///
/// Le premier mot est alors un type, une taille, un placement ou un titre
/// entre guillemets. Cette distinction protège aussi les titres qui
/// contiennent un `=`.
fn debut_compact(corps: &str) -> bool {
    let premier = corps.split_whitespace().next().unwrap_or("");
    if premier.is_empty() {
        return false;
    }
    if premier.starts_with('"') {
        return true;
    }
    if premier.contains('=') {
        return false;
    }
    let premier = premier.to_lowercase();
    crate::langage::chart::type_connu(&premier)
        || taille_compact(&premier).is_some()
        || placement_compact(&premier).is_some()
}

/// Un mot de la ligne de balise : son texte, et s'il était entre guillemets.
struct Mot {
    texte: String,
    cite: bool,
}

/// Les mots d'une balise compacte, guillemets et espaces compris.
fn positionnels(corps: &str) -> Vec<Mot> {
    let caracteres: Vec<char> = corps.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;

    while i < caracteres.len() {
        while i < caracteres.len() && caracteres[i].is_whitespace() {
            i += 1;
        }
        if i >= caracteres.len() {
            break;
        }

        if caracteres[i] == '"' {
            i += 1;
            let mut texte = String::new();
            while i < caracteres.len() {
                if caracteres[i] == '\\' && i + 1 < caracteres.len() {
                    texte.push(caracteres[i + 1]);
                    i += 2;
                    continue;
                }
                if caracteres[i] == '"' {
                    i += 1;
                    break;
                }
                texte.push(caracteres[i]);
                i += 1;
            }
            out.push(Mot { texte, cite: true });
            continue;
        }

        let debut = i;
        while i < caracteres.len() && !caracteres[i].is_whitespace() {
            i += 1;
        }
        out.push(Mot {
            texte: caracteres[debut..i].iter().collect(),
            cite: false,
        });
    }

    out
}

/// Une taille compacte : `10cm×6cm`, `10x6`, `12cm` (largeur seule).
fn taille_compact(token: &str) -> Option<(String, String)> {
    let normal = token.replace(['×', '*'], "x");
    let (largeur, hauteur) =
        if let Some((gauche, droite)) = normal.split_once('x').or_else(|| normal.split_once('/')) {
            (gauche, droite)
        } else if est_mesure(&normal) {
            (normal.as_str(), "6cm")
        } else {
            return None;
        };

    Some((mesure_compacte(largeur), mesure_compacte(hauteur)))
}

fn mesure_compacte(valeur: &str) -> String {
    let valeur = valeur.trim();
    if !valeur.is_empty() && valeur.chars().all(|c| c.is_ascii_digit() || c == '.') {
        format!("{valeur}cm")
    } else {
        valeur.to_string()
    }
}

fn est_mesure(token: &str) -> bool {
    token == "auto"
        || token.chars().all(|c| c.is_ascii_digit() || c == '.')
        || ["cm", "mm", "em", "pt", "in", "pc", "%"]
            .iter()
            .any(|unite| token.ends_with(unite))
}

/// Un placement compact ; `centre` par défaut.
fn placement_compact(token: &str) -> Option<&'static str> {
    match token.trim().to_lowercase().as_str() {
        "centre" => Some("centre"),
        "gauche" => Some("gauche"),
        "droite" => Some("droite"),
        "pleine-largeur" | "pleine" => Some("pleine-largeur"),
        _ => None,
    }
}

/// Les attributs `clé=valeur` d'une ligne de balise, guillemets compris.
fn attributs(corps: &str) -> Vec<(String, String)> {
    let caracteres: Vec<char> = corps.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < caracteres.len() {
        while i < caracteres.len() && caracteres[i].is_whitespace() {
            i += 1;
        }
        let debut = i;
        while i < caracteres.len() && !caracteres[i].is_whitespace() && caracteres[i] != '=' {
            i += 1;
        }
        let cle: String = caracteres[debut..i].iter().collect();
        while i < caracteres.len() && caracteres[i].is_whitespace() {
            i += 1;
        }
        if i >= caracteres.len() || caracteres[i] != '=' {
            continue;
        }
        i += 1;
        while i < caracteres.len() && caracteres[i].is_whitespace() {
            i += 1;
        }
        let mut valeur = String::new();
        if caracteres.get(i) == Some(&'"') {
            i += 1;
            while i < caracteres.len() {
                if caracteres[i] == '\\' && i + 1 < caracteres.len() {
                    valeur.push(caracteres[i + 1]);
                    i += 2;
                    continue;
                }
                if caracteres[i] == '"' {
                    i += 1;
                    break;
                }
                valeur.push(caracteres[i]);
                i += 1;
            }
        } else {
            let debut = i;
            while i < caracteres.len() && !caracteres[i].is_whitespace() {
                i += 1;
            }
            valeur = caracteres[debut..i].iter().collect();
        }
        if !cle.is_empty() {
            out.push((cle, valeur));
        }
    }
    out
}

fn oui(valeur: &str) -> bool {
    matches!(
        valeur.trim().to_lowercase().as_str(),
        "oui" | "true" | "1" | "vrai"
    )
}

/// Lit une image : `![légende](chemin)`. `None` si la forme n'y est pas.
///
/// La forme est celle du lien, à l'`!` près : elle hérite donc de tout ce
/// que le lecteur de lien sait déjà — l'imbrication des crochets, les
/// échappements, l'opacité du code, et les cibles qui portent des
/// parenthèses échappées. Une légende qui contient un lien se lit juste.
pub fn lire_image(ligne: &str) -> Option<(Vec<crate::langage::schema::Inline>, String)> {
    let corps = ligne.trim().strip_prefix('!')?;
    let (texte, cible, reste) = lien(corps)?;

    // Rien après la forme : une image est une ligne, pas une phrase.
    if !reste.trim().is_empty() {
        return None;
    }

    // La légende peut se trouver dans le lien : `![alt](chemin | légende)`.
    // Le `|` sépare le chemin de la légende — la légende l'emporte sur
    // le texte alternatif, qui reste pour l'accessibilité.
    if let Some((chemin, legende)) = cible.split_once('|') {
        let legende = legende.trim();
        return Some((parse_inline(legende), chemin.trim().to_string()));
    }

    Some((parse_inline(&texte), cible))
}

/// Lit un groupe placé : `{{place haut}}` … `{{/place}}`.
///
/// Le groupe est un document ordinaire : plusieurs blocs, des titres, des
/// listes. La position est un mot (`haut`, `centre`, `bas`, `gauche`…), pas
/// une propriété.
fn lire_place(lignes: &[&str], index: usize) -> Option<(Bloc, usize)> {
    let ligne = lignes.get(index)?.trim();
    let corps = ligne.strip_prefix("{{place")?;

    if !corps.starts_with(char::is_whitespace) && !corps.starts_with("}}") {
        return None;
    }

    let corps = corps.strip_suffix("}}")?.trim();
    let mut proprietes = crate::langage::schema::Proprietes::vide();
    let mut vertical: Option<&'static str> = None;
    let mut horizontal: Option<&'static str> = None;
    let mut position_complete: Option<&'static str> = None;

    for (cle, valeur) in attributs(corps) {
        match cle.as_str() {
            "x" | "y" | "largeur" => {
                if valeur.trim().is_empty() {
                    return None;
                }
                proprietes.poser(cle, valeur);
            }
            _ => return None,
        }
    }

    for mot in positionnels(corps) {
        if mot.texte.contains('=') {
            continue;
        }
        let position = crate::langage::schema::Proprietes::position_canonique(&mot.texte)?;

        match position {
            "haut" | "bas" => {
                if vertical.is_some() {
                    return None;
                }
                vertical = Some(position);
            }
            "gauche" | "droite" => {
                if horizontal.is_some() {
                    return None;
                }
                horizontal = Some(position);
            }
            "centre" => {
                if vertical.is_none() && horizontal.is_none() && position_complete.is_none() {
                    position_complete = Some("centre");
                }
            }
            "haut-gauche" | "haut-droite" | "bas-gauche" | "bas-droite" => {
                if position_complete.is_some() || vertical.is_some() || horizontal.is_some() {
                    return None;
                }
                position_complete = Some(position);
            }
            _ => return None,
        }
    }

    let position = match (position_complete, vertical, horizontal) {
        (Some(position), None, None) => position,
        (None, Some(vertical), Some(horizontal)) => match (vertical, horizontal) {
            ("haut", "gauche") => "haut-gauche",
            ("haut", "droite") => "haut-droite",
            ("bas", "gauche") => "bas-gauche",
            ("bas", "droite") => "bas-droite",
            _ => return None,
        },
        (None, Some(vertical), None) => vertical,
        (None, None, Some(horizontal)) => horizontal,
        (None, None, None) => {
            if proprietes
                .paires
                .iter()
                .any(|(cle, _)| cle == "x" || cle == "y")
            {
                "haut-gauche"
            } else {
                "centre"
            }
        }
        _ => return None,
    };
    proprietes.poser("position", position);

    let mut fin = index + 1;
    let mut profondeur = 0usize;

    while fin < lignes.len() {
        let ligne = lignes[fin].trim();

        if ligne == "{{/place}}" {
            if profondeur == 0 {
                break;
            }
            profondeur -= 1;
        } else if ligne == "{{place}}" || ligne.starts_with("{{place ") {
            profondeur += 1;
        }

        fin += 1;
    }

    if fin >= lignes.len() {
        return None;
    }

    let contenu = parse(&lignes[index + 1..fin].join("\n")).blocs;
    Some((
        Bloc::Place {
            proprietes,
            contenu,
        },
        fin + 1,
    ))
}

/// Lit une page de garde : tout ce qui se trouve entre `{{garde}}` et
/// `{{/garde}}` est un document ordinaire. Sans fermeture, ce n'est pas une
/// page de garde : les deux lignes restent du texte.
fn lire_garde(lignes: &[&str], index: usize) -> Option<(Vec<Bloc>, usize)> {
    let mut fin = index + 1;
    while fin < lignes.len() {
        if lignes[fin].trim() == "{{/garde}}" {
            let contenu = lignes[index + 1..fin].join("\n");
            let document = parse(&contenu);
            return Some((document.blocs, fin + 1));
        }
        fin += 1;
    }
    None
}

/// Lit un bloc brut Typst, jusqu'au délimiteur fermant de longueur compatible.
///
/// Les fences internes plus courtes restent du contenu ; le sérialiseur choisit
/// une ouverture plus longue que toute séquence présente dans le texte brut.
/// Renvoie le contenu brut et l'index de la ligne suivante.
fn lire_brut(lignes: &[&str], index: usize) -> (String, usize) {
    let longueur_ouverture = longueur_fence(lignes[index]).max(3);
    let mut contenu = Vec::new();
    let mut suivant = index + 1;

    while suivant < lignes.len() {
        if ferme_fence(lignes[suivant], longueur_ouverture) {
            return (contenu.join("\n"), suivant + 1);
        }

        contenu.push(lignes[suivant]);
        suivant += 1;
    }

    (contenu.join("\n"), suivant)
}

/// Lit une liste (à puces ou numérotée), jusqu'à une ligne qui n'en est plus.
///
/// Renvoie les éléments et l'index de la ligne suivante.
fn lire_liste(lignes: &[&str], index: usize, prefixe: &str) -> (Vec<ElementListe>, usize) {
    let mut items = Vec::new();
    let mut suivant = index;

    while suivant < lignes.len() {
        let ligne = lignes[suivant];

        // Le niveau d'imbrication : deux espaces de retrait par niveau
        // (bug-report-10, 3.1).
        let niveau = (ligne.len() - ligne.trim_start().len()) / 2;

        let contenu = if ligne.trim_start().starts_with('\\') {
            None
        } else if prefixe.is_empty() {
            // Liste numérotée : `1. texte`.
            if est_numero(ligne) {
                let debut = ligne.trim_start();
                let chiffres = debut.chars().take_while(|c| c.is_ascii_digit()).count();
                Some(&debut[chiffres + 2..])
            } else {
                None
            }
        } else if ligne.trim_start().starts_with(prefixe) {
            Some(&ligne.trim_start()[prefixe.len()..])
        } else {
            None
        };

        match contenu {
            Some(texte) => {
                items.push(ElementListe {
                    niveau,
                    contenu: parse_inline(texte.trim()),
                });
                suivant += 1;
            }
            None => break,
        }
    }

    (items, suivant)
}

/// Lit un paragraphe : une ligne, et une seule.
///
/// C'est la règle de la demande du 2026-12-01 : un saut de ligne est un
/// nouveau paragraphe. Les lignes ne se joignent plus par une espace ; une
/// ligne vide reste distincte et devient un [`Bloc::LigneVide`].
fn lire_paragraphe(lignes: &[&str], index: usize) -> (String, usize) {
    let ligne = lignes[index].trim().to_string();
    (ligne, index + 1)
}

/// Analyse une suite d'éléments inline.
///
/// Le balisage est reconnu : `**gras**`, `*italique*` ou `_italique_`,
/// `***gras+italique***`, `` `code` ``, `@clé`, `[texte](cible)`,
/// `{couleur:texte}`. La barre oblique échappe le caractère qui la suit.
fn parse_inline(texte: &str) -> Vec<Inline> {
    let mut elements = Vec::new();
    let mut tampon = String::new();
    let mut reste = texte;

    // L'échappement et le texte nu s'accumulent dans `tampon` : un paragraphe
    // sans balisage ne doit pas produire un élément par caractère.
    macro_rules! vider {
        () => {
            if !tampon.is_empty() {
                elements.push(Inline::Texte(std::mem::take(&mut tampon)));
            }
        };
    }

    while let Some(caractere) = reste.chars().next() {
        // Une barre oblique ouvre un **littéral** : le caractère qui suit ne
        // reçoit aucune interprétation — ni syntaxique, ni typographique.
        // Les échappements qui se suivent forment un seul littéral.
        if caractere == '\\' {
            vider!();

            let mut litteral = String::new();
            let mut position = 1;

            loop {
                // Le caractère que la barre porte.
                let Some(litterel) = reste[position..].chars().next() else {
                    // Une barre oblique en fin de texte reste elle-même.
                    litteral.push('\\');
                    break;
                };

                litteral.push(litterel);
                position += litterel.len_utf8();

                // Une autre barre enchaîne l'échappement ; sinon la main est
                // rendue au parseur.
                if reste[position..].starts_with('\\') {
                    position += 1;
                } else {
                    break;
                }
            }

            if !litteral.is_empty() {
                elements.push(Inline::Litteral(litteral));
            }

            reste = &reste[position..];
            continue;
        }

        // Gras + italique : `***texte***`.
        if let Some((contenu, apres)) = emphasis(reste, "***") {
            vider!();
            elements.push(Inline::GrasItalique(parse_inline(contenu)));
            reste = apres;
            continue;
        }

        // Gras : `**texte**`.
        if let Some((contenu, apres)) = emphasis(reste, "**") {
            vider!();
            elements.push(Inline::Gras(parse_inline(contenu)));
            reste = apres;
            continue;
        }

        // Souligné : `__texte__`.
        if let Some((contenu, apres)) = emphasis(reste, "__") {
            vider!();
            elements.push(Inline::Souligne(parse_inline(contenu)));
            reste = apres;
            continue;
        }

        // Barré : `~~texte~~`.
        if let Some((contenu, apres)) = emphasis(reste, "~~") {
            vider!();
            elements.push(Inline::Barre(parse_inline(contenu)));
            reste = apres;
            continue;
        }

        // Italique : `*texte*` ou `_texte_` (la seconde forme sert à
        // l'imbrication : `**gras _et italique_**`). Le `_`, lui, n'ouvre
        // qu'à une **frontière de mot** : `snake_case` est du texte
        // technique, pas deux mots dont le second serait en italique.
        let frontiere = {
            let avant = &texte[..texte.len() - reste.len()];
            !avant.chars().last().is_some_and(|c| c.is_alphanumeric())
        };

        if let Some((contenu, apres)) =
            emphasis(reste, "*").or_else(|| frontiere.then(|| emphasis(reste, "_")).flatten())
        {
            vider!();
            elements.push(Inline::Italique(parse_inline(contenu)));
            reste = apres;
            continue;
        }

        // Code : `` `texte` ``.
        if let Some((contenu, apres)) = delimit(reste, "`") {
            vider!();
            elements.push(Inline::Code(contenu.to_string()));
            reste = apres;
            continue;
        }

        // Formule en ligne : `$x^2$` — une bande opaque comme le code.
        if let Some((contenu, apres)) = delimit(reste, "$") {
            vider!();
            elements.push(Inline::Formule(contenu.to_string()));
            reste = apres;
            continue;
        }

        // Note : `^[texte]`.
        if let Some((contenu, apres)) = note(reste) {
            vider!();
            elements.push(Inline::Note(parse_inline(contenu)));
            reste = apres;
            continue;
        }

        // Une balise dans la forme canonique unifiée : `{{c …}}`,
        // `{{d …}}`, `{{g …}}`, `{{b …}}`.
        if let Some(balise) = balise_canonique(reste) {
            vider!();
            elements.push(balise);
            reste = &reste[fin_de_balise_canonique(reste).unwrap_or(reste.len())..];
            continue;
        }

        if let Some((contenu, apres)) = reference_bible(reste)
            && let Some((parties, forme)) = crate::langage::references::lire_groupe_complet(contenu)
        {
            vider!();
            match forme {
                Some(forme) => elements.push(Inline::BibleForme {
                    elements: parties,
                    forme,
                }),
                None => elements.push(Inline::Bible(parties)),
            }
            reste = apres;
            continue;
        }

        // Citation : `@clé`, `@clé[p. 45]`, ou un appel groupé
        // `@clé[p. 45]; @autre` qui réunit ses références dans une note.
        // Une adresse électronique ne s'ouvre pas ici : le `@` y est collé à
        // un mot, et la frontière est la même pour tous les lecteurs.
        let avant = &texte[..texte.len() - reste.len()];
        if (crate::langage::citation::frontiere(avant) || citation_collee_au_mot(reste))
            && let Some((references, apres)) = appel(reste)
        {
            vider!();
            elements.push(Inline::Citation(references));
            reste = apres;
            continue;
        }

        // Lien interne : `[[référence|texte]]`. Avant le lien externe, qui
        // verrait le premier crochet comme un texte de lien.
        if let Some((reference, texte_lien, afficher_titre, apres)) = lien_interne(reste) {
            vider!();
            elements.push(Inline::LienInterne {
                reference,
                texte: parse_inline(&texte_lien),
                afficher_titre,
            });
            reste = apres;
            continue;
        }

        // Lien : `[texte](cible)`.
        if let Some((texte_lien, cible, apres)) = lien(reste) {
            vider!();
            elements.push(Inline::Lien {
                texte: parse_inline(&texte_lien),
                cible,
            });
            reste = apres;
            continue;
        }

        tampon.push(caractere);
        reste = &reste[caractere.len_utf8()..];
    }

    vider!();

    elements
}

/// Lit une emphase ouverte au début de `texte`.
///
/// Le délimiteur ouvrant doit précéder un caractère non blanc — `**gras**`
/// colle au texte, comme dans `l'**Église**`. Le délimiteur fermant doit
/// suivre un caractère non blanc : `2 * 3` reste une multiplication.
fn emphasis<'a>(texte: &'a str, delim: &str) -> Option<(&'a str, &'a str)> {
    let reste = texte.strip_prefix(delim)?;

    // Un `*` seul ne doit pas être pris pour l'ouverture de `**`.
    if reste.starts_with('*') || reste.starts_with(|c: char| c.is_whitespace()) {
        return None;
    }

    let mut curseur = 0;
    let mut dernier: Option<char> = None;

    while curseur < reste.len() {
        let caractere = reste[curseur..].chars().next()?;

        // Une barre oblique et le caractère qu'elle porte font un tout.
        if caractere == '\\' {
            if let Some(litteral) = reste[curseur + 1..].chars().next() {
                dernier = Some(litteral);
                curseur += 1 + litteral.len_utf8();
                continue;
            }

            dernier = Some('\\');
            curseur += 1;
            continue;
        }

        // Un code est opaque : ce qui s'y trouve ne ferme pas l'emphase.
        if caractere == '`'
            && let Some(fin) = fin_du_code(reste, curseur)
        {
            dernier = Some('`');
            curseur = fin;
            continue;
        }

        if reste[curseur..].starts_with(delim)
            && curseur > 0
            && dernier.is_some_and(|d| !d.is_whitespace())
        {
            return Some((&reste[..curseur], &reste[curseur + delim.len()..]));
        }

        dernier = Some(caractere);
        curseur += caractere.len_utf8();
    }

    None
}

/// Trouve un texte entre deux délimiteurs identiques, sans contrainte de blanc.
///
/// Sert au code inline, dont le contenu est **littéral** : ni échappement ni
/// balisage n'y sont reconnus. Sa seule règle est de ne pas contenir le
/// délimiteur lui-même — un code ne contient pas de backtick.
fn delimit<'a>(texte: &'a str, delim: &str) -> Option<(&'a str, &'a str)> {
    let reste = texte.strip_prefix(delim)?;
    let ferme = reste.find(delim)?;

    Some((&reste[..ferme], &reste[ferme + delim.len()..]))
}

/// Une note : `^[texte]`.
///
/// Le crochet fermant se cherche à l'épreuve des échappements **et de
/// l'imbrication** : une note peut contenir un lien `[x](y)` ou une autre
/// note, dont les crochets se comptent par paire. Un crochet échappé n'en
/// ferme aucun.
fn note(texte: &str) -> Option<(&str, &str)> {
    let apres_ouverture = texte.strip_prefix("^[")?;
    let (contenu, reste) = jusqu_au_crochet_fermant(apres_ouverture)?;

    Some((contenu, reste))
}

/// Une balise dans la forme canonique unifiée.
///
/// Une autre graphie n'est pas une balise : elle reste du texte.
fn balise_canonique(texte: &str) -> Option<Inline> {
    let _ = texte.strip_prefix("{{")?;
    let fin = fin_de_balise_canonique(texte)?;
    let interieur = &texte[2..fin - 2];

    let (nom, reste) = interieur
        .split_once(char::is_whitespace)
        .map(|(nom, reste)| (nom, reste.trim()))
        .unwrap_or((interieur, ""));

    match nom.to_lowercase().as_str() {
        "c" => {
            let (tete, contenu) = reste.split_once('|').unwrap_or((reste, ""));
            let couleur = tete.trim();
            if couleur.is_empty()
                || couleur.contains(['{', '}', '|', '\\', '\n', '*', '`', '@', '['])
            {
                return None;
            }
            Some(Inline::Canonique(Box::new(Inline::Couleur {
                couleur: couleur.to_string(),
                contenu: parse_inline(contenu),
            })))
        }
        "d" => {
            let spec = reste.trim();
            if spec.is_empty() {
                return None;
            }
            Some(Inline::Canonique(Box::new(Inline::Date(spec.to_string()))))
        }
        "g" => {
            let mut mots = reste.split_whitespace();
            let cle = mots.next()?;
            if !crate::project::glossaire::EntreeGlossaire::cle_valide(cle) {
                return None;
            }
            let mut majuscule = false;
            let mut pluriel = false;
            for mot in mots {
                match mot {
                    "majuscule" => majuscule = true,
                    "pluriel" => pluriel = true,
                    _ => return None,
                }
            }
            Some(Inline::Canonique(Box::new(Inline::Glo {
                cle: cle.to_string(),
                majuscule,
                pluriel,
            })))
        }
        "b" => {
            let contenu = reste.trim();
            let (parties, forme) = crate::langage::references::lire_groupe_complet(contenu)?;
            match forme {
                Some(forme) => Some(Inline::Canonique(Box::new(Inline::BibleForme {
                    elements: parties,
                    forme,
                }))),
                None => Some(Inline::Canonique(Box::new(Inline::Bible(parties)))),
            }
        }
        "p" => {
            let (tete, contenu) = reste.split_once('|').unwrap_or((reste, ""));
            let cle = tete.trim();
            if !crate::project::personnes::EntreePersonne::cle_valide(cle) {
                return None;
            }
            Some(Inline::Canonique(Box::new(Inline::Personne {
                cle: cle.to_string(),
                contenu: parse_inline(contenu),
            })))
        }
        "m" => {
            let cle = reste.trim();
            crate::langage::schema::cle_meta_valide(cle).then(|| Inline::Meta(cle.to_string()))
        }
        _ => None,
    }
}

fn fin_de_balise_canonique(texte: &str) -> Option<usize> {
    // Une balise peut en contenir une autre : `{{c red|^[{{g mot}}]}}`.
    // On suit les doubles accolades imbriquées, plutôt que de couper à la
    // première fermeture rencontrée.
    let mut profondeur = 0usize;
    let mut position = 0usize;

    while position + 1 < texte.len() {
        // Une accolade échappée est du contenu, jamais une fermeture : dans
        // `{{c red|\}}}}`, le premier `}` appartient au littéral.
        if texte[position..].starts_with('\\') {
            position += 1;
            if let Some(caractere) = texte[position..].chars().next() {
                position += caractere.len_utf8();
            }
            continue;
        }

        if texte[position..].starts_with("{{") {
            profondeur += 1;
            position += 2;
            continue;
        }

        if texte[position..].starts_with("}}") {
            if profondeur == 0 {
                return Some(position + 2);
            }
            profondeur -= 1;
            position += 2;
            if profondeur == 0 {
                return Some(position);
            }
            continue;
        }

        position += texte[position..].chars().next().map_or(1, char::len_utf8);
    }

    None
}

/// Trouve la première occurrence non échappée de `marque` (2 octets ASCII).
fn trouver_fermeture_non_echappee(texte: &str, marque: &str) -> Option<usize> {
    let mut i = 0;
    while i < texte.len() {
        let restant = &texte[i..];
        if restant.starts_with('\\') {
            let mut chars = restant.chars();
            chars.next();
            if let Some(suivant) = chars.next() {
                i += 1 + suivant.len_utf8();
                continue;
            }
            i += 1;
            continue;
        }
        if restant.starts_with(marque) {
            return Some(i);
        }
        let ch = restant.chars().next()?;
        i += ch.len_utf8();
    }
    None
}

/// Une référence biblique entre doubles accolades : `{{Jean 3:16}}`, et un
/// groupe : `{{Jn 3:16 ; Gn 1:1}}`. Une accolade jamais fermée n'ouvre rien.
fn reference_bible(texte: &str) -> Option<(&str, &str)> {
    let apres = texte.strip_prefix("{{")?;
    // `{{m …}}` appartient aux métadonnées. Une clé invalide ne doit pas
    // être avalée par la lecture biblique : elle reste du texte.
    if apres
        .strip_prefix('m')
        .is_some_and(|suite| suite.starts_with(char::is_whitespace))
    {
        return None;
    }
    let fin = trouver_fermeture_non_echappee(apres, "}}")?;
    Some((&apres[..fin], &apres[fin + 2..]))
}

/// La fin d'un code inline ouvert par le backtick en `position`, s'il existe.
///
/// Un code est une **bande opaque** pour les balayages qui l'entourent : ce
/// qui s'y trouve ne ferme ni une emphase, ni une note, ni une couleur. Un
/// backtick jamais fermé n'ouvre pas de code — il reste du texte.
fn fin_du_code(texte: &str, position: usize) -> Option<usize> {
    let ferme = texte[position + 1..].find('`')?;
    Some(position + 1 + ferme + 1)
}

/// Le contenu d'un `[` ouvert, jusqu'au `]` qui le ferme.
///
/// Les crochets se comptent par paire et les échappements par unité :
/// `[un [deux] trois]` tient entier, comme `[un \] caché]`.
fn jusqu_au_crochet_fermant(texte: &str) -> Option<(&str, &str)> {
    let mut profondeur = 1;
    let mut curseur = 0;

    while curseur < texte.len() {
        let caractere = texte[curseur..].chars().next()?;

        if caractere == '\\' {
            if let Some(litteral) = texte[curseur + 1..].chars().next() {
                curseur += 1 + litteral.len_utf8();
                continue;
            }

            curseur += 1;
            continue;
        }

        // Un code est opaque : ce qui s'y trouve ne compte pas.
        if caractere == '`'
            && let Some(fin) = fin_du_code(texte, curseur)
        {
            curseur = fin;
            continue;
        }

        match caractere {
            '[' => profondeur += 1,
            ']' => {
                profondeur -= 1;

                if profondeur == 0 {
                    return Some((&texte[..curseur], &texte[curseur + 1..]));
                }
            }
            _ => {}
        }

        curseur += caractere.len_utf8();
    }

    None
}

/// Le contenu d'une `(` ouverte, jusqu'à la `)` qui la ferme, **déséchappé**.
///
/// Les parenthèses d'une cible de lien sont échappées à l'écriture ; la
/// lecture les rend littérales. Une barre oblique y échappe ce qui suit.
fn jusqu_au_parenthese_fermante(texte: &str) -> Option<(String, &str)> {
    let mut contenu = String::new();
    let mut caracteres = texte.chars();

    while let Some(caractere) = caracteres.next() {
        match caractere {
            '\\' => contenu.push(caracteres.next()?),
            ')' => return Some((contenu, caracteres.as_str())),
            _ => contenu.push(caractere),
        }
    }

    None
}

/// Une citation écrite sans espace après un mot : `famille@grudem[p. 981]`.
///
/// La frontière ordinaire protège les adresses électroniques
/// (`user@example.com`) : elle refuse tout `@` précédé d'une lettre. Mais
/// l'auteur écrit souvent la référence collée au mot qu'elle appuie, et Typst
/// lui-même la reconnaît. On accepte donc ce cas quand l'appel est
/// **explicite** : une mention de page (`[p. 981]`) ou une clé qui n'a pas la
/// forme d'un domaine (un point sans page reste une adresse probable).
fn citation_collee_au_mot(reste: &str) -> bool {
    let Some((references, _)) = appel(reste) else {
        return false;
    };

    references.iter().any(|reference| reference.page.is_some()) || !references[0].cle.contains('.')
}

/// Un appel de citation : `@clé`, `@clé[p. 45]`, ou plusieurs références.
///
/// Un appel est **une** note de bas de page : ses références se joignent par
/// `; ` — `@dupont2023[p. 45]; @martin2020` — et s'y retrouvent toutes. Un
/// mot entre deux rompt le groupe : `@a; puis @b` reste deux appels, donc
/// deux notes.
pub(crate) fn appel(texte: &str) -> Option<(Vec<Reference>, &str)> {
    let (premiere, mut reste) = reference(texte)?;
    let mut references = vec![premiere];

    while let Some((autre, apres)) = suite_appel(reste) {
        references.push(autre);
        reste = apres;
    }

    Some((references, reste))
}

/// La suite d'un appel : `; ` puis une autre référence, ou rien du tout.
fn suite_appel(texte: &str) -> Option<(Reference, &str)> {
    let apres = texte.trim_start().strip_prefix(';')?;
    reference(apres.trim_start())
}

/// Une référence : `@clé`, suivie de sa mention de page entre crochets.
///
/// La clé est une suite de caractères alphanumériques, tirets et underscores.
/// La page s'écrit telle qu'elle apparaîtra — `p. 45`, `pp. 12-15`,
/// `chap. 3` — et une barre oblique y rend littéral le caractère suivant.
fn reference(texte: &str) -> Option<(Reference, &str)> {
    let apres = texte.strip_prefix('@')?;

    let mut fin = apres
        .char_indices()
        .find(|(_, c)| !crate::langage::citation::est_caractere_de_cle(*c))
        .map(|(i, _)| i)
        .unwrap_or(apres.len());

    // Le point final d'une phrase n'appartient pas à la clé, même si les
    // points intérieurs (`smith.2020`) en font partie.
    while fin > 0 && apres[..fin].ends_with(['.', ':']) {
        fin -= 1;
    }

    if fin == 0 {
        return None;
    }

    let cle = &apres[..fin];
    if !crate::langage::citation::cle_valide(cle) {
        return None;
    }
    let reste = &apres[fin..];

    let Some(page_brute) = reste.strip_prefix('[') else {
        return Some((Reference::new(cle), reste));
    };

    match lire_page(page_brute) {
        // Une page vide n'est pas de page : `@clé[]` est `@clé`.
        Some((page, apres)) if page.is_empty() => Some((Reference::new(cle), apres)),
        Some((page, apres)) => Some((Reference::new(cle).avec_page(page), apres)),
        // Un crochet jamais fermé n'ouvre pas de page : la référence reste
        // nue, et les crochets qui suivent redeviennent du texte.
        None => Some((Reference::new(cle), reste)),
    }
}

/// L'appel de citation qui contient une position, et sa plage dans le texte.
///
/// C'est la porte du composeur sur une citation déjà écrite : un appel peut
/// réunir plusieurs références, et c'est son texte **entier** qu'il faut
/// connaître pour l'ouvrir dessus et le réécrire à la fin. On remonte aux `@`
/// précédents — un appel commence toujours par l'un d'eux, et un `@` échappé
/// n'en ouvre pas —, et le plus proche dont la plage contient la position est
/// le bon.
pub fn appel_autour(texte: &str, offset: usize) -> Option<(Vec<Reference>, usize, usize)> {
    let offset = offset.min(texte.len());
    let mut candidats = Vec::new();

    for (start, _) in texte.match_indices('@') {
        if start > offset {
            break;
        }

        // Un `@` échappé est du texte, pas un appel.
        if texte[..start].ends_with('\\') {
            continue;
        }

        // Un `@` collé à un mot est du texte : une adresse électronique
        // n'ouvre jamais le composeur.
        if !crate::langage::citation::frontiere(&texte[..start]) {
            continue;
        }

        candidats.push(start);
    }

    for start in candidats {
        let Some((references, reste)) = appel(&texte[start..]) else {
            continue;
        };

        let fin = texte.len() - reste.len();

        // Le premier `@` dont la plage contient la position ouvre l'appel du
        // plus **ancien** : c'est lui qui englobe un groupe entier, là où le
        // plus proche ne donnerait que la dernière référence.
        if offset <= fin {
            return Some((references, start, fin));
        }
    }

    None
}

/// Lit une mention de page, jusqu'au crochet fermant.
fn lire_page(texte: &str) -> Option<(String, &str)> {
    let mut page = String::new();
    let mut caracteres = texte.chars();

    while let Some(caractere) = caracteres.next() {
        match caractere {
            // Une barre oblique rend littéral le caractère suivant.
            '\\' => page.push(caracteres.next()?),
            ']' => return Some((page.trim().to_string(), caracteres.as_str())),
            _ => page.push(caractere),
        }
    }

    None
}

/// Un lien : `[texte](cible)`.
///
/// Le texte se lit jusqu'au crochet fermant à l'épreuve de l'imbrication —
/// il peut contenir une note ou un autre lien —, et la cible jusqu'à la
/// parenthèse fermante, déséchappée.
/// Un lien interne : `[[référence|texte]]`.
fn lien_interne(texte: &str) -> Option<(String, String, bool, &str)> {
    let apres_ouvert = texte.strip_prefix("[[")?;
    let fin = trouver_fermeture_non_echappee(apres_ouvert, "]]")?;
    let interieur = &apres_ouvert[..fin];
    let (partie_reference, texte_lien) =
        interieur.split_once('|').unwrap_or((interieur, interieur));

    let mut mots = partie_reference.split_whitespace();
    let reference = mots.next()?;
    let mut afficher_titre = false;

    // L'option est écrite après la référence : `[[t show-title=true|titre]]`.
    // Une option inconnue laisse la ligne du texte plutôt que de l'interpréter
    // à moitié.
    for option in mots {
        match option.to_ascii_lowercase().as_str() {
            "show-title=true" => afficher_titre = true,
            "show-title=false" => afficher_titre = false,
            _ => return None,
        }
    }

    if reference.is_empty()
        || reference.contains(['[', ']', '\n'])
        || !reference
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_.:".contains(c))
    {
        return None;
    }

    Some((
        reference.to_string(),
        texte_lien.to_string(),
        afficher_titre,
        &apres_ouvert[fin + 2..],
    ))
}

fn lien(texte: &str) -> Option<(String, String, &str)> {
    let apres_ouvert = texte.strip_prefix('[')?;

    let (texte_lien, apres_ferme) = jusqu_au_crochet_fermant(apres_ouvert)?;

    let apres_parenthese = apres_ferme.strip_prefix('(')?;
    let (cible, reste) = jusqu_au_parenthese_fermante(apres_parenthese)?;

    Some((texte_lien.to_string(), cible, reste))
}

/// Un bloc dans la forme canonique unifiée, et la ligne suivante.
fn lire_bloc_canonique(lignes: &[&str], index: usize) -> Option<(Bloc, usize)> {
    let ligne = lignes.get(index)?.trim();

    if let Some(encadre) = encadre_canonique(ligne) {
        return Some((encadre, index + 1));
    }

    if let Some((graphique, suivant)) = graphique_canonique(lignes, index) {
        return Some((graphique, suivant));
    }

    if let Some((chart, suivant)) = lire_chart(lignes, index) {
        return Some((Bloc::Canonique(Box::new(Bloc::Chart(chart))), suivant));
    }

    if let Some(titre) = titre_de_tableau(ligne)
        && let Some((mut tableau, suivant)) = lire_tableau(lignes, index + 1)
    {
        if let Bloc::Tableau {
            titre: champ_titre, ..
        } = &mut tableau
        {
            *champ_titre = titre;
        }
        return Some((Bloc::Canonique(Box::new(tableau)), suivant));
    }

    let bloc = match ligne {
        "{{s}}" => Bloc::Sommaire,
        "{{bib}}" => Bloc::Bibliographie,
        "{{idx}}" => Bloc::IndexBiblique,
        "{{ip}}" => Bloc::IndexPersonnes,
        "{{gs}}" => Bloc::Glossaire { tout: false },
        "{{gs tout}}" => Bloc::Glossaire { tout: true },
        _ => return None,
    };

    Some((Bloc::Canonique(Box::new(bloc)), index + 1))
}

/// Une balise d'encadré courte : `{{e type=note titre="…"|texte}}`.
///
/// Le corps est **dans la balise** : une ligne, un bloc, et le curseur n'a
/// pas à chercher la citation qui suit. Les paramètres gardent leurs noms
/// longs (`type`, `titre`, `bordure`…).
fn encadre_canonique(ligne: &str) -> Option<Bloc> {
    let apres = ligne
        // Seule la forme `{{e …}}` est la balise canonique de l'encadré.
        .strip_prefix("{{e ")?;
    let interieur = apres.strip_suffix("}}")?;
    let (config, corps) = interieur.split_once('|').unwrap_or((interieur, ""));

    let mut proprietes = crate::langage::schema::Proprietes::vide();
    proprietes.noms.push("callout".to_string());

    let mut type_ = "note".to_string();
    let mut titre = None;
    for (cle, valeur) in attributs(config) {
        match cle.as_str() {
            "type" => {
                if valeur.is_empty() {
                    return None;
                }
                type_ = valeur;
            }
            "titre" => titre = Some(valeur),
            _ => proprietes.poser(cle, valeur),
        }
    }

    proprietes.noms.push(type_);
    if let Some(titre) = titre.filter(|titre| !titre.is_empty()) {
        proprietes.poser("titre", titre);
    }

    let contenu = parse_inline(corps);
    Some(Bloc::Canonique(Box::new(Bloc::Décor {
        proprietes,
        bloc: Box::new(Bloc::Citation(contenu)),
    })))
}

/// Un graphique court : `{{gr type=barre titre="…"}}` puis ses données.
fn graphique_canonique(lignes: &[&str], index: usize) -> Option<(Bloc, usize)> {
    let ligne = lignes.get(index)?.trim();
    let corps = ligne
        .strip_prefix("{{gr ")
        .and_then(|corps| corps.strip_suffix("}}"))?
        .trim();

    let mut type_ = String::from("barre");
    let mut titre = String::new();
    for (cle, valeur) in attributs(corps) {
        match cle.as_str() {
            "type" => type_ = valeur,
            "titre" => titre = valeur,
            _ => return None,
        }
    }

    let mut donnees = Vec::new();
    let mut suivant = index + 1;
    while let Some(ligne) = lignes.get(suivant) {
        let ligne = ligne.trim();
        if ligne.is_empty() {
            break;
        }
        let (label, valeur) = ligne.split_once('|')?;
        let Ok(valeur) = valeur.trim().replace(',', ".").parse::<f64>() else {
            break;
        };
        donnees.push((label.trim().to_string(), valeur));
        suivant += 1;
    }

    if donnees.is_empty() {
        return None;
    }

    Some((
        Bloc::Canonique(Box::new(Bloc::Graphique {
            type_,
            titre,
            donnees,
        })),
        suivant,
    ))
}

#[cfg(test)]
mod tests {

    /// Une cellule en plus n'est jamais tronquée : le tableau s'élargit, et
    /// tout se relit. La seule transformation admise est la mise à largeur —
    /// comble les trous, garde tout le reste.
    /// Les cas nommés par la feuille de route (phase 2, point 2.2) côté
    /// analyseur : CRLF, chaînes vides, bords blancs, Unicode — chacun se
    /// normalise, et la normalisation tient le round-trip.
    #[test]
    fn la_normalisation_tient_sur_les_cas_nommes() {
        // CRLF et LF donnent le même document.
        assert_eq!(
            parse("Un paragraphe.\r\n\r\nUn autre.\r\n"),
            parse("Un paragraphe.\n\nUn autre.\n"),
            "CRLF et LF se lisent de même"
        );
        // Chaîne vide et blancs seuls.
        assert_eq!(parse("").blocs.len(), 0, "la chaîne vide est vide");
        // Une ligne de blancs n'est pas un paragraphe (mais trois sauts de
        // ligne — deux lignes vides — font un saut de page).
        let blancs = parse("   ");
        assert_eq!(
            blancs.blocs.len(),
            0,
            "les blancs seuls sont vides : {blancs:?}"
        );
        // Bords blancs : le texte se rogne.
        assert_eq!(
            parse("  Un paragraphe.  "),
            parse("Un paragraphe."),
            "les bords blancs se rognent"
        );
        // Unicode varié survit au round-trip.
        let unicode = "éàü 中文 🎉 a\u{0301} \u{202F}fin";
        let document = parse(unicode);
        let regenere = crate::langage::serialiser::serialiser(&document);
        assert_eq!(
            parse(&regenere),
            document,
            "l'Unicode tient le round-trip (sérialisé : {regenere:?})"
        );
    }

    #[test]
    fn une_cellule_en_plus_nest_jamais_perdue() {
        let source = "| A | B | C |\n| --- | --- | --- |\n| 1 | 2 | 3 | 4 |\n";
        let document = super::parse(source);
        let super::super::schema::Bloc::Tableau {
            entete,
            lignes,
            alignements,
            ..
        } = document.blocs.first().expect("tableau")
        else {
            panic!("ce devrait être un tableau");
        };
        assert_eq!(lignes[0].len(), 4, "la cellule en plus devient une colonne");
        assert_eq!(entete.len(), 4, "l'en-tête suit");
        assert_eq!(alignements.len(), 4, "les alignements suivent");
        let relu = super::parse(&crate::langage::serialiser(&document));
        assert!(
            relu.texte_nu().contains('4'),
            "la cellule survit au round-trip"
        );
        assert_eq!(
            crate::langage::serialiser(&relu),
            crate::langage::serialiser(&document),
            "le round-trip est stable"
        );
    }

    /// Un tableau irrégulier ne perd aucune cellule, quelle que soit la forme
    /// des lignes — courtes, longues, seules.
    #[test]
    fn un_tableau_irregulier_ne_perd_aucune_cellule() {
        let source = "| A | B |\n| --- | --- |\n| 1 | 2 | 3 |\n| seul |\n| 5 | 6 |\n";
        let document = super::parse(source);
        let nu = document.texte_nu();
        for valeur in ["A", "B", "1", "2", "3", "seul", "5", "6"] {
            assert!(nu.contains(valeur), "« {valeur} » perdue : {nu}");
        }
    }

    /// Les cellules unicode se relisent telles quelles.
    #[test]
    fn les_cellules_unicode_se_relisent_telles_quelles() {
        let source = "| Été | été |\n| --- | --- |\n| ça | naïve — « guillemets » |\n";
        let document = super::parse(source);
        let relu = super::parse(&crate::langage::serialiser(&document));
        assert_eq!(relu.texte_nu(), document.texte_nu());
        assert!(relu.texte_nu().contains("naïve — « guillemets »"));
    }

    /// Un `_` intramot est du texte : `snake_case` ne devient pas
    /// `snake` + italique `case`, et ne se réécrit pas en le devenant.
    #[test]
    fn le_tiret_bas_intramot_est_du_texte() {
        let document = parse("snake_case et _italique_ ici.\n");

        let nu = document.texte_nu();
        assert!(nu.contains("snake_case"), "le mot technique survit : {nu}");
        assert!(
            document.blocs.iter().any(|bloc| matches!(
                bloc,
                super::super::schema::Bloc::Paragraphe(contenu)
                    if contenu.iter().any(|element| matches!(
                        element,
                        super::super::schema::Inline::Italique(_)
                    ))
            )),
            "l'italique aux frontières compose : {document:?}"
        );
    }

    use super::*;

    /// Un document vide donne un Document vide.
    #[test]
    fn un_texte_vide_donne_un_document_vide() {
        assert_eq!(parse(""), Document::vide());
    }

    /// Une ligne vide sépare deux paragraphes sans créer de paragraphe vide ;
    /// deux lignes vides sont une frontière de page.
    #[test]
    fn les_lignes_vides_separent_les_blocs_sans_boucle_infinie() {
        let document = parse("\n# Titre\n\nTexte\n\n- puce\n\n");

        assert_eq!(
            document.blocs,
            vec![
                Bloc::Titre {
                    niveau: 1,
                    contenu: vec![Inline::Texte("Titre".to_string())],
                },
                Bloc::Paragraphe(vec![Inline::Texte("Texte".to_string())]),
                Bloc::ListePuce(vec![ElementListe {
                    niveau: 0,
                    contenu: vec![Inline::Texte("puce".to_string())],
                }]),
            ]
        );
    }

    /// Un titre se lit avec son niveau.
    #[test]
    fn un_titre_se_lit_avec_son_niveau() {
        let doc = parse("# Titre\n\n## Sous-titre\n");

        assert_eq!(
            doc.blocs,
            vec![
                Bloc::Titre {
                    niveau: 1,
                    contenu: vec![Inline::Texte("Titre".to_string())],
                },
                Bloc::Titre {
                    niveau: 2,
                    contenu: vec![Inline::Texte("Sous-titre".to_string())],
                },
            ]
        );
    }

    /// Un `#` sans espace n'est pas un titre.
    #[test]
    fn un_diese_sans_espace_n_est_pas_un_titre() {
        let doc = parse("#pas-un-titre\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::Paragraphe(vec![Inline::Texte(
                "#pas-un-titre".to_string()
            )])]
        );
    }

    /// Une ligne est un paragraphe : la suivante en ouvre un autre.
    #[test]
    fn une_ligne_est_un_paragraphe() {
        let doc = parse("Première ligne\nseconde ligne\n");

        assert_eq!(
            doc.blocs,
            vec![
                Bloc::Paragraphe(vec![Inline::Texte("Première ligne".to_string())]),
                Bloc::Paragraphe(vec![Inline::Texte("seconde ligne".to_string())]),
            ]
        );
    }

    /// Une ligne vide entre deux paragraphes devient un espace volontaire ;
    /// trois sauts de ligne (deux lignes vides) deviennent un saut de page.
    #[test]
    fn les_espaces_et_les_sauts_de_page_ont_leur_forme() {
        let espace = parse("Un\n\nDeux\n");
        assert_eq!(
            espace.blocs,
            vec![
                Bloc::Paragraphe(vec![Inline::Texte("Un".to_string())]),
                Bloc::LigneVide,
                Bloc::Paragraphe(vec![Inline::Texte("Deux".to_string())]),
            ]
        );

        let trois_sauts = parse("Un\n\n\nDeux\n");
        assert_eq!(
            trois_sauts.blocs,
            vec![
                Bloc::Paragraphe(vec![Inline::Texte("Un".to_string())]),
                Bloc::LigneVide,
                Bloc::Paragraphe(vec![Inline::Texte("Deux".to_string())]),
            ],
            "les lignes vides ne déclenchent plus de saut de page automatique"
        );

        let symbole = parse("Un\n===\nDeux\n");
        assert_eq!(
            symbole.blocs,
            vec![
                Bloc::Paragraphe(vec![Inline::Texte("Un".to_string())]),
                Bloc::SautDePage,
                Bloc::Paragraphe(vec![Inline::Texte("Deux".to_string())]),
            ],
            "=== est une autre écriture du saut de page"
        );
    }

    /// Le gras, l'italique et le gras+italique se lisent.
    #[test]
    fn le_balisage_de_texte_se_lit() {
        let doc = parse("Du **gras**, de l'*italique* et du ***les deux***.\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::Paragraphe(vec![
                Inline::Texte("Du ".to_string()),
                Inline::Gras(vec![Inline::Texte("gras".to_string())]),
                Inline::Texte(", de l'".to_string()),
                Inline::Italique(vec![Inline::Texte("italique".to_string())]),
                Inline::Texte(" et du ".to_string()),
                Inline::GrasItalique(vec![Inline::Texte("les deux".to_string())]),
                Inline::Texte(".".to_string()),
            ])]
        );
    }

    /// Un balisage collé à une apostrophe est bien du balisage.
    ///
    /// C'est le cas courant en français : `l'**Église**`. Exiger une espace
    /// avant l'ouverture laisserait les étoiles visibles dans le texte.
    #[test]
    fn un_balisage_colle_a_un_mot_se_lit() {
        let doc = parse("l'**Église** et *l'État*.\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::Paragraphe(vec![
                Inline::Texte("l'".to_string()),
                Inline::Gras(vec![Inline::Texte("Église".to_string())]),
                Inline::Texte(" et ".to_string()),
                Inline::Italique(vec![Inline::Texte("l'État".to_string())]),
                Inline::Texte(".".to_string()),
            ])]
        );
    }

    /// Une multiplication reste du texte : une étoile isolée par des espaces
    /// n'ouvre pas d'italique.
    #[test]
    fn une_etoile_isolee_reste_du_texte() {
        let doc = parse("2 * 3 font six.\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::Paragraphe(vec![Inline::Texte(
                "2 * 3 font six.".to_string()
            )])]
        );
    }

    /// L'italique bas s'écrit aussi `_`, pour l'imbrication.
    #[test]
    fn l_italique_bas_se_lit() {
        let doc = parse("**gras _et italique_**\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::Paragraphe(vec![Inline::Gras(vec![
                Inline::Texte("gras ".to_string()),
                Inline::Italique(vec![Inline::Texte("et italique".to_string())]),
            ])])]
        );
    }

    /// La barre oblique rend littéral le caractère suivant.
    #[test]
    fn l_echappement_rend_le_caractere_litteral() {
        let doc = parse("Une \\*étoile\\* et du \\#texte.\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::Paragraphe(vec![
                Inline::Texte("Une ".to_string()),
                Inline::Litteral("*".to_string()),
                Inline::Texte("étoile".to_string()),
                Inline::Litteral("*".to_string()),
                Inline::Texte(" et du ".to_string()),
                Inline::Litteral("#".to_string()),
                Inline::Texte("texte.".to_string()),
            ])],
            "l'échappement fait un littéral : le caractère nu, sans interprétation"
        );
    }

    /// Une ligne échappée n'ouvre pas de bloc : elle reste du texte.
    #[test]
    fn une_ligne_echappee_reste_du_paragraphe() {
        let doc = parse("Un paragraphe\n\\# pas un titre\n");

        assert_eq!(
            doc.blocs,
            vec![
                Bloc::Paragraphe(vec![Inline::Texte("Un paragraphe".to_string())]),
                Bloc::Paragraphe(vec![
                    Inline::Litteral("#".to_string()),
                    Inline::Texte(" pas un titre".to_string()),
                ]),
            ]
        );
    }

    /// Le code inline se lit.
    #[test]
    fn le_code_inline_se_lit() {
        let doc = parse("Du `code` ici.\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::Paragraphe(vec![
                Inline::Texte("Du ".to_string()),
                Inline::Code("code".to_string()),
                Inline::Texte(" ici.".to_string()),
            ])]
        );
    }

    /// Une citation collée au mot qu'elle appuie se lit comme une citation ;
    /// l'adresse électronique, elle, reste du texte.
    #[test]
    fn une_citation_collee_au_mot_se_lit() {
        let doc = parse("Une phrase famille@grudemwaynea2023theologie[p. 981].\n");

        let blocs = doc.blocs;
        assert_eq!(blocs.len(), 1);
        match &blocs[0] {
            Bloc::Paragraphe(inline) => {
                assert!(
                    inline.iter().any(|element| matches!(
                        element,
                        Inline::Citation(references)
                            if references[0].cle == "grudemwaynea2023theologie"
                                && references[0].page.as_deref() == Some("p. 981")
                    )),
                    "la citation collée est reconnue : {inline:?}"
                );
            }
            autre => panic!("un paragraphe attendu, pas {autre:?}"),
        }

        let doc = parse("Écrire à user@example.com.\n");
        let Bloc::Paragraphe(inline) = &doc.blocs[0] else {
            panic!("un paragraphe");
        };
        assert!(
            !inline
                .iter()
                .any(|element| matches!(element, Inline::Citation(_))),
            "l'adresse reste du texte : {inline:?}"
        );
    }

    /// Une citation bibliographique se lit.
    #[test]
    fn une_citation_se_lit() {
        let doc = parse("Voir @dupont2023.\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::Paragraphe(vec![
                Inline::Texte("Voir ".to_string()),
                Inline::Citation(vec![Reference::new("dupont2023")]),
                Inline::Texte(".".to_string()),
            ])]
        );
    }

    /// Une citation se lit aussi **dans une note de bas de page** : la note
    /// est un bloc inline comme un autre, et son contenu garde sa citation.
    #[test]
    fn une_citation_se_lit_dans_une_note() {
        let doc = parse("Une note^[Voir @dupont2023[p. 45].]\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::Paragraphe(vec![
                Inline::Texte("Une note".to_string()),
                Inline::Note(vec![
                    Inline::Texte("Voir ".to_string()),
                    Inline::Citation(vec![Reference::new("dupont2023").avec_page("p. 45")]),
                    Inline::Texte(".".to_string()),
                ]),
            ])]
        );
    }

    /// Une adresse électronique n'ouvre pas de citation : le `@` est collé
    /// à un mot, et la frontière est commune au parseur, à l'éditeur et au
    /// correcteur de compilation.
    #[test]
    fn une_adresse_electronique_reste_du_texte() {
        let doc = parse("Écrire à user@example.com.\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::Paragraphe(vec![Inline::Texte(
                "Écrire à user@example.com.".to_string()
            )])]
        );
    }

    /// Une clé à point intérieur se lit, mais le point final reste du texte.
    #[test]
    fn une_cle_a_point_garde_son_point_final_dehors() {
        let doc = parse("Voir @smith.2020.\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::Paragraphe(vec![
                Inline::Texte("Voir ".to_string()),
                Inline::Citation(vec![Reference::new("smith.2020")]),
                Inline::Texte(".".to_string()),
            ])]
        );
    }

    /// Une mention de page se lit avec sa référence, et rien n'autre.
    #[test]
    fn une_page_se_lit_avec_sa_reference() {
        let doc = parse("Voir @dupont2023[p. 45].\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::Paragraphe(vec![
                Inline::Texte("Voir ".to_string()),
                Inline::Citation(vec![Reference::new("dupont2023").avec_page("p. 45")]),
                Inline::Texte(".".to_string()),
            ])]
        );
    }

    /// Un point-virgule joint les références dans **un** appel — donc une
    /// note — et un mot entre deux rompt le groupe.
    #[test]
    fn un_point_virgule_reunit_les_references_d_un_meme_appel() {
        let doc = parse("Voir @dupont2023[p. 45]; @martin2020 et @bernard2021.\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::Paragraphe(vec![
                Inline::Texte("Voir ".to_string()),
                Inline::Citation(vec![
                    Reference::new("dupont2023").avec_page("p. 45"),
                    Reference::new("martin2020"),
                ]),
                Inline::Texte(" et ".to_string()),
                Inline::Citation(vec![Reference::new("bernard2021")]),
                Inline::Texte(".".to_string()),
            ])]
        );
    }

    /// L'appel autour du curseur se lit entier, groupe compris : c'est son
    /// texte tout entier que le composeur devra réécrire.
    #[test]
    fn l_appel_autour_se_lit_entier() {
        let texte = "Voir @dupont2023[p. 45]; @martin2020 ici.";
        let offset = texte.find("@martin").unwrap() + 3;

        let (references, debut, fin) = appel_autour(texte, offset).expect("un appel");

        assert_eq!(&texte[debut..fin], "@dupont2023[p. 45]; @martin2020");
        assert_eq!(references.len(), 2);

        // Le curseur en bout d'appel est encore dedans.
        assert!(appel_autour(texte, fin).is_some());
    }

    /// Hors d'un appel, il n'y en a pas — et un `@` échappé n'en ouvre pas.
    #[test]
    fn pas_d_appel_hors_citation() {
        let texte = "Un arobase nu @ n'ouvre rien, et \\@dupont2023 non plus.";
        assert_eq!(appel_autour(texte, 20), None);
        assert_eq!(appel_autour(texte, texte.find("dupont").unwrap()), None);
    }

    /// Un crochet jamais fermé n'ouvre pas de page : la référence reste nue,
    /// et les crochets redeviennent du texte.
    #[test]
    fn un_crochet_non_ferme_n_ouvre_pas_de_page() {
        let doc = parse("Voir @dupont2023[p. 45.\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::Paragraphe(vec![
                Inline::Texte("Voir ".to_string()),
                Inline::Citation(vec![Reference::new("dupont2023")]),
                Inline::Texte("[p. 45.".to_string()),
            ])]
        );
    }

    /// Un lien se lit avec son texte et sa cible.
    #[test]
    fn un_lien_se_lit() {
        let doc = parse("Un [lien](https://exemple.fr) ici.\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::Paragraphe(vec![
                Inline::Texte("Un ".to_string()),
                Inline::Lien {
                    texte: vec![Inline::Texte("lien".to_string())],
                    cible: "https://exemple.fr".to_string(),
                },
                Inline::Texte(" ici.".to_string()),
            ])]
        );
    }

    /// Une couleur se lit avec sa valeur et son contenu.
    #[test]
    fn une_couleur_se_lit() {
        let doc = parse("Du {{c rouge|texte coloré}}.\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::Paragraphe(vec![
                Inline::Texte("Du ".to_string()),
                Inline::Canonique(Box::new(Inline::Couleur {
                    couleur: "rouge".to_string(),
                    contenu: vec![Inline::Texte("texte coloré".to_string())],
                })),
                Inline::Texte(".".to_string()),
            ])]
        );
    }

    /// Une note inline se lit comme un élément distinct.
    #[test]
    fn une_note_inline_se_lit() {
        let doc = parse("Une note ^[texte précis] ici.\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::Paragraphe(vec![
                Inline::Texte("Une note ".to_string()),
                Inline::Note(vec![Inline::Texte("texte précis".to_string())]),
                Inline::Texte(" ici.".to_string()),
            ])]
        );
    }

    /// Une citation de bloc se lit.
    #[test]
    fn une_citation_de_bloc_se_lit() {
        let doc = parse("> Une citation.\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::Citation(vec![Inline::Texte(
                "Une citation.".to_string()
            )])]
        );
    }

    /// Une liste à puces se lit.
    #[test]
    fn une_liste_a_puces_se_lit() {
        let doc = parse("- un\n- deux\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::ListePuce(vec![
                ElementListe {
                    niveau: 0,
                    contenu: vec![Inline::Texte("un".to_string())],
                },
                ElementListe {
                    niveau: 0,
                    contenu: vec![Inline::Texte("deux".to_string())],
                },
            ])]
        );
    }

    /// Une liste multiniveau se lit — deux espaces de retrait par
    /// niveau (bug-report-10, 3.1).
    #[test]
    fn une_liste_multiniveau_se_lit() {
        let saut = &char::from(10).to_string();
        let source = ["- un", "  - sous", "- deux", ""].join(saut);
        let doc = parse(&source);

        assert_eq!(
            doc.blocs,
            vec![Bloc::ListePuce(vec![
                ElementListe {
                    niveau: 0,
                    contenu: vec![Inline::Texte("un".to_string())],
                },
                ElementListe {
                    niveau: 1,
                    contenu: vec![Inline::Texte("sous".to_string())],
                },
                ElementListe {
                    niveau: 0,
                    contenu: vec![Inline::Texte("deux".to_string())],
                },
            ])]
        );
    }
    /// Une liste numérotée se lit.
    #[test]
    fn une_liste_numerotee_se_lit() {
        let doc = parse("1. un\n2. deux\n");

        assert_eq!(
            doc.blocs,
            vec![Bloc::ListeNumero(vec![
                ElementListe {
                    niveau: 0,
                    contenu: vec![Inline::Texte("un".to_string())],
                },
                ElementListe {
                    niveau: 0,
                    contenu: vec![Inline::Texte("deux".to_string())],
                },
            ])]
        );
    }

    /// Un bloc brut Typst se lit, jusqu'au délimiteur fermant.
    #[test]
    fn un_bloc_brut_se_lit() {
        let doc = parse("```typst\n#figure(...)\n```\n");

        assert_eq!(doc.blocs, vec![Bloc::Brut("#figure(...)".to_string())]);
    }

    /// Un bloc brut non fermé se lit jusqu'à la fin.
    #[test]
    fn un_bloc_brut_non_ferme_se_lit_jusqu_a_la_fin() {
        let doc = parse("```typst\n#figure(...)\n");

        assert_eq!(doc.blocs, vec![Bloc::Brut("#figure(...)".to_string())]);
    }

    /// Les titres gardent leur ligne source pour la navigation de l'outline,
    /// sans prendre les faux titres d'un bloc Typst ou d'une ligne échappée.
    /// Les têtes d'une page de garde ne sont pas des têtes du document :
    /// elles ne décalent ni les chapitres ni leurs lignes.
    #[test]
    fn les_titres_du_texte_se_lisent_sans_ast() {
        let source = "# Premier\n\nDu texte.\n\n## Deuxième <section>\n\n```\n# Pas un titre\n```\n\n{{garde}}\n# Pas un titre non plus\n{{/garde}}\n\n# Troisième\n";

        let titres = titres_du_texte(source);

        assert_eq!(titres.len(), 3);
        assert_eq!(titres[0].text, "Premier");
        assert_eq!((titres[0].level, titres[0].line), (1, 1));
        assert_eq!(
            titres[1].text, "Deuxième",
            "l'ancre ne fait pas partie du titre"
        );
        assert_eq!((titres[1].level, titres[1].line), (2, 5));
        assert_eq!(titres[2].text, "Troisième");
    }

    #[test]
    fn les_titres_du_texte_ignorent_les_lignes_echappees() {
        let source = "\\# pas un titre\n\n# Un titre\n";

        assert_eq!(titres_du_texte(source).len(), 1);
    }

    #[test]
    fn les_titres_du_texte_ignorent_les_pages_de_garde() {
        let source =
            "{{garde}}\n# Dédicace\n\n## Sous-titre de garde\n{{/garde}}\n\n# Introduction\n";
        let titres = titres_du_texte(source);
        assert_eq!(
            titres,
            vec![SourceHeading {
                level: 1,
                text: "Introduction".to_string(),
                line: 7,
            }],
            "seule la tête du corps compte : {titres:?}"
        );
    }

    #[test]
    fn titres_source_ignorent_les_blocs_bruts_et_les_lignes_echappees() {
        let source = "# Introduction\n\n## Un **titre**\n\n````typst\n```\n# faux\n```\n````\n\\# échappé\n### Suite\n";
        let document = parse(source);

        let titres = titres_source(source, &document);

        assert_eq!(
            titres,
            vec![
                SourceHeading {
                    level: 1,
                    text: "Introduction".to_string(),
                    line: 1,
                },
                SourceHeading {
                    level: 2,
                    text: "Un titre".to_string(),
                    line: 3,
                },
                SourceHeading {
                    level: 3,
                    text: "Suite".to_string(),
                    line: 11,
                },
            ]
        );
    }
}

#[cfg(test)]
mod tests_de_la_section_bibliographie {
    use super::super::schema::{Bloc, Inline};

    /// La ligne `{{bib}}` est une section — et rien d'autre.
    #[test]
    fn la_ligne_bibliographie_est_un_bloc() {
        let doc = super::parse("Du texte.\n\n{{bib}}\n");

        assert_eq!(
            doc.blocs,
            vec![
                Bloc::Paragraphe(vec![Inline::Texte("Du texte.".to_string())]),
                Bloc::Canonique(Box::new(Bloc::Bibliographie)),
            ]
        );

        // Une ligne habillée de plus n'en est pas une.
        let doc = super::parse("{{bib}} de trop\n");
        assert!(
            !doc.blocs
                .iter()
                .any(|bloc| matches!(bloc, Bloc::Bibliographie)),
            "seule la ligne nue compte : {doc:?}"
        );
    }
}

#[cfg(test)]
mod tests_du_groupe_place {
    use super::super::schema::Bloc;

    /// Un groupe placé peut contenir plusieurs blocs, et non une seule
    /// ligne : c'est le remplacement de l'ancienne propriété `position`.
    #[test]
    fn un_groupe_place_contient_plusieurs_blocs() {
        let source = "{{garde}}\n{{place haut}}\n# Titre\n\nUn paragraphe.\n\n- une puce\n{{/place}}\n{{/garde}}\n\n# Introduction\n";
        let document = super::parse(source);

        let Bloc::Garde(garde) = &document.blocs[0] else {
            panic!("une garde attendue : {document:?}");
        };
        let Bloc::Place {
            proprietes,
            contenu,
        } = &garde[0]
        else {
            panic!("un groupe placé attendu : {garde:?}");
        };
        assert_eq!(proprietes.obtenir("position"), Some("haut"));
        assert!(
            matches!(
                contenu.as_slice(),
                [Bloc::Titre { .. }, Bloc::Paragraphe(_), Bloc::ListePuce(_)]
            ),
            "le groupe doit contenir trois blocs : {contenu:?}"
        );

        let relu = crate::langage::serialiser::serialiser(&document);
        assert!(relu.contains("{{place haut}}"), "{relu}");
        assert_eq!(super::parse(&relu), document, "le groupe placé se relit");
    }

    /// Les décalages et la largeur sont conservés par la lecture et
    /// l'écriture du groupe.
    #[test]
    fn un_groupe_place_garde_ses_coordonnees() {
        let source = "{{place x=2cm y=3cm largeur=8cm}}\nTexte.\n{{/place}}\n";
        let document = super::parse(source);
        let Bloc::Place {
            proprietes,
            contenu,
        } = &document.blocs[0]
        else {
            panic!("un groupe placé attendu : {document:?}");
        };
        assert_eq!(proprietes.obtenir("x"), Some("2cm"));
        assert_eq!(proprietes.obtenir("y"), Some("3cm"));
        assert_eq!(proprietes.obtenir("largeur"), Some("8cm"));
        assert_eq!(contenu.len(), 1);
        assert_eq!(
            super::parse(&crate::langage::serialiser::serialiser(&document)),
            document
        );
    }
}

#[cfg(test)]
mod tests_du_graphique_primaviz {
    use super::super::schema::Bloc;

    /// La balise `{{ch}` porte ses paramètres et son CSV ; le sérialiseur
    /// la relit sans perdre une ligne.
    #[test]
    fn la_balise_chart_se_lit_et_se_relit() {
        let source = "{{ch type=pie titre=\"Répartition annuelle\" largeur=12cm hauteur=7cm placement=gauche legende=oui valeurs=non}\nregion,ventes\nNord,30\nSud,70\n";
        let document = super::parse(source);
        let Some(Bloc::Canonique(inner)) = document.blocs.first() else {
            panic!("la balise doit devenir un graphique canonique : {document:?}");
        };
        let Bloc::Chart(chart) = inner.as_ref() else {
            panic!("un graphique attendu : {inner:?}");
        };
        assert_eq!(chart.type_, "pie");
        assert_eq!(chart.titre, "Répartition annuelle");
        assert_eq!(chart.largeur, "12cm");
        assert_eq!(chart.hauteur, "7cm");
        assert_eq!(chart.placement, "gauche");
        assert!(chart.legende);
        assert!(!chart.valeurs);
        assert!(chart.donnees.contains("Nord,30"));

        let relu = super::parse(&crate::langage::serialiser::serialiser(&document));
        assert_eq!(
            relu.blocs, document.blocs,
            "le graphique tient le round-trip"
        );
    }

    /// La forme concise porte le type, le titre, la taille et le placement
    /// sans clés verbeuses.
    #[test]
    fn la_balise_compacte_se_lit() {
        let document = super::parse(
            "{{ch pie \"Répartition annuelle\" 12cm×7cm gauche sans-legende sans-valeurs}}\nregion,ventes\nNord,30\nSud,70\n",
        );
        let Some(Bloc::Canonique(inner)) = document.blocs.first() else {
            panic!("la balise compacte doit devenir un graphique canonique : {document:?}");
        };
        let Bloc::Chart(chart) = inner.as_ref() else {
            panic!("un graphique attendu : {inner:?}");
        };
        assert_eq!(chart.type_, "pie");
        assert_eq!(chart.titre, "Répartition annuelle");
        assert_eq!(chart.largeur, "12cm");
        assert_eq!(chart.hauteur, "7cm");
        assert_eq!(chart.placement, "gauche");
        assert!(!chart.legende);
        assert!(!chart.valeurs);
        assert!(chart.donnees.contains("Nord,30"));
    }

    /// Un titre peut contenir un `=` : la forme compacte ne le confond pas
    /// avec une clé.
    #[test]
    fn un_titre_avec_egal_nait_pas_une_cle() {
        let document = super::parse("{{ch pie \"A=B\" 10cm×6cm}}\nregion,ventes\nNord,30\n");
        let Some(Bloc::Canonique(inner)) = document.blocs.first() else {
            panic!("le titre doit rester un titre canonique : {document:?}");
        };
        let Bloc::Chart(chart) = inner.as_ref() else {
            panic!("un graphique attendu : {inner:?}");
        };
        assert_eq!(chart.titre, "A=B");
        assert_eq!(chart.largeur, "10cm");
        assert_eq!(chart.hauteur, "6cm");
    }

    /// Une donnée fautive ne prend pas la place du texte : la balise reste
    /// telle quelle, et l'auteur voit son erreur à la compilation.
    #[test]
    fn une_balise_chart_sans_donnees_reste_du_texte() {
        let document = super::parse("{{ch type=bar}\n\nUn paragraphe.\n");
        assert!(
            !document
                .blocs
                .iter()
                .any(|bloc| matches!(bloc, Bloc::Chart(_))),
            "aucun graphique sans données : {document:?}"
        );
    }
}

#[cfg(test)]
mod tests_du_sommaire {
    use super::super::schema::{Bloc, Inline};

    /// La table des matières : `{{s}}` est une section (bug-report-10).
    #[test]
    fn la_ligne_toc_est_un_bloc() {
        let doc = super::parse("Du texte.\n\n{{s}}\n");

        assert_eq!(
            doc.blocs,
            vec![
                Bloc::Paragraphe(vec![Inline::Texte("Du texte.".to_string())]),
                Bloc::Canonique(Box::new(Bloc::Sommaire)),
            ]
        );
    }

    /// L'index des citations est un bloc, même collé au paragraphe qui le
    /// précède : sans cela, la balise serait avalée et disparaîtrait.
    #[test]
    fn la_ligne_index_est_un_bloc_meme_sans_ligne_vide() {
        let doc = super::parse("Du texte.\n{{idx}}\n");

        assert_eq!(
            doc.blocs,
            vec![
                Bloc::Paragraphe(vec![Inline::Texte("Du texte.".to_string())]),
                Bloc::Canonique(Box::new(Bloc::IndexBiblique)),
            ],
            "l index reste un bloc : {doc:?}"
        );
    }

    /// Un callout se lit dans sa forme courte, se relit à l'identique, et
    /// habille bien la citation qui le suit.
    #[test]
    fn un_callout_se_lit_et_se_relit() {
        let source = "{{callout note \"À retenir\"}}\n> Une citation importante.\n";
        let doc = super::parse(source);

        let Bloc::Décor { proprietes, bloc } = &doc.blocs[0] else {
            panic!("un décor attendu : {doc:?}");
        };
        assert_eq!(proprietes.noms, vec!["callout", "note"]);
        assert_eq!(proprietes.obtenir("titre"), Some("À retenir"));
        assert!(matches!(bloc.as_ref(), Bloc::Citation(_)));

        let relu = super::parse(&crate::langage::serialiser(&doc));
        assert_eq!(relu, doc, "le callout garde sa forme courte");
        assert!(doc.est_canonique());
    }

    /// Le type inconnu et le titre absent restent lisibles : le générateur
    /// choisit le repli, la source ne se perd pas.
    #[test]
    fn un_callout_sans_titre_garde_sa_source() {
        let doc = super::parse("{{callout}}\n> Une citation.\n");

        let Bloc::Décor { proprietes, .. } = &doc.blocs[0] else {
            panic!("un décor attendu : {doc:?}");
        };
        assert_eq!(proprietes.noms, vec!["callout"]);
        assert_eq!(
            crate::langage::serialiser(&doc),
            "{{callout}}\n> Une citation.\n",
            "la forme vide n'est pas complétée"
        );
        assert_eq!(super::parse(&crate::langage::serialiser(&doc)), doc);
    }

    /// Les écarts de style d'un callout sont des propriétés explicites :
    /// ils se relisent, se réécrivent, et ne se confondent pas avec le titre.
    #[test]
    fn un_callout_personnalise_garde_ses_proprietes() {
        let source = "{{callout attention \"Vigilance\" bordure=#112233 epaisseur=2pt largeur=80% rupture=false}}\n> Une citation.\n";
        let doc = super::parse(source);

        let Bloc::Décor { proprietes, .. } = &doc.blocs[0] else {
            panic!("un décor attendu : {doc:?}");
        };
        assert_eq!(proprietes.noms, vec!["callout", "attention"]);
        assert_eq!(proprietes.obtenir("titre"), Some("Vigilance"));
        assert_eq!(proprietes.obtenir("bordure"), Some("#112233"));
        assert_eq!(proprietes.obtenir("rupture"), Some("false"));
        assert_eq!(
            super::parse(&crate::langage::serialiser(&doc)),
            doc,
            "les propriétés de style survivent au round-trip"
        );
        assert!(crate::langage::serialiser(&doc).contains("bordure=#112233"));
    }
}

#[cfg(test)]
mod tests_du_nettoyage {
    use super::super::schema::Bloc;

    /// Les anciennes graphies ne sont plus des balises : elles restent du
    /// texte, sans être avalées ni converties en bloc.
    #[test]
    fn les_formes_anciennes_restent_du_texte() {
        for source in [
            "{bibliographie}",
            "{glossaire}",
            "{glossaire: tout}",
            "{glo:sdo}",
            "{date:2026.11.03}",
            "{rouge:mot}",
            "{callout note}",
            "{encadré}",
            "{position=haut}",
            "{chart bar}",
            "{graphique barre}",
            "[[TOC]]",
            "{{index}}",
            "{{index-personnes}}",
            "{{sommaire}}",
            "{{bibliographie}}",
            "{{glossaire-section}}",
            "{{index-biblique}}",
            "{{personne augustin}}",
        ] {
            let document = super::parse(source);
            assert!(
                !document.blocs.iter().any(|bloc| matches!(
                    bloc,
                    Bloc::Sommaire
                        | Bloc::Bibliographie
                        | Bloc::IndexBiblique
                        | Bloc::IndexPersonnes
                        | Bloc::Glossaire { .. }
                        | Bloc::Graphique { .. }
                        | Bloc::Chart(_)
                        | Bloc::Place { .. }
                        | Bloc::Décor { .. }
                )),
                "« {source} » ne doit plus être une balise : {document:?}"
            );
            let interieur = source.trim_matches(|c| matches!(c, '{' | '}' | '[' | ']'));
            assert!(
                document.texte_nu().contains(interieur),
                "« {source} » ne doit pas disparaître : {document:?}"
            );
        }
    }

    /// Une balise canonique incomplète reste aussi du texte, jamais une
    /// balise vide ou un bloc avalé.
    #[test]
    fn une_balise_canonique_incomplete_reste_du_texte() {
        for source in ["{{t \"Taux\"}}", "{{ch bar}}", "{{e note}}", "{{b}}"] {
            let document = super::parse(source);
            assert!(
                !document.blocs.is_empty(),
                "« {source} » doit rester visible : {document:?}"
            );
        }
    }
}

#[cfg(test)]
mod tests_des_metadonnees {
    use super::*;
    use crate::langage::schema::{Bloc, Inline};

    /// `{{m auteur}}` est une balise de plein droit : elle se lit, se relit
    /// et le générateur l'envoie vers la même source que les quick parts.
    #[test]
    fn une_metadonnee_est_une_balise_et_se_rend() {
        let doc = parse("Bonjour {{m auteur}}.");
        let Bloc::Paragraphe(elements) = &doc.blocs[0] else {
            panic!("un paragraphe attendu : {doc:?}");
        };
        assert!(
            elements
                .iter()
                .any(|element| matches!(element, Inline::Meta(cle) if cle == "auteur")),
            "la métadonnée est lue : {elements:?}"
        );

        let source = crate::langage::serialiser(&doc);
        assert!(
            source.contains("{{m auteur}}"),
            "forme canonique : {source}"
        );
        assert_eq!(parse(&source), doc, "le round-trip garde la balise");

        let typst = crate::langage::generer::generer(&doc);
        assert!(
            typst.contains("#sys.inputs.at(\"auteur\", default: \"\")"),
            "la valeur vient des métadonnées : {typst}"
        );
    }

    /// Une clé vide ou malformée n'est pas une métadonnée : elle reste du
    /// texte, et ne devient pas une référence biblique par accident.
    #[test]
    fn une_metadonnee_sans_cle_reste_du_texte() {
        let doc = parse("{{m }}");
        assert_eq!(doc.texte_nu(), "{{m }}");
        let typst = crate::langage::generer::generer(&doc);
        assert!(
            !typst.contains("sys.inputs.at"),
            "aucune métadonnée ne doit être inventée : {typst}"
        );
    }

    /// La forme unifiée `{{c …}}`, `{{d …}}`, `{{g …}}` se lit, se relit
    /// et se rend exactement comme son ancienne forme.
    #[test]
    fn les_balises_canoniques_se_lisent_et_se_relisent() {
        let source = "Un {{c red|mot}} le {{d 1789.07.14}} et le {{g foi}}.";
        let doc = parse(source);

        let Bloc::Paragraphe(elements) = &doc.blocs[0] else {
            panic!("un paragraphe attendu : {doc:?}");
        };
        assert_eq!(
            elements
                .iter()
                .filter(|element| matches!(element, Inline::Canonique(_)))
                .count(),
            3,
            "trois balises canoniques : {elements:?}"
        );

        let relu = crate::langage::serialiser(&doc);
        assert!(relu.contains("{{c red|mot}}"), "couleur : {relu}");
        assert!(relu.contains("{{d 1789.07.14}}"), "date : {relu}");
        assert!(relu.contains("{{g foi}}"), "glossaire : {relu}");
        assert_eq!(parse(&relu), doc, "le round-trip canonique tient");

        let typst = crate::langage::generer::generer(&doc);
        assert!(typst.contains("#text(fill: red)[mot]"), "couleur : {typst}");
        assert!(typst.contains("1789"), "date : {typst}");
        assert!(typst.contains("gls(\"foi\")"), "glossaire : {typst}");
    }

    /// Un encadré court garde ses paramètres et son corps.
    #[test]
    fn un_encadre_canonique_se_relit() {
        let doc = crate::langage::parse("{{e type=note titre=\"À retenir\"|Le texte}}");
        assert!(
            matches!(
                doc.blocs.first(),
                Some(Bloc::Canonique(inner)) if matches!(inner.as_ref(), Bloc::Décor { .. })
            ),
            "bloc : {:?}",
            doc.blocs
        );
        let relu = crate::langage::serialiser(&doc);
        assert!(
            relu.contains("{{e type=note titre=\"À retenir\"|Le texte}}"),
            "forme gardée : {relu}"
        );
        let typst = crate::langage::generer::generer(&doc);
        assert!(typst.contains("#showybox"), "rendu : {typst}");
    }

    #[test]
    fn un_graphique_canonique_se_relit() {
        let source = "{{gr type=barre titre=\"Ventes\"}}\nNord | 30\nSud | 20\n";
        let doc = crate::langage::parse(source);
        assert!(
            matches!(
                doc.blocs.first(),
                Some(Bloc::Canonique(inner)) if matches!(inner.as_ref(), Bloc::Graphique { .. })
            ),
            "bloc : {:?}",
            doc.blocs
        );
        let relu = crate::langage::serialiser(&doc);
        assert!(
            relu.contains("{{gr type=barre titre=\"Ventes\"}}"),
            "{relu}"
        );
        assert!(relu.contains("Nord | 30"), "{relu}");
        let typst = crate::langage::generer::generer(&doc);
        assert!(typst.contains("Nord"), "rendu : {typst}");
    }

    #[test]
    fn un_chart_canonique_se_relit() {
        let source = "{{ch type=pie titre=\"Répartition\" largeur=12cm hauteur=7cm}}\nregion,ventes\nNord,30\n";
        let doc = crate::langage::parse(source);
        assert!(
            matches!(
                doc.blocs.first(),
                Some(Bloc::Canonique(inner)) if matches!(inner.as_ref(), Bloc::Chart(_))
            ),
            "bloc : {:?}",
            doc.blocs
        );
        let relu = crate::langage::serialiser(&doc);
        assert!(relu.contains("{{ch pie"), "{relu}");
        assert!(relu.contains("region,ventes"), "{relu}");
        assert_eq!(crate::langage::parse(&relu), doc, "round-trip");
    }

    #[test]
    fn un_tableau_canonique_se_relit() {
        let source = "{{t}}\n| A | B |\n| --- | --- |\n| 1 | 2 |\n";
        let doc = crate::langage::parse(source);
        assert!(
            matches!(
                doc.blocs.first(),
                Some(Bloc::Canonique(inner)) if matches!(inner.as_ref(), Bloc::Tableau { .. })
            ),
            "bloc : {:?}",
            doc.blocs
        );
        let relu = crate::langage::serialiser(&doc);
        assert!(relu.contains("{{t}}"), "{relu}");
        assert!(relu.contains("| A | B |"), "{relu}");
    }

    /// La forme canonique de la Bible garde le groupe et sa forme.
    #[test]
    fn une_bible_canonique_se_relit() {
        let doc = parse("Voir {{b Jean 3:16}}.");
        let Bloc::Paragraphe(elements) = &doc.blocs[0] else {
            panic!("un paragraphe attendu : {doc:?}");
        };
        assert!(
            matches!(
                elements.get(1),
                Some(Inline::Canonique(interne))
                    if matches!(interne.as_ref(), Inline::Bible(_))
            ),
            "la Bible canonique est lue : {elements:?}"
        );

        let relu = crate::langage::serialiser(&doc);
        assert!(
            relu.contains("{{b ") && relu.contains("Jn 3.16"),
            "forme gardée : {relu}"
        );
        assert_eq!(parse(&relu), doc, "le round-trip biblique tient");
    }

    /// Les blocs de fin ont aussi une forme unifiée, et la gardent.
    #[test]
    fn les_blocs_canoniques_se_lisent_et_se_relisent() {
        let source = "{{s}}\n\n{{bib}}\n\n{{idx}}\n\n{{gs tout}}\n";
        let doc = parse(source);
        assert_eq!(doc.blocs.len(), 4, "quatre blocs : {doc:?}");
        assert!(
            doc.blocs
                .iter()
                .all(|bloc| matches!(bloc, Bloc::Canonique(_))),
            "tous canoniques : {doc:?}"
        );

        let relu = crate::langage::serialiser(&doc);
        for attendu in ["{{s}}", "{{bib}}", "{{idx}}", "{{gs tout}}"] {
            assert!(relu.contains(attendu), "{attendu} manque : {relu}");
        }
        assert_eq!(parse(&relu), doc, "le round-trip des blocs tient");
    }

    /// Une page de garde est un document imbriqué : elle se relit, et son
    /// contenu ne passe pas dans le corps du document.
    #[test]
    fn une_page_de_garde_se_lit_et_se_relit() {
        let source =
            "{{garde}}\n# La page de garde\n\nUn texte de garde.\n{{/garde}}\n\n# Introduction\n";
        let doc = parse(source);
        let Bloc::Garde(contenu) = &doc.blocs[0] else {
            panic!("une page de garde attendue : {doc:?}");
        };
        assert_eq!(contenu.len(), 2, "un titre et un paragraphe : {contenu:?}");
        assert_eq!(doc.blocs.len(), 2, "le corps suit : {doc:?}");

        let relu = crate::langage::serialiser(&doc);
        assert!(relu.starts_with("{{garde}}\n"), "{relu:?}");
        assert!(relu.contains("{{/garde}}\n"), "{relu:?}");
        assert_eq!(parse(&relu), doc, "le round-trip de la garde tient");
    }

    /// Un accent dans une balise biblique ne doit jamais faire tomber
    /// l'analyse : la saisie est incomplète à chaque frappe.
    #[test]
    fn un_accent_dans_une_balise_biblique_ne_panique_pas() {
        let textes = [
            "{{Genèse 3:16}}",
            "{{Génèse 3:16}}",
            "{{Gén 3:16}}",
            "{{Genèse 3:16 ; 3:17}}",
            "{{Genèse 3:16, 17}}",
            "{{Genèse 3:16|tob}}",
            "{{Genèse 3:16|long}}",
            "{{1 Énoch 1:1}}",
            "{{T. Rub. 1:1}}",
            "{{Genèse}}",
            "{{Genèse 3:16",
            "{{é}}",
            "é",
            "{{Genèse 3:16}}\n\n{{Jean 3:16}}",
        ];

        for texte in textes {
            let document = parse(texte);
            let relu = crate::langage::serialiser::serialiser(&document);
            let _ = crate::langage::generer::generer(&document);
            let _ = crate::plugins::bible::releve(texte);
            let mut statistiques = crate::plugins::bible::Statistiques::default();
            statistiques.ajouter(texte);
            assert!(!relu.is_empty() || texte.trim().is_empty());
        }
    }
}
/// Une ligne de balise suffit à la sélection : le parseur ne doit pas
/// confondre l'absence de grille avec un tableau à lire.
#[cfg(test)]
mod une_balise_de_tableau_seule {
    use super::parse;
    use crate::langage::schema::Bloc;

    #[test]
    fn une_balise_de_tableau_seule_ne_panique_pas() {
        let document = parse("{{t \"Taux\"}}\n");
        assert!(
            !document.blocs.iter().any(|bloc| matches!(
                bloc,
                Bloc::Canonique(interne)
                    if matches!(interne.as_ref(), Bloc::Tableau { .. })
            )),
            "aucun tableau sans grille : {document:?}"
        );
    }

    #[test]
    fn proprietes_acceptent_guillemets_et_fermetures_echappees() {
        let props = super::lire_proprietes_ligne("{{titre=\"Mon \\\"titre\\\"\" fond=#112233}}")
            .expect("propriétés lues");
        assert_eq!(props.obtenir("titre"), Some("Mon \"titre\""));
        assert_eq!(props.obtenir("fond"), Some("#112233"));
        assert_eq!(
            super::trouver_fermeture_non_echappee("abc\\}}def}}", "}}"),
            Some(9)
        );
        assert_eq!(
            super::trouver_fermeture_non_echappee("abc\\]]def]]", "]]"),
            Some(9)
        );
    }
}
