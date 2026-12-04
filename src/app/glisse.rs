//! L'élan du défilement de l'aperçu.
//!
//! Un défilement au pavé tactile arrive par rafales : quelques dizaines
//! d'événements rapprochés, puis plus rien. Sans élan, la page s'arrête au
//! dernier événement — brutalement, alors que le geste, lui, s'achève. Ici,
//! le geste donne une **vitesse** (pixels de contenu par seconde) ; les ticks
//! la consument avec un frottement exponentiel, et le bord du document
//! l'arrête net.
//!
//! Le module ne connaît ni iced ni l'état : il ne fait que des comptes, pour
//! que la durée et la distance d'un glissement se vérifient sans fenêtre.

use std::time::Instant;

/// Le frottement, en inverse de seconde.
///
/// Une vitesse `v` tombe à `v · e^(−k·t)` : à 5/s, un geste à 1500 px/s
/// parcourt ≈ 300 px en s'éteignant sur ≈ 0,8 s — la sensation d'un pavé
/// tactile, pas d'une roue libre.
pub const FROTTEMENT: f32 = 5.0;

/// En deçà, l'élan est éteint : cette vitesse ne déplace plus rien de visible.
pub const VITESSE_MIN: f32 = 30.0;

/// Plafond de vitesse : un geste ne doit pas traverser dix pages.
pub const VITESSE_MAX: f32 = 1800.0;

/// Écart minimal entre deux mouvements d'un même geste.
///
/// Au-delà, deux défilements ne se suivent pas : une molette tournée à la
/// main, un saut de page, une reprise de position. Aucun ne doit laisser
/// d'élan derrière lui.
pub const ECART_MAX_S: f32 = 0.12;

/// Déplacement maximal d'un seul événement, en pixels de contenu.
///
/// Un geste au pavé tactile avance par petits pas ; un saut de page ou une
/// reprise de position, non. Cette borne sépare les deux sans deviner la
/// source du geste.
pub const PAS_MAX: f32 = 400.0;

/// Un glissement en cours.
#[derive(Clone, Copy, Debug)]
pub struct Glisse {
    /// Vitesse actuelle, en pixels de contenu par seconde. Négative vers le
    /// haut, positive vers le bas.
    pub vitesse: f32,

    /// L'instant du dernier pas — geste ou tick.
    pub instant: Instant,

    /// Le décalage (repère du contenu) déjà demandé. C'est lui qui distingue
    /// nos propres déplacements de ceux de l'utilisateur.
    pub attendu: f32,
}

/// Ce qu'un tick fait d'un glissement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pas {
    /// L'élan s'éteint : plus rien à demander.
    Eteint,

    /// L'élan continue : décalage à demander et vitesse restante.
    Continue { y: f32, vitesse: f32 },

    /// Le bord du document arrête l'élan : on s'y pose, sans rebond.
    Bord(f32),
}

/// La vitesse d'un geste, en pixels de contenu par seconde.
///
/// `None` quand les deux mouvements n'appartiennent pas au même geste, ou
/// quand le pas est trop grand pour être un geste.
pub fn vitesse_du_geste(delta: f32, dt: f32) -> Option<f32> {
    if !(0.002..=ECART_MAX_S).contains(&dt) || delta.abs() > PAS_MAX {
        return None;
    }

    Some((delta / dt).clamp(-VITESSE_MAX, VITESSE_MAX))
}

/// Un pas de glissement.
///
/// `y` est le décalage courant dans le repère du contenu, `maximal` la borne
/// du défilement (contenu moins fenêtre).
pub fn pas(vitesse: f32, y: f32, dt: f32, maximal: f32) -> Pas {
    let vitesse = vitesse * (-FROTTEMENT * dt).exp();

    if vitesse.abs() < VITESSE_MIN {
        return Pas::Eteint;
    }

    let cible = y + vitesse * dt;

    if cible <= 0.0 {
        return Pas::Bord(0.0);
    }

    if cible >= maximal {
        return Pas::Bord(maximal.max(0.0));
    }

    Pas::Continue { y: cible, vitesse }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un geste rapide donne une vitesse ; un geste lent ou isolé n'en donne
    /// pas.
    #[test]
    fn la_vitesse_vient_d_une_rafale_de_mouvements() {
        assert_eq!(vitesse_du_geste(20.0, 0.016), Some(1250.0));
        assert_eq!(vitesse_du_geste(-20.0, 0.016), Some(-1250.0));
        assert_eq!(
            vitesse_du_geste(20.0, 0.4),
            None,
            "une molette tournée à la main n'est pas une rafale"
        );
        assert_eq!(
            vitesse_du_geste(600.0, 0.016),
            None,
            "un saut de page n'est pas un geste"
        );
        assert_eq!(
            vitesse_du_geste(10_000.0, 0.016),
            None,
            "un pas démesuré n'est jamais un geste"
        );
    }

    /// L'élan s'use : il avance de moins en moins, puis s'éteint — sans
    /// s'arrêter d'un coup.
    #[test]
    fn l_elan_s_use_par_le_frottement() {
        let mut vitesse = 1500.0;
        let mut y = 0.0;
        let mut pas_faits = 0;
        let mut precedente = f32::INFINITY;

        loop {
            match pas(vitesse, y, 1.0 / 60.0, 100_000.0) {
                Pas::Continue {
                    y: suivant,
                    vitesse: restante,
                } => {
                    let avance = suivant - y;
                    assert!(
                        avance > 0.0 && avance <= precedente,
                        "le pas ne recule pas et ne s'accélère pas"
                    );
                    precedente = avance;
                    y = suivant;
                    vitesse = restante;
                    pas_faits += 1;
                    assert!(pas_faits < 1000, "l'élan doit s'éteindre");
                }
                Pas::Eteint => break,
                Pas::Bord(_) => panic!("aucun bord ici"),
            }
        }

        assert!(
            (200.0..=400.0).contains(&y),
            "un geste à 1500 px/s glisse de quelques centaines de pixels : {y}"
        );
        assert!(pas_faits >= 20, "l'élan dure, il ne s'arrête pas net");
    }

    /// Le bord du document arrête l'élan, sans le dépasser.
    #[test]
    fn le_bord_arrete_l_elan() {
        assert_eq!(pas(1500.0, 95.0, 1.0 / 60.0, 100.0), Pas::Bord(100.0));
        assert_eq!(pas(-1500.0, 5.0, 1.0 / 60.0, 100.0), Pas::Bord(0.0));
    }

    /// Un geste très lent ne produit aucun élan.
    #[test]
    fn un_geste_trop_lent_s_eteint_tout_de_suite() {
        assert_eq!(pas(20.0, 50.0, 1.0 / 60.0, 1000.0), Pas::Eteint);
    }
}
