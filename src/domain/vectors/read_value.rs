//! `ReadValue`: what one read of a global path returned.
//!
//! JSON cannot say `undefined`, and `undefined` is the commonest wrong answer a script gives, so it
//! is a variant of its own rather than a `null` that would hide it. A value JSON cannot hold at all
//! (a function, a symbol, a cycle) is the executor's to refuse in the outcome, never to coerce.
//!
//! Two reads are compared by value: `serde_json::Map` equality ignores member order, so a
//! comparison never depends on `preserve_order` (plan D11). Anything that PRINTS a read value (a
//! golden, a report) walks objects in `json_member_order`, so the printed bytes do not either.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(PRD-875 W0-A): NEW. `Json`, `Undefined`.
//! - 2026-10-15T05:00:00Z @AI(PRD-875 W0-A review fix): comparison and printing are independent of
//!   `serde_json`'s map order.

/// The value a read found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReadValue {
  /// A value JSON can hold.
  Json(serde_json::Value),
  /// The path resolved to `undefined` (or a member along it was missing).
  Undefined,
}
