//! A button cannot contain a checkbox as its label.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "BOTH IN PARALLEL"): A button cannot contain a checkbox as its label.

type Control<'s> = typewright::rust::control::Control<'s>;
fn invalid(child: Control<'_>) { let _ = Control::button(child); }
fn main() {}
