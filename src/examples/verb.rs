//! `Verb`: a consumer's closed set of request verbs, declared with `literal_enum!` in the example, never in
//! typewright.
//!
//! Revision History
//! - 2026-12-05T21:59:19Z @AI(PRD-875-EXT 21-literal-guard, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

crate::literal_enum! {
  /// A request verb.
  pub enum Verb { Open = "open", Close = "close", Toggle = "toggle" }
}
