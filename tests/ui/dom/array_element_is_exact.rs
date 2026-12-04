//! Test: an array of a subtype does not pass where an array of its ancestor is wanted.
//! Justification: `ariaControlsElements` takes `ReadonlyArray<Element> | null`. TypeScript accepts an
//! `HTMLElement[]` there, but the typed layer relates arrays of exactly one element type (Scott's ruling "Exact element
//! only"), so an array of `HtmlElement` is refused; the script writes an array of `Element`. This is a usability cost,
//! not a safety one, and this case pins it.
//! - 2026-12-03T20:33:56Z @AI(PRD-875-EXT G8, on Scott's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let root =
        typewright::rust::dom::core::document::DocumentMembers::document_element(&*document)?;
      let roots = b.array(&root, &[])?;
      typewright::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_controls_elements(
        &root, b, &roots,
      )?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-26T15:49:45Z @AI(PRD-875-EXT TW-7 arrays, on Scott's ruling "Exact element only"): NEW.
