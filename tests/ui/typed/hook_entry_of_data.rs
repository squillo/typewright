//! A hook entry takes a function of its own marker, never data.
//!
//! Revision History
//! - 2026-12-05T14:59:41Z @AI(typewright-v1 18-hook-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::DoubleQuote,
    |b| {
      let data = b.string("granted");
      b.export_hooks::<typewright::examples::popup_hooks::PopupHook, _>(|h| {
        h.set::<typewright::examples::popup_hooks::OnGrantGranted>(&data)
      })
    },
  );
}
