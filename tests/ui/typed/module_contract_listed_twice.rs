//! A contract lists each export once: `module_contract!` with one export written twice does not compile.
//!
//! Revision History
//! - 2026-12-14T15:08:27Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW.

struct Page;

typewright::module_contract! {
  impl ModuleContract for Page {
    exports = [Ready, Ready];
  }
}

struct Ready;

typewright::module_export! {
  impl ModuleExport for Ready {
    type Contract = Page;
    type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
    const NAME = "ready";
  }
}

fn main() {}
