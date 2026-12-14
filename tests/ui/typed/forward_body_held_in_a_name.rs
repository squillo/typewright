//! Test: a forward function given, as its body, a `const` that holds an arrow of its own type does not compile.
//! Justification: a name is no body to print in a declaration: `function down(n) { ... }` needs the arrow's parameters
//! and statements, which only the `Lambda` a gap's arrow builder returns keeps (once `BuildError::ForwardBody`).
//!
//! Revision History
//! - 2026-12-14T07:46:08Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): NEW, the ui pin of the held arrow `forward.rs`'s `a_body_that_is_not_an_arrow_is_refused` refused at run time.

type Count = typewright::rust::fn1::Fn1<typewright::rust::ts_number::TsNumber, typewright::rust::ts_number::TsNumber>;

fn build(
  b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
) -> std::result::Result<(), typewright::error::build_error::BuildError> {
  let arrow = b.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))?;
  let held = b.constant("held", &arrow)?;
  let _ = b.forward::<Count, _>("down", |_, _| std::result::Result::Ok(held))?;
  std::result::Result::Ok(())
}

fn main() {}
