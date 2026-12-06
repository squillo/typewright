//! `compile_native(&TsModule) -> ScriptArtifact`: the one builder of `ScriptArtifact`s.
//!
//! The JavaScript is the type-erased projection of the typed TypeScript program, compiled by the Rust
//! compiler in-process with no Node in any build (the owner's R-Q, scoped by F4; typewright-v1 plan D4). The
//! model admits erasable syntax only, so the compile is the one printer run three times over the same value:
//! for shipped TypeScript, runnable JavaScript and audit TypeScript with spellable derived types.
//! The shipped TypeScript and JavaScript differ exactly by the erasable slots (a binding's annotation, an
//! arrow's return annotation), and the JavaScript equals the TypeScript of the same program written
//! without them. The unit tests below prove that on a small module and prove determinism, the kind
//! carried and that no HTML script-data hazard or raw U+2028/U+2029 survives into either projection;
//! the whole-script projection pins and the erasure invariant over generic fixtures live in
//! `tests/suite/erasure_projection.rs` (plan M1B). The output is identical with and without optional
//! features (plan D11): nothing here or in the printer is feature-gated. Infallible: every refusal
//! happened when the model was built (`JsIdent`, `MemberName`), and the printer is total.
//!
//! This is the ONLY caller of the crate-private `ScriptArtifact::new`, so a `ScriptArtifact` is
//! proof that the one printer produced its text. Script the generator did not print is never an
//! artifact; it is counted `ScriptSource::Legacy`.
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(typewright-v1 W0-A): NEW placeholder, no items. Owner: M1B.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): the "constructor stays public" parenthetical is
//!   gone; `compile_native` is the one builder of artifacts.
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   FILLED. `compile_native` prints both projections through the one printer and builds the
//!   artifact; the `allow(dead_code)` on `ScriptArtifact::new` is deleted in the same change, as this
//!   placeholder required. Tests: the erasure invariant and its byte pins, determinism, the kind
//!   carried, and the D5 hazards in both projections. M1B's remaining work: goldens under
//!   `tests/golden/projection/` once W0-C's golden comparator exists.
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): the whole-script fixture
//!   (`FIXTURE_TS`/`FIXTURE_JS`) and its erasure test MOVED to M1B's planned home,
//!   `tests/erasure_projection.rs`, rebuilt without the deleted type assertion (an `instanceof`
//!   narrowing instead). The unit tests here use one small typed module. Code unchanged.
//! - 2026-10-23T13:35:21Z @AI(typewright-v1 TW-1): the package and every path in this file renamed the predecessor generator -> typewright (name only; no behaviour change).
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `compile_native` compiles a module in any vocabulary, `V` inferred from the module, so every caller compiles unchanged; no printed byte changes.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-11-29T19:24:24Z @AI(typewright-v1 TW-4 audit projection, per the PRD's §3.6 "The audit projection" and §3.2 "derived, never supplied"): print the QA text from the same module.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Compiles `module` to its artifact: its kind and three projections printed from the same typed value.
///
/// ```
/// let ready = typewright::domain::js_literal::js_ident::JsIdent::new("ready")?;
/// let module = typewright::domain::ts_module::module::TsModule::iife(
///   typewright::domain::artifact::script_kind::ScriptKind::Classic,
///   typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
///   std::vec![typewright::domain::ts_module::stmt::Stmt::Let {
///     binding: typewright::domain::ts_module::binding::Binding::typed(
///       ready,
///       typewright::domain::ts_module::types::TsType::or_null(
///         typewright::domain::ts_module::types::TsType::Dom(
///           typewright::domain::ts_module::dom_interface::DomInterface::Element,
///         ),
///       ),
///     ),
///     init: std::option::Option::Some(typewright::domain::ts_module::expr::Expr::null()),
///   }],
/// );
/// let artifact = typewright::domain::compile_native::compile_native(&module);
/// std::assert_eq!(artifact.ts(), "(function () {\n  let ready: Element | null = null;\n})();\n");
/// std::assert_eq!(artifact.js(), "(function () {\n  let ready = null;\n})();\n");
/// std::assert_eq!(artifact, typewright::domain::compile_native::compile_native(&module));
/// # std::result::Result::Ok::<(), typewright::error::ident_error::IdentError>(())
/// ```
pub fn compile_native<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  module: &crate::domain::ts_module::module::TsModule<V>,
) -> crate::domain::artifact::script_artifact::ScriptArtifact {
  crate::domain::artifact::script_artifact::ScriptArtifact::new(
    module.kind(),
    crate::domain::ts_module::printer::print_module(
      module,
      crate::domain::ts_module::projection::Projection::TypeScript,
    ),
    crate::domain::ts_module::printer::print_module(
      module,
      crate::domain::ts_module::projection::Projection::JavaScript,
    ),
  )
  .with_audit_ts(crate::domain::ts_module::printer::print_module(
    module,
    crate::domain::ts_module::projection::Projection::AuditTypeScript,
  ))
}

#[cfg(test)]
mod tests {
  /// A checked name.
  fn ident(text: &str) -> crate::domain::js_literal::js_ident::JsIdent {
    match crate::domain::js_literal::js_ident::JsIdent::new(text) {
      std::result::Result::Ok(ident) => ident,
      std::result::Result::Err(refusal) => std::panic!("fixture name {text:?}: {refusal}"),
    }
  }

  /// `let opened: HTMLElement | null = null;` and a typed `void` handler stored in `const close`,
  /// in `kind`; every annotation present only when `typed` holds.
  fn small(
    kind: crate::domain::artifact::script_kind::ScriptKind,
    typed: bool,
  ) -> crate::domain::ts_module::module::TsModule {
    let element = crate::domain::ts_module::types::TsType::or_null(
      crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::HtmlElement,
      ),
    );
    let (opened, returns) = if typed {
      (
        crate::domain::ts_module::binding::Binding::typed(ident("opened"), element),
        std::option::Option::Some(crate::domain::ts_module::types::TsType::Void),
      )
    } else {
      (
        crate::domain::ts_module::binding::Binding::untyped(ident("opened")),
        std::option::Option::None,
      )
    };
    let close = crate::domain::ts_module::expr::Expr::arrow(std::vec![], returns, std::vec![]);
    crate::domain::ts_module::module::TsModule::iife(
      kind,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      std::vec![
        crate::domain::ts_module::stmt::Stmt::Let {
          binding: opened,
          init: std::option::Option::Some(crate::domain::ts_module::expr::Expr::null()),
        },
        crate::domain::ts_module::stmt::Stmt::Const {
          binding: crate::domain::ts_module::binding::Binding::untyped(ident("close")),
          init: close,
        },
      ],
    )
  }

  #[test]
  fn both_projections_come_from_the_one_printer_and_differ_by_the_type_slots() {
    // Test: the small module's TypeScript and JavaScript, byte for byte; the typed module's
    // JavaScript equals the untyped module's TypeScript.
    // Justification: plan M1B's erasure invariant at unit scale; the whole-script proof is
    // `tests/suite/erasure_projection.rs`.
    let classic = crate::domain::artifact::script_kind::ScriptKind::Classic;
    let artifact = super::compile_native(&small(classic, true));
    let ts = [
      "(function () {\n",
      "  let opened: HTMLElement | null = null;\n",
      "  const close = (): void => {};\n",
      "})();\n",
    ]
    .concat();
    let js = [
      "(function () {\n",
      "  let opened = null;\n",
      "  const close = () => {};\n",
      "})();\n",
    ]
    .concat();
    std::assert_eq!(artifact.ts(), ts);
    std::assert_eq!(artifact.js(), js);
    std::assert_eq!(
      artifact.js(),
      super::compile_native(&small(classic, false)).ts()
    );
  }

  #[test]
  fn compiling_is_deterministic_and_carries_the_kind() {
    // Test: one value compiled twice, and two equal values compiled, give equal artifacts; the
    // artifact's kind is the module's, and the kind never changes the bytes.
    // Justification: N_BOOK Code Generation :535-537 and plan D11: same input, same bytes.
    let classic = crate::domain::artifact::script_kind::ScriptKind::Classic;
    let module_kind = crate::domain::artifact::script_kind::ScriptKind::Module;
    let module = small(classic, true);
    std::assert_eq!(
      super::compile_native(&module),
      super::compile_native(&module)
    );
    std::assert_eq!(
      super::compile_native(&small(classic, true)),
      super::compile_native(&module)
    );
    let as_module = super::compile_native(&small(module_kind, true));
    std::assert_eq!(as_module.kind(), module_kind);
    std::assert_eq!(super::compile_native(&module).kind(), classic);
    std::assert_eq!(as_module.ts(), super::compile_native(&module).ts());
    std::assert_eq!(as_module.js(), super::compile_native(&module).js());
  }

  #[test]
  fn no_script_data_hazard_or_line_separator_survives_in_either_projection() {
    // Test: a module whose string carries `</SCRIPT>`, `<!--`, `<script`, U+2028 and U+2029 prints
    // none of them raw in either projection.
    // Justification: plan D5: an inline script must end where its module ends.
    let markup =
      crate::domain::ts_module::expr::Expr::string("</SCRIPT><!--<script>\u{2028}\u{2029}");
    let module = crate::domain::ts_module::module::TsModule::iife(
      crate::domain::artifact::script_kind::ScriptKind::Classic,
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      std::vec![crate::domain::ts_module::stmt::Stmt::Const {
        binding: crate::domain::ts_module::binding::Binding::untyped(ident("MARKUP")),
        init: markup,
      }],
    );
    let artifact = super::compile_native(&module);
    for text in [artifact.ts(), artifact.js()] {
      let lower = text.to_ascii_lowercase();
      for hazard in ["</script", "<!--", "<script"] {
        std::assert!(!lower.contains(hazard), "{hazard:?} in {text:?}");
      }
      std::assert!(!text.contains('\u{2028}') && !text.contains('\u{2029}'));
    }
  }
}
