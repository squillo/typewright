//! `literal_enum!` refuses an enum with no literal.
//!
//! Revision History
//! - 2026-12-05T21:59:19Z @AI(typewright-v1 21-literal-guard, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

typewright::literal_enum! {
  pub enum Nothing {}
}

fn main() {}
