//! `StateDeclSeal`: the seal of `rust::state_decl::StateDecl`.
//!
//! Revision History
//! - 2026-12-14T14:00:32Z @AI(typewright-v1 0.2.0 Phase C F, on the owner's ruling "Seal, keep backstop (Recommended)"): NEW.

/// Implemented by `state_record!` only, so that every `StateDecl` gives the literal and the field handles of its own
/// shape.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a state record declared with `typewright::state_record!`",
  label = "`StateDecl` is sealed",
  note = "`typewright::state_record!` is the only implementation of `StateDecl`: it writes the shape, the literal and the field handles from one list of fields"
)]
pub trait StateDeclSeal {}
