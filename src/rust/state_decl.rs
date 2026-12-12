//! `StateDecl`: a consumer's state record, declared in Rust by `state_record!`.
//!
//! `Ty` is sealed, so a consumer cannot implement it. The route is the one `data_record!` and `literal_enum!` take:
//! the macro writes the struct and this public trait, and typewright's `State<S>` is the sealed `Ty`. The trait says
//! what the record's fields are (`shape`), gives the values of an object literal in field order (`literal`), and
//! makes the field handles (`places`). `Block::state` checks the literal against the shape and `StateField::of`
//! checks each handle, so an implementation written by hand that disagrees with its own shape is refused when the
//! script is built (`StateMismatch`), never printed.
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.

/// A consumer-declared state record; written by `state_record!`.
pub trait StateDecl: Sized + 'static {
  /// The record's struct with the carrier `C`: `state_record!` writes one struct for the three carriers.
  type With<C: crate::rust::state_carrier::StateCarrier>;

  /// Adds each field, in declaration order, to `shape`.
  ///
  /// # Errors
  ///
  /// Whatever `StateShape::field` refuses.
  fn shape(
    shape: &mut crate::rust::state_shape::StateShape,
  ) -> std::result::Result<(), crate::error::build_error::BuildError>;

  /// Gives each field's value of `value`, in declaration order, to `literal`.
  fn literal<'s>(
    value: &Self::With<crate::rust::state_value::StateValue<'s>>,
    literal: &mut crate::rust::state_literal::StateLiteral,
  );

  /// The field handles of `object`, one per field.
  ///
  /// # Errors
  ///
  /// Whatever `StateField::of` refuses.
  fn places<'s>(
    object: &crate::rust::ex::Ex<'s, crate::rust::state::State<Self>>,
  ) -> std::result::Result<
    Self::With<crate::rust::state_places::StatePlaces<'s>>,
    crate::error::build_error::BuildError,
  >;
}
