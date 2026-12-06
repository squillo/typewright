//! `literal_enum!` refuses a text written twice.
//!
//! Revision History
//! - 2026-12-05T21:59:19Z @AI(typewright-v1 21-literal-guard, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

typewright::literal_enum! {
  pub enum Twice { First = "same", Second = "same" }
}

fn main() {}
