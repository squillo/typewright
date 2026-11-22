//! Test: the generated `ElementMembers` has no `set_inner_html` and no `set_text_content`.
//! Justification: `innerHTML` is an HTML sink and `textContent` a script-text sink (plan §9 rulings 4 and 7); both
//! are listed in `dom-gen/exclusions.toml`, so their reads are generated and their writes are not.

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
// - 2026-11-21T22:51:49Z @AI(PRD-875-EXT TW-7 (c)-2, on Scott's rulings "Traits + prelude" and "Exclude them too"): NEW.
