//! `Ty`: a typed marker, the Rust-side name of one TypeScript type.
//!
//! A marker is never constructed (every one is uninhabited); it only labels an `Ex<T>`, a `Var<T>` or
//! a `Place<T>`. The trait is sealed, so the set of types is exactly what this crate defines.
//! Every marker is spelled (the owner's ruling "Spell all (Recommended)"), and the type system sees it (the owner's
//! ruling "Make it total (Recommended)"): `spelling`, the one item every marker must give, is its annotation where
//! the script that writes it is known, so no door refuses a type for having no spelling. A type the model could not
//! spell would force a LAST-POSITION addition to `TsType`, never a silent omission: that is how functions
//! (`FunctionOf`), `typeof globalThis` and a class's `typeof C` came to be spelled. `ts_type` is the spelling's type
//! where it names nothing the script declares, and `None` for a type that names a declaration of its script's own (a
//! decoded record, `Data<R>`, or what holds one), whose `spelling` names the declarations, which the annotating door
//! registers. An annotation is always derived from here and never supplied by a caller, so it cannot lie. `widens` says whether a fresh object or
//! array literal of the type would be inferred as a wider type in an unannotated `const`, and `widening` is the
//! annotation `Block::constant` then gives it (the owner's ruling "Annotate the const").
//!
//! Revision History
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-23T17:50:47Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's ruling "Annotate the const"): `widens`, appended LAST with a default of `false`.
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) Promise spelling and `then`, on the owner's ruling "Spell it"): the doc's example of a type with no spelling is a `Promise` of one, not every `Promise` (doc only).
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `local_spelling`, appended last behind `serde-trace`: a type's spelling where it may name a script-local declaration, with the declarations it names (a decoded record's interface, held by a nullable or a state record's field); its default is `ts_type`'s.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): every marker is spelled, so `Unannotatable` is gone and the doc says so; `local_data` and `local_spelling` removed; `spelling` (every build: the annotation with the script-local declarations it names, `ts_type`'s by default), `widening` (the annotation of a fresh literal that widens, `ts_type`'s when `widens`) and `LOCAL` (whether the spelling names a script-local declaration, for `module_export!`'s check), appended last.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` is the one required item, so every marker gives its spelling and none can answer `None`; `ts_type` is provided, the spelling's type where it names nothing the script declares; `widening` is the spelling of a type that widens, or `None`; the doc says so.

/// One TypeScript type, named in Rust.
pub trait Ty: crate::rust::seal::Seal + 'static {
  /// The model's spelling of this type, where it names nothing the script declares: `spelling`'s type. `None` only
  /// for a type whose spelling names a declaration of its script's own (a decoded record, `Data<R>`, or what holds
  /// one), which an inferred binding leaves unwritten, or whose spelling is refused.
  fn ts_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    Self::spelling()
      .ok()
      .and_then(crate::rust::spelling::Spelling::into_plain)
  }

  /// Whether TypeScript infers a wider type than this one for a fresh object or array literal of it held in an
  /// unannotated `const`: true for a literal type (`'open'` in `{ mode: 'open' }` is inferred as `string`) and for
  /// what holds one.
  fn widens() -> bool {
    false
  }

  /// This type's spelling: its annotation, with every declaration of the script's own it names (a decoded record's
  /// interface, held by an array, a nullable or a state record's field), which the annotating door registers. Every
  /// marker gives one (the owner's ruling "Make it total (Recommended)"): a type that names nothing the script
  /// declares is `Spelling::plain` of its type, and a composite joins its parts'.
  ///
  /// # Errors
  ///
  /// Never for want of a spelling. Only a decoded record's trace refuses (`Data`), the backstop of a module contract
  /// or a state record whose seal was bypassed through `__private`, and the model's check of a DOM collection's
  /// element.
  #[doc(hidden)]
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError>;

  /// The annotation of a fresh object or array literal of this type held in a `const`, where TypeScript would infer a
  /// wider type (`widens`): this type's spelling. `None` when TypeScript infers it exactly.
  ///
  /// # Errors
  ///
  /// Whatever `spelling` refuses.
  #[doc(hidden)]
  fn widening() -> std::result::Result<
    std::option::Option<crate::rust::spelling::Spelling>,
    crate::error::build_error::BuildError,
  > {
    Self::widens().then(Self::spelling).transpose()
  }

  /// Whether this type's spelling names a declaration of its script's own (a decoded record's interface): such a
  /// type is spelled only inside a script, so `module_export!` refuses it as an export's signature at `cargo check`.
  #[doc(hidden)]
  const LOCAL: bool = false;
}
