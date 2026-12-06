//! Test: an `Element | null` is not an argument where a `Node` is wanted.
//! Justification: `compareDocumentPosition(other: Node)` throws on `null`, and TypeScript refuses the call; the
//! generated member's `Assignable<Node>` bound has no impl for a nullable value.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let selector = b.string("p");
      let lookup = document.query_selector(&selector)?;
      let maybe = b.constant("maybe", &lookup)?;
      let div = b.guard_instance_of::<_, typewright::rust::dom::html::html_div_element::HtmlDivElement>(&maybe)?;
      typewright::rust::dom::core::node::NodeMembers::compare_document_position(&*div, &*maybe)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-22T01:03:12Z @AI(typewright-v1 TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism): NEW.
