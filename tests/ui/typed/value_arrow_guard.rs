//! Test: a value arrow cannot leave with a bare return.
//! Justification: A guard can narrow by early return only in a void block.
//!
//! Revision History
//! - 2026-11-28T20:40:47Z @AI(typewright-v1 iteration landing I2, on the owner's ruling "Expression body when it can"): NEW.

fn build(block: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>) {
  let _ = block.arrow1::<typewright::rust::or_undefined::OrUndefined<typewright::rust::ts_number::TsNumber>, typewright::rust::ts_number::TsNumber, _>("n", |inner, n| {
    let number = inner.guard_defined(n)?;
    std::result::Result::Ok((*number).clone())
  });
}

fn main() {}
