//! `Block::no_timeout`: the timeout id no timer has, `0`, the value a state record's timer field starts at.
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// `0` as a `TimeoutId`: the id no timer has, as a timer cell starts at (`Block::timer_cell`), so clearing it
  /// clears nothing. A state record's timer field starts here and holds what `set_timeout` gives after.
  pub fn no_timeout(&self) -> crate::rust::ex::Ex<'s, crate::rust::timeout_id::TimeoutId> {
    crate::rust::ex::Ex::from_parts(
      crate::domain::ts_module::expr::Expr::number(0.0),
      std::vec::Vec::new(),
    )
  }
}
