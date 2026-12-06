//! The seal behind every typed marker: a type this crate did not mint cannot join the typed layer.
//!
//! `Ty` has this trait as a supertrait, and its module is `pub(crate)`, so the trait is nameable only
//! inside this crate (the design book ch15 §7: the module stays private and the trait stays `pub`,
//! because the public `Ty` names it). A downstream crate therefore cannot implement `Ty`, and so
//! cannot make a marker whose `ts_type` lies: the fake-types problem stops at the crate boundary.
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Implemented only by this crate's typed markers.
pub trait Seal {}
