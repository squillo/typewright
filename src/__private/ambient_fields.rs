//! `AmbientFields`: the carrier of a state record's reach, which `rust::state::State` reads as its own.
//!
//! Revision History
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "Carry via macros (Recommended)"): NEW.

/// Implemented by `state_record!` only, for a record whose every field type is `Ambient`, with their reach joined.
///
/// The macro writes it as `impl<R> AmbientFields for Record where for<'a> (A, (B, ())): AmbientList<Reach = R>`: the
/// higher-ranked bound is checked where the record is used, not where it is declared, so a record holding a decoded
/// record still compiles and only lacks the impl, and no field type is named in the record's public interface. Only a
/// seal of `StateDecl` written by hand, through `__private`, can write it apart from the fields; `ForeignGlobal`'s
/// run-time checks (`BuildError::ForeignAnnotation`, `BuildError::Data`) are the backstop of that bypass.
pub trait AmbientFields: crate::rust::state_decl::StateDecl {
  /// The reach of the record's field types joined.
  type Reach: crate::rust::reach::Reach;
}
