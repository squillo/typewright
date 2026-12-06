//! The seal of the content models: a model this crate did not mint cannot be one an element marker names (the owner's
//! ruling "Typed content model (Recommended)").
//!
//! `ModelKind` has this trait as a supertrait, and its module is `pub(crate)`, so the trait is nameable only inside
//! this crate, as `Seal` is for `Ty`. A model is not the type of a value, so it has its own seal rather than `Seal`.
//!
//! Revision History
//! - 2026-12-01T20:35:11Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed content model (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Implemented only by this crate's five content models.
pub trait KindSeal {}
