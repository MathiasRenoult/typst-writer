//! Le plugin des personnes citées : son registre, son index et son état de vue.

pub mod catalogue;
pub mod completion;
pub mod etat;
pub mod sources;

pub use etat::{EditionPersonne, PersonnePanneau, PersonnesEtat};
pub use sources::Portee;
