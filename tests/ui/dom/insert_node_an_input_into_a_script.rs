//! Test: `insert_node_before` does not put a built input into a script element.
//!
//! Revision History
//! - 2026-12-05T04:10:10Z @AI(typewright-v1 15-r3-elements, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for element insertion): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let lookup = b.document().get_element_by_id(&b.string("code"))?;
      let found = b.constant("found", &lookup)?;
      let code = b.guard_instance_of::<_, typewright::rust::dom::html::html_script_element::HtmlScriptElement>(&found)?;
      let first = typewright::rust::dom::core::node::NodeMembers::first_child(&*code)?;
      let input = b.build_element("input", typewright::rust::dom::tags::InputTag)?;
      b.insert_node_before(&code, &input, &first)
    },
  );
}

// Justification: a script element is `RawText`, which admits nothing: its children are its source. The input is an
// `Insertable` built element, so the parent's `AdmitsChild` bound is the only one that fails.
