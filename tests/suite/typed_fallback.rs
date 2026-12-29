//! A value that may be missing, given a fallback with `??`: `unwrap_or` and `or` on a nullable attribute and on an
//! array element (lane M, on the owner's rulings "Both kinds (Recommended)" and "unwrap_or + or (Recommended)").
//!
//! The program is the shape of the four downstream sites that read a value that may be missing: an attribute read with
//! an empty fallback, a second attribute tried when the first is missing and a fixed word after both, and an element
//! read at an index that may be past the end, then another, then a value already held.
//!
//! ```text
//! (function () {
//!   const node = document.querySelector('[data-charge]');
//!   if (node === null) {
//!     return;
//!   }
//!   const held = node.getAttribute('data-charge') ?? '';
//!   const lang = node.getAttribute('data-lang') ?? node.getAttribute('lang') ?? 'en';
//!   const words = ['a', 'b'];
//!   const picked = words[2] ?? words[0] ?? held;
//!   node.ariaLabel = held + lang + picked;
//! })();
//! ```
//!
//! The program is byte-pinned in both projections and in its audit projection, and written to the corpus with its
//! typed-layer label. The module is built only with `dom-core` (`tests/suite/main.rs` gates it), because the ARIA member
//! is generated.
//!
//! Revision History
//! - 2026-12-29T07:10:16Z @AI(typewright-v1 0.2.0 lane M nullish coalescing, on the owner's rulings "Both kinds (Recommended)" and "unwrap_or + or (Recommended)"): NEW.

/// The program's TypeScript and JavaScript: it has no annotation, so the two are the same bytes.
const PRINTED: &str = "(function () {\n  const node = document.querySelector('[data-charge]');\n  if (node === null) {\n    return;\n  }\n  const held = node.getAttribute('data-charge') ?? '';\n  const lang = node.getAttribute('data-lang') ?? node.getAttribute('lang') ?? 'en';\n  const words = ['a', 'b'];\n  const picked = words[2] ?? words[0] ?? held;\n  node.ariaLabel = held + lang + picked;\n})();\n";

/// The audit projection: every binding annotated with the type the typed layer gave it.
const AUDITED: &str = "(function () {\n  const node: Element | null = document.querySelector('[data-charge]');\n  if (node === null) {\n    return;\n  }\n  const held: string = node.getAttribute('data-charge') ?? '';\n  const lang: string = node.getAttribute('data-lang') ?? node.getAttribute('lang') ?? 'en';\n  const words: string[] = ['a', 'b'];\n  const picked: string = words[2] ?? words[0] ?? held;\n  node.ariaLabel = held + lang + picked;\n})();\n";

/// The program: three fallbacks on two attributes and two array elements.
fn fallback() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let selector = b.string("[data-charge]");
      let found = document.query_selector(&selector)?;
      let node = b.constant("node", &found)?;
      let node = b.guard_not_null(&node)?;
      let charge = node.get_attribute(&b.string("data-charge"))?;
      let held = b.constant("held", &charge.unwrap_or(&b.string("")))?;
      let own = node.get_attribute(&b.string("data-lang"))?;
      let page = node.get_attribute(&b.string("lang"))?;
      let lang = b.constant("lang", &own.or(&page).unwrap_or(&b.string("en")))?;
      let list = b.array(&b.string("a"), &[&b.string("b")])?;
      let words = b.constant("words", &list)?;
      let past = words.index(&b.number(2.0));
      let first = words.index(&b.number(0.0));
      let picked = b.constant("picked", &past.or(&first).unwrap_or(&held))?;
      let label = held.concat(&lang).concat(&picked);
      typewright::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_label(&*node, b, &label)
    },
  )
}

#[test]
fn each_fallback_prints_value_first_and_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the program prints each `??` with the value on its left, a second fallback after the first without
  // parentheses, byte for byte in both projections; its audit projection types `held`, `lang` and `picked` as
  // `string`; and the pair the corpus holds, with its typed-layer label, is the pair compiled.
  // Justification: a fallback that is a plain value makes the result a plain value, which is what lets a missing
  // attribute or element be used without a guard statement; the oracle and the pinned TypeScript compiler check the
  // written pair independently.
  let module = fallback()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), PRINTED);
  std::assert_eq!(artifact.js(), PRINTED);
  std::assert_eq!(artifact.audit_ts(), AUDITED);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_fallback", module.module())?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(&javascript)?, artifact.js());
  std::assert_eq!(
    std::fs::read_to_string(typescript.with_extension("audit.ts"))?,
    artifact.audit_ts()
  );
  std::assert_eq!(
    std::fs::read_to_string(typescript.with_extension("layer"))?,
    "typed\n"
  );
  std::result::Result::Ok(())
}
