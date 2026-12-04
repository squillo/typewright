//! Refuse two optional layers sharing one JSON null.
//!
//! Revision History
//! - 2026-12-03T23:45:01Z @AI(PRD-875-EXT G7 DEC, on Scott's instruction to build the recommended options ("get to work on the obvious")): Refuse two optional layers sharing one JSON null.

fn check<W: typewright::rust::serde_trace::wire::Wire>() {}
fn main() {
  check::<Option<Option<String>>>();
}
