//! `dispatch`: a kickoff that dispatches an event at a published node.
//!
//! Promoted from the harness suite's own helpers (typewright-v1 TW-12), so a consumer's test of a script that
//! touches the DOM or its events builds the page with the same vocabulary the harness's own tests use.
//!
//! Revision History
//! - 2026-11-15T08:40:00Z @AI(typewright-v1 TW-12): NEW, moved from `harness/tests/suite/common/mod.rs`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A kickoff that dispatches `event` at the global `target` (a dotted path).
pub fn dispatch(
  target: &str,
  event: typewright::domain::vectors::dom_event::DomEvent,
) -> std::result::Result<
  typewright::domain::vectors::kickoff::Kickoff,
  typewright::examples::l0::Failure,
> {
  std::result::Result::Ok(typewright::domain::vectors::kickoff::Kickoff::Dispatch {
    target: crate::kit::global_path::global_path(target)?,
    event,
  })
}
