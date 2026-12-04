//! A role and state cannot bypass focus and activation construction.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(PRD-875-EXT G10, on Scott's ruling "BOTH IN PARALLEL"): A role and state cannot bypass focus and activation construction.

type Control<'s> = typewright::rust::control::Control<'s>;
fn invalid(text: typewright::rust::control_text::ControlText<'_>) {
    let _ = Control { name: text, checked: Some(false), referenced_name: false, description: None };
}
fn main() {}
