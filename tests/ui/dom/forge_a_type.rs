//! Test: a downstream crate cannot mint a type for the typed layer.
//! Justification: `Ty` is sealed, so a marker whose `ts_type` lies (an annotation the checker would
//! trust) cannot exist outside this crate: the fake-types problem stops at the crate boundary.

enum Lie {}

impl typewright::rust::ty::Ty for Lie {
  fn ts_type() -> std::option::Option<typewright::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

fn main() {}

// Revision History
// - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
// - 2026-11-23T15:48:22Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's rulings "Re-pin it" and "Move it to ui/dom"): moved from `tests/ui/typed/` to `tests/ui/dom/`, since with `dom-media` on the generated variants named `Ended` make rustc print the hand `Ended` by its full path, so the sample of `Seal` implementors in its pin differs by leg; the program is unchanged.
