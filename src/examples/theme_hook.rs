//! `theme_hook`: a SvelteKit server hook that applies a visitor's theme, read CLOSED.
//!
//! The hook reads a theme from the `theme` query parameter or, when that is empty, the `colortheme` cookie, and
//! writes it into the page's `data-theme=""` attribute as the page streams. Both sources are client-supplied text,
//! and the attribute is written by string replacement into HTML a stylesheet selects on, so the read is closed:
//! only `dark`, `light` and `system` are ever applied, and any other value applies nothing. A value holding a quote
//! or markup therefore never reaches the attribute. The source is chosen first, as before the read was closed: a
//! query value outside the three is not replaced by the cookie's.
//!
//! Built from the model's `ModuleItem` forms. The hook is passed to `sequence` directly, because a module's own
//! statements print inside an IIFE (`ModuleItem::Run`), so a top-level `const` the export could name is not a form
//! the model prints. Its parameter is one name (`input`), read as `input.event` and `input.resolve`, and the chunk
//! transform has a block body. Its printed bytes are pinned in `tests/suite/typed_modules.rs`, which writes the pair to
//! the corpus for the oracle. GENERIC ONLY (the design book ch15 §478).
//!
//! Revision History
//! - 2026-11-20T00:53:31Z @AI(typewright-v1, the closed theme read, on the owner's ruling Q145 "TypeWright prints fix now"): NEW.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The only themes the hook applies.
const THEMES: [&str; 3] = ["dark", "light", "system"];

/// A checked name.
fn name(
  text: &str,
) -> std::result::Result<
  crate::domain::js_literal::js_ident::JsIdent,
  crate::error::build_error::BuildError,
> {
  std::result::Result::Ok(crate::domain::js_literal::js_ident::JsIdent::new(text)?)
}

/// `object.property`.
fn member(
  object: crate::domain::ts_module::expr::Expr,
  property: &str,
) -> std::result::Result<crate::domain::ts_module::expr::Expr, crate::error::build_error::BuildError>
{
  std::result::Result::Ok(crate::domain::ts_module::expr::Expr::member(
    object,
    crate::domain::ts_module::member_name::MemberName::new(property)?,
  ))
}

/// `hooks.server.ts`: the two imports, then `export const handle: Handle = sequence(async (input) => { … });`.
///
/// ```
/// let module = typewright::examples::theme_hook::hooks_server()?;
/// let artifact = typewright::domain::compile_native::compile_native(&module);
/// std::assert!(artifact.ts().contains("theme === 'dark' || theme === 'light' || theme === 'system'"));
/// std::assert!(!artifact.js().contains("Handle"));
/// # std::result::Result::<(), typewright::error::build_error::BuildError>::Ok(())
/// ```
pub fn hooks_server() -> std::result::Result<
  crate::domain::ts_module::module::TsModule,
  crate::error::build_error::BuildError,
> {
  let ident = |text: &str| {
    std::result::Result::Ok::<_, crate::error::build_error::BuildError>(
      crate::domain::ts_module::expr::Expr::ident(name(text)?),
    )
  };
  let event = || member(ident("input")?, "event");
  let resolve = |args: std::vec::Vec<crate::domain::ts_module::expr::Expr>| {
    std::result::Result::Ok::<_, crate::error::build_error::BuildError>(
      crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::Some(
        crate::domain::ts_module::expr::Expr::await_of(crate::domain::ts_module::expr::Expr::call(
          member(ident("input")?, "resolve")?,
          args,
        )),
      )),
    )
  };
  let constant = |binding: &str, init: crate::domain::ts_module::expr::Expr| {
    std::result::Result::Ok::<_, crate::error::build_error::BuildError>(
      crate::domain::ts_module::stmt::Stmt::Const {
        binding: crate::domain::ts_module::binding::Binding::untyped(name(binding)?),
        init,
      },
    )
  };
  let get = |object: crate::domain::ts_module::expr::Expr, key: &str| {
    std::result::Result::Ok::<_, crate::error::build_error::BuildError>(
      crate::domain::ts_module::expr::Expr::method_call(
        object,
        crate::domain::ts_module::member_name::MemberName::new("get")?,
        std::vec![crate::domain::ts_module::expr::Expr::string(key)],
      ),
    )
  };
  let is = |theme: &str| {
    std::result::Result::Ok::<_, crate::error::build_error::BuildError>(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
        ident("theme")?,
        crate::domain::ts_module::expr::Expr::string(theme),
      ),
    )
  };
  let or = |left, right| {
    crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::Or,
      left,
      right,
    )
  };
  let [dark, light, system] = THEMES;
  let closed = or(or(is(dark)?, is(light)?), is(system)?);
  let transform = crate::domain::ts_module::expr::Expr::arrow(
    std::vec![crate::domain::ts_module::binding::Binding::untyped(name(
      "chunk"
    )?)],
    std::option::Option::None,
    std::vec![crate::domain::ts_module::stmt::Stmt::Return(
      std::option::Option::Some(crate::domain::ts_module::expr::Expr::method_call(
        member(ident("chunk")?, "html")?,
        crate::domain::ts_module::member_name::MemberName::new("replace")?,
        std::vec![
          crate::domain::ts_module::expr::Expr::string("data-theme=\"\""),
          crate::domain::ts_module::expr::Expr::template("data-theme=\"", ident("theme")?, "\""),
        ],
      )),
    )],
  );
  let body = std::vec![
    constant(
      "newTheme",
      get(member(member(event()?, "url")?, "searchParams")?, "theme")?
    )?,
    constant(
      "cookieTheme",
      get(member(event()?, "cookies")?, "colortheme")?
    )?,
    constant("theme", or(ident("newTheme")?, ident("cookieTheme")?))?,
    crate::domain::ts_module::stmt::Stmt::If {
      test: closed,
      consequent: std::vec![resolve(std::vec![
        event()?,
        crate::domain::ts_module::expr::Expr::object(std::vec![("transformPageChunk", transform)])?,
      ])?],
      alternate: std::option::Option::None,
    },
    resolve(std::vec![event()?])?,
  ];
  let handle_type = || {
    std::result::Result::Ok::<_, crate::error::build_error::BuildError>(
      crate::domain::ts_module::types::TsType::Named(
        crate::domain::ts_module::type_name::TypeName::new(name("Handle")?)?,
      ),
    )
  };
  std::result::Result::Ok(crate::domain::ts_module::module::TsModule::module(
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    std::vec![
      crate::domain::ts_module::module_item::ModuleItem::Import {
        specifier: std::string::String::from("@sveltejs/kit/hooks"),
        clause: crate::domain::ts_module::import_clause::ImportClause::Named(std::vec![
          crate::domain::ts_module::import_name::ImportName::new(
            name("sequence")?,
            name("sequence")?
          ),
        ]),
      },
      crate::domain::ts_module::module_item::ModuleItem::ImportType {
        specifier: std::string::String::from("@sveltejs/kit"),
        names: std::vec![crate::domain::ts_module::import_name::ImportName::new(
          name("Handle")?,
          name("Handle")?
        )],
      },
      crate::domain::ts_module::module_item::ModuleItem::ExportConst {
        binding: crate::domain::ts_module::binding::Binding::typed(name("handle")?, handle_type()?),
        init: crate::domain::ts_module::expr::Expr::call(
          ident("sequence")?,
          std::vec![crate::domain::ts_module::expr::Expr::async_arrow(
            std::vec![crate::domain::ts_module::binding::Binding::untyped(name(
              "input"
            )?)],
            std::option::Option::None,
            body,
          )],
        ),
      },
    ],
  ))
}
