//! Test: a void result cannot select a void body for a value arrow.
//! Justification: Otherwise the body would gain the void-only guards.
//!
//! Revision History
//! - 2026-11-28T20:40:47Z @AI(typewright-v1 iteration landing I2, on the owner's ruling "Expression body when it can"): NEW.

fn build(block: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>) {
  let _ = block.arrow1::<typewright::rust::ts_number::TsNumber, typewright::rust::ts_void::TsVoid, _>("n", |_, _| unreachable!());
}

fn main() {}
