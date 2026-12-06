//! Test: a promised number cannot be a string.
//! Justification: A successful body must return an expression of the declared result type.
//!
//! Revision History
//! - 2026-11-28T20:40:47Z @AI(typewright-v1 iteration landing I2, on the owner's ruling "Expression body when it can"): NEW.
//! - 2026-11-28T22:22:53Z @AI(typewright-v1 iteration landing I2, on the owner's ruling "Rewrite the case"): the wrong result is a bound value the closure returns, so rustc's diagnostic names the arrow's result type and never points into the standard library's sources (the gate host has no rust-src).

fn build(block: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>) {
  let _ = block.arrow1::<typewright::rust::ts_number::TsNumber, typewright::rust::ts_number::TsNumber, _>("n", |inner, _| {
    let wrong: std::result::Result<_, typewright::error::build_error::BuildError> = std::result::Result::Ok(inner.string("wrong"));
    wrong
  });
}

fn main() {}
