//! A statement printed: `const`, `let`, an expression, `if`/`else`, `return`, a block.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts and the house layout). `print_stmt`
//! writes one statement without its line break (the enclosing block writes that, `block_printer`).
//! Every statement except a block and an `if` ends with `;`, and a `return`'s value starts on the
//! `return` line (a line break after `return` is an automatic semicolon).
//!
//! STATEMENT HEADS. Two guards. An expression statement whose expression is a bare string literal is
//! printed in parentheses, so it is never a directive (`'use strict'`). And an expression statement whose
//! printed text BEGINS with `{` is wrapped whole, so it is never a block (`({}.b);`): the writer takes a
//! mark before the expression, and if the text written since it begins with `{`, wraps it. The first
//! token decides, so the rule needs no copy of the expression printer's precedence logic. Those are the
//! statement-head guards the model needs. TypeScript also reads a statement that starts with `type`, `interface`, `module`,
//! `namespace`, `using`, `declare`, `abstract`, `async` or `global` as the start of a declaration
//! when the next token on the same line is an identifier (after `module`/`namespace` also a string,
//! after `global` also `{`; `isStartOfDeclaration`). No node here can put any of those right after a
//! leading name: a name is followed only by `.`, `(`, `=`, `?` (a conditional), a binary operator (a punctuator or the
//! reserved word `instanceof`), `,`, `)` or `;`, and an `as` assertion prints inside its own parentheses. So such a statement always
//! prints as the expression it is (a test pins three).
//!
//! Revision History
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): NEW leaf, one item per file:
//!   `print_stmt` and its private helpers moved here from `printer.rs` with their tests (`print_block`
//!   calls it, so it is crate-visible and needs its own leaf). The directive guard no longer looks
//!   through a type assertion (the node is gone); the statement-head reasoning above is new, and a
//!   test pins statements led by contextual keywords. Fixture nouns are neutral (`media`, `OPEN`).
//! - 2026-10-20T00:00:00Z @AI(PRD-608-EXT ONS-6, the verify-card seam): an expression statement led by
//!   an object literal is parenthesized like the bare-string directive (a `{` at a statement head is
//!   a block); one test pins it.
//! - 2026-10-23T18:41:00Z @AI(typewright-v1 P1): `print_declaration` is crate-visible, because an
//!   `export const` / `export let` is the same declaration behind `export ` (`module_item_printer`).
//! - 2026-10-24T00:40:00Z @AI(typewright-v1 P2): the object-literal guard looks at the statement's FIRST
//!   TOKEN, not at whether the expression is an object: an expression statement whose printed text begins
//!   with `{` is wrapped whole (`({}.b);`). The ONS-6 guard parenthesized only `Expr::Object` itself, so
//!   `{}.b;` printed as a block and `{} + 1;` as a block then a unary plus (a different program). Found by
//!   the generated-program check; the whole-object output is byte-identical (`({ ok: true });`).
//! - 2026-10-24T19:55:00Z @AI(typewright-v1 P1): `Stmt::HtmlSink` prints as the expression statement of
//!   `HtmlSinkWrite::as_untyped_expr`, so a typed sink write is byte-identical to the untyped form.
//! - 2026-11-01T15:16:20Z @AI(typewright-v1 P11 step A1): the statement-head paragraph now lists `?` among what can follow a leading name (a
//!   conditional), and one test pins three such statements; no existing test or expectation changed.
//! - 2026-11-01T18:28:33Z @AI(typewright-v1 P11 step A1, step 10): its 2 `space, token, space` site(s) call `ScriptWriter::spaced`; no printed byte changes.
//! - 2026-11-15T02:05:00Z @AI(typewright-v1 TW-11 S1, L11): the `Stmt::Comment` arm, printed by `comment_printer`.
//! - 2026-11-15T03:40:00Z @AI(typewright-v1 TW-11 S1, L1): the `Stmt::Function` arm, printed by `function_decl_printer`.
//! - 2026-11-17T19:00:00Z @AI(typewright-v1 TW-11 L7): the arms for `Throw`, `Try`, `ForOf`, `While`, `Break` and `Continue`, with byte pins.
//! - 2026-11-18T00:00:00Z @AI(typewright-v1 TW-11 L7): the `Switch` arm, `print_switch`, and its byte pins.
//! - 2026-11-18T02:00:00Z @AI(typewright-v1 TW-11 L10): the statement-head paragraph says an `as` assertion is parenthesized (it no longer says there is no `as` node).
//! - 2026-11-18T02:30:00Z @AI(typewright-v1 TW-11 L8): the `Stmt::Class` arm, printed by `class_printer`.
//! - 2026-11-18T13:30:00Z @AI(typewright-v1 TW-11 L8, destructuring): `ConstPattern` and `LetPattern` print `keyword pattern[: Type] = init;` through `pattern_printer` and the one annotation slot.
//! - 2026-11-18T19:46:00Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's rulings "Always" and "Per-script, closure-held"): `Stmt::HtmlSink` prints `HtmlSinkWrite::as_printed_expr`, its markup through the script's Trusted Types wrapper; where no wrapper is declared at the script's top (a fragment, a markup expression) the write is a block that declares its own. The sink byte pins are re-pinned on the owner's card text ("This crate's sink pins are re-pinned in that commit").
//! - 2026-11-20T04:25:56Z @AI(typewright-v1 TW-10 E2, the capability audit, on the owner's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): `Stmt::CrossingFunction` prints as `Stmt::Function` does; the directive check reads a statement's expression through `Expr::bare`, so a marked string is grouped as a bare one is.
//! - 2026-11-20T05:11:40Z @AI(typewright-v1 TW-10 E2): one test, a crossing function printing as its declaration and a marked string grouped as a bare one.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): every printer here takes a statement in any vocabulary; `Stmt::HtmlSink` prints `Vocabulary::sink_expr` with its markup through `html_sink::wrapped_markup`, and where no wrapper is in scope, a block the wrapper leads (`block_printer::print_led_block`); a `try`'s rest is read by variant, its `catch` by `print_catch`, because `TryRest::CatchFinally` holds a `Page` clause in every vocabulary; no printed byte changes.
//! - 2026-11-20T18:07:51Z @AI(typewright-v1 TW-10 E8, on the owner's ruling "Fix it now"): `TryRest::CatchFinally` holds a `CatchClause<V>`, so a `try`'s rest is read through `TryRest::catch` and `TryRest::finally` again and `print_catch` is folded back into the `Try` arm; no printed byte changes.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-5, on the owner's ruling "One reductive landing first"): test only: `each_html_sink_write_prints_as_the_ordinary_assignment_or_call` loses its `document.write` row with the deleted variant (edited with the owner's permission); no printed byte changes.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-11-28T20:39:28Z @AI(typewright-v1 iteration landing I4, on the owner's ruling "Replace with a match"): print match arms through the switch layout.
//! - 2026-11-28T22:33:37Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): use checked names for loop items and catch parameters.
//! - 2026-11-29T00:23:23Z @AI(typewright-v1 retiring Switch, on the owner's ruling "Retire it now (Recommended)"): the `Switch` arm and its byte-pin test are deleted. `print_switch` now prints only `Match`; a new last test pins a match with no fallback, with only a fallback and with neither, the shapes the deleted test pinned.
//! - 2026-12-03T21:20:23Z @AI(typewright-v1 G7, on the owner's ruling "Local, first in IIFE (Recommended)"): Carry local data declarations through both projections.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Writes one statement, without its line break (the enclosing block writes that).
pub(crate) fn print_stmt<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  stmt: &crate::domain::ts_module::stmt::Stmt<V>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  match stmt {
    crate::domain::ts_module::stmt::Stmt::LocalInterface(declared) => {
      crate::domain::ts_module::interface_printer::print_interface(writer, declared)
    }
    crate::domain::ts_module::stmt::Stmt::LocalAlias(declared) => {
      writer.token(crate::domain::ts_module::token::Token::TypeKeyword);
      writer.space();
      writer.ident(declared.name().ident());
      writer.spaced(crate::domain::ts_module::token::Token::Assign);
      crate::domain::ts_module::type_printer::print_type(writer, declared.aliased());
      writer.token(crate::domain::ts_module::token::Token::Semicolon);
    }
    crate::domain::ts_module::stmt::Stmt::Const { binding, init } => {
      let keyword = crate::domain::ts_module::token::Token::Const;
      let init = std::option::Option::Some(init);
      print_declaration(writer, keyword, binding, init, projection)
    }
    crate::domain::ts_module::stmt::Stmt::Let { binding, init } => {
      let keyword = crate::domain::ts_module::token::Token::Let;
      print_declaration(writer, keyword, binding, init.as_ref(), projection)
    }
    crate::domain::ts_module::stmt::Stmt::Expression(expr) => {
      print_expression_stmt(writer, expr, projection)
    }
    crate::domain::ts_module::stmt::Stmt::If {
      test,
      consequent,
      alternate,
    } => print_if(writer, test, consequent, alternate.as_deref(), projection),
    crate::domain::ts_module::stmt::Stmt::Return(value) => {
      writer.token(crate::domain::ts_module::token::Token::Return);
      if let std::option::Option::Some(expr) = value {
        writer.space();
        crate::domain::ts_module::expr_printer::print_expr(writer, expr, projection);
      }
      writer.token(crate::domain::ts_module::token::Token::Semicolon);
    }
    crate::domain::ts_module::stmt::Stmt::Block(stmts) => {
      crate::domain::ts_module::block_printer::print_block(writer, stmts, projection)
    }
    crate::domain::ts_module::stmt::Stmt::HtmlSink(write) => {
      writer.note_sink();
      let printed = V::sink_expr(
        write,
        crate::domain::ts_module::html_sink::wrapped_markup::<V>,
      );
      if writer.wrapper_in_scope() {
        print_expression_stmt(writer, &printed, projection)
      } else {
        // The wrapper is built in `Page` whatever the write's vocabulary: it holds no host position.
        crate::domain::ts_module::block_printer::print_led_block(
          writer,
          std::option::Option::Some(
            &crate::domain::ts_module::trusted_types_prelude::trusted_types_prelude(),
          ),
          &[crate::domain::ts_module::stmt::Stmt::Expression(printed)],
          projection,
        )
      }
    }
    crate::domain::ts_module::stmt::Stmt::Comment(comment) => {
      crate::domain::ts_module::comment_printer::print_comment(writer, comment)
    }
    // A crossing function prints as the declaration alone: the mark changes no byte.
    crate::domain::ts_module::stmt::Stmt::Function(declared)
    | crate::domain::ts_module::stmt::Stmt::CrossingFunction {
      function: declared, ..
    } => crate::domain::ts_module::function_decl_printer::print_function_decl(
      writer, declared, projection,
    ),
    crate::domain::ts_module::stmt::Stmt::Throw(value) => {
      writer.token(crate::domain::ts_module::token::Token::Throw);
      writer.space();
      crate::domain::ts_module::expr_printer::print_expr(writer, value, projection);
      writer.token(crate::domain::ts_module::token::Token::Semicolon);
    }
    crate::domain::ts_module::stmt::Stmt::Try { block, rest } => {
      writer.token(crate::domain::ts_module::token::Token::Try);
      writer.space();
      crate::domain::ts_module::block_printer::print_block(writer, block, projection);
      if let std::option::Option::Some(clause) = rest.catch() {
        writer.spaced(crate::domain::ts_module::token::Token::Catch);
        if let std::option::Option::Some(param) = &clause.param {
          writer.token(crate::domain::ts_module::token::Token::OpenParen);
          writer.name(param);
          writer.token(crate::domain::ts_module::token::Token::CloseParen);
          writer.space();
        }
        crate::domain::ts_module::block_printer::print_block(writer, &clause.body, projection);
      }
      if let std::option::Option::Some(body) = rest.finally() {
        writer.spaced(crate::domain::ts_module::token::Token::Finally);
        crate::domain::ts_module::block_printer::print_block(writer, body, projection);
      }
    }
    crate::domain::ts_module::stmt::Stmt::ForOf {
      item,
      iterable,
      body,
    } => {
      writer.token(crate::domain::ts_module::token::Token::For);
      writer.space();
      writer.token(crate::domain::ts_module::token::Token::OpenParen);
      writer.token(crate::domain::ts_module::token::Token::Const);
      writer.space();
      writer.name(item);
      writer.spaced(crate::domain::ts_module::token::Token::Of);
      crate::domain::ts_module::expr_printer::print_expr(writer, iterable, projection);
      writer.token(crate::domain::ts_module::token::Token::CloseParen);
      writer.space();
      crate::domain::ts_module::block_printer::print_block(writer, body, projection);
    }
    crate::domain::ts_module::stmt::Stmt::While { test, body } => {
      writer.token(crate::domain::ts_module::token::Token::While);
      writer.space();
      writer.token(crate::domain::ts_module::token::Token::OpenParen);
      crate::domain::ts_module::expr_printer::print_expr(writer, test, projection);
      writer.token(crate::domain::ts_module::token::Token::CloseParen);
      writer.space();
      crate::domain::ts_module::block_printer::print_block(writer, body, projection);
    }
    crate::domain::ts_module::stmt::Stmt::Break => {
      writer.token(crate::domain::ts_module::token::Token::Break);
      writer.token(crate::domain::ts_module::token::Token::Semicolon);
    }
    crate::domain::ts_module::stmt::Stmt::Continue => {
      writer.token(crate::domain::ts_module::token::Token::Continue);
      writer.token(crate::domain::ts_module::token::Token::Semicolon);
    }
    crate::domain::ts_module::stmt::Stmt::Match { subject, arms } => {
      print_switch(writer, subject, arms.cases(), arms.otherwise(), projection)
    }
    crate::domain::ts_module::stmt::Stmt::Class(declared) => {
      crate::domain::ts_module::class_printer::print_class(writer, declared, projection)
    }
    crate::domain::ts_module::stmt::Stmt::ConstPattern {
      pattern,
      annotation,
      init,
    } => {
      let keyword = crate::domain::ts_module::token::Token::Const;
      print_pattern_declaration(
        writer,
        keyword,
        pattern,
        annotation.as_ref(),
        init,
        projection,
      )
    }
    crate::domain::ts_module::stmt::Stmt::LetPattern {
      pattern,
      annotation,
      init,
    } => {
      let keyword = crate::domain::ts_module::token::Token::Let;
      print_pattern_declaration(
        writer,
        keyword,
        pattern,
        annotation.as_ref(),
        init,
        projection,
      )
    }
  }
}

/// Writes `keyword pattern[: Type] = init;`, the annotation in the TypeScript projection only.
fn print_pattern_declaration<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  keyword: crate::domain::ts_module::token::Token,
  pattern: &crate::domain::ts_module::destructuring::Destructuring<V>,
  annotation: std::option::Option<&crate::domain::ts_module::types::TsType<V>>,
  init: &crate::domain::ts_module::expr::Expr<V>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  writer.token(keyword);
  writer.space();
  crate::domain::ts_module::pattern_printer::print_pattern(writer, pattern.pattern(), projection);
  crate::domain::ts_module::annotation_printer::print_annotation(writer, annotation, projection);
  writer.spaced(crate::domain::ts_module::token::Token::Assign);
  crate::domain::ts_module::expr_printer::print_expr(writer, init, projection);
  writer.token(crate::domain::ts_module::token::Token::Semicolon);
}

/// Writes `keyword binding;` or `keyword binding = init;`.
pub(crate) fn print_declaration<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  keyword: crate::domain::ts_module::token::Token,
  binding: &crate::domain::ts_module::binding::Binding<V>,
  init: std::option::Option<&crate::domain::ts_module::expr::Expr<V>>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  writer.token(keyword);
  writer.space();
  crate::domain::ts_module::binding_printer::print_binding(writer, binding, projection);
  if let std::option::Option::Some(value) = init {
    writer.spaced(crate::domain::ts_module::token::Token::Assign);
    crate::domain::ts_module::expr_printer::print_expr(writer, value, projection);
  }
  writer.token(crate::domain::ts_module::token::Token::Semicolon);
}

/// Writes `expr;`, grouping a bare string literal so the statement is never a directive prologue
/// (the module documentation explains why no other statement head needs a guard).
fn print_expression_stmt<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  expr: &crate::domain::ts_module::expr::Expr<V>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  let directive_like = std::matches!(
    expr.bare(),
    crate::domain::ts_module::expr::Expr::Literal(
      crate::domain::ts_module::literal::Literal::String(_)
    )
  );
  let mark = writer.mark();
  if directive_like {
    writer.token(crate::domain::ts_module::token::Token::OpenParen);
  }
  crate::domain::ts_module::expr_printer::print_expr(writer, expr, projection);
  if directive_like {
    writer.token(crate::domain::ts_module::token::Token::CloseParen);
  } else if writer.begins_with_since(mark, '{') {
    // A statement may not BEGIN with `{`: that reads as a block. The first token is what matters, not
    // whether the whole expression is an object literal (`{}.b`, `{} + 1`, `{}.m()`, `{ k: 1 }.x = 2`).
    writer.parenthesize_since(mark);
  }
  writer.token(crate::domain::ts_module::token::Token::Semicolon);
}

/// Writes `if (test) { … }`, then ` else { … }` when there is an alternate.
fn print_if<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  test: &crate::domain::ts_module::expr::Expr<V>,
  consequent: &[crate::domain::ts_module::stmt::Stmt<V>],
  alternate: std::option::Option<&[crate::domain::ts_module::stmt::Stmt<V>]>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  writer.token(crate::domain::ts_module::token::Token::If);
  writer.space();
  writer.token(crate::domain::ts_module::token::Token::OpenParen);
  crate::domain::ts_module::expr_printer::print_expr(writer, test, projection);
  writer.token(crate::domain::ts_module::token::Token::CloseParen);
  writer.space();
  crate::domain::ts_module::block_printer::print_block(writer, consequent, projection);
  if let std::option::Option::Some(otherwise) = alternate {
    writer.spaced(crate::domain::ts_module::token::Token::Else);
    crate::domain::ts_module::block_printer::print_block(writer, otherwise, projection);
  }
}

/// Writes `switch (discriminant) {`, one `case test: { … }` line per case, then `default: { … }` when there
/// is one, and `}`. A `switch` with neither prints `switch (discriminant) {}`.
fn print_switch<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  discriminant: &crate::domain::ts_module::expr::Expr<V>,
  cases: &[crate::domain::ts_module::switch_case::SwitchCase<V>],
  default: std::option::Option<&[crate::domain::ts_module::stmt::Stmt<V>]>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  writer.token(crate::domain::ts_module::token::Token::Switch);
  writer.space();
  writer.token(crate::domain::ts_module::token::Token::OpenParen);
  crate::domain::ts_module::expr_printer::print_expr(writer, discriminant, projection);
  writer.token(crate::domain::ts_module::token::Token::CloseParen);
  writer.space();
  writer.token(crate::domain::ts_module::token::Token::OpenBrace);
  if cases.is_empty() && default.is_none() {
    writer.token(crate::domain::ts_module::token::Token::CloseBrace);
    return;
  }
  writer.newline();
  writer.indent();
  for case in cases {
    writer.token(crate::domain::ts_module::token::Token::Case);
    writer.space();
    crate::domain::ts_module::expr_printer::print_expr(writer, &case.test, projection);
    writer.token(crate::domain::ts_module::token::Token::Colon);
    writer.space();
    crate::domain::ts_module::block_printer::print_block(writer, &case.body, projection);
    writer.newline();
  }
  if let std::option::Option::Some(body) = default {
    writer.token(crate::domain::ts_module::token::Token::Default);
    writer.token(crate::domain::ts_module::token::Token::Colon);
    writer.space();
    crate::domain::ts_module::block_printer::print_block(writer, body, projection);
    writer.newline();
  }
  writer.dedent();
  writer.token(crate::domain::ts_module::token::Token::CloseBrace);
}

#[cfg(test)]
mod tests {
  /// A string carrying every D5 hazard class: the house quote, a backslash, `</script`, `<!--`,
  /// U+2028, U+2029 and a newline.
  const HAZARD: &str = "it's \\ </script> <!-- \u{2028}\u{2029}\n";

  /// `HAZARD` as the one encoder prints it in the house (single) quote.
  const ENCODED: &str = "'it\\'s \\\\ \\u003c/script> \\u003c!-- \\u2028\\u2029\\n'";

  /// A checked name.
  fn ident(text: &str) -> crate::domain::js_literal::js_ident::JsIdent {
    match crate::domain::js_literal::js_ident::JsIdent::new(text) {
      std::result::Result::Ok(ident) => ident,
      std::result::Result::Err(refusal) => std::panic!("fixture name {text:?}: {refusal}"),
    }
  }

  /// A read of a checked name.
  fn name(text: &str) -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::ident(ident(text))
  }

  /// An object literal of `entries`.
  fn object(
    entries: std::vec::Vec<(&str, crate::domain::ts_module::expr::Expr)>,
  ) -> crate::domain::ts_module::expr::Expr {
    match crate::domain::ts_module::expr::Expr::object(entries) {
      std::result::Result::Ok(expr) => expr,
      std::result::Result::Err(refusal) => std::panic!("fixture object: {refusal}"),
    }
  }

  /// The member name `text`.
  fn property(text: &str) -> crate::domain::ts_module::member_name::MemberName {
    match crate::domain::ts_module::member_name::MemberName::new(text) {
      std::result::Result::Ok(member) => member,
      std::result::Result::Err(refusal) => std::panic!("fixture member {text:?}: {refusal}"),
    }
  }

  /// The DOM type `interface`.
  fn dom(
    interface: crate::domain::ts_module::dom_interface::DomInterface,
  ) -> crate::domain::ts_module::types::TsType {
    crate::domain::ts_module::types::TsType::Dom(interface)
  }

  /// `callee()` as a statement.
  fn call_stmt(callee: &str) -> crate::domain::ts_module::stmt::Stmt {
    crate::domain::ts_module::stmt::Stmt::Expression(crate::domain::ts_module::expr::Expr::call(
      name(callee),
      std::vec![],
    ))
  }

  /// `stmt` printed alone in `projection`, inside a script whose Trusted Types wrapper is declared at its top
  /// (as every script that holds a sink write is), so a sink write prints its call of the wrapper.
  fn printed(
    stmt: &crate::domain::ts_module::stmt::Stmt,
    projection: crate::domain::ts_module::projection::Projection,
  ) -> std::string::String {
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    );
    writer.declare_wrapper();
    super::print_stmt(&mut writer, stmt, projection);
    writer.finish()
  }

  /// Asserts `stmt` prints `ts` in TypeScript and `js` in JavaScript.
  fn pins(stmt: &crate::domain::ts_module::stmt::Stmt, ts: &str, js: &str) {
    let typescript = crate::domain::ts_module::projection::Projection::TypeScript;
    let javascript = crate::domain::ts_module::projection::Projection::JavaScript;
    std::assert_eq!(printed(stmt, typescript), ts, "TypeScript of {stmt:?}");
    std::assert_eq!(printed(stmt, javascript), js, "JavaScript of {stmt:?}");
  }

  #[test]
  fn a_const_prints_its_annotation_only_in_typescript() {
    // Test: a typed `const` loses exactly `: Type` in JavaScript; an untyped one prints the same.
    // Justification: the declaration's annotation slot is the only difference between projections.
    let typed = crate::domain::ts_module::stmt::Stmt::Const {
      binding: crate::domain::ts_module::binding::Binding::typed(
        ident("media"),
        crate::domain::ts_module::types::TsType::or_null(dom(
          crate::domain::ts_module::dom_interface::DomInterface::HtmlVideoElement,
        )),
      ),
      init: crate::domain::ts_module::expr::Expr::null(),
    };
    pins(
      &typed,
      "const media: HTMLVideoElement | null = null;",
      "const media = null;",
    );
    let untyped = crate::domain::ts_module::stmt::Stmt::Const {
      binding: crate::domain::ts_module::binding::Binding::untyped(ident("OPEN")),
      init: crate::domain::ts_module::expr::Expr::string("[data-n=\"OPEN\"]"),
    };
    pins(
      &untyped,
      "const OPEN = '[data-n=\"OPEN\"]';",
      "const OPEN = '[data-n=\"OPEN\"]';",
    );
  }

  #[test]
  fn a_let_prints_with_and_without_an_initializer() {
    // Test: `let target: Element;` erases to `let target;`; `let count = 0;` is the same in both.
    // Justification: `let` is the one declaration whose initializer is optional.
    let declared = crate::domain::ts_module::stmt::Stmt::Let {
      binding: crate::domain::ts_module::binding::Binding::typed(
        ident("target"),
        dom(crate::domain::ts_module::dom_interface::DomInterface::Element),
      ),
      init: std::option::Option::None,
    };
    pins(&declared, "let target: Element;", "let target;");
    let counted = crate::domain::ts_module::stmt::Stmt::Let {
      binding: crate::domain::ts_module::binding::Binding::untyped(ident("count")),
      init: std::option::Option::Some(crate::domain::ts_module::expr::Expr::number(0.0)),
    };
    pins(&counted, "let count = 0;", "let count = 0;");
  }

  #[test]
  fn expression_and_return_statements_end_with_a_semicolon() {
    // Test: `refresh();`, `return;`, `return null;` and `return !ready;`.
    // Justification: the printer never relies on automatic semicolon insertion.
    pins(&call_stmt("refresh"), "refresh();", "refresh();");
    let bare = crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::None);
    pins(&bare, "return;", "return;");
    let valued = crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::Some(
      crate::domain::ts_module::expr::Expr::null(),
    ));
    pins(&valued, "return null;", "return null;");
    let negated = crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::Some(
      crate::domain::ts_module::expr::Expr::logical_not(name("ready")),
    ));
    pins(&negated, "return !ready;", "return !ready;");
  }

  #[test]
  fn a_returned_arrow_starts_on_the_return_line() {
    // Test: `return (event: Event): void => {` … `};` keeps the arrow's first token on the
    // `return` line, one space after the keyword, in both projections.
    // Justification: a line break after `return` is an automatic semicolon (the value would be
    // lost), and a keyword glued to its value would be a different token.
    let arrow = crate::domain::ts_module::expr::Expr::arrow(
      std::vec![crate::domain::ts_module::binding::Binding::typed(
        ident("event"),
        dom(crate::domain::ts_module::dom_interface::DomInterface::Event),
      )],
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Void),
      std::vec![call_stmt("refresh")],
    );
    let stmt = crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::Some(arrow));
    pins(
      &stmt,
      "return (event: Event): void => {\n  refresh();\n};",
      "return (event) => {\n  refresh();\n};",
    );
  }

  #[test]
  fn a_bare_string_statement_is_never_a_directive() {
    // Test: an expression statement that is only a string literal prints in parentheses; a string
    // with a member call does not.
    // Justification: `'use strict';` as a body's first statement is a directive that changes the
    // body's semantics; `('use strict');` is an ordinary expression.
    let bare = crate::domain::ts_module::stmt::Stmt::Expression(
      crate::domain::ts_module::expr::Expr::string("use strict"),
    );
    pins(&bare, "('use strict');", "('use strict');");
    let called = crate::domain::ts_module::stmt::Stmt::Expression(
      crate::domain::ts_module::expr::Expr::method_call(
        crate::domain::ts_module::expr::Expr::string("a"),
        match crate::domain::ts_module::member_name::MemberName::new("trim") {
          std::result::Result::Ok(member) => member,
          std::result::Result::Err(refusal) => std::panic!("fixture member: {refusal}"),
        },
        std::vec![],
      ),
    );
    pins(&called, "'a'.trim();", "'a'.trim();");
  }

  #[test]
  fn a_bare_object_statement_is_never_a_block() {
    // Test: `({ ok: true });` — the object literal statement is grouped.
    // Justification: `{ ok: true };` parses as a block holding a labelled statement, not an object.
    let object = match crate::domain::ts_module::expr::Expr::object(std::vec![(
      "ok",
      crate::domain::ts_module::expr::Expr::boolean(true),
    )]) {
      std::result::Result::Ok(expr) => expr,
      std::result::Result::Err(refusal) => std::panic!("fixture object: {refusal}"),
    };
    let stmt = crate::domain::ts_module::stmt::Stmt::Expression(object);
    pins(&stmt, "({ ok: true });", "({ ok: true });");
  }

  #[test]
  fn a_statement_led_by_an_object_literal_is_wrapped_whole() {
    // Test: `{}.b`, `{} + 1`, `{}.m()` and `{ k: 1 }.x = 2` as statements print inside one pair of
    // parentheses: `({}.b);`, `({} + 1);`, `({}.m());`, `({ k: 1 }.x = 2);`.
    // Justification: it is the statement's FIRST TOKEN that matters, not whether the expression IS an
    // object. `{}.b;` is a syntax error (a block, then `.b`), and `{} + 1;` is worse: it parses as an empty
    // block followed by a unary plus, a valid but DIFFERENT program. The generated-program check found
    // `{}.b;` (`tests/suite/printer_roundtrip.rs`); the guard used to test only for a whole-object expression.
    expression_pins(
      crate::domain::ts_module::expr::Expr::member(object(std::vec![]), property("b")),
      "({}.b);",
    );
    expression_pins(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::Add,
        object(std::vec![]),
        crate::domain::ts_module::expr::Expr::number(1.0),
      ),
      "({} + 1);",
    );
    expression_pins(
      crate::domain::ts_module::expr::Expr::method_call(
        object(std::vec![]),
        property("m"),
        std::vec![],
      ),
      "({}.m());",
    );
    expression_pins(
      crate::domain::ts_module::expr::Expr::assign(
        crate::domain::ts_module::reference::Reference::member(
          object(std::vec![(
            "k",
            crate::domain::ts_module::expr::Expr::number(1.0)
          )]),
          property("x"),
        ),
        crate::domain::ts_module::expr::Expr::number(2.0),
      ),
      "({ k: 1 }.x = 2);",
    );
  }

  #[test]
  fn an_object_literal_that_is_not_the_first_token_is_left_alone() {
    // Test: `a.b({})` and `a + {}` as statements print with no added parentheses.
    // Justification: the guard must not over-fire: parentheses are only for a statement that BEGINS with
    // `{`, so an object elsewhere in the expression changes nothing.
    expression_pins(
      crate::domain::ts_module::expr::Expr::method_call(
        name("a"),
        property("b"),
        std::vec![object(std::vec![])],
      ),
      "a.b({});",
    );
    expression_pins(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::Add,
        name("a"),
        object(std::vec![]),
      ),
      "a + {};",
    );
  }

  #[test]
  fn the_wrap_follows_the_indent_and_never_precedes_it() {
    // Test: a statement led by an object, printed one level deep, is `  ({}.b);` (indent, then the
    // parenthesis), in both projections.
    // Justification: the wrap is spliced into the buffer after the fact; a mark taken before the line's
    // indent was written would put the `(` in front of the indentation.
    let stmt = crate::domain::ts_module::stmt::Stmt::Expression(
      crate::domain::ts_module::expr::Expr::member(object(std::vec![]), property("b")),
    );
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    );
    writer.indent();
    super::print_stmt(
      &mut writer,
      &stmt,
      crate::domain::ts_module::projection::Projection::JavaScript,
    );
    std::assert_eq!(writer.finish(), "  ({}.b);");
  }

  /// Asserts the expression statement of `value` prints `text` in both projections.
  fn expression_pins(value: crate::domain::ts_module::expr::Expr, text: &str) {
    pins(
      &crate::domain::ts_module::stmt::Stmt::Expression(value),
      text,
      text,
    );
  }

  #[test]
  fn a_statement_led_by_a_contextual_keyword_stays_an_expression() {
    // Test: `type instanceof Element;`, `namespace = module;` and `declare(abstract);` print the
    // same in both projections, with nothing inserted.
    // Justification: TypeScript starts a declaration at `type`/`namespace`/`declare` only when an
    // identifier follows on the same line; the model can only follow a leading name with `instanceof`
    // (a reserved word, never an identifier), `=`, `(` or `.`, so these stay expressions.
    let instance = crate::domain::ts_module::stmt::Stmt::Expression(
      crate::domain::ts_module::expr::Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::InstanceOf,
        name("type"),
        crate::domain::ts_module::expr::Expr::dom_class(
          crate::domain::ts_module::dom_interface::DomInterface::Element,
        ),
      ),
    );
    pins(
      &instance,
      "type instanceof Element;",
      "type instanceof Element;",
    );
    let assigned = crate::domain::ts_module::stmt::Stmt::Expression(
      crate::domain::ts_module::expr::Expr::assign(
        crate::domain::ts_module::reference::Reference::name(ident("namespace")),
        name("module"),
      ),
    );
    pins(&assigned, "namespace = module;", "namespace = module;");
    let called = crate::domain::ts_module::stmt::Stmt::Expression(
      crate::domain::ts_module::expr::Expr::call(name("declare"), std::vec![name("abstract")]),
    );
    pins(&called, "declare(abstract);", "declare(abstract);");
  }

  #[test]
  fn an_if_prints_empty_blocks_inline_and_an_else_only_when_given() {
    // Test: `if (ready) {}` with no alternate, and `if (ready) {} else {}` with an empty one.
    // Justification: `None` and `Some(empty)` are different values and must print differently.
    let no_else = crate::domain::ts_module::stmt::Stmt::If {
      test: name("ready"),
      consequent: std::vec![],
      alternate: std::option::Option::None,
    };
    pins(&no_else, "if (ready) {}", "if (ready) {}");
    let empty_else = crate::domain::ts_module::stmt::Stmt::If {
      test: name("ready"),
      consequent: std::vec![],
      alternate: std::option::Option::Some(std::vec![]),
    };
    pins(
      &empty_else,
      "if (ready) {} else {}",
      "if (ready) {} else {}",
    );
  }

  #[test]
  fn an_if_else_indents_each_body_one_level() {
    // Test: `if (ready) {` / `  return;` / `} else {` / `  refresh();` / `}`.
    // Justification: the house layout puts each statement on its own line one level deeper.
    let stmt = crate::domain::ts_module::stmt::Stmt::If {
      test: name("ready"),
      consequent: std::vec![crate::domain::ts_module::stmt::Stmt::Return(
        std::option::Option::None
      )],
      alternate: std::option::Option::Some(std::vec![call_stmt("refresh")]),
    };
    let expected = "if (ready) {\n  return;\n} else {\n  refresh();\n}";
    pins(&stmt, expected, expected);
  }

  #[test]
  fn nested_blocks_indent_once_per_level() {
    // Test: a block holding a block holding `return;` indents the return twice; `{}` when empty.
    // Justification: the indent is the writer's depth, opened and closed by each block.
    let inner = crate::domain::ts_module::stmt::Stmt::Block(std::vec![
      crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::None)
    ]);
    let outer = crate::domain::ts_module::stmt::Stmt::Block(std::vec![inner]);
    pins(
      &outer,
      "{\n  {\n    return;\n  }\n}",
      "{\n  {\n    return;\n  }\n}",
    );
    let empty = crate::domain::ts_module::stmt::Stmt::Block(std::vec![]);
    pins(&empty, "{}", "{}");
  }

  #[test]
  fn every_statement_string_path_carries_the_d5_hazards_encoded() {
    // Test: the hazard string as a `const` and a `let` initializer, a returned value, an `if` test
    // and a whole expression statement prints as exactly the encoder's literal.
    // Justification: plan D5: every string literal goes through the one encoder, whatever the path.
    let hazard = || crate::domain::ts_module::expr::Expr::string(HAZARD);
    let binding = || crate::domain::ts_module::binding::Binding::untyped(ident("value"));
    let cases = [
      (
        crate::domain::ts_module::stmt::Stmt::Const {
          binding: binding(),
          init: hazard(),
        },
        ["const value = ", ENCODED, ";"].concat(),
      ),
      (
        crate::domain::ts_module::stmt::Stmt::Let {
          binding: binding(),
          init: std::option::Option::Some(hazard()),
        },
        ["let value = ", ENCODED, ";"].concat(),
      ),
      (
        crate::domain::ts_module::stmt::Stmt::Return(std::option::Option::Some(hazard())),
        ["return ", ENCODED, ";"].concat(),
      ),
      (
        crate::domain::ts_module::stmt::Stmt::If {
          test: hazard(),
          consequent: std::vec![],
          alternate: std::option::Option::None,
        },
        ["if (", ENCODED, ") {}"].concat(),
      ),
      (
        crate::domain::ts_module::stmt::Stmt::Expression(hazard()),
        ["(", ENCODED, ");"].concat(),
      ),
    ];
    for (stmt, expected) in &cases {
      pins(stmt, expected, expected);
      std::assert!(!expected.contains('\n') && !expected.contains('\u{2028}'));
    }
  }

  /// A trusted constant, which the fixtures below only build from markup the type accepts.
  fn trusted(markup: &str) -> crate::domain::ts_module::html_sink::TrustedHtml {
    match crate::domain::ts_module::html_sink::TrustedHtml::constant(markup) {
      std::result::Result::Ok(html) => html,
      std::result::Result::Err(refusal) => std::panic!("fixture markup {markup:?}: {refusal}"),
    }
  }

  #[test]
  fn each_html_sink_write_prints_as_the_ordinary_assignment_or_call() {
    // Test: the three sink writes print `box.innerHTML = typewright$html('...');`,
    // `box.outerHTML = typewright$html('...');` and `box.insertAdjacentHTML('afterbegin', typewright$html('...'));`,
    // identically in TypeScript and JavaScript (re-pinned for Trusted Types on the owner's card text, 2026-11-18: the
    // markup goes through the script's wrapper).
    // Justification: the sink node exists to be typed, not to look different: every reader of the printed
    // program (the oracle, the digest, Boa) must see an ordinary program, and the erasure invariant (the
    // JavaScript projection equals the TypeScript one with annotations removed) holds trivially.
    let write = |sink: crate::domain::ts_module::html_sink::HtmlSinkWrite| {
      crate::domain::ts_module::stmt::Stmt::HtmlSink(sink)
    };
    let html = || trusted("<b>x</b>");
    pins(
      &write(
        crate::domain::ts_module::html_sink::HtmlSinkWrite::InnerHtml {
          target: name("box"),
          html: html(),
        },
      ),
      "box.innerHTML = typewright$html('<b>x</b>');",
      "box.innerHTML = typewright$html('<b>x</b>');",
    );
    pins(
      &write(
        crate::domain::ts_module::html_sink::HtmlSinkWrite::OuterHtml {
          target: name("box"),
          html: html(),
        },
      ),
      "box.outerHTML = typewright$html('<b>x</b>');",
      "box.outerHTML = typewright$html('<b>x</b>');",
    );
    pins(
      &write(
        crate::domain::ts_module::html_sink::HtmlSinkWrite::InsertAdjacentHtml {
          target: name("box"),
          position: crate::domain::vectors::host::adjacent_position::AdjacentPosition::AfterBegin,
          html: html(),
        },
      ),
      "box.insertAdjacentHTML('afterbegin', typewright$html('<b>x</b>'));",
      "box.insertAdjacentHTML('afterbegin', typewright$html('<b>x</b>'));",
    );
  }

  #[test]
  fn each_adjacent_position_prints_its_own_word() {
    // Test: all four positions print as the lower-case word the standard defines.
    // Justification: the position selects where the markup lands; printing the wrong word would move the
    // write without any test of the markup noticing.
    for position in crate::domain::vectors::host::adjacent_position::AdjacentPosition::ALL {
      let stmt = crate::domain::ts_module::stmt::Stmt::HtmlSink(
        crate::domain::ts_module::html_sink::HtmlSinkWrite::InsertAdjacentHtml {
          target: name("box"),
          position,
          html: trusted("x"),
        },
      );
      let expected = std::format!(
        "box.insertAdjacentHTML('{}', typewright$html('x'));",
        position.js_name()
      );
      pins(&stmt, &expected, &expected);
    }
  }

  #[test]
  fn sink_markup_goes_through_the_one_encoder() {
    // Test: markup holding `</script`, `<!--`, a quote and a backslash prints with the encoder's escapes,
    // so the printed literal holds no `<script` or `<!--` and ends where it should.
    // Justification: escaping for a medium that compiles belongs to the generator (ch15 §527). A sink
    // node that wrote its markup around the encoder would reopen exactly the hole the encoder closes.
    let stmt = crate::domain::ts_module::stmt::Stmt::HtmlSink(
      crate::domain::ts_module::html_sink::HtmlSinkWrite::InnerHtml {
        target: name("box"),
        html: trusted("a</script>b<!--c'd\\e"),
      },
    );
    let printed = printed(
      &stmt,
      crate::domain::ts_module::projection::Projection::JavaScript,
    );
    std::assert_eq!(
      printed,
      "box.innerHTML = typewright$html('a\\u003c/script>b\\u003c!--c\\'d\\\\e');"
    );
    std::assert!(!printed.contains("</script") && !printed.contains("<!--"));
  }

  #[test]
  fn a_sink_target_that_is_not_a_simple_name_keeps_its_grouping() {
    // Test: a target that is an addition prints in parentheses (`(a + b).innerHTML = ...`), and a target
    // that is an object literal makes the whole statement parenthesized.
    // Justification: the sink reuses the expression printer's member access, so its precedence and its
    // statement-head guard apply to the target without a second copy of either rule.
    let sum = crate::domain::ts_module::expr::Expr::binary(
      crate::domain::ts_module::binary_op::BinaryOp::Add,
      name("a"),
      name("b"),
    );
    let on_sum = crate::domain::ts_module::stmt::Stmt::HtmlSink(
      crate::domain::ts_module::html_sink::HtmlSinkWrite::InnerHtml {
        target: sum,
        html: trusted("x"),
      },
    );
    pins(
      &on_sum,
      "(a + b).innerHTML = typewright$html('x');",
      "(a + b).innerHTML = typewright$html('x');",
    );
    let on_object = crate::domain::ts_module::stmt::Stmt::HtmlSink(
      crate::domain::ts_module::html_sink::HtmlSinkWrite::InnerHtml {
        target: object(std::vec![]),
        html: trusted("x"),
      },
    );
    pins(
      &on_object,
      "({}.innerHTML = typewright$html('x'));",
      "({}.innerHTML = typewright$html('x'));",
    );
  }

  #[test]
  fn a_statement_led_by_a_contextual_keyword_and_a_conditional_stays_an_expression() {
    // Test: `type ? a : b;`, `async ? declare : abstract;` and a conditional whose test is an object member
    // (`event.target ? a : b;`) print the same in both projections, with nothing inserted.
    // Justification: a conditional can now follow a leading name with `?`. TypeScript starts a declaration at
    // `type`, `async` and the like only when an identifier follows on the same line, and `?` is not one, so these
    // stay expressions; the generated-program check feeds the printed text to a real TypeScript parser.
    let value = |test: crate::domain::ts_module::expr::Expr,
                 consequent: crate::domain::ts_module::expr::Expr,
                 alternate: crate::domain::ts_module::expr::Expr| {
      crate::domain::ts_module::stmt::Stmt::Expression(
        crate::domain::ts_module::expr::Expr::conditional(test, consequent, alternate),
      )
    };
    pins(
      &value(name("type"), name("a"), name("b")),
      "type ? a : b;",
      "type ? a : b;",
    );
    pins(
      &value(name("async"), name("declare"), name("abstract")),
      "async ? declare : abstract;",
      "async ? declare : abstract;",
    );
    let target = crate::domain::ts_module::expr::Expr::member(name("event"), property("target"));
    pins(
      &value(target, name("a"), name("b")),
      "event.target ? a : b;",
      "event.target ? a : b;",
    );
  }
  #[test]
  fn a_throw_and_the_two_jumps_end_with_a_semicolon() {
    // Test: `throw failure;`, `break;` and `continue;`, the same in both projections.
    // Justification: a line break after `throw` is a SyntaxError and after `break` an automatic semicolon,
    // so each is one line that ends in its own semicolon.
    let thrown = crate::domain::ts_module::stmt::Stmt::Throw(name("failure"));
    pins(&thrown, "throw failure;", "throw failure;");
    pins(
      &crate::domain::ts_module::stmt::Stmt::Break,
      "break;",
      "break;",
    );
    pins(
      &crate::domain::ts_module::stmt::Stmt::Continue,
      "continue;",
      "continue;",
    );
  }

  #[test]
  fn a_try_prints_each_of_its_three_forms() {
    // Test: `catch (error)` with `finally`, a `catch` with no parameter, and a `finally` alone.
    // Justification: `catch` and `finally` open on the closing brace's line, and a `catch` with no
    // parameter prints no parentheses; an empty pair there is a SyntaxError.
    let clause =
      |param: std::option::Option<&str>| crate::domain::ts_module::try_rest::CatchClause {
        param: param.map(|text| ident(text).into()),
        body: std::vec![call_stmt("report")],
      };
    let guarded = |rest| crate::domain::ts_module::stmt::Stmt::Try {
      block: std::vec![call_stmt("refresh")],
      rest,
    };
    let both = "try {\n  refresh();\n} catch (error) {\n  report();\n} finally {\n  done();\n}";
    pins(
      &guarded(crate::domain::ts_module::try_rest::TryRest::CatchFinally(
        clause(std::option::Option::Some("error")),
        std::vec![call_stmt("done")],
      )),
      both,
      both,
    );
    let bare = "try {\n  refresh();\n} catch {\n  report();\n}";
    pins(
      &guarded(crate::domain::ts_module::try_rest::TryRest::Catch(clause(
        std::option::Option::None,
      ))),
      bare,
      bare,
    );
    let last = "try {\n  refresh();\n} finally {\n  done();\n}";
    pins(
      &guarded(crate::domain::ts_module::try_rest::TryRest::Finally(
        std::vec![call_stmt("done")],
      )),
      last,
      last,
    );
  }

  #[test]
  fn the_two_loops_print_their_head_and_a_block() {
    // Test: `for (const item of items) { … }` and `while (ready) { … }`, the same in both projections.
    // Justification: the `for`..`of` binding is always `const` and never annotated, so there is nothing
    // to erase; `of` needs a space on both sides or it joins the names around it.
    let each = crate::domain::ts_module::stmt::Stmt::ForOf {
      item: ident("item").into(),
      iterable: name("items"),
      body: std::vec![call_stmt("refresh")],
    };
    let each_text = "for (const item of items) {\n  refresh();\n}";
    pins(&each, each_text, each_text);
    let looped = crate::domain::ts_module::stmt::Stmt::While {
      test: name("ready"),
      body: std::vec![
        call_stmt("refresh"),
        crate::domain::ts_module::stmt::Stmt::Break
      ],
    };
    let looped_text = "while (ready) {\n  refresh();\n  break;\n}";
    pins(&looped, looped_text, looped_text);
  }

  #[test]
  fn a_crossing_function_prints_as_its_declaration_and_a_marked_string_is_still_grouped() {
    // Test: a crossing function with a typed parameter prints byte for byte as the same `Stmt::Function`, in
    // both projections; a marked string statement prints `('use strict');` as the bare one does.
    // Justification: the marks are for the capability audit only (the owner's rulings "Typed crossing marker" and
    // "Stmt marker too"); a directive check that saw the mark would print `'use strict';`, a directive that
    // changes how the whole function body runs.
    let declared = crate::domain::ts_module::function_decl::FunctionDecl::new(
      ident("overlay"),
      std::vec![crate::domain::ts_module::binding::Binding::typed(
        ident("host"),
        dom(crate::domain::ts_module::dom_interface::DomInterface::Element),
      )],
      std::option::Option::None,
      std::vec![call_stmt("paint")],
    );
    let crossing = crate::domain::ts_module::stmt::Stmt::CrossingFunction {
      environment: crate::domain::environment::target_environment::Environment::Page,
      function: declared.clone(),
    };
    let plain = crate::domain::ts_module::stmt::Stmt::Function(declared);
    for projection in [
      crate::domain::ts_module::projection::Projection::TypeScript,
      crate::domain::ts_module::projection::Projection::JavaScript,
    ] {
      std::assert_eq!(printed(&crossing, projection), printed(&plain, projection));
    }
    pins(
      &crossing,
      "function overlay(host: Element) {\n  paint();\n}",
      "function overlay(host) {\n  paint();\n}",
    );
    let marked = crate::domain::ts_module::stmt::Stmt::Expression(
      crate::domain::ts_module::expr::Expr::crossing(
        crate::domain::environment::target_environment::Environment::Page,
        crate::domain::ts_module::expr::Expr::string("use strict"),
      ),
    );
    pins(&marked, "('use strict');", "('use strict');");
  }

  #[test]
  fn each_match_arm_leaves_in_both_projections() {
    // Test: empty and ordinary arms break. Return, throw, break and continue already leave.
    // Justification: a redundant break is unreachable, and a missing one runs another arm.
    type Stmt = crate::domain::ts_module::stmt::Stmt;
    let case = |label, body| crate::domain::ts_module::switch_case::SwitchCase {
      test: name(label),
      body,
    };
    let choice = Stmt::Match {
      subject: name("mode"),
      arms: crate::domain::ts_module::match_arms::MatchArms::new(
        std::vec![
          case("empty", std::vec![]),
          case("done", std::vec![Stmt::Return(None)]),
          case("fail", std::vec![Stmt::Throw(name("error"))]),
          case("stop", std::vec![Stmt::Break]),
          case("again", std::vec![Stmt::Continue]),
          case("work", std::vec![call_stmt("run")]),
        ],
        Some(std::vec![call_stmt("act")]),
      ),
    };
    let text = "switch (mode) {\n  case empty: {\n    break;\n  }\n  case done: {\n    return;\n  }\n  case fail: {\n    throw error;\n  }\n  case stop: {\n    break;\n  }\n  case again: {\n    continue;\n  }\n  case work: {\n    run();\n    break;\n  }\n  default: {\n    act();\n    break;\n  }\n}";
    pins(&choice, text, text);
  }
  #[test]
  fn a_match_without_a_fallback_or_without_cases_keeps_its_shape() {
    // Test: a match with one case and no fallback, one with only a fallback, and one with neither.
    // Justification: with no fallback no `default` is printed; a lone fallback still prints as `default:` and
    // breaks; a match with nothing to test prints `switch (mode) {}` on one line.
    type Stmt = crate::domain::ts_module::stmt::Stmt;
    let arms = crate::domain::ts_module::match_arms::MatchArms::new;
    let no_default = Stmt::Match {
      subject: name("mode"),
      arms: arms(
        std::vec![crate::domain::ts_module::switch_case::SwitchCase {
          test: crate::domain::ts_module::expr::Expr::number(1.0),
          body: std::vec![call_stmt("open")],
        }],
        std::option::Option::None,
      ),
    };
    let no_default_text = "switch (mode) {\n  case 1: {\n    open();\n    break;\n  }\n}";
    pins(&no_default, no_default_text, no_default_text);
    let only_default = Stmt::Match {
      subject: name("mode"),
      arms: arms(std::vec![], std::option::Option::Some(std::vec![])),
    };
    let only_default_text = "switch (mode) {\n  default: {\n    break;\n  }\n}";
    pins(&only_default, only_default_text, only_default_text);
    let empty = Stmt::Match {
      subject: name("mode"),
      arms: arms(std::vec![], std::option::Option::None),
    };
    pins(&empty, "switch (mode) {}", "switch (mode) {}");
  }
}
