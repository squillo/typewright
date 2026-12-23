//! `StateDecl`: a consumer's state record, declared in Rust by `state_record!`.
//!
//! `Ty` is sealed, so a consumer cannot implement it. The route is the one `data_record!` and `literal_enum!` take:
//! the macro writes the struct and this public trait, and typewright's `State<S>` is the sealed `Ty`. The trait says
//! what the record's fields are (`shape`), gives the values of an object literal in field order (`literal`), and
//! makes the field handles (`places`).
//!
//! The trait is sealed by `__private::state_decl_seal::StateDeclSeal`: `state_record!` is its only implementation,
//! and writes the three methods from one list of fields, so a program written through it cannot give a literal or a
//! field handle its shape does not have, and an `impl` written by hand does not compile. `Block::state` still checks
//! the literal against the shape and `StateField::of` each handle. That is the backstop of a seal bypassed through
//! typewright's hidden `__private` module, the only declaration that reaches it: it is refused when the script is
//! built (`StateMismatch`), never printed. The check has no `cargo check` form, because the three methods are code
//! the declaration runs, and whether they agree is known only once they have run.
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-14T14:00:52Z @AI(typewright-v1 0.2.0 Phase C F, on the owner's ruling "Seal, keep backstop (Recommended)"): sealed by `__private::state_decl_seal::StateDeclSeal`; `state_record!` is its only implementation. The three methods are unchanged, and the module documentation says that `StateMismatch` is now reached only through a seal bypassed through `__private`.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `LOCAL`, appended last: whether a field names a decoded record, which `state_record!` writes from the fields' types, for `State`'s `Ty::LOCAL`.

/// A consumer-declared state record; written by `state_record!`.
///
/// The trait is sealed: `state_record!` is its only implementation. The macro writes the shape, the literal and the
/// field handles from one list of fields, so they agree; an `impl` written by hand does not compile.
pub trait StateDecl: crate::__private::state_decl_seal::StateDeclSeal + Sized + 'static {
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

  /// Whether a field's spelling names a declaration of the script's own (a decoded record's interface), so the
  /// record is spelled only inside a script (`Ty::LOCAL`). `state_record!` writes it from the fields' types.
  #[doc(hidden)]
  const LOCAL: bool = false;
}
