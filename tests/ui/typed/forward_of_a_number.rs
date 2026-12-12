//! Test: a forward handle of a number does not compile: only a function marker, `Fn0` to `Fn5`, is a
//! `ForwardSignature`.
//! Justification: `define` prints a function declaration, which a number has no spelling as; the bound refuses the
//! handle where it is declared, not at a `define` that could never succeed.
//!
//! Revision History
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.

fn build(
  b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
) -> std::result::Result<(), typewright::error::build_error::BuildError> {
  let _ = b.forward::<typewright::rust::ts_number::TsNumber>("count")?;
  std::result::Result::Ok(())
}

fn main() {}
