//! A free ID cannot supply a description target.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(PRD-875-EXT G10, on Scott's ruling "BOTH IN PARALLEL"): A free ID cannot supply a description target.

type Control<'s> = typewright::rust::control::Control<'s>;
fn invalid(control: Control<'_>) { let _ = control.described_by("elsewhere"); }
fn main() {}
