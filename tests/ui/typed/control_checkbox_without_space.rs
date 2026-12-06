//! A finished checkbox cannot omit space support.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "BOTH IN PARALLEL"): A finished checkbox cannot omit space support.

fn invalid(name: typewright::rust::control_text::ControlText<'_>) {
    let finished = typewright::rust::control::Control::checkbox(name, false);
    let _ = typewright::rust::control::Control { keyboard_activation: false, ..finished };
}
fn main() {}
