//! Test: a nullable of a nullable has no expression type.
//! Justification: `T | null | null` is not a type anyone means; `Nullable<P>` requires a non-null
//! `P`, so the second level is refused where the type is named.

fn needs_ex(
  _: &typewright::rust::ex::Ex<
    '_,
    typewright::rust::nullable::Nullable<
      typewright::rust::nullable::Nullable<
        typewright::rust::element::Element,
      >,
    >,
  >,
) {
}

fn main() {}

// Revision History
// - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
// - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): moved from `tests/ui/typed/` to `tests/ui/dom/`, which run with every area on: `AnyFunction` is crate-private now, so it left the eight types that implement `NonNull` the diagnostic lists, and the eighth is `Made<E>` with `dom-core` on and `Promise<T>` without, so the pin changes with the areas that are on. No program text changes.
