//! A finished checkbox cannot omit focus support.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(PRD-875-EXT G10, on Scott's ruling "BOTH IN PARALLEL"): A finished checkbox cannot omit focus support.

fn invalid(name: typewright::rust::control_text::ControlText<'_>) {
    let finished = typewright::rust::control::Control::checkbox(name, false);
    let _ = typewright::rust::control::Control { tab_index: -1, ..finished };
}
fn main() {}
