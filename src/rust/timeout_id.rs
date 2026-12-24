//! `TimeoutId`: the id `setTimeout` gives back, a sealed handle that only `clearTimeout` takes (tour gap G5).
//!
//! lib.dom.d.ts and lib.webworker.d.ts both type the id as `number`, and so does this marker's spelling: an annotation
//! derived from it reads as lib's, `const pending: number = setTimeout(...)` in the audit projection and
//! `let timer: number = 0;` for a timer cell. In Rust it is not a number (the owner's ruling "Arrow-only, sealed id
//! (Recommended)"). It is not `NonNull` and extends nothing, not even itself, so it is `Assignable` to no parameter: a
//! generated member that wants a `number` never takes an id, and `Block::clear_timeout`, which takes only an id,
//! never takes a number. No arithmetic is offered on it. `Block::set_timeout` is the only builder that gives one.
//!
//! What it admits, and why: a `const` holds one (`constant` takes any marker), so a script can keep the id it will
//! clear. It compares with another id (`strict_eq` and `strict_ne`, which every `Ex` offers between two values of one
//! type), and the comparison reads no number out of it. The builders of records, maps, arrays and keyed records take
//! any marker, so they hold ids too, and whatever reads one back gives a `TimeoutId`, never a `number`. It is not
//! `NonNull`, so there is no `TimeoutId | null` or `TimeoutId | undefined` (the guarded reads that would give one,
//! `record_get`, `TsMap::get` and `TsArray::index`, are not offered), no value arrow returns one, and no promise
//! settles to one.
//!
//! Revision History
//! - 2026-12-01T19:04:23Z @AI(typewright-v1 tour gap G5, on the owner's ruling "Arrow-only, sealed id (Recommended)"): NEW.
//! - 2026-12-03T20:29:30Z @AI(typewright-v1 G5/G6, on the owner's ruling "Sealed timer cell (Recommended)"): Integrate the typed timer door and cell on the current scoped builder.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-12T18:24:57Z @AI(typewright-v1 0.2.0 Phase B, on the owner's ruling "Contracts only (Recommended)"): the sentence on passing an id through the untyped escape removed with the escape; docs only.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `Everywhere`, since it names no DOM interface that lib.webworker.d.ts lacks, so a foreign global of it can be declared for every place.

/// The id of a timeout, spelled `number` as lib.dom.d.ts spells it.
#[derive(Debug)]
pub enum TimeoutId {}

impl crate::rust::seal::Seal for TimeoutId {}

impl crate::rust::ty::Ty for TimeoutId {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(crate::rust::spelling::Spelling::plain(
      crate::domain::ts_module::types::TsType::Number,
    ))
  }
}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for TimeoutId {
  type Reach = crate::rust::everywhere::Everywhere;
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_timeout_id_is_spelled_number() {
    // Test: the marker spells `number`.
    // Justification: lib.dom.d.ts types the id `setTimeout` returns and `clearTimeout` takes as `number`, so every
    // annotation derived from the marker (a timer cell's `let`, the audit projection of a `const` holding an id) must
    // spell `number`, or `tsc` would refuse the printed program.
    std::assert_eq!(
      <super::TimeoutId as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Number)
    );
  }
}
