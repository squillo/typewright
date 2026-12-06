//! Test: a rest argument is a slice of its element type.
//! Justification: `DOMTokenList.add(...tokens: string[])` takes strings; a `number` among them is a call TypeScript
//! refuses, so the member must not accept it.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let root =
        typewright::rust::dom::core::document::DocumentMembers::document_element(&*document)?;
      let tokens = typewright::rust::dom::core::element::ElementMembers::class_list(&root)?;
      let added = typewright::rust::dom::core::dom_token_list::DomTokenListMembers::add(
        &tokens,
        &[&b.number(1.0)],
      )?;
      b.run(&added)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) optional and rest arguments, on the owner's ruling "Exact rest slice"): NEW.
