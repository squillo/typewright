//! A hook object of one contract takes that contract's entries only.
//!
//! Revision History
//! - 2026-12-05T14:59:41Z @AI(typewright-v1 18-hook-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): the contract is declared with `hook_contract!`, the only implementation of the now sealed `HookContract`, and the closure ends `Ok(())`, since `set` returns nothing; the refusal pinned is the same.

struct Other;

typewright::hook_contract! {
  impl HookContract for Other {
    const GLOBAL = "__OTHER_HOOK__";
  }
}

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    |b| {
      let ready = b.void_arrow(|_| Ok(()))?;
      b.export_hooks::<Other, _>(|h| {
        h.set::<typewright::examples::popup_hooks::OnReady>(&ready);
        Ok(())
      })
    },
  );
}
