//! Test: `String(x)` of an element does not compile.
//! Justification: an element's text is `'[object HTMLButtonElement]'`, or whatever its own `toString` gives, never
//! data; `Block::string_of` takes a number or a boolean only (`PlainText`), so an object has no call (tour gap G8).

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let selector = b.string("button");
      let found = document.query_selector(&selector)?;
      let more = b.constant("more", &found)?;
      let more = b.guard_not_null(&more)?;
      let _ = b.string_of(&*more)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-12-01T18:15:06Z @AI(typewright-v1 tour gap G8, on the owner's ruling "Build all three (Recommended)"): NEW.
