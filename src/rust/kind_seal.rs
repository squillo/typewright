//! The seal of the content models: a model this crate did not mint cannot be one an element marker names (Scott's
//! ruling "Typed content model (Recommended)").
//!
//! `ModelKind` has this trait as a supertrait, and its module is `pub(crate)`, so the trait is nameable only inside
//! this crate, as `Seal` is for `Ty`. A model is not the type of a value, so it has its own seal rather than `Seal`.
//!
//! Revision History
//! - 2026-12-01T20:35:11Z @AI(PRD-875-EXT tour gap G3, on Scott's ruling "Typed content model (Recommended)"): NEW.

/// Implemented only by this crate's five content models.
pub trait KindSeal {}
