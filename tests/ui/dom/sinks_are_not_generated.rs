//! Test: the generated `ElementMembers` has no `set_inner_html` and no `set_text_content`.
//! Justification: `innerHTML` is an HTML sink and `textContent` a script-text sink (plan §9 rulings 4 and 7); both
//! are in `dom-gen/exclusions.toml`: `textContent`'s read is generated, and `innerHTML` has no member at all (SEC-9).

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let selector = b.string("div");
      let lookup = document.query_selector(&selector)?;
      let maybe = b.constant("maybe", &lookup)?;
      let div = b.guard_instance_of::<_, typewright::rust::dom::html::html_div_element::HtmlDivElement>(&maybe)?;
      let text = b.string("<b>x</b>");
      typewright::rust::dom::core::element::ElementMembers::set_inner_html(&*div, b, &text)?;
      typewright::rust::dom::core::element::ElementMembers::set_text_content(&*div, b, &text)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-21T22:51:49Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude" and "Exclude them too"): NEW.
// - 2026-11-27T23:17:56Z @AI(typewright-v1 security landing SEC-9, on the owner's ruling "Exclude in dom-gen"): docs only: `innerHTML` has no member at all now, read or write; the code and its line numbers are unchanged.
