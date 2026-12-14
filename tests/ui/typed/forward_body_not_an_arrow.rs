//! Test: a forward function of `(n: number) => number` given a number as its body does not compile.
//! Justification: the body prints as `function down(n) { ... }`, which a number has no spelling as; only a gap's arrow
//! builders make a `Lambda` (once `BuildError::ForwardBody`, refused only when the script was built).
//!
//! Revision History
//! - 2026-12-14T07:46:08Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): NEW, the ui pin of what `forward.rs`'s `a_body_that_is_not_an_arrow_is_refused` refused at run time.

type Count = typewright::rust::fn1::Fn1<typewright::rust::ts_number::TsNumber, typewright::rust::ts_number::TsNumber>;

fn build(
  b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
) -> std::result::Result<(), typewright::error::build_error::BuildError> {
  let one = b.number(1.0);
  let _ = b.forward::<Count, _>("down", |_, _| std::result::Result::Ok(one))?;
  std::result::Result::Ok(())
}

fn main() {}
