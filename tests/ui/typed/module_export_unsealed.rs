//! `ModuleExport` is sealed: an `impl` written by hand, which `module_export!` would have checked, does not compile.
//!
//! Revision History
//! - 2026-12-14T15:08:27Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW.

struct Ready;

impl typewright::rust::module_export::ModuleExport for Ready {
  type Contract = typewright::examples::media_hook::MediaHook;
  type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
  const NAME: &'static str = "ready";
}

fn main() {}
