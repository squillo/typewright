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
// - 2026-11-19T14:55:20Z @AI(PRD-875-EXT, the typed layer's move, on Scott's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
