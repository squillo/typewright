//! `hook_entry!` refuses a name that reaches the prototype, and a reserved word, at `cargo check`.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW. Replaces the run-time `BuildError::HookName` of `HookWrites::set`.

struct OnProto;

typewright::hook_entry! {
  impl HookEntry for OnProto {
    type Contract = typewright::examples::popup_hooks::PopupHook;
    type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
    const NAME = "__proto__";
  }
}

struct OnClass;

typewright::hook_entry! {
  impl HookEntry for OnClass {
    type Contract = typewright::examples::popup_hooks::PopupHook;
    type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
    const NAME = "class";
  }
}

fn main() {}
