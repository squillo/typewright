//! `dispatch`: a kickoff that dispatches an event at a published node.
//!
//! Promoted from the harness suite's own helpers (PRD-875-EXT TW-12), so a consumer's test of a script that
//! touches the DOM or its events builds the page with the same vocabulary the harness's own tests use.
//!
//! Revision History
//! - 2026-11-15T08:40:00Z @AI(PRD-875-EXT TW-12): NEW, moved from `harness/tests/suite/common/mod.rs`.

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
