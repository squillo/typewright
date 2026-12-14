//! Test: a forward function of `(n: number) => number` given a body of `(n: number) => string` does not compile.
//! Justification: the arrows built before the body called the handle at its declared type, so a body of another type
//! would give them a value of a type they never checked.
//!
//! Revision History
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-14T07:46:08Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): re-cut for `Block::forward`: the body of another type is what the closure returns.

type Count = typewright::rust::fn1::Fn1<typewright::rust::ts_number::TsNumber, typewright::rust::ts_number::TsNumber>;

fn build(
  b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
) -> std::result::Result<(), typewright::error::build_error::BuildError> {
  let _ = b.forward::<Count, _>("down", |gap, _| {
    gap.arrow1::<typewright::rust::ts_number::TsNumber, _, _>("n", |b, _| std::result::Result::Ok(b.string("n")))
  })?;
  std::result::Result::Ok(())
}

fn main() {}
