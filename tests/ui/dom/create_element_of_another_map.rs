//! Test: `createElement` does not take `CircleTag`, a tag of the SVG map alone.
//! Justification: `document.createElement` is keyed by `HTMLElementTagNameMap`, which has no `"circle"` (TypeScript
//! types it only through `createElementNS` with the SVG namespace); the generated member asks
//! `TagIn<HtmlElementTagNameMap>`, which only the HTML map's tags implement.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let made = typewright::rust::dom::core::document::DocumentMembers::create_element(
        &*document,
        typewright::rust::dom::tags::CircleTag,
      )?;
      b.constant("made", &made)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) TagKey, on the owner's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): NEW.
