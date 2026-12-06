//! Test: A worker cannot read document.forms.
//! Justification: The document receiver requires the DOM capability.
//!
//! Revision History
//! - 2026-11-29T19:24:18Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::worker_iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let wide = typewright::rust::dom::core::document::DocumentMembers::forms(&*b.document())?;
      b.constant("wide", &wide)?;
      std::result::Result::Ok(())
    },
  );
}
