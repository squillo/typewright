//! The seal behind `Reach` (0.2.0 Phase C, census mechanisms C and D).
//!
//! `Reach` has this trait as a supertrait and its module is `pub(crate)`, as `places_seal` is for `Places`, so
//! `Everywhere` and `DomOnly` are the only reaches: no type outside this crate can claim a reach of its own.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): NEW.

/// Implemented by `Everywhere` and `DomOnly` only.
pub trait ReachSeal {}
