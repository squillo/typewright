//! Test: where a literal type is wanted, a string is refused.
//! Justification: `ShadowRootInit.mode` is `ShadowRootMode`, `"open" | "closed"`; a `string` may hold any text, so
//! TypeScript refuses it there, and a script names the value by its variant instead.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let init =
        typewright::rust::dom::core::shadow_root_init::ShadowRootInit::new(&b.string("open"))
          .build()?;
      b.constant("init", &init)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-23T14:44:00Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's rulings "Enum is the marker" and "N prefix, Empty"): NEW.
