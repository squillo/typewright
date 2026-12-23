//! Test: finding a nullable element is refused.
//! Justification: The found element must narrow to a plain value after the undefined guard.
//!
//! Revision History
//! - 2026-11-28T20:40:47Z @AI(typewright-v1 iteration landing I3, on the owner's ruling "Full combinator set"): NEW.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): moved from `tests/ui/typed/` to `tests/ui/dom/`, which run with every area on: `AnyFunction` is crate-private now, so it left the eight types that implement `NonNull` the diagnostic lists, and the eighth is `Made<E>` with `dom-core` on and `Promise<T>` without, so the pin changes with the areas that are on. No program text changes.

type Item = typewright::rust::nullable::Nullable<typewright::rust::ts_number::TsNumber>;

fn build<'s>(
  xs: &typewright::rust::ex::Ex<'s, typewright::rust::ts_array::TsArray<Item>>,
  predicate: &typewright::rust::ex::Ex<'s, typewright::rust::fn1::Fn1<Item, typewright::rust::ts_boolean::TsBoolean>>,
) {
  let _ = xs.find(predicate);
}

fn main() {}
