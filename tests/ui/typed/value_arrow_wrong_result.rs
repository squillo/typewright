//! Test: a promised number cannot be a string.
//! Justification: A successful body must return an expression of the declared result type.
//!
//! Revision History
//! - 2026-11-28T20:40:47Z @AI(PRD-875-EXT iteration landing I2, on Scott's ruling "Expression body when it can"): NEW.

fn build(block: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>) {
  let _ = block.arrow1::<typewright::rust::ts_number::TsNumber, typewright::rust::ts_number::TsNumber, _>("n", |inner, _| {
    std::result::Result::Ok(inner.string("wrong"))
  });
}

fn main() {}
