//! Find-first as a bounded recursion: `Block::guard_not_null_or` and `Block::give_if` in a value function (Phase D step
//! (b), on the owner's ruling "Value guards (Recommended)").
//!
//! Downstream finds the first child whose `data-nl-lang` matches, or `null`, with a `for` loop that returns from
//! inside it. The model has no loop: a function that calls itself, its bound tested before the call, is the loop (the
//! owner's ruling "Bounded recursion"). `item(at)` is `null` past the last child, so that test is the bound, and the
//! fallback it gives is the search's `null`:
//!
//! ```text
//! (function () {
//!   function find(parent: Element, lang: string, at: number): Element | null {
//!     const child = parent.children.item(at);
//!     if (child === null) {
//!       return null;
//!     }
//!     if (child.getAttribute('data-nl-lang') === lang) {
//!       return child;
//!     }
//!     return find(parent, lang, at + 1);
//!   }
//!   const spanFor = (parent: Element, lang: string | null): Element | null => {
//!     if (lang === null) {
//!       return null;
//!     }
//!     return find(parent, lang, 0);
//!   };
//!   const root = document.getElementById('copy');
//!   if (root === null) {
//!     return;
//!   }
//!   const span = spanFor(root, 'en');
//! })();
//! ```
//!
//! The program is byte-pinned in both projections and in its audit projection, and written to the corpus with its
//! typed-layer label.
//!
//! Revision History
//! - 2026-12-30T16:56:10Z @AI(typewright-v1 0.2.0 Phase D step (b), value guards, on the owner's ruling "Value guards (Recommended)"): NEW.

/// The program's TypeScript.
const TYPESCRIPT: &str = "(function () {\n  function find(parent: Element, lang: string, at: number): Element | null {\n    const child = parent.children.item(at);\n    if (child === null) {\n      return null;\n    }\n    if (child.getAttribute('data-nl-lang') === lang) {\n      return child;\n    }\n    return find(parent, lang, at + 1);\n  }\n  const spanFor = (parent: Element, lang: string | null): Element | null => {\n    if (lang === null) {\n      return null;\n    }\n    return find(parent, lang, 0);\n  };\n  const root = document.getElementById('copy');\n  if (root === null) {\n    return;\n  }\n  const span = spanFor(root, 'en');\n})();\n";

/// The program's JavaScript: the TypeScript without its annotations.
const JAVASCRIPT: &str = "(function () {\n  function find(parent, lang, at) {\n    const child = parent.children.item(at);\n    if (child === null) {\n      return null;\n    }\n    if (child.getAttribute('data-nl-lang') === lang) {\n      return child;\n    }\n    return find(parent, lang, at + 1);\n  }\n  const spanFor = (parent, lang) => {\n    if (lang === null) {\n      return null;\n    }\n    return find(parent, lang, 0);\n  };\n  const root = document.getElementById('copy');\n  if (root === null) {\n    return;\n  }\n  const span = spanFor(root, 'en');\n})();\n";

/// The audit projection: every binding annotated with the type the typed layer gave it.
const AUDITED: &str = "(function () {\n  function find(parent: Element, lang: string, at: number): Element | null {\n    const child: Element | null = parent.children.item(at);\n    if (child === null) {\n      return null;\n    }\n    if (child.getAttribute('data-nl-lang') === lang) {\n      return child;\n    }\n    return find(parent, lang, at + 1);\n  }\n  const spanFor: (a: Element, b: string | null) => Element | null = (parent: Element, lang: string | null): Element | null => {\n    if (lang === null) {\n      return null;\n    }\n    return find(parent, lang, 0);\n  };\n  const root: HTMLElement | null = document.getElementById('copy');\n  if (root === null) {\n    return;\n  }\n  const span: Element | null = spanFor(root, 'en');\n})();\n";

/// A search over a parent's children, a span picked by language through it, and one call of the pick.
fn find_first() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  type Element = typewright::rust::element::Element;
  type Text = typewright::rust::ts_string::TsString;
  type Number = typewright::rust::ts_number::TsNumber;
  type Found = typewright::rust::nullable::Nullable<Element>;
  type Search = typewright::rust::fn3::Fn3<Element, Text, Number, Found>;
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let find = b.forward::<Search, _>("find", |gap, find| {
        gap.arrow3::<Element, Text, Number, Found, _>(
          ["parent", "lang", "at"],
          |b, parent, lang, at| {
            let children =
              typewright::rust::dom::core::parent_node::ParentNodeMembers::children(&**parent)?;
            let child = b.constant(
              "child",
              &typewright::rust::dom::core::html_collection_base::HtmlCollectionBaseMembers::item(
                &children, &**at,
              )?,
            )?;
            let child = b.guard_not_null_or(&child, &b.null())?;
            let tag = typewright::rust::dom::core::element::ElementMembers::get_attribute(
              &*child,
              &b.string("data-nl-lang"),
            )?;
            b.give_if(&tag.strict_eq_value(lang), &child.or_null())?;
            std::result::Result::Ok(find.call3(parent, lang, &at.plus_number(&b.number(1.0))))
          },
        )
      })?;
      let span_for = b.arrow2::<Element, typewright::rust::nullable::Nullable<Text>, Found, _>(
        ["parent", "lang"],
        |b, parent, lang| {
          let lang = b.guard_not_null_or(lang, &b.null())?;
          std::result::Result::Ok(find.call3(parent, &lang, &b.number(0.0)))
        },
      )?;
      let span_for = b.constant("spanFor", &span_for)?;
      let document = b.document();
      let root = b.constant("root", &document.get_element_by_id(&b.string("copy"))?)?;
      let root = b.guard_not_null(&root)?;
      b.constant(
        "span",
        &span_for.call2(&root.widen::<Element>(), &b.string("en").or_null()),
      )?;
      std::result::Result::Ok(())
    },
  )
}

/// The program: a bounded search that gives its match early, a pick that guards its language, and a call.
#[test]
fn find_first_gives_its_match_early_and_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the search is a `function` that reads `item(at)`, gives `null` when it is `null`, gives the child when its
  // `data-nl-lang` is the language, and calls itself one step on; the pick gives `null` for a `null` language and the
  // search from `0` otherwise; both projections and the audit projection are byte-pinned, and the pair the corpus
  // holds, with its typed-layer label, is the pair compiled.
  // Justification: a find-first returns from the middle of its body, which a value body could not do before value
  // guards; the oracle and the pinned TypeScript compiler check the written pair independently.
  let module = find_first()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), TYPESCRIPT);
  std::assert_eq!(artifact.js(), JAVASCRIPT);
  std::assert_eq!(artifact.audit_ts(), AUDITED);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_find_first", module.module())?;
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
