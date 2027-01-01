//! Test: a `chain` whose link gives a `P | null` (an element's `getAttribute`) is refused (`error[E0277]`, "cannot end
//! a `?.` chain").
//! Justification: the chain would be `string | null | undefined`, which has no marker; the attribute is read on a
//! narrowed element (`guard_not_null`) and narrowed or given a fallback itself. The chain's value is dropped unread:
//! read through `?` or a `const`, rustc would also type it through the one impl that could match,
//! `OrUndefined<Nullable<TsString>>`, which is no type, after the refusal, and list `NonNull`'s implementors, which
//! change with the areas that are on; dropped, the refusal is the case's one error, the same with every area on or off.
//!
//! Revision History
//! - 2026-12-31T15:46:08Z @AI(typewright-v1 0.2.0 Phase D step (b), the typed optional chain, on the owner's ruling "Add it as x.chain(b, |v| ..) (Recommended)"): NEW.

fn main() {
  let _ = typewright::rust::script::Script::iife(
    typewright::rust::script_kind::ScriptKind::Classic,
    typewright::rust::print_style::PrintStyle::SingleQuote,
    |b| {
      let found = b.document().query_selector(&b.string("p"))?;
      let node = b.constant("node", &found)?;
      let title = b.string("title");
      let _ = node.chain(b, |v| v.get_attribute(&title));
      std::result::Result::Ok(())
    },
  );
}
