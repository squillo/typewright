//! `literal_enum!` refuses an enum with no literal.
//!
//! Revision History
//! - 2026-12-05T21:59:19Z @AI(PRD-875-EXT 21-literal-guard, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

typewright::literal_enum! {
  pub enum Nothing {}
}

fn main() {}
