//! `es_module_pair`: a small ES module that imports from two stub modules, and the two stubs.
//!
//! The fourth shared specimen, and the only one built from the model's `ModuleItem` forms rather than
//! the typed layer, because the typed layer does not cover ES module structure yet. The consumer takes
//! `answer` and `label` (as `title`) from `./values.js`, loads `./effects.js` for its effect, and then
//! publishes what it took on `globalThis`, so a vector can read it back. Its printed bytes are pinned in
//! `tests/suite/typed_modules.rs`; the Boa harness (`harness/`) runs it against stub modules, where a vector
//! separates a served specifier from a refused one. GENERIC ONLY (the design book ch15 §478).
//!
//! Revision History
//! - 2026-10-23T19:05:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The specifier the consumer imports its values from, exactly as it writes it.
pub const VALUES_SPECIFIER: &str = "./values.js";

/// The specifier the consumer imports for its effect only.
pub const EFFECTS_SPECIFIER: &str = "./effects.js";

/// `globalThis.property = value;` as a statement.
fn publish(
  property: &str,
  value: crate::domain::ts_module::expr::Expr,
) -> std::result::Result<crate::domain::ts_module::stmt::Stmt, crate::error::build_error::BuildError>
{
  std::result::Result::Ok(crate::domain::ts_module::stmt::Stmt::Expression(
    crate::domain::ts_module::expr::Expr::assign(
      crate::domain::ts_module::reference::Reference::member(
        crate::domain::ts_module::expr::Expr::ident(
          crate::domain::js_literal::js_ident::JsIdent::new("globalThis")?,
        ),
        crate::domain::ts_module::member_name::MemberName::new(property)?,
      ),
      value,
    ),
  ))
}

/// The stub behind `./values.js`: `export const answer = 42;` and `export const label = 'values';`.
pub fn values() -> std::result::Result<
  crate::domain::ts_module::module::TsModule,
  crate::error::build_error::BuildError,
> {
  let export = |name: &str, init: crate::domain::ts_module::expr::Expr| {
    std::result::Result::Ok::<_, crate::error::build_error::BuildError>(
      crate::domain::ts_module::module_item::ModuleItem::ExportConst {
        binding: crate::domain::ts_module::binding::Binding::untyped(
          crate::domain::js_literal::js_ident::JsIdent::new(name)?,
        ),
        init,
      },
    )
  };
  std::result::Result::Ok(crate::domain::ts_module::module::TsModule::module(
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    std::vec![
      export("answer", crate::domain::ts_module::expr::Expr::number(42.0))?,
      export(
        "label",
        crate::domain::ts_module::expr::Expr::string("values")
      )?,
    ],
  ))
}

/// The stub behind `./effects.js`: it runs once, when loaded, and sets `globalThis.effect` to `'ran'`.
pub fn effects() -> std::result::Result<
  crate::domain::ts_module::module::TsModule,
  crate::error::build_error::BuildError,
> {
  std::result::Result::Ok(crate::domain::ts_module::module::TsModule::module(
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    std::vec![crate::domain::ts_module::module_item::ModuleItem::Run(
      std::vec![publish(
        "effect",
        crate::domain::ts_module::expr::Expr::string("ran")
      )?]
    )],
  ))
}

/// The module under test: imports `answer` and `label as title` from `./values.js`, loads
/// `./effects.js`, then sets `globalThis.answer` and `globalThis.title` to what it took.
pub fn consumer() -> std::result::Result<
  crate::domain::ts_module::module::TsModule,
  crate::error::build_error::BuildError,
> {
  let name = |text: &str| crate::domain::js_literal::js_ident::JsIdent::new(text);
  let read = |text: &str| {
    std::result::Result::Ok::<_, crate::error::build_error::BuildError>(
      crate::domain::ts_module::expr::Expr::ident(
        crate::domain::js_literal::js_ident::JsIdent::new(text)?,
      ),
    )
  };
  std::result::Result::Ok(crate::domain::ts_module::module::TsModule::module(
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    std::vec![
      crate::domain::ts_module::module_item::ModuleItem::Import {
        specifier: std::string::String::from(VALUES_SPECIFIER),
        clause: crate::domain::ts_module::import_clause::ImportClause::Named(std::vec![
          crate::domain::ts_module::import_name::ImportName::new(name("answer")?, name("answer")?),
          crate::domain::ts_module::import_name::ImportName::new(name("label")?, name("title")?),
        ]),
      },
      crate::domain::ts_module::module_item::ModuleItem::Import {
        specifier: std::string::String::from(EFFECTS_SPECIFIER),
        clause: crate::domain::ts_module::import_clause::ImportClause::SideEffect,
      },
      crate::domain::ts_module::module_item::ModuleItem::Run(std::vec![
        publish("answer", read("answer")?)?,
        publish("title", read("title")?)?,
      ]),
    ],
  ))
}
