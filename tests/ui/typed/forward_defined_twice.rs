//! Test: a forward function given a second body after `forward` does not compile: there is no `define`, and the body
//! is the value `forward`'s closure returned, once.
//! Justification: two declarations of one name would be TypeScript's "Duplicate function implementation" and, in
//! JavaScript, the second would silently replace the first; defining exactly once is the closure's one return.
//!
//! Revision History
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-14T07:46:08Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): re-cut for `Block::forward`, which takes the body in the same call: the second definition is a `define` that no longer exists.

type Count = typewright::rust::fn1::Fn1<typewright::rust::ts_number::TsNumber, typewright::rust::ts_number::TsNumber>;

fn build(
  b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
) -> std::result::Result<(), typewright::error::build_error::BuildError> {
  let down = b.forward::<Count, _>("down", |gap, _| {
    gap.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))
  })?;
  let body = b.arrow1("n", |_, n| std::result::Result::Ok((**n).clone()))?;
  b.define(down, &body)?;
  std::result::Result::Ok(())
}

fn main() {}
