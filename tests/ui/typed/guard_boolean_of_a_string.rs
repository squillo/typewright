//! A boolean guard narrows a value spelled `unknown` only (`Unknown` or `JsonValue`): a string already has its type.
//!
//! Revision History
//! - 2026-12-10T13:25:11Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): NEW (G15). Pin the rejected guard.

fn build<'s>(
  b: &mut typewright::rust::block::Block<'s, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
  text: &typewright::rust::var::Var<'s, typewright::rust::ts_string::TsString>,
) {
  // Test: guard a string as a boolean.
  // Justification: the guard would always return, and the boolean it gave back would be a string's name.
  let _ = b.guard_boolean(text);
}

fn main() {}
