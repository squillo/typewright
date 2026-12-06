//! Test: `content_range` is not offered over the contents of an `Element`.
//!
//! Revision History
//! - 2026-12-03T21:54:32Z @AI(typewright-v1 G3, on the owner's ruling "Typed content model (Recommended)"): Restore this compiler refusal.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let selector = b.string("p");
      let lookup = document.query_selector(&selector)?;
      let found = b.constant("found", &lookup)?;
      let element = b.guard_not_null(&found)?;
      let _range = b.content_range("range", &element)?;
      std::result::Result::Ok(())
    },
  );
}

// Justification: a value typed `Element` may be an HTML or SVG `<script>` at run time, so a marker a class extends has
// no content model (`element_models`), and a range over its contents would put text into a script. The element is a
// lookup guarded non-null, so the range's bound is the only one that fails.

// Revision History
// - 2026-12-01T20:29:32Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Type Range now"): NEW.
