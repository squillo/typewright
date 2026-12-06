//! Test: a timer cell's value is never an `Ex`: the cell is not one, cannot be held in a `const`, and its
//! field is private.
//! Justification: the cell's only operations are restart and cancel, so its value cannot be read, passed or
//! assigned (the owner's ruling "Sealed timer cell (Recommended)").
//!
//! Revision History
//! - 2026-12-01T19:39:30Z @AI(typewright-v1 tour gap G6, on the owner's ruling "Sealed timer cell (Recommended)"): NEW.
//! - 2026-12-03T20:29:30Z @AI(typewright-v1 G5/G6, on the owner's ruling "Sealed timer cell (Recommended)"): Integrate the typed timer door and cell on the current scoped builder.

fn build(b: &mut typewright::rust::block::Block<'_, '_, typewright::rust::ts_void::TsVoid, typewright::rust::in_page::InPage>) -> std::result::Result<(), typewright::error::build_error::BuildError> {
  let timer = b.timer_cell("timer")?;
  let _value: &typewright::rust::ex::Ex<'_, typewright::rust::timeout_id::TimeoutId> = &timer;
  let _ = b.constant("copy", &timer);
  let _ = &timer.cell;
  std::result::Result::Ok(())
}

fn main() {}
