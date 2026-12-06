//! Test: narrowing an element lookup to the generated `Text` does not compile.
//! Justification: `Text` extends `CharacterData`, `Node` and `EventTarget`, never `Element`, so `instanceof Text`
//! on an `Element | null` can never succeed; the generated `Extends` closure holds only what the file states.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let selector = b.string("p");
      let lookup = document.query_selector(&selector)?;
      let maybe = b.constant("maybe", &lookup)?;
      let _ = b.guard_instance_of::<_, typewright::rust::dom::core::text::Text>(&maybe);
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): NEW.
