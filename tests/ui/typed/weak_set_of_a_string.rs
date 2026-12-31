//! Test: a weak set of strings does not compile.
//! Justification: a `WeakSet` holds only objects (the lib's `T extends WeakKey`, `object` in the ES2022 lib); a string
//! in one is a type error, and its `add` throws a `TypeError`, so `weak_set_of` takes only a `WeakKey`, which no
//! primitive is (the owner's ruling "Sealed WeakKey trait (Recommended)").
//!
//! Revision History
//! - 2026-12-30T15:10:22Z @AI(typewright-v1 0.2.0 Phase D step (b), WeakSet, on the owner's ruling "Sealed WeakKey trait (Recommended)"): NEW.

fn check(
  b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>,
) -> Result<(), typewright::error::build_error::BuildError> {
  b.weak_set_of::<typewright::rust::ts_string::TsString>("names")?;
  Ok(())
}

fn main() {}
