//! `not` negates a boolean only: `!name` on a string, a truthiness test, has no constructor.
//!
//! Revision History
//! - 2026-12-10T13:25:11Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): NEW (G12). Pin the rejected negation.

fn build<'s>(
  b: &mut typewright::rust::block::Block<'s, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
) {
  // Test: negate a string.
  // Justification: `!''` is `true` and `!'false'` is `false`: a negation of a string reads its truthiness, not a value.
  let _ = b.string("yes").not();
}

fn main() {}
