//! Run a document listener and its interval on the virtual clock.
//!
//! Revision History
//! - 2026-12-04T03:26:42Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Observe both deadlines, replacement and cancellation.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T18:00:35Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

// Share the exact program checked in the typed corpus.
#[path = "../../../tests/fixtures/typed_interval.rs"]
mod fixture;

#[test]
fn an_interval_repeats_restarts_and_stops() -> Result<(), crate::common::Failure> {
  let module = fixture::program()?;
  let click = || crate::common::round_trip::click_at("document");
  let advance = crate::common::round_trip::advance;
  let mut vectors = Vec::new();
  for (name, steps, stored) in [
    ("before the first tick", vec![click()?, advance(9)], None),
    (
      "at the first tick",
      vec![click()?, advance(10)],
      Some("first"),
    ),
    (
      "at the second tick without another click",
      vec![click()?, advance(20)],
      Some("second"),
    ),
    (
      "cancelled from the second callback",
      vec![click()?, advance(100)],
      Some("second"),
    ),
    (
      "a second click clears the old deadline",
      vec![click()?, advance(9), click()?, advance(1)],
      None,
    ),
    (
      "the restarted interval fires on its new deadline",
      vec![click()?, advance(9), click()?, advance(10)],
      Some("first"),
    ),
  ] {
    let session = crate::common::round_trip::session_of(Vec::new(), module.module(), steps, &[])?;
    let mut vector = crate::common::round_trip::vector(name, session);
    if let Some(value) = stored {
      vector.expected.host.local_storage =
        crate::common::round_trip::storage_seed(&[("ticks", value)]);
    }
    vectors.push(vector);
  }
  crate::common::round_trip::accept(vectors)
}
