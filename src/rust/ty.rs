//! `Ty`: a typed marker, the Rust-side name of one TypeScript type.
//!
//! A marker is never constructed (every one is uninhabited); it only labels an `Ex<T>`, a `Var<T>` or
//! a `Place<T>`. The trait is sealed, so the set of types is exactly what this crate defines.
//! `ts_type` is the model's spelling of the type, or `None` when the model has no spelling yet (an
//! `EventTarget`, a `Promise` of one, a function type): an attempt to ANNOTATE such a type is a build-time
//! `Unannotatable` refusal, which forces a LAST-POSITION addition to `TsType` instead of a silent
//! omission. An annotation is always derived from here and never supplied by a caller, so it cannot
//! lie. `widens` says whether a fresh object or array literal of the type would be inferred as a wider type in an
//! unannotated `const`, which `Block::constant` then annotates (the owner's ruling "Annotate the const").
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-23T17:50:47Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's ruling "Annotate the const"): `widens`, appended LAST with a default of `false`.
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) Promise spelling and `then`, on the owner's ruling "Spell it"): the doc's example of a type with no spelling is a `Promise` of one, not every `Promise` (doc only).
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `local_spelling`, appended last behind `serde-trace`: a type's spelling where it may name a script-local declaration, with the declarations it names (a decoded record's interface, held by a nullable or a state record's field); its default is `ts_type`'s.

/// One TypeScript type, named in Rust.
pub trait Ty: crate::rust::seal::Seal + 'static {
  /// The model's spelling of this type, or `None` when the model cannot spell it yet.
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType>;

  /// Whether TypeScript infers a wider type than this one for a fresh object or array literal of it held in an
  /// unannotated `const`: true for a literal type (`'open'` in `{ mode: 'open' }` is inferred as `string`) and for
  /// what holds one.
  fn widens() -> bool {
    false
  }
  /// Declarations that must be registered before a named data marker can annotate a parameter.
  #[cfg(feature = "serde-trace")]
  #[doc(hidden)]
  fn local_data() -> Result<
    Option<crate::rust::serde_trace::local_data::LocalData>,
    crate::error::build_error::BuildError,
  > {
    Ok(None)
  }

  /// This type's spelling where it may name a script-local declaration (a decoded record's interface, as a field of a
  /// state record or under `| null`), with every declaration that spelling names, which the annotating door registers.
  /// `None` when the type has no spelling.
  #[cfg(feature = "serde-trace")]
  #[doc(hidden)]
  fn local_spelling() -> Result<
    Option<(
      crate::domain::ts_module::types::TsType,
      Vec<crate::rust::serde_trace::local_data::LocalData>,
    )>,
    crate::error::build_error::BuildError,
  > {
    Ok(Self::ts_type().map(|ty| (ty, Vec::new())))
  }
}
