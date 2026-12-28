//! ARIA state written through the generated `ARIAMixin` properties (tour gap G4, on the owner's ruling "Generated ARIA
//! properties (Recommended)").
//!
//! A typed program writes a toggle's ARIA state as lib.dom.d.ts types it: `ariaPressed` and `ariaExpanded` are
//! `string | null`, so the generated setters take a string, and a bare `null` (`Block::null`, which a `string | null`
//! setter takes) removes the attribute. `setAttribute` stays excluded as an attribute writer; these properties are the
//! replacement the tour programs move to. The program is byte-pinned in both projections and in its audit projection,
//! and written to the corpus with its typed-layer label. The harness runs the same program
//! (`harness/tests/suite/dom_aria.rs`, which pins the same JavaScript) and checks the attributes it leaves.
//!
//! ```text
//! (function () {
//!   const toggle = document.querySelector('button');
//!   if (toggle === null) {
//!     return;
//!   }
//!   toggle.ariaPressed = 'true';
//!   toggle.ariaExpanded = 'false';
//!   const pressed = toggle.ariaPressed;
//!   if (pressed === 'true') {
//!     toggle.ariaPressed = null;
//!   }
//! })();
//! ```
//!
//! Every write is observable afterwards: the string writes replace what the page shipped, the read gates the
//! removal, and the removal leaves no `aria-pressed` attribute. The module is built only with `dom-core`
//! (`tests/suite/main.rs` gates it), because the ARIA members are generated.
//!
//! Revision History
//! - 2026-12-01T01:48:00Z @AI(typewright-v1 G4 ARIA state, on the owner's ruling "Generated ARIA properties (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T04:06:38Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): the toggle's `aria-pressed` is removed with `inner.null()`, a bare `null` (`TsNull`), which the generated `string | null` setter takes (`Assignable`); no type argument names it now. The program prints the same bytes, and no expected value changes.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The TypeScript and the JavaScript of the program: it has no annotation, so the two are the same bytes.
const PRINTED: &str = "(function () {\n  const toggle = document.querySelector('button');\n  if (toggle === null) {\n    return;\n  }\n  toggle.ariaPressed = 'true';\n  toggle.ariaExpanded = 'false';\n  const pressed = toggle.ariaPressed;\n  if (pressed === 'true') {\n    toggle.ariaPressed = null;\n  }\n})();\n";

/// The audit projection: each `const` with the type the typed layer derived for it.
const AUDITED: &str = "(function () {\n  const toggle: Element | null = document.querySelector('button');\n  if (toggle === null) {\n    return;\n  }\n  toggle.ariaPressed = 'true';\n  toggle.ariaExpanded = 'false';\n  const pressed: string | null = toggle.ariaPressed;\n  if (pressed === 'true') {\n    toggle.ariaPressed = null;\n  }\n})();\n";

/// The program: find the first `button`, set `ariaPressed` to `'true'` and `ariaExpanded` to `'false'`, read
/// `ariaPressed` back, and set it to `null` when it reads `'true'`.
fn aria_state() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let selector = b.string("button");
      let found = document.query_selector(&selector)?;
      let toggle = b.constant("toggle", &found)?;
      let toggle = b.guard_not_null(&toggle)?;
      let on = b.string("true");
      typewright::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_pressed(
        &*toggle, b, &on,
      )?;
      let off = b.string("false");
      typewright::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_expanded(
        &*toggle, b, &off,
      )?;
      let read = typewright::rust::dom::core::aria_mixin::AriaMixinMembers::aria_pressed(&*toggle)?;
      let pressed = b.constant("pressed", &read)?;
      b.if_(&pressed.strict_eq_value(&on), |inner| {
        let cleared = inner.null();
        typewright::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_pressed(
          &*toggle, inner, &cleared,
        )
      })
    },
  )
}

#[test]
fn aria_state_is_written_through_the_generated_properties_and_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the program prints `toggle.ariaPressed = 'true';`, `toggle.ariaExpanded = 'false';`, the read
  // `const pressed = toggle.ariaPressed;` and `toggle.ariaPressed = null;` byte for byte in both projections, its
  // audit projection types `toggle` as `Element | null` and `pressed` as `string | null`, and the pair the corpus
  // holds, with its typed-layer label, is the pair compiled.
  // Justification: the tour programs move their ARIA writes from `setAttribute` to these setters, so the setter
  // must print an assignment to the lib.dom.d.ts property, take a string and `null`, and the getter must read the
  // same property; the oracle and the pinned TypeScript compiler check the written pair independently.
  let module = aria_state()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), PRINTED);
  std::assert_eq!(artifact.js(), PRINTED);
  std::assert_eq!(artifact.audit_ts(), AUDITED);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_aria_state", module.module())?;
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
