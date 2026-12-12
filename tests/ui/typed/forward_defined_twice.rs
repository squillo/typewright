//! Test: a forward function defined a second time does not compile: `define` took the handle by value.
//! Justification: two declarations of one name would be TypeScript's "Duplicate function implementation" and, in
//! JavaScript, the second would silently replace the first; defining exactly once is the move of the handle.
//!
//! Revision History
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.

type Count = typewright::rust::fn1::Fn1<typewright::rust::ts_number::TsNumber, typewright::rust::ts_number::TsNumber>;

fn build(
  b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
) -> std::result::Result<(), typewright::error::build_error::BuildError> {
  let down = b.forward::<Count>("down")?;
  let body = b.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))?;
  b.define(down, &body)?;
  b.define(down, &body)?;
  std::result::Result::Ok(())
}

fn main() {}
