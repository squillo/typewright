//! Require a named schema when a generic wire type reaches the decoder boundary.
//!
//! Revision History
//! - 2026-12-03T23:45:01Z @AI(PRD-875-EXT G7 DEC, on Scott's instruction to build the recommended options ("get to work on the obvious")): Require a named schema when a generic wire type reaches the decoder boundary.

fn invalid<'s, T: typewright::rust::serde_trace::wire::Wire>(
  value: typewright::rust::ex::Ex<'s, typewright::rust::promise::Promise<typewright::rust::unknown::Unknown>>,
  b: &mut typewright::rust::block::Block<'s, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
) {
  let _ = value.then_decode::<T>(b);
}
fn main() {}
