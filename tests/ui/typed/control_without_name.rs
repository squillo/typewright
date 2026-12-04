//! A native button requires a name.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(PRD-875-EXT G10, on Scott's ruling "BOTH IN PARALLEL"): A native button requires a name.

type Control<'s> = typewright::rust::control::Control<'s>;
fn main() { let _ = Control::button(); }
