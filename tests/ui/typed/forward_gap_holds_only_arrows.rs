//! Test: a `const` of a call in a forward function's gap does not compile: the gap's `constant` holds a `Lambda`, an
//! arrow, only.
//! Justification: evaluating `const early = down(2);` calls the function before it has a body, as a statement run in
//! the gap would (once `BuildError::ForwardRunsEarly`); evaluating an arrow calls nothing.
//!
//! Revision History
//! - 2026-12-14T07:46:08Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): NEW, the ui pin of the `const` of a call `forward.rs`'s `a_top_level_statement_that_could_run_code_before_the_body_exists_is_refused` refused at run time.

type Count = typewright::rust::fn1::Fn1<typewright::rust::ts_number::TsNumber, typewright::rust::ts_number::TsNumber>;

fn build(
  b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
) -> std::result::Result<(), typewright::error::build_error::BuildError> {
  let two = b.number(2.0);
  let _ = b.forward::<Count, _>("down", |gap, down| {
    gap.constant("early", &down.call1(&two))?;
    gap.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))
  })?;
  std::result::Result::Ok(())
}

fn main() {}
