//! Only the constructed label can be referenced.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(PRD-875-EXT G10, on Scott's ruling "BOTH IN PARALLEL"): Only the constructed label can be referenced.

type Control<'s> = typewright::rust::control::Control<'s>;
fn invalid(control: Control<'_>) { let _ = control.labelled_by("elsewhere"); }
fn main() {}
