//! `TsRecord<T>`: TypeScript's `Record<string, T>`, an object read by string keys, every value a `T`.
//!
//! A record is declared with `Block::record`, holding its entries, and is read by a run-time key with
//! `Block::record_get`, the owner's ruling "Own-property guard": `Object.prototype.hasOwnProperty.call(r, k) ? r[k] :
//! undefined`. A key the record does not hold as its OWN property reads `undefined`, so `toString`, `constructor`
//! and `__proto__` never reach what the prototype holds. The read's type is `T | undefined` (`OrUndefined<T>`);
//! using the value needs `Block::guard_defined` first. A record is read-only: the owner ruled that a write by a run-time
//! key goes through a keyed record, a checked slot or a typed map, never a plain record.
//!
//! A record is `NonNull`, as `TsArray` is (the owner's ruling "Make it NonNull (Recommended)"), so a record can hold
//! records: `record_get` on a `TsRecord<TsRecord<T>>` reads an `OrUndefined<TsRecord<T>>`, and the record it narrows
//! to is read by a key again. The web i18n store's messages, a record of each locale's record, are read so.
//!
//! Revision History
//! - 2026-11-19T00:03:26Z @AI(typewright-v1 TW-11, record read, on the owner's rulings "Own-property guard" and "Annotated const"): NEW.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-26T13:38:59Z @AI(typewright-v1 TW-7 arrays, on the owner's ruling "Make it NonNull"): docs only: `TsArray` is `NonNull` now, so the reason a record is not is stated on its own.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `spelling`, `Record<string, T>` of the value's spelling with the declarations it names, and `LOCAL`, the value's, appended last; the spelling test's unspelled probe, `EventTarget`, is spelled now, so its assertion pins the record of `EventTarget` in place of `None`.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `ts_type` removed: it is made from `spelling`, as every marker's is.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: it is one when its part is, with its part's reach, as the audit walks its part.
//! - 2026-12-30T19:32:29Z @AI(typewright-v1 0.2.0 Phase D step (b), TsRecord NonNull for the web i18n store, on the owner's ruling "Make it NonNull (Recommended)"): `TsRecord<T>` is `NonNull`, appended last; the doc says a record holds records.

/// `Record<string, T>`.
#[derive(Debug)]
pub struct TsRecord<T>(std::marker::PhantomData<fn() -> T>);

impl<T: crate::rust::ty::Ty> crate::rust::seal::Seal for TsRecord<T> {}

impl<T: crate::rust::ty::Ty> crate::rust::ty::Ty for TsRecord<T> {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(
      <T as crate::rust::ty::Ty>::spelling()?.map(crate::domain::ts_module::types::TsType::record),
    )
  }

  const LOCAL: bool = <T as crate::rust::ty::Ty>::LOCAL;
}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::ambient::Ambient> crate::rust::ambient::Ambient for TsRecord<T> {
  type Reach = <T as crate::rust::ambient::Ambient>::Reach;
}

impl<T: crate::rust::ty::Ty> crate::rust::non_null::NonNull for TsRecord<T> {}

#[cfg(test)]
mod tests {
  #[test]
  fn a_record_spells_record_of_string_and_its_value_type() {
    // Test: `TsRecord<TsNumber>` spells `Record<string, number>`, and `TsRecord<EventTarget>`
    // `Record<string, EventTarget>`.
    // Justification: the one annotated `const` is derived from here; every marker is spelled (the owner's ruling
    // "Spell all (Recommended)"), so a record's annotation is its value's, never a guess.
    std::assert_eq!(
      <super::TsRecord<crate::rust::ts_number::TsNumber> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::record(
        crate::domain::ts_module::types::TsType::Number
      ))
    );
    std::assert_eq!(
      <super::TsRecord<crate::rust::event_target::EventTarget> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(crate::domain::ts_module::types::TsType::record(
        crate::domain::ts_module::types::TsType::Dom(
          crate::domain::ts_module::dom_interface::DomInterface::Lib(
            crate::domain::ts_module::lib_class::LibClass::EventTarget,
          ),
        )
      ))
    );
  }
}
