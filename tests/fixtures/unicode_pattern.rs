//! Unicode destructuring bindings shared by the corpus and the execution vector.
//!
//! Revision History
//! - 2026-11-28T22:22:43Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub fn program() -> std::result::Result<
  typewright::domain::ts_module::module::TsModule,
  std::boxed::Box<dyn std::error::Error>,
> {
  type Expr = typewright::domain::ts_module::expr::Expr;
  type Pattern = typewright::domain::ts_module::pattern::Pattern;
  type Unicode = typewright::domain::js_literal::unicode_ident::UnicodeIdent;
  let first = Unicode::new("π")?;
  let tail = Unicode::new("余り")?;
  let others = Unicode::new("résidu")?;
  let object = Pattern::Object {
    properties: vec![
      typewright::domain::ts_module::pattern_property::PatternProperty {
        key: typewright::domain::ts_module::member_name::MemberName::new("item")?,
        value: Pattern::Name(first.clone().into()),
        default: None,
      },
    ],
    rest: Some(others.clone().into()),
  };
  let pattern = typewright::domain::ts_module::destructuring::Destructuring::new(Pattern::Array {
    elements: vec![Some(
      typewright::domain::ts_module::pattern_element::PatternElement {
        value: object,
        default: None,
      },
    )],
    rest: Some(tail.clone().into()),
  })?;
  let input = Expr::array(vec![
    Expr::object(vec![
      ("item", Expr::number(2.0)),
      ("other", Expr::number(5.0)),
    ])?,
    Expr::number(9.0),
  ]);
  type Stmt = typewright::domain::ts_module::stmt::Stmt;
  let item = Unicode::new("数")?;
  let caught = Unicode::new("誤")?;
  let values = typewright::domain::js_literal::js_ident::JsIdent::new("values")?;
  Ok(typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![
      Stmt::ConstPattern {
        pattern,
        annotation: None,
        init: input,
      },
      Stmt::Const {
        binding: typewright::domain::ts_module::binding::Binding::untyped(values.clone()),
        init: Expr::array(vec![
          Expr::ident(first.clone()),
          Expr::ident(tail),
          Expr::ident(others),
        ]),
      },
      Stmt::ForOf {
        item: item.clone().into(),
        iterable: Expr::array(vec![Expr::ident(first)]),
        body: vec![Stmt::Try {
          block: vec![Stmt::Throw(Expr::ident(item))],
          rest: typewright::domain::ts_module::try_rest::TryRest::Catch(
            typewright::domain::ts_module::try_rest::CatchClause {
              param: Some(caught.clone().into()),
              body: vec![Stmt::Expression(Expr::method_call(
                Expr::ident(values),
                typewright::domain::ts_module::member_name::MemberName::new("push")?,
                vec![Expr::ident(caught)],
              ))],
            },
          ),
        }],
      },
    ],
  ))
}
