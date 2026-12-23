//! Test: `null` is not an argument where a non-null `string` is wanted.
//! Justification: `Element.id` is `string`, and TypeScript refuses `el.id = null` under `strictNullChecks`;
//! `Block::null` is a bare `null` (`TsNull`), which passes only where a `T | null` is wanted (`ariaPressed`), so the
//! generated `set_id` has no impl for it.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let root =
        typewright::rust::dom::core::document::DocumentMembers::document_element(&*document)?;
      let null = b.null();
      typewright::rust::dom::core::element::ElementMembers::set_id(&root, b, &null)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-12-01T01:58:11Z @AI(typewright-v1 G4 ARIA state, on the owner's ruling "Generated ARIA properties (Recommended)"): NEW.
// - 2026-12-22T04:07:29Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): `b.null()` takes no type argument: it is a bare `null` (`TsNull`), still refused where a `string` is wanted; re-pinned, as the refused type is `TsNull` now.
