//! Test: calling an async arrow delivers a promise.
//! Justification: its value is unavailable synchronously.
//!
//! Revision History
//! - 2026-11-28T22:17:34Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): NEW.

fn check<'s>(b: &mut typewright::rust::block::Block<'s, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>) -> Result<(), typewright::error::build_error::BuildError> {
  let f = b.async_arrow(|inner| Ok(inner.body().number(7.0)))?;
  let _: typewright::rust::ex::Ex<'s, typewright::rust::ts_number::TsNumber> = f.call0();
  Ok(())
}

fn main() {}
