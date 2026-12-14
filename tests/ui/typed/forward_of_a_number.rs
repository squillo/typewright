//! Test: a forward handle of a number does not compile: only a function marker, `Fn0` to `Fn5`, is a
//! `ForwardSignature`.
//! Justification: `forward` prints a function declaration, which a number has no spelling as; the bound refuses the
//! handle where it is declared, not at a body that could never be given.
//!
//! Revision History
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-14T07:46:08Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): re-cut for `Block::forward`, which takes the body in the same call.

fn build(
  b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
) -> std::result::Result<(), typewright::error::build_error::BuildError> {
  let _ = b.forward::<typewright::rust::ts_number::TsNumber, _>("count", |gap, _| {
    gap.void_arrow(|_| std::result::Result::Ok(()))
  })?;
  std::result::Result::Ok(())
}

fn main() {}
