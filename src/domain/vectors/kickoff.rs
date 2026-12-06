//! `Kickoff`: what a session does after its scripts load, as typed data rather than script text.
//!
//! A vector never asks an executor to evaluate a string of script to start the test; it names a
//! function by `GlobalPath` and gives its arguments as JSON values, which the executor converts
//! into the engine's values itself. A session's kickoffs run in order after its scripts load and its
//! jobs drain. Further kinds of kickoff (a DOM event dispatch, HOST-B) are LAST-POSITION variants
//! (the design book ch15 §172).
//!
//! THE CONVERSION RULE every executor shares (plan D11): an object argument's members are created
//! in `json_member_order`'s order (ascending key bytes), at every depth, never in
//! `serde_json::Map` iteration order, which depends on `preserve_order` and so on the cargo root.
//! Arrays keep their element order; scalars convert to the JavaScript value JSON names.
//!
//! Revision History
//! - 2026-10-15T01:50:00Z @AI(typewright-v1 W0-A): NEW. `Call`.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): the object-conversion rule
//!   (`json_member_order`), so an argument's observable key order is one answer in every cargo root.
//! - 2026-10-23T15:41:02Z @AI(typewright-v1 P1): `Dispatch` added LAST-POSITION (§172): a DOM event dispatched at a node, as typed data.
//! - 2026-10-24T05:00:00Z @AI(typewright-v1 P1): `AdvanceTime` added LAST-POSITION (§172): virtual time moves
//!   forward, and the timers that fall due run. A session's time never moves on its own, so a vector says
//!   exactly how much passes, the same way it says which events happen.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One step that starts or drives a loaded session.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kickoff {
  /// Call the function at `path` with `args`, in order.
  Call {
    /// The function to call, walked from the global object.
    path: crate::domain::vectors::global_path::GlobalPath,
    /// The arguments, in order, as JSON values; objects convert in `json_member_order`.
    args: std::vec::Vec<serde_json::Value>,
  },
  /// Dispatch `event` at the node the global `target` names: the capture phase down the ancestors, the
  /// target, then (if the event bubbles) the bubble phase up. A listener that throws fails the session.
  Dispatch {
    /// The event target, walked from the global object.
    target: crate::domain::vectors::global_path::GlobalPath,
    /// The event to dispatch.
    event: crate::domain::vectors::dom_event::DomEvent,
  },
  /// Move virtual time forward by `millis` milliseconds. Every timer that falls due within the span runs,
  /// in the order of its due time (ties in the order the timers were created), with the promise jobs each
  /// one queued drained before the next runs; a timer a callback creates runs in the same span if it falls
  /// due within it. `0` runs the timers that are due now (a `setTimeout(f, 0)`). The clock a script reads
  /// (`Date.now()`) moves with it.
  AdvanceTime {
    /// How many milliseconds pass.
    millis: u64,
  },
}
