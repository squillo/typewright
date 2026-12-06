//! Test: `set_text_content` is not offered on an `Element`.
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
      let words = b.string("alert(1)");
      element.set_text_content(b, &words)
    },
  );
}

// Justification: a value typed `Element` may be an HTML or SVG `<script>` or `<style>` at run time, so a marker a
// class extends has no content model (`element_models`), and the hand `Element` has no `ContentModel` impl. The
// element is a lookup guarded non-null, so the writer's bound is the only one that fails.

// Revision History
// - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed text door (Recommended)"): NEW.
// - 2026-12-01T20:29:32Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed content model (Recommended)"): the door is bound on the element's content model, so the justification names it and the pin is the `ContentModel` bound; the program is unchanged.
