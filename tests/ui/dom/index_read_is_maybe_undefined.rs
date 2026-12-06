//! Test: an index read is not a value of the element's own type.
//! Justification: `DOMTokenList`'s `[index: number]: string` may be read past the end, which gives `undefined`; the
//! read is `OrUndefined<TsString>`, which `guard_defined` must narrow before it is a `string`.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let root =
        typewright::rust::dom::core::document::DocumentMembers::document_element(&*document)?;
      let tokens = typewright::rust::dom::core::element::ElementMembers::class_list(&root)?;
      let first: typewright::rust::ex::Ex<'_, typewright::rust::ts_string::TsString> =
        typewright::rust::dom::core::dom_token_list::DomTokenListMembers::index(
          &tokens,
          &b.number(0.0),
        );
      b.constant("first", &first)?;
      std::result::Result::Ok(())
    },
  );
}

// Revision History
// - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) index reads, on the owner's ruling "Plain Ex, like TsArray"): NEW.
