//! The class-declaration printer: `class Name[ extends Base] { fields constructor methods static-blocks }`.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts). Each member prints on its own line one level
//! deeper, in the one order `class_decl::ClassDecl` holds them: every field, then the constructor, then every
//! method, then each static block. A field always ends with `;`, so no member can run into the next one, whatever its name. Parameters,
//! a return annotation and a body are printed by the code that prints a function's
//! (`expr_printer::print_signature`, `block_printer::print_block`), and a field's annotation by the one erasable
//! slot (`annotation_printer`), so the JavaScript projection is the TypeScript one with the types erased. In a
//! derived class the constructor's `super(…)` call is printed as its first statement. An empty class is
//! `class Name {}`; a declaration takes no semicolon.
//!
//! The base is a left-hand-side expression in the grammar, so a base looser than a call or a member access
//! (an arrow, a binary or conditional expression, an `await`) is grouped: `class A extends (b || c) {`.
//!
//! Revision History
//! - 2026-11-18T02:30:00Z @AI(typewright-v1 TW-11 L8): NEW.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): `print_class` writes a class in any vocabulary; no printed byte changes.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-28T21:04:24Z @AI(typewright-v1 TW-11 L8, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): print static initialization blocks using the ordinary projected block printer.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Writes `declared` at the writer's position; it does not end the line.
pub(crate) fn print_class<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  declared: &crate::domain::ts_module::class_decl::ClassDecl<V>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  writer.token(crate::domain::ts_module::token::Token::Class);
  writer.space();
  writer.ident(declared.name());
  if let std::option::Option::Some(base) = declared.extends() {
    writer.spaced(crate::domain::ts_module::token::Token::Extends);
    let loose = crate::domain::ts_module::precedence::Precedence::of(base)
      < crate::domain::ts_module::precedence::Precedence::Call;
    if loose {
      writer.token(crate::domain::ts_module::token::Token::OpenParen);
    }
    crate::domain::ts_module::expr_printer::print_expr(writer, base, projection);
    if loose {
      writer.token(crate::domain::ts_module::token::Token::CloseParen);
    }
  }
  writer.space();
  writer.token(crate::domain::ts_module::token::Token::OpenBrace);
  let empty = declared.fields().is_empty()
    && declared.constructor().is_none()
    && declared.methods().is_empty()
    && declared.static_blocks().is_empty();
  if empty {
    writer.token(crate::domain::ts_module::token::Token::CloseBrace);
    return;
  }
  writer.newline();
  writer.indent();
  for field in declared.fields() {
    if field.is_static {
      writer.token(crate::domain::ts_module::token::Token::Static);
      writer.space();
    }
    writer.member_name(&field.name);
    crate::domain::ts_module::annotation_printer::print_annotation(
      writer,
      field.ty.as_ref(),
      projection,
    );
    if let std::option::Option::Some(init) = &field.init {
      writer.spaced(crate::domain::ts_module::token::Token::Assign);
      crate::domain::ts_module::expr_printer::print_expr(writer, init, projection);
    }
    writer.token(crate::domain::ts_module::token::Token::Semicolon);
    writer.newline();
  }
  if let std::option::Option::Some(made) = declared.constructor() {
    writer.token(crate::domain::ts_module::token::Token::Constructor);
    crate::domain::ts_module::expr_printer::print_signature(
      writer,
      &made.params,
      std::option::Option::None,
      projection,
    );
    writer.space();
    match &made.super_args {
      std::option::Option::Some(args) => {
        writer.token(crate::domain::ts_module::token::Token::OpenBrace);
        writer.newline();
        writer.indent();
        writer.token(crate::domain::ts_module::token::Token::Super);
        writer.token(crate::domain::ts_module::token::Token::OpenParen);
        for (index, arg) in args.iter().enumerate() {
          if index > 0 {
            writer.fixed(crate::domain::js_literal::list_separator::LIST_SEPARATOR);
          }
          crate::domain::ts_module::expr_printer::print_expr(writer, arg, projection);
        }
        writer.token(crate::domain::ts_module::token::Token::CloseParen);
        writer.token(crate::domain::ts_module::token::Token::Semicolon);
        writer.newline();
        for stmt in &made.body {
          crate::domain::ts_module::stmt_printer::print_stmt(writer, stmt, projection);
          writer.newline();
        }
        writer.dedent();
        writer.token(crate::domain::ts_module::token::Token::CloseBrace);
      }
      std::option::Option::None => {
        crate::domain::ts_module::block_printer::print_block(writer, &made.body, projection)
      }
    }
    writer.newline();
  }
  for method in declared.methods() {
    if method.is_static {
      writer.token(crate::domain::ts_module::token::Token::Static);
      writer.space();
    }
    if method.is_async {
      writer.token(crate::domain::ts_module::token::Token::Async);
      writer.space();
    }
    writer.member_name(&method.name);
    crate::domain::ts_module::expr_printer::print_signature(
      writer,
      &method.params,
      method.returns.as_ref(),
      projection,
    );
    writer.space();
    crate::domain::ts_module::block_printer::print_block(writer, &method.body, projection);
    writer.newline();
  }
  for body in declared.static_blocks() {
    writer.token(crate::domain::ts_module::token::Token::Static);
    writer.space();
    crate::domain::ts_module::block_printer::print_block(writer, body, projection);
    writer.newline();
  }
  writer.dedent();
  writer.token(crate::domain::ts_module::token::Token::CloseBrace);
}

#[cfg(test)]
mod tests {
  fn ident(text: &str) -> crate::domain::js_literal::js_ident::JsIdent {
    match crate::domain::js_literal::js_ident::JsIdent::new(text) {
      std::result::Result::Ok(ident) => ident,
      std::result::Result::Err(refusal) => std::panic!("fixture name {text:?}: {refusal}"),
    }
  }

  fn member(text: &str) -> crate::domain::ts_module::member_name::MemberName {
    match crate::domain::ts_module::member_name::MemberName::new(text) {
      std::result::Result::Ok(name) => name,
      std::result::Result::Err(refusal) => std::panic!("fixture member {text:?}: {refusal}"),
    }
  }

  fn printed(
    declared: &crate::domain::ts_module::class_decl::ClassDecl,
    projection: crate::domain::ts_module::projection::Projection,
  ) -> std::string::String {
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    );
    super::print_class(&mut writer, declared, projection);
    writer.finish()
  }

  fn class(
    name: &str,
    extends: std::option::Option<crate::domain::ts_module::expr::Expr>,
    fields: std::vec::Vec<crate::domain::ts_module::class_field::ClassField>,
    constructor: std::option::Option<crate::domain::ts_module::class_constructor::ClassConstructor>,
    methods: std::vec::Vec<crate::domain::ts_module::class_method::ClassMethod>,
  ) -> crate::domain::ts_module::class_decl::ClassDecl {
    match crate::domain::ts_module::class_decl::ClassDecl::new(
      ident(name),
      extends,
      fields,
      constructor,
      methods,
    ) {
      std::result::Result::Ok(declared) => declared,
      std::result::Result::Err(refusal) => std::panic!("fixture class {name}: {refusal}"),
    }
  }

  #[test]
  fn a_class_prints_fields_then_its_constructor_then_methods_with_types_only_in_typescript() {
    // Test: a derived class with a typed static field that has a value, a typed instance field with none, a
    // constructor that calls `super(x, 1)` and assigns `this.x`, and a static async method with a return type
    // prints each member on its own line in that order, the annotations in TypeScript only; a base looser than a
    // call is grouped; an empty class, base or derived, is `{}`.
    // Justification: the JavaScript is the TypeScript with the types erased and nothing else changed; a field
    // always ends with `;`, and the super call opens the constructor's body, where the language needs it.
    let number = crate::domain::ts_module::types::TsType::Number;
    let either = crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::Or,
      crate::domain::ts_module::expr::Expr::ident(ident("a")),
      crate::domain::ts_module::expr::Expr::ident(ident("b")),
    );
    let this_x = crate::domain::ts_module::reference::Reference::member(
      crate::domain::ts_module::expr::Expr::This,
      member("x"),
    );
    let point = class(
      "Point",
      std::option::Option::Some(either),
      std::vec![
        crate::domain::ts_module::class_field::ClassField {
          name: member("origin"),
          is_static: true,
          ty: std::option::Option::Some(number.clone()),
          init: std::option::Option::Some(crate::domain::ts_module::expr::Expr::number(0.0)),
        },
        crate::domain::ts_module::class_field::ClassField {
          name: member("x"),
          is_static: false,
          ty: std::option::Option::Some(number.clone()),
          init: std::option::Option::None,
        },
      ],
      std::option::Option::Some(
        crate::domain::ts_module::class_constructor::ClassConstructor {
          params: std::vec![crate::domain::ts_module::binding::Binding::typed(
            ident("x"),
            number.clone()
          )],
          super_args: std::option::Option::Some(std::vec![
            crate::domain::ts_module::expr::Expr::ident(ident("x")),
            crate::domain::ts_module::expr::Expr::number(1.0),
          ]),
          body: std::vec![crate::domain::ts_module::stmt::Stmt::Expression(
            crate::domain::ts_module::expr::Expr::assign(
              this_x,
              crate::domain::ts_module::expr::Expr::ident(ident("x"))
            ),
          )],
        },
      ),
      std::vec![crate::domain::ts_module::class_method::ClassMethod {
        name: member("at"),
        is_static: true,
        is_async: true,
        params: std::vec![],
        returns: std::option::Option::Some(crate::domain::ts_module::types::TsType::Void),
        body: std::vec![],
      }],
    );
    std::assert_eq!(
      printed(
        &point,
        crate::domain::ts_module::projection::Projection::TypeScript
      ),
      "class Point extends (a || b) {\n  static origin: number = 0;\n  x: number;\n  constructor(x: number) {\n    super(x, 1);\n    this.x = x;\n  }\n  static async at(): void {}\n}"
    );
    std::assert_eq!(
      printed(
        &point,
        crate::domain::ts_module::projection::Projection::JavaScript
      ),
      "class Point extends (a || b) {\n  static origin = 0;\n  x;\n  constructor(x) {\n    super(x, 1);\n    this.x = x;\n  }\n  static async at() {}\n}"
    );
    let base = class(
      "A",
      std::option::Option::None,
      std::vec![],
      std::option::Option::None,
      std::vec![],
    );
    let derived = class(
      "B",
      std::option::Option::Some(crate::domain::ts_module::expr::Expr::call(
        crate::domain::ts_module::expr::Expr::ident(ident("make")),
        std::vec![],
      )),
      std::vec![],
      std::option::Option::None,
      std::vec![],
    );
    for projection in [
      crate::domain::ts_module::projection::Projection::TypeScript,
      crate::domain::ts_module::projection::Projection::JavaScript,
    ] {
      std::assert_eq!(printed(&base, projection), "class A {}");
      std::assert_eq!(printed(&derived, projection), "class B extends make() {}");
    }
  }
}
