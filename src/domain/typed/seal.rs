//! The seal behind every typed marker: a type this crate did not mint cannot join the typed layer.
//!
//! `Ty` has this trait as a supertrait, and its module is `pub(crate)`, so the trait is nameable only
//! inside this crate (SQUILLO_BOOK ch15 §7: the module stays private and the trait stays `pub`,
//! because the public `Ty` names it). A downstream crate therefore cannot implement `Ty`, and so
//! cannot make a marker whose `ts_type` lies: the fake-types problem stops at the crate boundary.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(PRD-875-EXT TW-3): NEW.

/// Implemented only by this crate's typed markers.
pub trait Seal {}
