//! Test: a downstream crate cannot mint a type for the typed layer.
//! Justification: `Ty` is sealed, so a marker whose `ts_type` lies (an annotation the checker would
//! trust) cannot exist outside this crate: the fake-types problem stops at the crate boundary.

enum Lie {}

impl squillo_tsgen::domain::typed::ty::Ty for Lie {
  fn ts_type() -> std::option::Option<squillo_tsgen::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

fn main() {}
