//! `check`: the parse-only check. Does `source` parse as a classic script or as an ES module?
//!
//! the design book ch15 §527 names it `syntax::check(source, ScriptKind) -> SyntaxVerdict`; in this crate
//! it is `syntax::check::check` (one item per file, and no `use` to re-export it). It parses with
//! `boa_parser` and STOPS: there is no `Context`, no engine, nothing executes, so a consumer that only
//! needs to know whether a script parses never links an engine.
//!
//! The grammar follows the kind, exactly as an executor chooses it (an executor never guesses a kind from
//! the text): a classic script is parsed as a Script (sloppy mode, Annex B on, `import` and `export`
//! illegal), a module as a Module (strict, `import` and `export` legal). The parse runs with a global
//! `Scope`, so the early errors that need scope analysis (a duplicate lexical declaration, a duplicate
//! export) are reported, the same as when an engine loads the text. A verdict of `Valid` means the parser
//! accepted the WHOLE text.
//!
//! This judges JavaScript. It is not a TypeScript check: a TypeScript projection that carries
//! annotations is `Invalid` here, because it is not JavaScript (the type verdict is R6's job).
//!
//! Revision History
//! - 2026-10-23T20:50:00Z @AI(typewright-v1 P4): NEW, replacing the W0-A placeholder. The three dependency
//!   markers the placeholder held are deleted: this file is the change that first names each crate.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// Parses `source` under the grammar `kind` selects and says whether it parsed.
pub fn check(
  source: &str,
  kind: crate::domain::artifact::script_kind::ScriptKind,
) -> crate::domain::syntax::syntax_verdict::SyntaxVerdict {
  let mut interner = boa_interner::Interner::new();
  let scope = boa_ast::scope::Scope::new_global();
  let mut parser = boa_parser::Parser::new(boa_parser::Source::from_bytes(source));
  let parsed = match kind {
    crate::domain::artifact::script_kind::ScriptKind::Classic => {
      parser.parse_script(&scope, &mut interner).map(|_| ())
    }
    crate::domain::artifact::script_kind::ScriptKind::Module => {
      parser.parse_module(&scope, &mut interner).map(|_| ())
    }
  };
  match parsed {
    std::result::Result::Ok(()) => crate::domain::syntax::syntax_verdict::SyntaxVerdict::Valid,
    std::result::Result::Err(error) => {
      crate::domain::syntax::syntax_verdict::SyntaxVerdict::Invalid(
        crate::domain::syntax::fault_of::fault_of(&error),
      )
    }
  }
}

#[cfg(test)]
mod tests {
  type Failure = std::boxed::Box<dyn std::error::Error>;

  /// A checked name.
  fn ident(
    text: &str,
  ) -> std::result::Result<crate::domain::js_literal::js_ident::JsIdent, Failure> {
    std::result::Result::Ok(crate::domain::js_literal::js_ident::JsIdent::new(text)?)
  }

  /// A module of `items`, printed to JavaScript.
  fn js_of(
    items: std::vec::Vec<crate::domain::ts_module::module_item::ModuleItem>,
  ) -> std::string::String {
    let module = crate::domain::ts_module::module::TsModule::module(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
      items,
    );
    std::string::String::from(crate::domain::compile_native::compile_native(&module).js())
  }

  /// `import 'x';` as a module item.
  fn import() -> crate::domain::ts_module::module_item::ModuleItem {
    crate::domain::ts_module::module_item::ModuleItem::Import {
      specifier: std::string::String::from("x"),
      clause: crate::domain::ts_module::import_clause::ImportClause::SideEffect,
    }
  }

  /// `export const name = 1;` as a module item.
  fn export(
    name: &str,
  ) -> std::result::Result<crate::domain::ts_module::module_item::ModuleItem, Failure> {
    std::result::Result::Ok(
      crate::domain::ts_module::module_item::ModuleItem::ExportConst {
        binding: crate::domain::ts_module::binding::Binding::untyped(ident(name)?),
        init: crate::domain::ts_module::expr::Expr::number(1.0),
      },
    )
  }

  /// An empty house IIFE as a module item.
  fn run() -> crate::domain::ts_module::module_item::ModuleItem {
    crate::domain::ts_module::module_item::ModuleItem::Run(std::vec![])
  }

  /// The fault of an invalid verdict.
  fn fault_of(
    verdict: crate::domain::syntax::syntax_verdict::SyntaxVerdict,
  ) -> std::result::Result<crate::domain::syntax::syntax_fault::SyntaxFault, Failure> {
    match verdict {
      crate::domain::syntax::syntax_verdict::SyntaxVerdict::Invalid(fault) => {
        std::result::Result::Ok(fault)
      }
      crate::domain::syntax::syntax_verdict::SyntaxVerdict::Valid => {
        std::result::Result::Err(Failure::from("expected Invalid, got Valid"))
      }
    }
  }

  const CLASSIC: crate::domain::artifact::script_kind::ScriptKind =
    crate::domain::artifact::script_kind::ScriptKind::Classic;
  const MODULE: crate::domain::artifact::script_kind::ScriptKind =
    crate::domain::artifact::script_kind::ScriptKind::Module;

  #[test]
  fn every_generated_specimen_parses_under_the_grammar_of_its_kind()
  -> std::result::Result<(), Failure> {
    // Test: the JavaScript of each shared specimen is `Valid` under its own kind's grammar, and the
    // house-IIFE ones are valid under the module grammar too.
    // Justification: this is the property the check exists for: what the generator prints is accepted
    // by the engine family's own parser, early errors included. An IIFE is valid in both grammars.
    let js = |module: &crate::domain::ts_module::module::TsModule| {
      std::string::String::from(crate::domain::compile_native::compile_native(module).js())
    };
    let iifes = [
      js(crate::examples::click_handler::click_handler(CLASSIC)?.module()),
      js(crate::examples::media_listeners::media_listeners()?.module()),
      js(crate::examples::primary_click_gate::primary_click_gate(CLASSIC)?.module()),
    ];
    for text in &iifes {
      for kind in [CLASSIC, MODULE] {
        std::assert_eq!(
          super::check(text, kind),
          crate::domain::syntax::syntax_verdict::SyntaxVerdict::Valid,
          "{kind:?}: {text}"
        );
      }
    }
    for module in [
      crate::examples::es_module_pair::values()?,
      crate::examples::es_module_pair::effects()?,
      crate::examples::es_module_pair::consumer()?,
    ] {
      let text = js(&module);
      std::assert!(super::check(&text, MODULE).is_valid(), "{text}");
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn typescript_is_not_javascript() -> std::result::Result<(), Failure> {
    // Test: the TypeScript projection of an annotated program is `Invalid` under both grammars, at the
    // first annotation, while its JavaScript projection is `Valid`.
    // Justification: the check judges JavaScript. A consumer that fed it TypeScript and got `Valid` would
    // believe a type annotation is executable; the type verdict is a different rung (R6).
    let artifact = crate::examples::click_handler::click_handler(CLASSIC)?;
    for kind in [CLASSIC, MODULE] {
      std::assert!(super::check(artifact.js(), kind).is_valid());
      let fault = fault_of(super::check(artifact.ts(), kind))?;
      std::assert_eq!(
        fault.position,
        std::option::Option::Some(crate::domain::syntax::source_position::SourcePosition {
          line: 4,
          column: 44
        })
      );
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn an_import_is_legal_in_a_module_and_not_in_a_classic_script() {
    // Test: the same text, `import 'x';`, is `Valid` as a module and `Invalid` as a classic script.
    // Justification: the kind chooses the grammar, and an executor never guesses it from the text; if the
    // check ignored the kind, a module would be "validated" as a script or the reverse.
    let text = js_of(std::vec![import()]);
    std::assert!(super::check(&text, MODULE).is_valid());
    std::assert!(!super::check(&text, CLASSIC).is_valid());
  }

  #[test]
  fn an_export_is_illegal_in_a_classic_script_at_its_own_position()
  -> std::result::Result<(), Failure> {
    // Test: a module's `export const a = 1;` checked as a classic script is `Invalid` at line 1, column 1.
    // Justification: pins the other direction of the kind test (the module construct is `export`, here),
    // and that the position is the parser's: the `export` keyword's.
    let text = js_of(std::vec![export("a")?]);
    std::assert!(super::check(&text, MODULE).is_valid());
    let fault = fault_of(super::check(&text, CLASSIC))?;
    std::assert_eq!(
      fault.position,
      std::option::Option::Some(crate::domain::syntax::source_position::SourcePosition {
        line: 1,
        column: 1
      })
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn the_position_names_the_line_the_fault_is_on() -> std::result::Result<(), Failure> {
    // Test: two IIFEs and then an import, checked as a classic script, fault on line 3.
    // Justification: a position that always said line 1 would still pass the tests above; the fault here
    // is two lines down.
    let text = js_of(std::vec![run(), run(), import()]);
    let fault = fault_of(super::check(&text, CLASSIC))?;
    std::assert_eq!(
      fault.position.map(|at| at.line),
      std::option::Option::Some(3)
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_duplicate_export_is_an_early_error_only_scope_analysis_finds()
  -> std::result::Result<(), Failure> {
    // Test: `export const a` twice is `Invalid` as a module, with the parser's own wording naming `a`.
    // Justification: the text is valid token by token; only the scope the parse runs with can reject it.
    // A check that parsed without a scope would call it `Valid` and an engine would then refuse to load it.
    let text = js_of(std::vec![export("a")?, export("a")?]);
    let fault = fault_of(super::check(&text, MODULE))?;
    std::assert!(fault.message.contains("`a`"), "{}", fault.message);
    std::result::Result::Ok(())
  }

  #[test]
  fn an_empty_text_is_valid_in_both_grammars() {
    // Test: the empty string parses as a classic script and as a module.
    // Justification: an empty script is a script; a check that read "no statements" as a fault would
    // refuse a harmless artifact.
    for kind in [CLASSIC, MODULE] {
      std::assert!(super::check("", kind).is_valid(), "{kind:?}");
    }
  }
}
