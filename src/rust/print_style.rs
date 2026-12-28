//! `PrintStyle`: the typed layer's name for how a script's string literals are quoted, single or double
//! (`PrintStyle::SingleQuote`, `PrintStyle::DoubleQuote`).
//!
//! It names the body model's enum, so the model never depends on the typed layer, and a program names the style here
//! (0.2.0 Phase D, the door, on the owner's ruling "Opaque output").
//!
//! Revision History
//! - 2026-12-24T17:45:45Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): NEW.

/// The quote style a `Script` constructor prints its string literals in.
pub type PrintStyle = crate::domain::ts_module::print_style::PrintStyle;
