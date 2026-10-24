//! `Timer`: one pending `setTimeout` or `setInterval`, as the harness reads it out of the engine heap.
//!
//! The table lives in the heap (a registry array of rows; see `read_timers` and `write_timers`), so no Rust
//! state is shared across the engine boundary. A timer is due at an ABSOLUTE virtual time in milliseconds,
//! and ties are broken by `seq`, the order the timer was created or last rescheduled in, which is the order
//! a browser runs equal-delay timers in.
//!
//! Revision History
//! - 2026-10-24T05:00:00Z @AI(PRD-875-EXT P1): NEW.

/// One pending timer.
#[derive(Debug, Clone)]
pub struct Timer {
  /// The id `setTimeout` or `setInterval` returned (1, 2, 3, ..., shared by both).
  pub id: u32,
  /// The virtual time, in milliseconds, at which it falls due.
  pub due: u64,
  /// The period of an interval, in milliseconds; `None` for a timeout.
  pub period: std::option::Option<u64>,
  /// Creation order: the tie-break between timers due at the same time.
  pub seq: u64,
  /// The function to call.
  pub callback: boa_engine::JsObject,
  /// The extra arguments the timer was created with.
  pub args: std::vec::Vec<boa_engine::JsValue>,
}
