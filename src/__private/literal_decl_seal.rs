//! `LiteralDeclSeal`: the seal of `rust::literal_decl::LiteralDecl`.
//!
//! Revision History
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): NEW.

/// Implemented by `literal_enum!` only, so that every `LiteralDecl` is a non-empty set of distinct texts, each its
/// variant's.
#[diagnostic::on_unimplemented(
  message = "`{Self}` is not a literal set declared with `typewright::literal_enum!`",
  label = "`LiteralDecl` is sealed",
  note = "`typewright::literal_enum!` is the only implementation of `LiteralDecl`: it writes the enum, its texts and their order from one list of variants"
)]
pub trait LiteralDeclSeal {}
