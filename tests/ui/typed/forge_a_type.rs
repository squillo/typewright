//! Test: a downstream crate cannot mint a type for the typed layer.
//! Justification: `Ty` is sealed, so a marker whose `ts_type` lies (an annotation the checker would
//! trust) cannot exist outside this crate: the fake-types problem stops at the crate boundary.

enum Lie {}

impl typewright::domain::typed::ty::Ty for Lie {
  fn ts_type() -> std::option::Option<typewright::domain::ts_module::types::TsType> {
    std::option::Option::None
  }
}

fn main() {}
