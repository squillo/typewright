//! A hook entry takes a function of its own marker, never data.
//!
//! Revision History
//! - 2026-12-05T14:59:41Z @AI(typewright-v1 18-hook-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): the closure ends `Ok(())`, since `set` returns nothing; the refusal pinned is the same.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    |b| {
      let data = b.string("granted");
      b.export_hooks::<typewright::examples::popup_hooks::PopupHook, _>(|h| {
        h.set::<typewright::examples::popup_hooks::OnGrantGranted>(&data);
        Ok(())
      })
    },
  );
}
