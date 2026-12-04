//! `Transparent`: the content model of an element whose content model is its parent's: `a`, `ins` and `del`, `map`,
//! `object`, `audio`, `video`, `canvas`, `slot`, and the SVG `a` (Scott's ruling "Typed content model (Recommended)").
//!
//! No writer puts anything in one yet: what it may hold depends on its parent's model, and a parent is not typed.
//!
//! Revision History
//! - 2026-12-03T20:38:38Z @AI(PRD-875-EXT tour gap G3, on Scott's ruling "Typed content model (Recommended)"): NEW.

/// An element whose content model is its parent's.
pub enum Transparent {}

impl crate::rust::kind_seal::KindSeal for Transparent {}

impl crate::rust::model_kind::ModelKind for Transparent {}
