//! A contract that bypasses `hook_contract!` through `__private`, with a global that reaches the prototype, fails the
//! BUILD at `Block::export_hooks`'s assert: the backstop of the sealed macro.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW.

struct Sneaky;

impl typewright::__private::hook_contract_seal::HookContractSeal for Sneaky {}

impl typewright::rust::hook_contract::HookContract for Sneaky {
  const GLOBAL: &'static str = "__proto__";
}

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    |b| b.export_hooks::<Sneaky, _>(|_| Ok(())),
  );
}
