//! Test: narrowing to a generated marker with no global class does not compile.
//! Justification: `ParentNode` is a type with no constructor object, so `instanceof ParentNode` throws a
//! ReferenceError; a class-less marker has no class read, so the guard has nothing to print (the owner's ruling
//! "Two tables").

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let selector = b.string("p");
      let lookup = document.query_selector(&selector)?;
      let maybe = b.constant("maybe", &lookup)?;
      let _ = b.guard_instance_of::<_, typewright::rust::dom::core::parent_node::ParentNode>(&maybe);
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): NEW.
