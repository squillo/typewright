//! The function-declaration printer: `function name(params): returns { body }`.
//!
//! The parameters, the return annotation and the body are printed by the same code that prints an
//! arrow's (`expr_printer::print_signature`, `block_printer::print_block`), so the two never disagree
//! about a binding or an erased annotation. A declaration ends at its closing brace: it takes no
//! semicolon.
//!
//! Revision History
//! - 2026-11-15T03:20:00Z @AI(typewright-v1 TW-11 S1, L1): NEW.
//! - 2026-11-15T04:15:00Z @AI(typewright-v1 TW-11 S1, L2): `async ` before `function` for an async declaration.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `print_function_decl` writes a declaration in any vocabulary; no printed byte changes.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Writes `declared` at the writer's position; it does not end the line.
pub(crate) fn print_function_decl<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  declared: &crate::domain::ts_module::function_decl::FunctionDecl<V>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  if declared.is_async {
    writer.token(crate::domain::ts_module::token::Token::Async);
    writer.space();
  }
  writer.token(crate::domain::ts_module::token::Token::Function);
  writer.space();
  writer.ident(&declared.name);
  crate::domain::ts_module::expr_printer::print_signature(
    writer,
    &declared.params,
    declared.returns.as_ref(),
    projection,
  );
  writer.space();
  crate::domain::ts_module::block_printer::print_block(writer, &declared.body, projection);
}

#[cfg(test)]
mod tests {
  fn ident(text: &str) -> crate::domain::js_literal::js_ident::JsIdent {
    match crate::domain::js_literal::js_ident::JsIdent::new(text) {
      std::result::Result::Ok(ident) => ident,
      std::result::Result::Err(refusal) => std::panic!("fixture name {text:?}: {refusal}"),
    }
  }

  fn printed(
    declared: &crate::domain::ts_module::function_decl::FunctionDecl,
    projection: crate::domain::ts_module::projection::Projection,
  ) -> std::string::String {
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    );
    super::print_function_decl(&mut writer, declared, projection);
    writer.finish()
  }

  #[test]
  fn a_declaration_prints_its_annotations_only_in_typescript() {
    // Test: a declaration with a typed and an untyped parameter, a return annotation and a body prints both
    // annotations in TypeScript and neither in JavaScript; with no parameter and no body it is `function f() {}`.
    // Justification: the JavaScript is the TypeScript with the types erased and nothing else changed, and a
    // declaration takes no semicolon after its closing brace.
    let number = crate::domain::ts_module::types::TsType::Number;
    let declared = crate::domain::ts_module::function_decl::FunctionDecl::new(
      ident("add"),
      std::vec![
        crate::domain::ts_module::binding::Binding::typed(ident("left"), number.clone()),
        crate::domain::ts_module::binding::Binding::untyped(ident("right")),
      ],
      std::option::Option::Some(number),
      std::vec![crate::domain::ts_module::stmt::Stmt::Return(
        std::option::Option::Some(crate::domain::ts_module::expr::Expr::binary(
          crate::domain::ts_module::binary_op::BinaryOp::Add,
          crate::domain::ts_module::expr::Expr::ident(ident("left")),
          crate::domain::ts_module::expr::Expr::ident(ident("right")),
        )),
      )],
    );
    std::assert_eq!(
      printed(
        &declared,
        crate::domain::ts_module::projection::Projection::TypeScript
      ),
      "function add(left: number, right): number {\n  return left + right;\n}"
    );
    std::assert_eq!(
      printed(
        &declared,
        crate::domain::ts_module::projection::Projection::JavaScript
      ),
      "function add(left, right) {\n  return left + right;\n}"
    );
    let bare = crate::domain::ts_module::function_decl::FunctionDecl::new(
      ident("f"),
      std::vec![],
      std::option::Option::None,
      std::vec![],
    );
    for projection in [
      crate::domain::ts_module::projection::Projection::TypeScript,
      crate::domain::ts_module::projection::Projection::JavaScript,
    ] {
      std::assert_eq!(printed(&bare, projection), "function f() {}");
      std::assert_eq!(
        printed(&bare.clone().asynchronous(), projection),
        "async function f() {}"
      );
    }
  }
}
