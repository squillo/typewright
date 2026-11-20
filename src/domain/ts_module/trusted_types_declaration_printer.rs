//! `print_trusted_types_declaration`: the ambient declaration of `trustedTypes` a TypeScript script prints first.
//!
//! The pinned TypeScript (6.0.3) does not declare `trustedTypes`, so a script whose prelude reads it would not
//! type-check. On Scott's ruling "One ambient declaration" (2026-11-18) the TypeScript projection declares it
//! once, at the top, and the JavaScript projection prints nothing (a declaration is a type, and erases):
//!
//! ```text
//! declare var trustedTypes: { createPolicy: (name: string, rules: { createHTML: (html: string) => string }) => { createHTML: (html: string) => string } } | undefined;
//! ```
//!
//! in a classic script, and in a file that is a module by its syntax (it shows an import or an export) the same
//! `var` inside `declare global { ... }`, so it names the global and not a module-local binding. An ES module of
//! `Run` items alone shows neither, and TypeScript reads such a file as a script, where `declare global` is
//! refused (TS2669): it takes the classic form, which there declares the global. A Svelte component takes the
//! classic form in its module script (`print_component`). The policy's type is `trusted_types_policy_type`, whose `createHTML` returns `string`:
//! the one stated place where the printed types differ from run time. `| undefined` keeps the prelude's
//! `typeof` check honest: a browser without Trusted Types has no such global.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts).
//!
//! Revision History
//! - 2026-11-18T19:46:00Z @AI(PRD-875-EXT TW-11, Trusted Types, on Scott's ruling "One ambient declaration"): NEW.
//! - 2026-11-18T20:10:09Z @AI(PRD-875-EXT TW-11, Trusted Types): one test pinning both forms and the empty JavaScript.
//! - 2026-11-20T19:26:22Z @AI(PRD-875-EXT TW-9, on Scott's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).

/// Writes the declaration and its line break in the TypeScript projection; nothing in the JavaScript one.
/// `in_module` chooses the module form.
pub(crate) fn print_trusted_types_declaration(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  projection: crate::domain::ts_module::projection::Projection,
  in_module: bool,
) {
  if projection == crate::domain::ts_module::projection::Projection::JavaScript {
    return;
  }
  writer.token(crate::domain::ts_module::token::Token::Declare);
  writer.space();
  if in_module {
    writer.token(crate::domain::ts_module::token::Token::Global);
    writer.space();
    writer.token(crate::domain::ts_module::token::Token::OpenBrace);
    writer.newline();
    writer.indent();
  }
  writer.token(crate::domain::ts_module::token::Token::Var);
  writer.space();
  writer.ident(&crate::domain::js_literal::js_ident::JsIdent::fixed(
    "trustedTypes",
  ));
  writer.token(crate::domain::ts_module::token::Token::Colon);
  writer.space();
  let policy = crate::domain::ts_module::trusted_types_policy_type::trusted_types_policy_type;
  let declared = crate::domain::ts_module::types::TsType::Union(
    std::boxed::Box::new(crate::domain::ts_module::types::TsType::ObjectOf(
      std::vec![crate::domain::ts_module::type_member::TypeMember::required(
        crate::domain::ts_module::member_name::MemberName::fixed("createPolicy"),
        crate::domain::ts_module::types::TsType::FunctionOf {
          params: std::vec![
            (
              crate::domain::js_literal::js_ident::JsIdent::fixed("name"),
              crate::domain::ts_module::types::TsType::String,
            ),
            (
              crate::domain::js_literal::js_ident::JsIdent::fixed("rules"),
              policy(),
            ),
          ],
          returns: std::boxed::Box::new(policy()),
        },
      )],
    )),
    std::boxed::Box::new(crate::domain::ts_module::types::TsType::Undefined),
  );
  crate::domain::ts_module::type_printer::print_type(writer, &declared);
  writer.token(crate::domain::ts_module::token::Token::Semicolon);
  writer.newline();
  if in_module {
    writer.dedent();
    writer.token(crate::domain::ts_module::token::Token::CloseBrace);
    writer.newline();
  }
}

#[cfg(test)]
mod tests {
  /// The declaration printed alone.
  fn printed(
    projection: crate::domain::ts_module::projection::Projection,
    in_module: bool,
  ) -> std::string::String {
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    );
    super::print_trusted_types_declaration(&mut writer, projection, in_module);
    writer.finish()
  }

  #[test]
  fn the_declaration_is_a_var_or_a_global_block_in_typescript_and_nothing_in_javascript() {
    // Test: the classic form is `declare var trustedTypes: T;` and a line break; the module form holds the same
    // `var` in `declare global { ... }`, indented once; the JavaScript projection prints nothing in either form.
    // Justification: Scott's ruling "One ambient declaration" (2026-11-18): the pinned TypeScript declares no
    // `trustedTypes`, so the TypeScript must, and a declaration is a type, which the JavaScript erases.
    let decl = "trustedTypes: { createPolicy: (name: string, rules: { createHTML: (html: string) => string }) => { createHTML: (html: string) => string } } | undefined;";
    std::assert_eq!(
      printed(
        crate::domain::ts_module::projection::Projection::TypeScript,
        false
      ),
      ["declare var ", decl, "\n"].concat()
    );
    std::assert_eq!(
      printed(
        crate::domain::ts_module::projection::Projection::TypeScript,
        true
      ),
      ["declare global {\n  var ", decl, "\n}\n"].concat()
    );
    for in_module in [false, true] {
      std::assert_eq!(
        printed(
          crate::domain::ts_module::projection::Projection::JavaScript,
          in_module
        ),
        ""
      );
    }
  }
}
