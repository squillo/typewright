//! `String()`, `Number()`, `Date.now()` and `includes` in one typed program (tour gap G8, on the owner's ruling "Build all
//! three (Recommended)").
//!
//! The program is the three tour lines G8 names, written through the typed layer: the consent test of
//! `consent_banner` (`('; ' + document.cookie).includes('; consent=yes')`), the stamp of `autosave`
//! (`String(Date.now())`) and the page of `load_more` (`Number(more.getAttribute('data-page'))`), with the attribute
//! narrowed before `Number`, since `Number(null)` is `0`. The stamp goes to a cookie and the rest to the button's ARIA
//! state, where a test reads them back: the typed layer reaches `localStorage` only with `dom-files-storage`, and the
//! harness builds with `dom-core` alone. An array `includes` asks whether the page is one of the first three.
//!
//! ```text
//! (function () {
//!   const consented = ('; ' + document.cookie).includes('; consent=yes');
//!   document.cookie = 'saved_at=' + String(Date.now());
//!   const more = document.querySelector('button');
//!   if (more === null) {
//!     return;
//!   }
//!   more.ariaPressed = String(consented);
//!   const raw = more.getAttribute('data-page');
//!   if (raw === null) {
//!     return;
//!   }
//!   const page = Number(raw);
//!   more.ariaLabel = 'Page ' + String(page);
//!   const listed = [1, 2, 3].includes(page);
//!   more.ariaExpanded = String(listed);
//! })();
//! ```
//!
//! The program is byte-pinned in both projections and in its audit projection, and written to the corpus with its
//! typed-layer label. The harness runs the same program (`harness/tests/suite/typed_conversions.rs`, which pins the
//! same JavaScript) and checks the cookie and the attributes it leaves. The module is built only with `dom-core`
//! (`tests/suite/main.rs` gates it), because `document.cookie` and the ARIA members are generated.
//!
//! Revision History
//! - 2026-12-01T18:13:30Z @AI(typewright-v1 tour gap G8, on the owner's ruling "Build all three (Recommended)"): NEW.
//! - 2026-12-03T20:33:56Z @AI(typewright-v1 G8, on the owner's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The TypeScript and the JavaScript of the program: it has no annotation, so the two are the same bytes.
const PRINTED: &str = "(function () {\n  const consented = ('; ' + document.cookie).includes('; consent=yes');\n  document.cookie = 'saved_at=' + String(Date.now());\n  const more = document.querySelector('button');\n  if (more === null) {\n    return;\n  }\n  more.ariaPressed = String(consented);\n  const raw = more.getAttribute('data-page');\n  if (raw === null) {\n    return;\n  }\n  const page = Number(raw);\n  more.ariaLabel = 'Page ' + String(page);\n  const listed = [1, 2, 3].includes(page);\n  more.ariaExpanded = String(listed);\n})();\n";

/// The audit projection: each `const` with the type the typed layer derived for it.
const AUDITED: &str = "(function () {\n  const consented: boolean = ('; ' + document.cookie).includes('; consent=yes');\n  document.cookie = 'saved_at=' + String(Date.now());\n  const more: Element | null = document.querySelector('button');\n  if (more === null) {\n    return;\n  }\n  more.ariaPressed = String(consented);\n  const raw: string | null = more.getAttribute('data-page');\n  if (raw === null) {\n    return;\n  }\n  const page: number = Number(raw);\n  more.ariaLabel = 'Page ' + String(page);\n  const listed: boolean = [1, 2, 3].includes(page);\n  more.ariaExpanded = String(listed);\n})();\n";

/// The program: test the cookie for consent, save the time as a cookie, then, on the first `button`, write the
/// consent as `ariaPressed`, read `data-page` as a number, write it as `ariaLabel`, and write whether it is one of
/// 1, 2 and 3 as `ariaExpanded`.
fn conversions() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let cookie = typewright::rust::dom::core::document::DocumentMembers::cookie(&*document)?;
      let wanted = b.string("; consent=yes");
      let held = b.string("; ").concat(&cookie).includes(&wanted);
      let consented = b.constant("consented", &held)?;
      let now = b.date_now()?;
      let stamp = b.string_of(&now)?;
      let saved = b.string("saved_at=").concat(&stamp);
      typewright::rust::dom::core::document::DocumentMembers::set_cookie(&*document, b, &saved)?;
      let selector = b.string("button");
      let found = document.query_selector(&selector)?;
      let more = b.constant("more", &found)?;
      let more = b.guard_not_null(&more)?;
      let pressed = b.string_of(&consented)?;
      typewright::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_pressed(
        &*more, b, &pressed,
      )?;
      let attribute = b.string("data-page");
      let read = more.get_attribute(&attribute)?;
      let raw = b.constant("raw", &read)?;
      let raw = b.guard_not_null(&raw)?;
      let page = b.constant("page", &b.number_of(&raw))?;
      let shown = b.string_of(&page)?;
      let label = b.string("Page ").concat(&shown);
      typewright::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_label(&*more, b, &label)?;
      let pages = b.array(&b.number(1.0), &[&b.number(2.0), &b.number(3.0)])?;
      let listed = b.constant("listed", &pages.includes(&page))?;
      let expanded = b.string_of(&listed)?;
      typewright::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_expanded(
        &*more, b, &expanded,
      )
    },
  )
}

#[test]
fn the_conversions_print_lib_spelling_and_are_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the program prints `('; ' + document.cookie).includes('; consent=yes')`, `String(Date.now())`,
  // `Number(raw)`, `String(page)` and `[1, 2, 3].includes(page)` byte for byte in both projections; its audit
  // projection types `consented` and `listed` as `boolean`, `raw` as `string | null` and `page` as `number`; and the
  // pair the corpus holds, with its typed-layer label, is the pair compiled.
  // Justification: these are the four lib calls the tour programs move to when they are rebuilt on the typed layer, so
  // each must print exactly lib's spelling, with a joined receiver grouped; the oracle and the pinned TypeScript
  // compiler check the written pair independently.
  let module = conversions()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), PRINTED);
  std::assert_eq!(artifact.js(), PRINTED);
  std::assert_eq!(artifact.audit_ts(), AUDITED);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_conversions", module.module())?;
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
