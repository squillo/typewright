//! An entry that bypasses `hook_entry!` through `__private`, with a name that is a reserved word, fails the BUILD at
//! `HookWrites::set`'s assert: the backstop of the sealed macro.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW.

struct Sneaky;

impl typewright::__private::hook_entry_seal::HookEntrySeal for Sneaky {}

impl typewright::rust::hook_entry::HookEntry for Sneaky {
  type Contract = typewright::examples::popup_hooks::PopupHook;
  type Signature = typewright::rust::fn0::Fn0<typewright::rust::ts_void::TsVoid>;
  const NAME: &'static str = "class";
}

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    |b| {
      let ready = b.void_arrow(|_| Ok(()))?;
      b.export_hooks::<typewright::examples::popup_hooks::PopupHook, _>(|hooks| {
        hooks.set::<Sneaky>(&ready);
        Ok(())
      })
    },
  );
}
