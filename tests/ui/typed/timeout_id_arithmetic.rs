//! Test: a `TimeoutId` has no arithmetic and is no number: it cannot be added to, and it is not a delay.
//! Justification: the id is a sealed handle whose spelling is lib's `number` but which no numeric operation
//! takes (the owner's ruling "Arrow-only, sealed id (Recommended)").
//!
//! Revision History
//! - 2026-12-01T19:39:30Z @AI(typewright-v1 tour gap G5, on the owner's ruling "Arrow-only, sealed id (Recommended)"): NEW.
//! - 2026-12-03T20:29:30Z @AI(typewright-v1 G5/G6, on the owner's ruling "Sealed timer cell (Recommended)"): Integrate the typed timer door and cell on the current scoped builder.

fn build(b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>) -> std::result::Result<(), typewright::error::build_error::BuildError> {
  let delay = b.number(300.0);
  let id = b.set_timeout(&delay, |_| std::result::Result::Ok(()))?;
  let _ = b.set_timeout(&id, |_| std::result::Result::Ok(()))?;
  let _ = id + 1.0;
  std::result::Result::Ok(())
}

fn main() {}
