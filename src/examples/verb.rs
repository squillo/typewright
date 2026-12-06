//! `Verb`: a consumer's closed set of request verbs, declared with `literal_enum!` in the example, never in
//! typewright.
//!
//! Revision History
//! - 2026-12-05T21:59:19Z @AI(typewright-v1 21-literal-guard, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

crate::literal_enum! {
  /// A request verb.
  pub enum Verb { Open = "open", Close = "close", Toggle = "toggle" }
}
