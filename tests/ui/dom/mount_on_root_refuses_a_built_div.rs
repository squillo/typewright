//! Test: a `div` the script built is not a shadow host, so `mount_on_root` does not take it: only the host
//! `shadow_host` made, whose content lives in its closed root, goes under `document.documentElement`.
//!
//! Revision History
//! - 2026-12-27T23:26:30Z @AI(typewright-v1 0.2.0 overlay shadow host, on the owner's rulings "Update typewright" and "Shadow host door (Recommended)"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let card = b.build_element("card", typewright::rust::dom::tags::DivTag)?;
      b.mount_on_root(&card)
    },
  );
}
