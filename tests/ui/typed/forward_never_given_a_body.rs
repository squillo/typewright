//! Test: a forward function whose closure returns no body does not compile: the closure must return the body.
//! Justification: a function declared and never given its body would be a name every call of which throws a
//! `ReferenceError` (once `BuildError::ForwardUndefined`, refused only when the script was built).
//!
//! Revision History
//! - 2026-12-14T07:46:08Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): NEW, the ui pin of what `forward.rs`'s `a_handle_never_defined_is_refused_when_the_script_is_built` refused at run time.

type Count = typewright::rust::fn1::Fn1<typewright::rust::ts_number::TsNumber, typewright::rust::ts_number::TsNumber>;

fn build(
  b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
) -> std::result::Result<(), typewright::error::build_error::BuildError> {
  let _ = b.forward::<Count, _>("down", |_, _| std::result::Result::Ok(()))?;
  std::result::Result::Ok(())
}

fn main() {}
