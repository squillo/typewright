//! `ModuleContract` is sealed: an `impl` written by hand, which lists no export as one `export` may read, does not
//! compile.
//!
//! Revision History
//! - 2026-12-14T15:08:27Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW.

struct Page;

impl typewright::rust::module_contract::ModuleContract for Page {
  fn exports() -> std::vec::Vec<typewright::rust::export_spec::ExportSpec> {
    std::vec::Vec::new()
  }
}

fn main() {}
