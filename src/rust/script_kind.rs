//! `ScriptKind`: the typed layer's name for the kind of script a `Script` constructor builds, a classic script or
//! an ES module (`ScriptKind::Classic`, `ScriptKind::Module`).
//!
//! It names the body model's enum, so the model never depends on the typed layer, and a program names the kind here
//! (0.2.0 Phase D, the door, on the owner's ruling "Opaque output").
//!
//! Revision History
//! - 2026-12-24T17:45:45Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): NEW.

/// Classic script or ES module: what a `Script` constructor is given and what `Program::kind` answers.
pub type ScriptKind = crate::domain::artifact::script_kind::ScriptKind;
