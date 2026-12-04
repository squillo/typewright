//! A checkbox requires an initial checked state.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(PRD-875-EXT G10, on Scott's ruling "BOTH IN PARALLEL"): A checkbox requires an initial checked state.

type Control<'s> = typewright::rust::control::Control<'s>;
fn invalid(text: typewright::rust::control_text::ControlText<'_>) { let _ = Control::checkbox(text); }
fn main() {}
