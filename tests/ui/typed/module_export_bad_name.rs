//! `module_export!` refuses, at `cargo check`, a name that is an HTML sink, and one that is no identifier name.
//!
//! Revision History
//! - 2026-12-14T15:08:27Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW. Replaces the run-time refusals of such a name (`Unannotatable` from `narrow`, `Ident` from `export`), which stay as the backstop of an export whose seal was written by hand.

struct Write;

typewright::module_export! {
  impl ModuleExport for Write {
    type Contract = typewright::examples::media_hook::MediaHook;
    type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
    const NAME = "innerHTML";
  }
}

struct OnReady;

typewright::module_export! {
  impl ModuleExport for OnReady {
    type Contract = typewright::examples::media_hook::MediaHook;
    type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
    const NAME = "on-ready";
  }
}

fn main() {}
