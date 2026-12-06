//! `Transparent`: the content model of an element whose content model is its parent's: `a`, `ins` and `del`, `map`,
//! `object`, `audio`, `video`, `canvas`, `slot`, and the SVG `a` (the owner's ruling "Typed content model (Recommended)").
//!
//! No writer puts anything in one yet: what it may hold depends on its parent's model, and a parent is not typed.
//!
//! Revision History
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed content model (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// An element whose content model is its parent's.
pub enum Transparent {}

impl crate::rust::kind_seal::KindSeal for Transparent {}

impl crate::rust::model_kind::ModelKind for Transparent {}
