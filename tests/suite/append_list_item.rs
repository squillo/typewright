//! Append a newly constructed list item to a checked unordered list.
//!
//! Revision History
//! - 2026-12-03T21:11:21Z @AI(PRD-875-EXT G10, on Scott's ruling "Right after the model (Recommended)"): Construct a list item containing text before insertion.
//! - 2026-12-03T23:16:00Z @AI(PRD-875-EXT 06, on Scott's ruling "Approve, retire old later (Recommended)"): Take the checked list as a Block helper argument.

#[test]
fn a_list_receives_only_the_new_item_after_its_text_is_written()
-> Result<(), Box<dyn std::error::Error>> {
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let found = b.document().get_element_by_id(&b.string("items"))?;
      let list = b.constant("list", &found)?;
      let list = b
        .guard_instance_of::<_, typewright::rust::dom::html::htmlu_list_element::HtmluListElement>(
          &list,
        )?;
      b.append_list_item(&list, "item", &b.string("<b>literal</b>"))
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(&module);
  assert!(artifact.ts().contains(
    "const item = document.createElement('li');
  item.textContent = '<b>literal</b>';
  list.appendChild(item);"
  ));
  crate::corpus_typed::emit_typed("typed_append_list_item", &module)?;
  Ok(())
}
