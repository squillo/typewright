//! Refuse two optional layers sharing one JSON null.
//!
//! Revision History
//! - 2026-12-03T23:45:01Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Refuse two optional layers sharing one JSON null.

fn check<W: typewright::rust::serde_trace::wire::Wire>() {}
fn main() {
  check::<Option<Option<String>>>();
}
