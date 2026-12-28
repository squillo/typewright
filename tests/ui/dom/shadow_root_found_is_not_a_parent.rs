//! Test: a `ShadowRoot` from `attach_shadow` is not a parent of the node doors: a script may have made it open, or
//! filled it. Only the `ClosedShadowRoot` of `shadow_host` is one.
//!
//! Revision History
//! - 2026-12-27T23:26:30Z @AI(typewright-v1 0.2.0 overlay shadow host, on the owner's rulings "Update typewright" and "Shadow host door (Recommended)"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let card = b.build_element("card", typewright::rust::dom::tags::DivTag)?;
      let mode = b.literal(typewright::rust::dom::core::shadow_root_mode::ShadowRootMode::Open);
      let init = typewright::rust::dom::core::shadow_root_init::ShadowRootInit::new(&mode).build()?;
      let root = typewright::rust::dom::core::element::ElementMembers::attach_shadow(&card.element(), &init)?;
      let menu = b.build_element("menu", typewright::rust::dom::tags::DivTag)?;
      b.insert_node_at_end(&root, &menu)
    },
  );
}
