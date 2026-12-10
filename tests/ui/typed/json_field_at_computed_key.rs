//! An own-field read by a run-time key takes a declared key only: a key computed in place is refused.
//!
//! Revision History
//! - 2026-12-10T13:25:11Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): NEW (G15). Pin the rejected key.

fn build<'s>(
  b: &mut typewright::rust::block::Block<'s, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
  items: &typewright::rust::var::Var<'s, typewright::rust::json_value::JsonValue>,
  origin: &typewright::rust::var::Var<'s, typewright::rust::ts_string::TsString>,
) {
  // Test: read the field at `'stc.toggle.' + origin`, written in place.
  // Justification: the read prints the key twice, in its own-property test and in its read; a key computed in place
  // could name one property to the test and another to the read.
  let key = b.string("stc.toggle.").concat(origin);
  let _ = b.json_field_at(items, &key);
}

fn main() {}
