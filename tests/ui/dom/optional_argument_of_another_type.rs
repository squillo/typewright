//! Test: an optional argument is a value of its parameter's type, or `None`.
//! Justification: `Node.cloneNode(subtree?: boolean)` takes a `boolean` or nothing; a `number` there is a call
//! TypeScript refuses, so the member must not accept it, though it accepts `None` and any `boolean`.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let copy =
        typewright::rust::dom::core::node::NodeMembers::clone_node(&*document, &b.number(1.0))?;
      b.constant("copy", &copy)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) optional and rest arguments, on the owner's ruling "Given or None"): NEW.
