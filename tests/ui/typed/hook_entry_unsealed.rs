//! `HookEntry` is sealed: an `impl` written by hand, which `hook_entry!` would have checked, does not compile.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW.

struct OnReady;

impl typewright::rust::hook_entry::HookEntry for OnReady {
  type Contract = typewright::examples::popup_hooks::PopupHook;
  type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
  const NAME: &'static str = "onReady";
}

fn main() {}
