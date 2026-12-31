//! The one printer's expression half: every `Expr` node, in either projection, through the writer.
//!
//! Part of THE ONE PRINTER (`printer`'s `//!` lists the parts; they call each other for arrow bodies
//! and annotations and share the one writer, so the D5 token-boundary rule is enforced once for
//! every byte). Deterministic and total: every value prints, the same value prints the same bytes,
//! nothing is read from a map (plan D11). Grouping is decided here from `precedence::Precedence`
//! alone, so a caller never writes a parenthesis:
//! - a binary operand is parenthesized when it binds more loosely than the operator (the right one
//!   also when it binds equally, since every operator here is left-associative), so `a && (b && c)`
//!   and `a && b && c` stay two different texts for two different trees (injective, ch15 §151);
//! - a unary operand is parenthesized when it binds more loosely than a prefix;
//! - a member object or a callee is parenthesized when it binds more loosely than a call, and a
//!   number literal always is (`(1).x`, never the `1.x` that a number parses);
//! - so an assignment or an arrow, which bind loosest, is grouped wherever it is an operand, a member
//!   object or a callee (`(a = b) === c`, `(a = b).c`, `!(a = b)`, `a || (() => {})`).
//! - a conditional's test is parenthesized when it binds as loosely as a conditional itself (a conditional, an
//!   assignment, an arrow); its two branches never are, because the grammar takes an assignment-level
//!   expression there, so `a ? b : c ? d : e` (a chain) and `a ? b ? c : d : e` (a nested consequent) stay two
//!   texts for two trees. A conditional as an operand, a member object, a callee or a prefix operand is
//!   grouped by the rules above, because it binds more loosely than all of them (`(a ? b : c).d`).
//! - `new callee(args)` binds as a member expression, tighter than a call, so a construct is never grouped as a
//!   member object or a callee (`new Foo().bar`, `new Foo()()`), and its OWN callee is grouped by the callee
//!   rule above plus one more: a callee that is a call, or reaches one through member accesses, is grouped
//!   (`new (f())()`, `new (f().x)()`), because `new f()()` is a call of a construct and `new f().x` a member of
//!   one; a name or a plain member path is not (`new Foo(a, b)`, `new a.b.C()`), and neither is a construct in
//!   the chain (`new new Foo().bar()` is `new (new Foo().bar)()`);
//! - `[a, b]` (an array) is a primary, never grouped; each item is an assignment-level expression, so none is
//!   (the model has no sequence node, so no item can need the comma guard);
//! - `>` is left-associative at `instanceof`'s level, so the right operand is grouped when it binds equally.
//!
//! The only projection-dependent output is an arrow's annotations; a node binds the same in both
//! projections, so the JavaScript is the TypeScript with the annotation slots emptied.
//!
//! Revision History
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   NEW. Literals, references, calls, arrows, assignment, unary, binary and the erasable type
//!   assertion, with precedence-driven parentheses; `strip_assertions` for the two text-level rules
//!   (a number member object, a directive-like expression statement) that must see through it.
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial + W1B-MODEL (arrow, landed ahead of its
//!   section), review fix): SCOPE: the arrow printing above is W1B-MODEL's construct, landed early
//!   for the first generated seam. `print_assertion` and `strip_assertions` DELETED with
//!   `Expr::TypeAssertion` (F3); `Precedence::of` takes no projection. NEW: `Expr::DomClass` prints
//!   `DomInterface::text`. Tests: pins for assignment and arrow grouping (operand, member object,
//!   prefix operand, both binary sides), an `instanceof` against a class read, and neutral fixture
//!   nouns (`media`, `MEDIA`).
//! - 2026-10-20T00:00:00Z @AI(PRD-608-EXT ONS-6, the verify-card seam): `Expr::Object` prints
//!   `{ key: value, … }` (a bare key when the text is a member name, a string literal through the
//!   one encoder otherwise; `{}` when empty), `UnaryOp::TypeOf` prints the word with one space
//!   before its operand, `BinaryOp::Add` prints `+`. Tests pin each in both projections.
//! - 2026-10-24T20:15:00Z @AI(typewright-v1 P1): an object key's bare-or-quoted decision uses
//!   `MemberName::shaped` (the shape check without the HTML sink refusal), so `{ innerHTML: a }` keeps
//!   printing a bare key; one test pins it.
//! - 2026-11-01T15:15:46Z @AI(typewright-v1 P11 step A1): `Expr::Conditional` prints `test ? consequent : alternate` (`print_conditional`): the
//!   test is grouped at a conditional's own level or looser, the branches never; four tests pin it in both projections.
//! - 2026-11-01T18:28:33Z @AI(typewright-v1 P11 step A1, step 10): its 5 `space, token, space` site(s) call `ScriptWriter::spaced`; no printed byte changes.
//! - 2026-11-08T20:53:55Z @AI(typewright-v1 W6 landing lane E): `Expr::Construct` prints `new callee(args)` (`print_construct`; the callee is grouped when it reaches a call, see the
//!   preamble), `Expr::Array` prints `[a, b]` (`print_array`), `BinaryOp::GreaterThan` prints `>` (`binary_token`); byte-exact tests pin each, and the HouseDouble quote.
//! - 2026-11-09T15:47:49Z @AI(typewright-v1 /loop X3 pre-check): rustfmt reflow only (`cargo fmt` on the pinned stable 1.98.1, as verify.sh step 1 checks it); no token, string literal or expected value changed.
//! - 2026-11-12T01:06:23Z @AI(typewright-v1 /loop L4 attempt 1): the test closure `foo` is renamed `new_foo` (clippy `disallowed_names`, `-D warnings`, verify.sh step 2 refused the placeholder name at tests/printer_roundtrip.rs:989 and this unit test is the same defect behind it); a rename only, no string literal, expected value or assertion changed, rustfmt reflowed the one line it lengthened.
//! - 2026-11-14T15:05:00Z @AI(a consumer calculator seam, the owner 2026-11-14: "Fold it into rung-6"): `binary_token` spells `BinaryOp::Subtract` `-` (`Token::Minus`), `Multiply` `*`, `Divide` `/` and `Remainder` `%`; `print_binary` is unchanged (they group by `Precedence::of_binary` like every operator). One new byte-exact test pins their grouping in both projections.
//! - 2026-11-15T03:05:00Z @AI(typewright-v1 TW-11 S1, L6): a `<` prints inside its own parentheses; `binary_token` gains the three comparison tokens; three byte-pin tests.
//! - 2026-11-15T03:40:00Z @AI(typewright-v1 TW-11 S1, L1): `print_signature`, the parameters and return annotation an arrow and a function declaration share, split out of `print_arrow`; no printed byte changed.
//! - 2026-11-15T04:15:00Z @AI(typewright-v1 TW-11 S1, L2): the `AsyncArrow` arm (`async ` then the arrow) and the `Await` arm (`await ` then its operand, grouped when it binds more loosely than a prefix operator); one byte-pin test.
//! - 2026-11-15T10:20:00Z @AI(typewright-v1 phase 0): two pins the mutation gate found missing (row X115 survived): an async arrow is grouped as a callee and as a conditional test.
//! - 2026-11-17T01:00:00Z @AI(typewright-v1 TW-11 L3): the `Template` arm and its byte-pin test.
//! - 2026-11-17T17:00:00Z @AI(typewright-v1 TW-11 L5): `??` prints, always grouped beside `&&` and `||` (`mixes_coalesce`); one byte-pin test.
//! - 2026-11-17T18:00:00Z @AI(typewright-v1 TW-11 L5): the `OptionalMember` arm (`?.`), and the two groups the grammar demands: a chain as a `new` callee and as the object of an assignment target; one byte-pin test.
//! - 2026-11-17T21:40:00Z @AI(typewright-v1 TW-11 L4): `object[key]` (`Reference::Index`) prints through `print_key`, groups its object as a member does, continues an optional chain, and is grouped as an assignment target whose object is a chain.
//! - 2026-11-17T23:00:00Z @AI(typewright-v1 TW-11 L6): `-x`, `a ** b` (right-associative; a prefix-operator left operand grouped) and `k in o`.
//! - 2026-11-18T01:00:00Z @AI(typewright-v1 TW-11 L10): `print_signature` writes its return type through `return_annotation_printer`, which groups a function type.
//! - 2026-11-18T02:00:00Z @AI(typewright-v1 TW-11 L10): `(value as T)`, in its own parentheses in both projections; a value at comparison level or looser is grouped inside.
//! - 2026-11-18T02:30:00Z @AI(typewright-v1 TW-11 L8): `this`.
//! - 2026-11-18T04:40:00Z @AI(typewright-v1 TW-11 L5 follow-up): the `OptionalCall` arm (`callee?.(args)`), a link of the chain in `in_optional_chain`; one byte-pin test.
//! - 2026-11-18T05:06:00Z @AI(typewright-v1 TW-11, spread): a call's, a `new`'s, an optional call's and an array's items print through `print_argument` (`...` before a spread, never grouped); one byte-pin test.
//! - 2026-11-18T14:32:00Z @AI(typewright-v1 TW-11, Unicode names, on the owner's ruling "A name enum per position"): a `Reference::Name` is written by `ScriptWriter::name`.
//! - 2026-11-18T21:50:53Z @AI(typewright-v1 TW-11, typed index): `undefined` prints through the one token of that spelling; a run-time key (`IndexKeyValue::Computed`) prints as its expression inside the brackets; one byte-pin test.
//! - 2026-11-20T04:25:56Z @AI(typewright-v1 TW-10 E2, the capability audit, on the owner's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): the `Crossing` arm prints its value alone; every check of a child's shape (a number callee or object, `mixes_coalesce`, `in_optional_chain`, `reaches_a_call`) reads it through `Expr::bare`, so a mark never changes grouping.
//! - 2026-11-20T05:11:40Z @AI(typewright-v1 TW-10 E2): one test, a crossing mark printing its value alone with every grouping unchanged.
//! - 2026-11-20T16:21:14Z @AI(typewright-v1 TW-10 E8 stage 2, on the owner's ruling "Generic now, Page in core"): every printer here takes an expression in any vocabulary; `Expr::DomClass` is spelled by `Vocabulary::interface_text` (`Page`'s is `DomInterface::text`); no printed byte changes. One test names its type `<TsType>::Dom(video)`, so it is `Page` (a `DomInterface` alone cannot tell the generic `print_type` its vocabulary); no expected value changed.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote`, and the tests named for them are renamed to match (names only; no printed byte and no expected value changes).
//! - 2026-11-28T17:33:07Z @AI(typewright-v1 iteration landing I1, on the owner's ruling "Expression body when it can"): the `ValueArrow` arm, appended last: the signature, `=>` and the value, wrapped when its text begins with `{`; a test, appended last.
//! - 2026-11-28T21:04:24Z @AI(typewright-v1 TW-11 L8, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): print spread operands and bracketed keys in entry order.
//! - 2026-11-28T21:05:19Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Support consumer-declared globals and constant script URLs.
//! - 2026-11-28T22:15:43Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): read the expression-bodied async arrow.
//! - 2026-12-01T01:40:55Z @AI(typewright-v1 SPD-1 step R10, the release gate's printer finding X535): a test, appended LAST, pins a marked LEFT operand beside `??`, the one place `mixes_coalesce` alone adds the parentheses (a right operand at the same level is grouped by precedence anyway, so the crossing-mark test's right-hand case could not see the mark).
//! - 2026-12-05T01:48:55Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): the `DynamicImport` arm, appended last: `(import(specifier) as Promise< unknown>)` in TypeScript, `(import(specifier))` in JavaScript; a test, appended last.
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 19-char-class, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): the `Expr::Regex` arm, appended last: `/body/flags` as it is.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-08T14:29:17Z @AI(founder-invite lane, run-time dynamic import): the `DynamicImport` arm's body moves, byte for byte, into `print_import_call`, and the `Expr::DynamicImportComputed` arm, appended last, prints through it, so a run-time specifier prints exactly as a sealed one does; no printed byte of an existing node changes; a test, appended last.
//! - 2026-12-31T03:17:17Z @AI(typewright-v1 0.2.0 Phase D step (b), the optional index the web i18n store asked for (ICONS ask 2), under TW-11's optional chaining): an optional index prints `object?.[key]` and is a link of the optional chain; a test of where its chain is and is not grouped, appended LAST.

/// Writes `expr` in `projection`.
pub(crate) fn print_expr<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  expr: &crate::domain::ts_module::expr::Expr<V>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  match expr {
    crate::domain::ts_module::expr::Expr::Literal(literal) => print_literal(writer, literal),
    crate::domain::ts_module::expr::Expr::Reference(reference) => {
      print_reference(writer, reference, projection)
    }
    crate::domain::ts_module::expr::Expr::Call { callee, args } => {
      print_object(writer, callee, projection);
      writer.token(crate::domain::ts_module::token::Token::OpenParen);
      print_list(writer, args.as_slice(), projection, print_argument);
      writer.token(crate::domain::ts_module::token::Token::CloseParen);
    }
    crate::domain::ts_module::expr::Expr::Arrow {
      params,
      returns,
      body,
    } => print_arrow(writer, params, returns.as_ref(), body, projection),
    crate::domain::ts_module::expr::Expr::Assign { target, value } => {
      match target {
        // `a?.b.c = v` is a SyntaxError: a chain is not assignable. The chain is grouped, so the target is a
        // member OF its value, `(a?.b).c = v`, which is what a place whose object is a chain means.
        crate::domain::ts_module::reference::Reference::Member { object, property }
          if in_optional_chain(object) =>
        {
          print_wrapped(writer, object, true, projection);
          writer.token(crate::domain::ts_module::token::Token::Dot);
          writer.member_name(property);
        }
        crate::domain::ts_module::reference::Reference::Index { object, key }
          if in_optional_chain(object) =>
        {
          print_wrapped(writer, object, true, projection);
          print_key(writer, key, projection);
        }
        _ => print_reference(writer, target, projection),
      }
      writer.spaced(crate::domain::ts_module::token::Token::Assign);
      print_expr(writer, value, projection);
    }
    crate::domain::ts_module::expr::Expr::Unary { op, operand } => {
      print_unary(writer, *op, operand, projection)
    }
    crate::domain::ts_module::expr::Expr::Binary {
      op: op @ crate::domain::ts_module::binary_op::BinaryOp::LessThan,
      left,
      right,
    } => {
      // Always its own group: see `BinaryOp::LessThan`.
      writer.token(crate::domain::ts_module::token::Token::OpenParen);
      print_binary(writer, *op, left, right, projection);
      writer.token(crate::domain::ts_module::token::Token::CloseParen);
    }
    crate::domain::ts_module::expr::Expr::Binary { op, left, right } => {
      print_binary(writer, *op, left, right, projection)
    }
    crate::domain::ts_module::expr::Expr::DomClass(interface) => {
      writer.fixed(V::interface_text(interface))
    }
    crate::domain::ts_module::expr::Expr::Object(entries) => {
      print_object_literal(writer, entries.as_slice(), projection)
    }
    crate::domain::ts_module::expr::Expr::Conditional {
      test,
      consequent,
      alternate,
    } => print_conditional(writer, test, consequent, alternate, projection),
    crate::domain::ts_module::expr::Expr::Construct { callee, args } => {
      print_construct(writer, callee, args.as_slice(), projection)
    }
    crate::domain::ts_module::expr::Expr::Array(items) => {
      print_array(writer, items.as_slice(), projection)
    }
    crate::domain::ts_module::expr::Expr::AsyncArrow {
      params,
      returns,
      body,
    } => {
      writer.token(crate::domain::ts_module::token::Token::Async);
      writer.space();
      print_arrow(writer, params, returns.as_ref(), body, projection)
    }
    crate::domain::ts_module::expr::Expr::Template {
      head,
      first,
      after_first,
      rest,
    } => {
      // A hole holds a full expression (the grammar allows even a comma there), so nothing in one is grouped.
      writer.template_start(head);
      writer.template_hole();
      print_expr(writer, first, projection);
      writer.template_resume(after_first);
      for (value, after) in rest {
        writer.template_hole();
        print_expr(writer, value, projection);
        writer.template_resume(after);
      }
      writer.template_end();
    }
    crate::domain::ts_module::expr::Expr::OptionalMember { object, property } => {
      print_object(writer, object, projection);
      writer.token(crate::domain::ts_module::token::Token::OptionalDot);
      writer.member_name(property);
    }
    crate::domain::ts_module::expr::Expr::Await(operand) => {
      writer.token(crate::domain::ts_module::token::Token::Await);
      writer.space();
      let loose = crate::domain::ts_module::precedence::Precedence::of(operand)
        < crate::domain::ts_module::precedence::Precedence::Unary;
      print_wrapped(writer, operand, loose, projection);
    }
    crate::domain::ts_module::expr::Expr::As { value, ty } => {
      // `as` binds like a comparison, so a value at that level or looser is grouped inside the assertion.
      let asserts = crate::domain::ts_module::projection::Projection::prints_types(projection);
      let loose_value = crate::domain::ts_module::precedence::Precedence::of(value)
        <= crate::domain::ts_module::precedence::Precedence::Relational;
      writer.token(crate::domain::ts_module::token::Token::OpenParen);
      print_wrapped(writer, value, loose_value, projection);
      if asserts {
        writer.spaced(crate::domain::ts_module::token::Token::As);
        crate::domain::ts_module::type_printer::print_type(writer, ty);
      }
      writer.token(crate::domain::ts_module::token::Token::CloseParen);
    }
    crate::domain::ts_module::expr::Expr::This => {
      writer.token(crate::domain::ts_module::token::Token::This)
    }
    crate::domain::ts_module::expr::Expr::OptionalCall { callee, args } => {
      print_object(writer, callee, projection);
      writer.token(crate::domain::ts_module::token::Token::OptionalDot);
      writer.token(crate::domain::ts_module::token::Token::OpenParen);
      print_list(writer, args.as_slice(), projection, print_argument);
      writer.token(crate::domain::ts_module::token::Token::CloseParen);
    }
    // The mark prints nothing: its value prints as if it stood here alone.
    crate::domain::ts_module::expr::Expr::Crossing { value, .. } => {
      print_expr(writer, value, projection)
    }
    crate::domain::ts_module::expr::Expr::ValueArrow {
      params,
      returns,
      value,
    }
    | crate::domain::ts_module::expr::Expr::AsyncValueArrow {
      params,
      returns,
      value,
    } => {
      if matches!(
        expr,
        crate::domain::ts_module::expr::Expr::AsyncValueArrow { .. }
      ) {
        writer.token(crate::domain::ts_module::token::Token::Async);
        writer.space();
      }
      print_signature(writer, params, returns.as_ref(), projection);
      writer.spaced(crate::domain::ts_module::token::Token::Arrow);
      // A body that begins with `{` is a block, so the value is wrapped whole, by the statement head's rule: the
      // first token written decides, with no copy of the precedence logic. Every other value is at least an
      // assignment expression (the model has no comma operator), which is what a body may be.
      let mark = writer.mark();
      print_expr(writer, value, projection);
      if writer.begins_with_since(mark, '{') {
        writer.parenthesize_since(mark);
      }
    }
    crate::domain::ts_module::expr::Expr::ForeignGlobal(name) => writer.ident(name),
    // Its own group in both projections, as an assertion is; the TypeScript projection asserts the promise of
    // `unknown` the dynamic import resolves to, so the program must narrow the namespace before using it.
    crate::domain::ts_module::expr::Expr::DynamicImport(specifier) => {
      print_import_call(writer, &specifier.expr::<V>(), projection)
    }
    // A regular-expression literal from a closed class: its body and flags are compile-time constants, printed as
    // they are in both projections.
    crate::domain::ts_module::expr::Expr::Regex(literal) => {
      writer.fixed("/");
      writer.fixed(literal.body());
      writer.fixed("/");
      writer.fixed(literal.flags());
    }
    // A specifier the program computes prints through the same import call as a sealed one, so the two forms
    // differ only in where the specifier came from.
    crate::domain::ts_module::expr::Expr::DynamicImportComputed(specifier) => {
      print_import_call(writer, specifier, projection)
    }
    crate::domain::ts_module::expr::Expr::OptionalIndex { object, key } => {
      print_object(writer, object, projection);
      writer.token(crate::domain::ts_module::token::Token::OptionalDot);
      print_key(writer, key, projection);
    }
  }
}

/// Writes `(import(specifier) as Promise< unknown>)` in TypeScript and `(import(specifier))` in JavaScript: the
/// one import call both `Expr::DynamicImport` and `Expr::DynamicImportComputed` print through. The specifier is the
/// call's one argument, an assignment expression, so it is written whole and never grouped (the model has no comma
/// operator); the outer group keeps the `as` from reaching past the call it asserts.
fn print_import_call<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  specifier: &crate::domain::ts_module::expr::Expr<V>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  writer.token(crate::domain::ts_module::token::Token::OpenParen);
  writer.token(crate::domain::ts_module::token::Token::Import);
  writer.token(crate::domain::ts_module::token::Token::OpenParen);
  print_expr(writer, specifier, projection);
  writer.token(crate::domain::ts_module::token::Token::CloseParen);
  if crate::domain::ts_module::projection::Projection::prints_types(projection) {
    writer.spaced(crate::domain::ts_module::token::Token::As);
    crate::domain::ts_module::type_printer::print_type(
      writer,
      &crate::domain::ts_module::types::TsType::<V>::PromiseOf(std::boxed::Box::new(
        crate::domain::ts_module::types::TsType::Unknown,
      )),
    );
  }
  writer.token(crate::domain::ts_module::token::Token::CloseParen);
}

/// Writes `{ key: value, … }` (`{}` when empty): one space inside each brace, entries joined by the
/// one list separator, a key bare when it is a member name and a string literal otherwise.
fn print_object_literal<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  entries: &[crate::domain::ts_module::object_property::ObjectProperty<V>],
  projection: crate::domain::ts_module::projection::Projection,
) {
  writer.token(crate::domain::ts_module::token::Token::OpenBrace);
  if entries.is_empty() {
    writer.token(crate::domain::ts_module::token::Token::CloseBrace);
    return;
  }
  writer.space();
  print_list(writer, entries, projection, print_property);
  writer.space();
  writer.token(crate::domain::ts_module::token::Token::CloseBrace);
}

/// Writes an arrow function: its parameters, its return annotation (TypeScript only), `=>` and its
/// block body.
fn print_arrow<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  params: &[crate::domain::ts_module::binding::Binding<V>],
  returns: std::option::Option<&crate::domain::ts_module::types::TsType<V>>,
  body: &[crate::domain::ts_module::stmt::Stmt<V>],
  projection: crate::domain::ts_module::projection::Projection,
) {
  print_signature(writer, params, returns, projection);
  writer.spaced(crate::domain::ts_module::token::Token::Arrow);
  crate::domain::ts_module::block_printer::print_block(writer, body, projection);
}

/// Writes `(params)` and, in the TypeScript projection, the return annotation: the part an arrow and a
/// function declaration share.
pub(crate) fn print_signature<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  params: &[crate::domain::ts_module::binding::Binding<V>],
  returns: std::option::Option<&crate::domain::ts_module::types::TsType<V>>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  writer.token(crate::domain::ts_module::token::Token::OpenParen);
  print_list(
    writer,
    params,
    projection,
    crate::domain::ts_module::binding_printer::print_binding,
  );
  writer.token(crate::domain::ts_module::token::Token::CloseParen);
  crate::domain::ts_module::return_annotation_printer::print_return_annotation(
    writer, returns, projection,
  );
}

/// Writes a literal: a string through the one encoder, a number through the writer's number rule,
/// a boolean or `null` as its token.
fn print_literal(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  literal: &crate::domain::ts_module::literal::Literal,
) {
  match literal {
    crate::domain::ts_module::literal::Literal::String(value) => writer.string_literal(value),
    crate::domain::ts_module::literal::Literal::Number(value) => writer.number(*value),
    crate::domain::ts_module::literal::Literal::Boolean(true) => {
      writer.token(crate::domain::ts_module::token::Token::True)
    }
    crate::domain::ts_module::literal::Literal::Boolean(false) => {
      writer.token(crate::domain::ts_module::token::Token::False)
    }
    crate::domain::ts_module::literal::Literal::Null => {
      writer.token(crate::domain::ts_module::token::Token::Null)
    }
    // The one token spelled `undefined`, the value here as well as the type.
    crate::domain::ts_module::literal::Literal::Undefined => {
      writer.token(crate::domain::ts_module::token::Token::UndefinedType)
    }
  }
}

/// Writes a name or `object.property`.
fn print_reference<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  reference: &crate::domain::ts_module::reference::Reference<V>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  match reference {
    crate::domain::ts_module::reference::Reference::Name(name) => writer.name(name),
    crate::domain::ts_module::reference::Reference::Member { object, property } => {
      print_object(writer, object, projection);
      writer.token(crate::domain::ts_module::token::Token::Dot);
      writer.member_name(property);
    }
    crate::domain::ts_module::reference::Reference::Index { object, key } => {
      print_object(writer, object, projection);
      print_key(writer, key, projection);
    }
  }
}

/// Writes `[key]`: a string key through the one encoder, an integer key in decimal, a run-time key as its
/// expression (the brackets delimit it, so it is never grouped).
fn print_key<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  key: &crate::domain::ts_module::index_key::IndexKey<V>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  writer.token(crate::domain::ts_module::token::Token::OpenBracket);
  match key.value() {
    crate::domain::ts_module::index_key::IndexKeyValue::String(text) => writer.string_literal(text),
    crate::domain::ts_module::index_key::IndexKeyValue::Position(position) => {
      writer.number(f64::from(position))
    }
    crate::domain::ts_module::index_key::IndexKeyValue::Computed(key) => {
      print_expr(writer, key, projection)
    }
  }
  writer.token(crate::domain::ts_module::token::Token::CloseBracket);
}

/// Writes a member object or a callee, parenthesized when it binds more loosely than a call or is
/// a number literal.
fn print_object<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  object: &crate::domain::ts_module::expr::Expr<V>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  let loose = crate::domain::ts_module::precedence::Precedence::of(object)
    < crate::domain::ts_module::precedence::Precedence::Call;
  let number = std::matches!(
    object.bare(),
    crate::domain::ts_module::expr::Expr::Literal(
      crate::domain::ts_module::literal::Literal::Number(_)
    )
  );
  print_wrapped(writer, object, loose || number, projection);
}

/// Writes a prefix operator and its operand.
fn print_unary<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  op: crate::domain::ts_module::unary_op::UnaryOp,
  operand: &crate::domain::ts_module::expr::Expr<V>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  match op {
    crate::domain::ts_module::unary_op::UnaryOp::Not => {
      writer.token(crate::domain::ts_module::token::Token::Bang);
    }
    crate::domain::ts_module::unary_op::UnaryOp::TypeOf => {
      writer.token(crate::domain::ts_module::token::Token::TypeOf);
      writer.space();
    }
    crate::domain::ts_module::unary_op::UnaryOp::Negate => {
      writer.token(crate::domain::ts_module::token::Token::Minus);
    }
  }
  let loose = crate::domain::ts_module::precedence::Precedence::of(operand)
    < crate::domain::ts_module::precedence::Precedence::Unary;
  print_wrapped(writer, operand, loose, projection);
}

/// The token that spells an infix operator.
fn binary_token(
  op: crate::domain::ts_module::binary_op::BinaryOp,
) -> crate::domain::ts_module::token::Token {
  match op {
    crate::domain::ts_module::binary_op::BinaryOp::StrictEquals => {
      crate::domain::ts_module::token::Token::StrictEquals
    }
    crate::domain::ts_module::binary_op::BinaryOp::StrictNotEquals => {
      crate::domain::ts_module::token::Token::StrictNotEquals
    }
    crate::domain::ts_module::binary_op::BinaryOp::And => {
      crate::domain::ts_module::token::Token::And
    }
    crate::domain::ts_module::binary_op::BinaryOp::Or => crate::domain::ts_module::token::Token::Or,
    crate::domain::ts_module::binary_op::BinaryOp::Coalesce => {
      crate::domain::ts_module::token::Token::Coalesce
    }
    crate::domain::ts_module::binary_op::BinaryOp::Exponent => {
      crate::domain::ts_module::token::Token::StarStar
    }
    crate::domain::ts_module::binary_op::BinaryOp::In => crate::domain::ts_module::token::Token::In,
    crate::domain::ts_module::binary_op::BinaryOp::InstanceOf => {
      crate::domain::ts_module::token::Token::InstanceOf
    }
    crate::domain::ts_module::binary_op::BinaryOp::Add => {
      crate::domain::ts_module::token::Token::Plus
    }
    crate::domain::ts_module::binary_op::BinaryOp::GreaterThan => {
      crate::domain::ts_module::token::Token::GreaterThan
    }
    crate::domain::ts_module::binary_op::BinaryOp::Subtract => {
      crate::domain::ts_module::token::Token::Minus
    }
    crate::domain::ts_module::binary_op::BinaryOp::Multiply => {
      crate::domain::ts_module::token::Token::Star
    }
    crate::domain::ts_module::binary_op::BinaryOp::Divide => {
      crate::domain::ts_module::token::Token::Slash
    }
    crate::domain::ts_module::binary_op::BinaryOp::Remainder => {
      crate::domain::ts_module::token::Token::Percent
    }
    crate::domain::ts_module::binary_op::BinaryOp::LessThan => {
      crate::domain::ts_module::token::Token::LessThan
    }
    crate::domain::ts_module::binary_op::BinaryOp::LessThanOrEqual => {
      crate::domain::ts_module::token::Token::LessThanOrEqual
    }
    crate::domain::ts_module::binary_op::BinaryOp::GreaterThanOrEqual => {
      crate::domain::ts_module::token::Token::GreaterThanOrEqual
    }
  }
}

/// Whether `operand` under `op` puts `??` directly beside `&&` or `||`, which the grammar forbids bare.
fn mixes_coalesce<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  op: crate::domain::ts_module::binary_op::BinaryOp,
  operand: &crate::domain::ts_module::expr::Expr<V>,
) -> bool {
  type Op = crate::domain::ts_module::binary_op::BinaryOp;
  let crate::domain::ts_module::expr::Expr::Binary { op: inner, .. } = operand.bare() else {
    return false;
  };
  std::matches!(
    (op, inner),
    (Op::Coalesce, Op::And | Op::Or) | (Op::And | Op::Or, Op::Coalesce)
  )
}

/// Writes `left op right`, each operand parenthesized as the operator's precedence requires.
fn print_binary<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  op: crate::domain::ts_module::binary_op::BinaryOp,
  left: &crate::domain::ts_module::expr::Expr<V>,
  right: &crate::domain::ts_module::expr::Expr<V>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  let level = crate::domain::ts_module::precedence::Precedence::of_binary(op);
  // `**` is right-associative, and a prefix operator on its left is a SyntaxError bare (`-a ** b`), so its left
  // operand groups at its own level and at `Unary`; its right operand groups only below its level.
  let power = op == crate::domain::ts_module::binary_op::BinaryOp::Exponent;
  let left_level = crate::domain::ts_module::precedence::Precedence::of(left);
  let left_loose = match power {
    true => left_level <= crate::domain::ts_module::precedence::Precedence::Unary,
    false => left_level < level || mixes_coalesce(op, left),
  };
  print_wrapped(writer, left, left_loose, projection);
  writer.spaced(binary_token(op));
  let right_level = crate::domain::ts_module::precedence::Precedence::of(right);
  let right_loose = match power {
    true => right_level < level,
    false => right_level <= level || mixes_coalesce(op, right),
  };
  print_wrapped(writer, right, right_loose, projection);
}

/// Writes `test ? consequent : alternate`. The grammar's test is a short-circuit expression, so a conditional, an
/// assignment or an arrow there is grouped; the two branches are assignment-level, so neither ever is.
fn print_conditional<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  test: &crate::domain::ts_module::expr::Expr<V>,
  consequent: &crate::domain::ts_module::expr::Expr<V>,
  alternate: &crate::domain::ts_module::expr::Expr<V>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  let loose = crate::domain::ts_module::precedence::Precedence::of(test)
    <= crate::domain::ts_module::precedence::Precedence::Conditional;
  print_wrapped(writer, test, loose, projection);
  writer.spaced(crate::domain::ts_module::token::Token::Question);
  print_expr(writer, consequent, projection);
  writer.spaced(crate::domain::ts_module::token::Token::Colon);
  print_expr(writer, alternate, projection);
}

/// Writes `new callee(args)`: the keyword and one space, the callee (grouped when
/// `construct_callee_is_grouped` says so), then the arguments as a call writes them.
fn print_construct<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  callee: &crate::domain::ts_module::expr::Expr<V>,
  args: &[crate::domain::ts_module::argument::Argument<V>],
  projection: crate::domain::ts_module::projection::Projection,
) {
  writer.token(crate::domain::ts_module::token::Token::New);
  writer.space();
  print_wrapped(
    writer,
    callee,
    construct_callee_is_grouped(callee),
    projection,
  );
  writer.token(crate::domain::ts_module::token::Token::OpenParen);
  print_list(writer, args, projection, print_argument);
  writer.token(crate::domain::ts_module::token::Token::CloseParen);
}

/// Whether the callee of a `new` is written inside parentheses: when it binds more loosely than a call or is a
/// number literal (the rule every callee follows, `print_object`), or when it reaches a CALL through member
/// accesses. `new` takes a member expression, never a call: `new f()()` is `(new f())()` and `new f().x` is
/// `(new f()).x`, so the callee `f()` or `f().x` must be grouped to stay the callee.
fn construct_callee_is_grouped<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  callee: &crate::domain::ts_module::expr::Expr<V>,
) -> bool {
  let loose = crate::domain::ts_module::precedence::Precedence::of(callee)
    < crate::domain::ts_module::precedence::Precedence::Call;
  let number = std::matches!(
    callee.bare(),
    crate::domain::ts_module::expr::Expr::Literal(
      crate::domain::ts_module::literal::Literal::Number(_)
    )
  );
  // `new a?.b()` is a SyntaxError: a chain may not be a `new` callee.
  loose || number || reaches_a_call(callee) || in_optional_chain(callee)
}

/// Whether `expr` is an optional link (`?.b` or `?.()`), or a member access or call whose object or callee
/// (recursively) is one.
fn in_optional_chain<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  expr: &crate::domain::ts_module::expr::Expr<V>,
) -> bool {
  match expr.bare() {
    crate::domain::ts_module::expr::Expr::OptionalMember { .. } => true,
    crate::domain::ts_module::expr::Expr::Reference(
      crate::domain::ts_module::reference::Reference::Member { object, .. },
    ) => in_optional_chain(object),
    crate::domain::ts_module::expr::Expr::Reference(
      crate::domain::ts_module::reference::Reference::Index { object, .. },
    ) => in_optional_chain(object),
    crate::domain::ts_module::expr::Expr::Call { callee, .. } => in_optional_chain(callee),
    crate::domain::ts_module::expr::Expr::OptionalCall { .. } => true,
    crate::domain::ts_module::expr::Expr::OptionalIndex { .. } => true,
    _ => false,
  }
}

/// Whether `expr` is a call, or a member access whose object (recursively) is one: the shapes a printed callee
/// can start with a call and so let a following `new` stop short.
fn reaches_a_call<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  expr: &crate::domain::ts_module::expr::Expr<V>,
) -> bool {
  match expr.bare() {
    crate::domain::ts_module::expr::Expr::Call { .. } => true,
    crate::domain::ts_module::expr::Expr::Reference(
      crate::domain::ts_module::reference::Reference::Member { object, .. },
    ) => reaches_a_call(object),
    crate::domain::ts_module::expr::Expr::Reference(
      crate::domain::ts_module::reference::Reference::Index { object, .. },
    ) => reaches_a_call(object),
    _ => false,
  }
}

/// Writes `[item, item]` (`[]` when empty): the items in order, the one list separator between them, each at
/// assignment level so none is grouped.
fn print_array<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  items: &[crate::domain::ts_module::argument::Argument<V>],
  projection: crate::domain::ts_module::projection::Projection,
) {
  writer.token(crate::domain::ts_module::token::Token::OpenBracket);
  print_list(writer, items, projection, print_argument);
  writer.token(crate::domain::ts_module::token::Token::CloseBracket);
}

/// Writes one argument or array item: a value as it is, a spread as `...` and its operand. The operand is an
/// assignment-level expression in the grammar and the model has no comma node, so it is never grouped.
fn print_argument<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  argument: &crate::domain::ts_module::argument::Argument<V>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  match argument {
    crate::domain::ts_module::argument::Argument::Value(value) => {
      print_expr(writer, value, projection)
    }
    crate::domain::ts_module::argument::Argument::Spread(iterable) => {
      writer.token(crate::domain::ts_module::token::Token::Spread);
      print_expr(writer, iterable, projection);
    }
  }
}

/// Writes `expr`, inside parentheses when `wrap` holds.
fn print_wrapped<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  expr: &crate::domain::ts_module::expr::Expr<V>,
  wrap: bool,
  projection: crate::domain::ts_module::projection::Projection,
) {
  if wrap {
    writer.token(crate::domain::ts_module::token::Token::OpenParen);
  }
  print_expr(writer, expr, projection);
  if wrap {
    writer.token(crate::domain::ts_module::token::Token::CloseParen);
  }
}

/// Writes `items` in order, the one list separator between them.
fn print_list<T>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  items: &[T],
  projection: crate::domain::ts_module::projection::Projection,
  each: fn(
    &mut crate::domain::ts_module::script_writer::ScriptWriter,
    &T,
    crate::domain::ts_module::projection::Projection,
  ),
) {
  for (index, item) in items.iter().enumerate() {
    if index > 0 {
      writer.fixed(crate::domain::js_literal::list_separator::LIST_SEPARATOR);
    }
    each(writer, item, projection);
  }
}

/// Writes one checked property at its position in the literal.
fn print_property<V: crate::domain::ts_module::vocabulary::Vocabulary>(
  writer: &mut crate::domain::ts_module::script_writer::ScriptWriter,
  entry: &crate::domain::ts_module::object_property::ObjectProperty<V>,
  projection: crate::domain::ts_module::projection::Projection,
) {
  let value = match entry {
    crate::domain::ts_module::object_property::ObjectProperty::Named(entry) => {
      match crate::domain::ts_module::member_name::MemberName::shaped(entry.key()) {
        std::result::Result::Ok(bare) => writer.member_name(&bare),
        std::result::Result::Err(_) => writer.string_literal(entry.key()),
      }
      entry.value()
    }
    crate::domain::ts_module::object_property::ObjectProperty::Spread(source) => {
      writer.token(crate::domain::ts_module::token::Token::Spread);
      print_expr(writer, source, projection);
      return;
    }
    crate::domain::ts_module::object_property::ObjectProperty::Computed { key, value } => {
      writer.token(crate::domain::ts_module::token::Token::OpenBracket);
      print_expr(writer, key, projection);
      writer.token(crate::domain::ts_module::token::Token::CloseBracket);
      value
    }
  };
  writer.token(crate::domain::ts_module::token::Token::Colon);
  writer.space();
  print_expr(writer, value, projection);
}

#[cfg(test)]
mod tests {
  /// A string carrying every D5 hazard class: the house quote, a backslash, `</script`, `<!--`,
  /// U+2028, U+2029 and a newline.
  const HAZARD: &str = "it's \\ </script> <!-- \u{2028}\u{2029}\n";

  /// `HAZARD` as the one encoder prints it in the house (single) quote.
  const ENCODED: &str = "'it\\'s \\\\ \\u003c/script> \\u003c!-- \\u2028\\u2029\\n'";

  /// A checked name read.
  fn name(text: &str) -> crate::domain::ts_module::expr::Expr {
    match crate::domain::js_literal::js_ident::JsIdent::new(text) {
      std::result::Result::Ok(ident) => crate::domain::ts_module::expr::Expr::ident(ident),
      std::result::Result::Err(refusal) => std::panic!("fixture name {text:?}: {refusal}"),
    }
  }

  /// A checked name as an assignable place.
  fn place(text: &str) -> crate::domain::ts_module::reference::Reference {
    match crate::domain::js_literal::js_ident::JsIdent::new(text) {
      std::result::Result::Ok(ident) => crate::domain::ts_module::reference::Reference::name(ident),
      std::result::Result::Err(refusal) => std::panic!("fixture name {text:?}: {refusal}"),
    }
  }

  /// A checked member name.
  fn member(text: &str) -> crate::domain::ts_module::member_name::MemberName {
    match crate::domain::ts_module::member_name::MemberName::new(text) {
      std::result::Result::Ok(member) => member,
      std::result::Result::Err(refusal) => std::panic!("fixture member {text:?}: {refusal}"),
    }
  }

  /// `object.property`.
  fn dot(
    object: crate::domain::ts_module::expr::Expr,
    property: &str,
  ) -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::member(object, member(property))
  }

  /// `left op right`.
  fn bin(
    op: crate::domain::ts_module::binary_op::BinaryOp,
    left: crate::domain::ts_module::expr::Expr,
    right: crate::domain::ts_module::expr::Expr,
  ) -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::binary(op, left, right)
  }

  /// A read of the DOM class `interface`.
  fn class(
    interface: crate::domain::ts_module::dom_interface::DomInterface,
  ) -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::dom_class(interface)
  }

  /// `expr` printed in `projection`.
  fn printed(
    expr: &crate::domain::ts_module::expr::Expr,
    projection: crate::domain::ts_module::projection::Projection,
  ) -> std::string::String {
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    );
    super::print_expr(&mut writer, expr, projection);
    writer.finish()
  }

  /// Asserts `expr` prints `ts` in TypeScript and `js` in JavaScript.
  fn pins(expr: &crate::domain::ts_module::expr::Expr, ts: &str, js: &str) {
    let typescript = crate::domain::ts_module::projection::Projection::TypeScript;
    let javascript = crate::domain::ts_module::projection::Projection::JavaScript;
    std::assert_eq!(printed(expr, typescript), ts, "TypeScript of {expr:?}");
    std::assert_eq!(printed(expr, javascript), js, "JavaScript of {expr:?}");
  }

  #[test]
  fn literals_print_the_same_in_both_projections() {
    // Test: a string (single-quoted through the encoder), numbers, both booleans and `null`.
    // Justification: a literal has no erasable slot, so the projections must agree byte for byte.
    pins(
      &crate::domain::ts_module::expr::Expr::string("video"),
      "'video'",
      "'video'",
    );
    pins(
      &crate::domain::ts_module::expr::Expr::string(HAZARD),
      ENCODED,
      ENCODED,
    );
    pins(&crate::domain::ts_module::expr::Expr::number(0.0), "0", "0");
    pins(
      &crate::domain::ts_module::expr::Expr::number(-2.5),
      "-2.5",
      "-2.5",
    );
    pins(
      &crate::domain::ts_module::expr::Expr::boolean(true),
      "true",
      "true",
    );
    pins(
      &crate::domain::ts_module::expr::Expr::boolean(false),
      "false",
      "false",
    );
    pins(
      &crate::domain::ts_module::expr::Expr::null(),
      "null",
      "null",
    );
  }

  #[test]
  fn names_and_members_print_dotted_with_reserved_member_names_allowed() {
    // Test: `document`, `event.target`, and `media.play().catch`, whose member name is reserved.
    // Justification: a member name after `.` is an IdentifierName; `catch` must print, not refuse.
    pins(&name("document"), "document", "document");
    pins(
      &dot(name("event"), "target"),
      "event.target",
      "event.target",
    );
    let play = crate::domain::ts_module::expr::Expr::call(dot(name("media"), "play"), std::vec![]);
    pins(
      &dot(play, "catch"),
      "media.play().catch",
      "media.play().catch",
    );
  }

  #[test]
  fn calls_print_their_arguments_with_the_one_separator() {
    // Test: `refresh()`, `document.querySelector(MEDIA)` and `f(a, 'b', 1, true)`.
    // Justification: arguments are an ordered list joined by `LIST_SEPARATOR`, the inline-list home.
    let none = crate::domain::ts_module::expr::Expr::call(name("refresh"), std::vec![]);
    pins(&none, "refresh()", "refresh()");
    let query = crate::domain::ts_module::expr::Expr::method_call(
      name("document"),
      member("querySelector"),
      std::vec![name("MEDIA")],
    );
    pins(
      &query,
      "document.querySelector(MEDIA)",
      "document.querySelector(MEDIA)",
    );
    let many = crate::domain::ts_module::expr::Expr::call(
      name("f"),
      std::vec![
        name("a"),
        crate::domain::ts_module::expr::Expr::string("b"),
        crate::domain::ts_module::expr::Expr::number(1.0),
        crate::domain::ts_module::expr::Expr::boolean(true),
      ],
    );
    pins(&many, "f(a, 'b', 1, true)", "f(a, 'b', 1, true)");
  }

  #[test]
  fn an_arrow_prints_its_annotations_only_in_typescript() {
    // Test: a typed parameter and a `void` return annotation print in TypeScript and are erased in
    // JavaScript; an empty body is `{}`; a body expands one statement per line.
    // Justification: the arrow carries two erasable slots; the JavaScript is the TypeScript minus
    // exactly those slots, parentheses kept.
    let event = match crate::domain::js_literal::js_ident::JsIdent::new("event") {
      std::result::Result::Ok(ident) => ident,
      std::result::Result::Err(refusal) => std::panic!("fixture name: {refusal}"),
    };
    let typed = crate::domain::ts_module::binding::Binding::typed(
      event.clone(),
      crate::domain::ts_module::types::TsType::Dom(
        crate::domain::ts_module::dom_interface::DomInterface::MouseEvent,
      ),
    );
    let void = std::option::Option::Some(crate::domain::ts_module::types::TsType::Void);
    let empty = crate::domain::ts_module::expr::Expr::arrow(std::vec![], void.clone(), std::vec![]);
    pins(&empty, "(): void => {}", "() => {}");
    let one = crate::domain::ts_module::expr::Expr::arrow(
      std::vec![typed],
      void,
      std::vec![crate::domain::ts_module::stmt::Stmt::Return(
        std::option::Option::None
      )],
    );
    pins(
      &one,
      "(event: MouseEvent): void => {\n  return;\n}",
      "(event) => {\n  return;\n}",
    );
    let untyped = crate::domain::ts_module::expr::Expr::arrow(
      std::vec![crate::domain::ts_module::binding::Binding::untyped(event)],
      std::option::Option::None,
      std::vec![],
    );
    pins(&untyped, "(event) => {}", "(event) => {}");
  }

  #[test]
  fn an_assignment_writes_its_member_target() {
    // Test: `media.currentTime = 0` and `media.muted = false`.
    // Justification: the assignment target is a typed place, printed as a member reference.
    let time = crate::domain::ts_module::expr::Expr::assign(
      crate::domain::ts_module::reference::Reference::member(name("media"), member("currentTime")),
      crate::domain::ts_module::expr::Expr::number(0.0),
    );
    pins(&time, "media.currentTime = 0", "media.currentTime = 0");
    let muted = crate::domain::ts_module::expr::Expr::assign(
      crate::domain::ts_module::reference::Reference::member(name("media"), member("muted")),
      crate::domain::ts_module::expr::Expr::boolean(false),
    );
    pins(&muted, "media.muted = false", "media.muted = false");
  }

  #[test]
  fn unary_not_groups_only_a_looser_operand() {
    // Test: `!ready`, `!!ready`, `!f()` stay bare; `!(target instanceof Element)` is grouped.
    // Justification: `!target instanceof Element` would negate the target, not the test.
    let not = crate::domain::ts_module::expr::Expr::logical_not;
    pins(&not(name("ready")), "!ready", "!ready");
    pins(&not(not(name("ready"))), "!!ready", "!!ready");
    let call = crate::domain::ts_module::expr::Expr::call(name("f"), std::vec![]);
    pins(&not(call), "!f()", "!f()");
    let test = bin(
      crate::domain::ts_module::binary_op::BinaryOp::InstanceOf,
      name("target"),
      class(crate::domain::ts_module::dom_interface::DomInterface::Element),
    );
    pins(
      &not(test),
      "!(target instanceof Element)",
      "!(target instanceof Element)",
    );
  }

  #[test]
  fn binary_operands_group_by_precedence_and_associativity() {
    // Test: `a || b && c` needs no group, `(a || b) && c` does; `a && b && c` (left-nested) and
    // `a && (b && c)` (right-nested) print differently; every operator prints its spelling.
    // Justification: the printer is injective and reads back as the same tree (ch15 §151).
    let or = crate::domain::ts_module::binary_op::BinaryOp::Or;
    let and = crate::domain::ts_module::binary_op::BinaryOp::And;
    let tight = bin(or, name("a"), bin(and, name("b"), name("c")));
    pins(&tight, "a || b && c", "a || b && c");
    let grouped = bin(and, bin(or, name("a"), name("b")), name("c"));
    pins(&grouped, "(a || b) && c", "(a || b) && c");
    let left = bin(and, bin(and, name("a"), name("b")), name("c"));
    pins(&left, "a && b && c", "a && b && c");
    let right = bin(and, name("a"), bin(and, name("b"), name("c")));
    pins(&right, "a && (b && c)", "a && (b && c)");
    let equals = crate::domain::ts_module::binary_op::BinaryOp::StrictEquals;
    let differs = crate::domain::ts_module::binary_op::BinaryOp::StrictNotEquals;
    let null = crate::domain::ts_module::expr::Expr::null;
    pins(&bin(equals, name("a"), null()), "a === null", "a === null");
    pins(&bin(differs, name("a"), null()), "a !== null", "a !== null");
  }

  #[test]
  fn an_instanceof_test_reads_the_class_from_the_type_table() {
    // Test: `media instanceof HTMLVideoElement` prints the class through `DomInterface::text`, the
    // same text the type printer writes for `TsType::Dom(HtmlVideoElement)`, in both projections.
    // Justification: one spelling home for a type and the class that narrows to it; a class read is
    // a primary, so it is never grouped on the right of `instanceof`.
    let video = crate::domain::ts_module::dom_interface::DomInterface::HtmlVideoElement;
    let test = bin(
      crate::domain::ts_module::binary_op::BinaryOp::InstanceOf,
      name("media"),
      class(video),
    );
    pins(
      &test,
      "media instanceof HTMLVideoElement",
      "media instanceof HTMLVideoElement",
    );
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(
      crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    );
    crate::domain::ts_module::type_printer::print_type(
      &mut writer,
      &<crate::domain::ts_module::types::TsType>::Dom(video),
    );
    let typescript = crate::domain::ts_module::projection::Projection::TypeScript;
    std::assert_eq!(printed(&class(video), typescript), writer.finish());
  }

  #[test]
  fn an_assignment_or_an_arrow_is_grouped_wherever_it_binds_too_loosely() {
    // Test: `(a = b) === c`, `(a = b).c`, `!(a = b)`, `a || (() => {})`, `(() => {}) || a` and
    // `a || ((): void => {})`, which erases to `a || (() => {})`.
    // Justification: an assignment or an arrow binds loosest; without its group `a = b === c`
    // assigns the comparison, `a = b.c` reads a member of `b`, `!a = b` is an early SyntaxError and
    // `a || () => {}` does not parse.
    let assign = || crate::domain::ts_module::expr::Expr::assign(place("a"), name("b"));
    let equals = crate::domain::ts_module::binary_op::BinaryOp::StrictEquals;
    let compared = bin(equals, assign(), name("c"));
    pins(&compared, "(a = b) === c", "(a = b) === c");
    pins(&dot(assign(), "c"), "(a = b).c", "(a = b).c");
    let negated = crate::domain::ts_module::expr::Expr::logical_not(assign());
    pins(&negated, "!(a = b)", "!(a = b)");
    let or = crate::domain::ts_module::binary_op::BinaryOp::Or;
    let arrow = |returns: std::option::Option<crate::domain::ts_module::types::TsType>| {
      crate::domain::ts_module::expr::Expr::arrow(std::vec![], returns, std::vec![])
    };
    let none = std::option::Option::None;
    pins(
      &bin(or, name("a"), arrow(none.clone())),
      "a || (() => {})",
      "a || (() => {})",
    );
    pins(
      &bin(or, arrow(none), name("a")),
      "(() => {}) || a",
      "(() => {}) || a",
    );
    let void = std::option::Option::Some(crate::domain::ts_module::types::TsType::Void);
    pins(
      &bin(or, name("a"), arrow(void)),
      "a || ((): void => {})",
      "a || (() => {})",
    );
  }

  #[test]
  fn a_function_return_type_is_grouped() {
    // Test: an arrow whose return type is a function type prints it in parentheses; one whose return type is an
    // object type or a union does not.
    // Justification: an arrow's own `=>` follows its return type, so `(): () => void => {}` would ask the parser
    // where the return type ends; with the group it never has to.
    let arrow = |returns: crate::domain::ts_module::types::TsType| {
      crate::domain::ts_module::expr::Expr::arrow(
        std::vec![],
        std::option::Option::Some(returns),
        std::vec![],
      )
    };
    let callback = crate::domain::ts_module::types::TsType::function(
      std::vec![],
      crate::domain::ts_module::types::TsType::Void,
    );
    pins(&arrow(callback), "(): (() => void) => {}", "() => {}");
    pins(
      &arrow(crate::domain::ts_module::types::TsType::object(std::vec![])),
      "(): {} => {}",
      "() => {}",
    );
    pins(
      &arrow(crate::domain::ts_module::types::TsType::String.or_null()),
      "(): string | null => {}",
      "() => {}",
    );
  }

  #[test]
  fn member_objects_and_callees_group_when_looser_than_a_call_or_a_number() {
    // Test: `(1).toFixed()`, `(-1).x`, `(NaN).x` and an arrow called in place.
    // Justification: `1.toFixed()` is a SyntaxError and `-1 .x` negates the read; every number
    // literal is grouped as an object, the non-finite reads too; an arrow callee without its group
    // is not a call at all.
    let one = crate::domain::ts_module::expr::Expr::number(1.0);
    let fixed =
      crate::domain::ts_module::expr::Expr::method_call(one, member("toFixed"), std::vec![]);
    pins(&fixed, "(1).toFixed()", "(1).toFixed()");
    let negative = dot(crate::domain::ts_module::expr::Expr::number(-1.0), "x");
    pins(&negative, "(-1).x", "(-1).x");
    let not_a_number = dot(crate::domain::ts_module::expr::Expr::number(f64::NAN), "x");
    pins(&not_a_number, "(NaN).x", "(NaN).x");
    let arrow = crate::domain::ts_module::expr::Expr::arrow(
      std::vec![],
      std::option::Option::Some(crate::domain::ts_module::types::TsType::Void),
      std::vec![],
    );
    let iife = crate::domain::ts_module::expr::Expr::call(arrow, std::vec![]);
    pins(&iife, "((): void => {})()", "(() => {})()");
  }

  #[test]
  fn an_object_literal_prints_bare_or_quoted_keys_and_empty_braces() {
    // Test: `{}`; `{ method: 'POST', 'Content-Type': value }` (a member-name key bare, a
    // hyphenated key as a string literal); a nested object as a value.
    // Justification: one key text has one printed form (injective), and a key the grammar cannot
    // spell bare must still reach the browser as the same property name.
    let empty = match crate::domain::ts_module::expr::Expr::object(std::vec![]) {
      std::result::Result::Ok(expr) => expr,
      std::result::Result::Err(refusal) => std::panic!("fixture object: {refusal}"),
    };
    pins(&empty, "{}", "{}");
    let init = match crate::domain::ts_module::expr::Expr::object(std::vec![
      (
        "method",
        crate::domain::ts_module::expr::Expr::string("POST")
      ),
      ("Content-Type", name("value")),
    ]) {
      std::result::Result::Ok(expr) => expr,
      std::result::Result::Err(refusal) => std::panic!("fixture object: {refusal}"),
    };
    pins(
      &init,
      "{ method: 'POST', 'Content-Type': value }",
      "{ method: 'POST', 'Content-Type': value }",
    );
    let nested = match crate::domain::ts_module::expr::Expr::object(std::vec![("headers", init)]) {
      std::result::Result::Ok(expr) => expr,
      std::result::Result::Err(refusal) => std::panic!("fixture object: {refusal}"),
    };
    pins(
      &nested,
      "{ headers: { method: 'POST', 'Content-Type': value } }",
      "{ headers: { method: 'POST', 'Content-Type': value } }",
    );
  }

  #[test]
  fn an_object_key_named_like_an_html_sink_is_still_a_bare_key() {
    // Test: `{ innerHTML: a, outerHTML: b, insertAdjacentHTML: c }` prints with bare keys.
    // Justification: `MemberName::new` refuses those three names as ACCESSES, but an object literal key
    // DEFINES a property and writes nothing to any element; routing keys through the access check would
    // have printed `{ 'innerHTML': a }`, a silent change of bytes for every existing object with such a
    // key. Keys use the shape check alone.
    let init = match crate::domain::ts_module::expr::Expr::object(std::vec![
      ("innerHTML", name("a")),
      ("outerHTML", name("b")),
      ("insertAdjacentHTML", name("c")),
    ]) {
      std::result::Result::Ok(expr) => expr,
      std::result::Result::Err(refusal) => std::panic!("fixture object: {refusal}"),
    };
    pins(
      &init,
      "{ innerHTML: a, outerHTML: b, insertAdjacentHTML: c }",
      "{ innerHTML: a, outerHTML: b, insertAdjacentHTML: c }",
    );
  }

  #[test]
  fn typeof_prints_as_a_word_before_its_operand() {
    // Test: `typeof hook`, `typeof hook.reveal === 'function'` (no group: unary binds tighter than
    // equality) and `typeof (a = b)` (grouped: an assignment binds looser than a prefix).
    // Justification: `typeofhook` would be one identifier; the word operator needs its space, and
    // grouping follows the same rule as `!`.
    let type_of = crate::domain::ts_module::expr::Expr::type_of;
    pins(&type_of(name("hook")), "typeof hook", "typeof hook");
    let detect = bin(
      crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
      type_of(dot(name("hook"), "reveal")),
      crate::domain::ts_module::expr::Expr::string("function"),
    );
    pins(
      &detect,
      "typeof hook.reveal === 'function'",
      "typeof hook.reveal === 'function'",
    );
    let assigned = crate::domain::ts_module::expr::Expr::assign(place("a"), name("b"));
    pins(&type_of(assigned), "typeof (a = b)", "typeof (a = b)");
  }

  #[test]
  fn add_binds_tighter_than_relational_and_groups_its_right_nest() {
    // Test: `a + b + c` (left-nested, flat), `a + (b + c)` (right-nested, grouped),
    // `a + b === c` (no group: additive binds tighter than equality), `(a === b) + c` (grouped),
    // `'[' + attribute + ']'` (a selector built from an attribute name).
    // Justification: injective printing of the additive level, which sits between `instanceof` and
    // the prefix operators in ECMA-262's grammar.
    let add = crate::domain::ts_module::binary_op::BinaryOp::Add;
    let equals = crate::domain::ts_module::binary_op::BinaryOp::StrictEquals;
    pins(
      &bin(add, bin(add, name("a"), name("b")), name("c")),
      "a + b + c",
      "a + b + c",
    );
    pins(
      &bin(add, name("a"), bin(add, name("b"), name("c"))),
      "a + (b + c)",
      "a + (b + c)",
    );
    pins(
      &bin(equals, bin(add, name("a"), name("b")), name("c")),
      "a + b === c",
      "a + b === c",
    );
    pins(
      &bin(add, bin(equals, name("a"), name("b")), name("c")),
      "(a === b) + c",
      "(a === b) + c",
    );
    let selector = bin(
      add,
      bin(
        add,
        crate::domain::ts_module::expr::Expr::string("["),
        name("attribute"),
      ),
      crate::domain::ts_module::expr::Expr::string("]"),
    );
    pins(&selector, "'[' + attribute + ']'", "'[' + attribute + ']'");
  }

  /// The hazard string at every expression position a string literal can take: a call argument,
  /// both binary operands, a unary operand, a member object, an assigned value, an `instanceof`
  /// operand and an arrow's returned value.
  fn hazard_paths() -> [crate::domain::ts_module::expr::Expr; 7] {
    let hazard = || crate::domain::ts_module::expr::Expr::string(HAZARD);
    let equals = crate::domain::ts_module::binary_op::BinaryOp::StrictEquals;
    [
      crate::domain::ts_module::expr::Expr::call(name("f"), std::vec![hazard()]),
      bin(equals, hazard(), hazard()),
      crate::domain::ts_module::expr::Expr::logical_not(hazard()),
      dot(hazard(), "length"),
      crate::domain::ts_module::expr::Expr::assign(
        crate::domain::ts_module::reference::Reference::member(name("a"), member("b")),
        hazard(),
      ),
      bin(
        crate::domain::ts_module::binary_op::BinaryOp::InstanceOf,
        hazard(),
        class(crate::domain::ts_module::dom_interface::DomInterface::Element),
      ),
      crate::domain::ts_module::expr::Expr::arrow(
        std::vec![],
        std::option::Option::None,
        std::vec![crate::domain::ts_module::stmt::Stmt::Return(
          std::option::Option::Some(hazard())
        )],
      ),
    ]
  }

  /// What each of `hazard_paths` prints (the same in both projections: no path has a type slot).
  fn hazard_expected() -> [std::string::String; 7] {
    [
      ["f(", ENCODED, ")"].concat(),
      [ENCODED, " === ", ENCODED].concat(),
      ["!", ENCODED].concat(),
      [ENCODED, ".length"].concat(),
      ["a.b = ", ENCODED].concat(),
      [ENCODED, " instanceof Element"].concat(),
      ["() => {\n  return ", ENCODED, ";\n}"].concat(),
    ]
  }

  #[test]
  fn every_expression_string_path_carries_the_d5_hazards_encoded() {
    // Test: at every expression position (`hazard_paths`) the hazard string prints as exactly the
    // encoder's literal in both projections, and no raw `</script`, `<!--`, U+2028 or U+2029
    // survives (the quote, backslash and newline are escaped inside `ENCODED`; the only raw
    // newlines are the arrow body's layout).
    // Justification: plan D5: every string literal goes through the one encoder, whatever the path.
    for (path, expected) in hazard_paths().iter().zip(hazard_expected().iter()) {
      pins(path, expected, expected);
      for projection in [
        crate::domain::ts_module::projection::Projection::TypeScript,
        crate::domain::ts_module::projection::Projection::JavaScript,
      ] {
        let text = printed(path, projection).to_ascii_lowercase();
        std::assert!(
          !text.contains("</script") && !text.contains("<!--"),
          "{text}"
        );
        std::assert!(
          !text.contains('\u{2028}') && !text.contains('\u{2029}'),
          "{text}"
        );
      }
    }
  }

  /// `test ? consequent : alternate`.
  fn cond(
    test: crate::domain::ts_module::expr::Expr,
    consequent: crate::domain::ts_module::expr::Expr,
    alternate: crate::domain::ts_module::expr::Expr,
  ) -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::conditional(test, consequent, alternate)
  }

  #[test]
  fn a_conditional_prints_its_test_and_two_branches_with_one_space_around_each_mark() {
    // Test: `a ? b : c`, `true ? 'yes' : null`, and a conditional whose two branches carry the D5 hazard string,
    // in both projections.
    // Justification: a conditional has no erasable slot, so the projections agree byte for byte; a branch string
    // goes through the one encoder like every other string path.
    pins(
      &cond(name("a"), name("b"), name("c")),
      "a ? b : c",
      "a ? b : c",
    );
    pins(
      &cond(
        crate::domain::ts_module::expr::Expr::boolean(true),
        crate::domain::ts_module::expr::Expr::string("yes"),
        crate::domain::ts_module::expr::Expr::null(),
      ),
      "true ? 'yes' : null",
      "true ? 'yes' : null",
    );
    let hazard = || crate::domain::ts_module::expr::Expr::string(HAZARD);
    let text = std::format!("a ? {ENCODED} : {ENCODED}");
    pins(&cond(name("a"), hazard(), hazard()), &text, &text);
  }

  #[test]
  fn nested_conditionals_keep_the_nesting_they_were_built_with() {
    // Test: a chain in the alternate prints `a ? b : c ? d : e`, a conditional in the consequent prints
    // `a ? b ? c : d : e`, and a conditional as the test prints `(a ? b : c) ? d : e`; the three texts differ.
    // Justification: the design book ch15 §151 (one value, one printed form, injective): a printer that dropped the
    // group on the test, or added one to a branch, would print two different trees as the same text.
    let chain = cond(name("a"), name("b"), cond(name("c"), name("d"), name("e")));
    let in_consequent = cond(name("a"), cond(name("b"), name("c"), name("d")), name("e"));
    let in_test = cond(cond(name("a"), name("b"), name("c")), name("d"), name("e"));
    pins(&chain, "a ? b : c ? d : e", "a ? b : c ? d : e");
    pins(&in_consequent, "a ? b ? c : d : e", "a ? b ? c : d : e");
    pins(&in_test, "(a ? b : c) ? d : e", "(a ? b : c) ? d : e");
  }

  #[test]
  fn a_conditional_is_grouped_wherever_it_binds_too_loosely() {
    // Test: `(a ? b : c).d`, `(a ? b : c)()`, `!(a ? b : c)`, and a conditional as the left and as the right
    // operand of each of the six binary operators (`(a ? b : c) === x`, `x === (a ? b : c)`, and so on);
    // `(a || b) ? c : d` is NOT grouped (`a || b ? c : d`).
    // Justification: a conditional binds looser than every operator, a call and a member access; without its
    // group `a ? b : c.d` reads the member of `c` only, and `a ? b : c || d` makes `c || d` the alternate. The
    // `||` test needs no group, because `||` binds tighter than the mark.
    let value = || cond(name("a"), name("b"), name("c"));
    pins(&dot(value(), "d"), "(a ? b : c).d", "(a ? b : c).d");
    pins(
      &crate::domain::ts_module::expr::Expr::call(value(), std::vec![]),
      "(a ? b : c)()",
      "(a ? b : c)()",
    );
    pins(
      &crate::domain::ts_module::expr::Expr::logical_not(value()),
      "!(a ? b : c)",
      "!(a ? b : c)",
    );
    type Op = crate::domain::ts_module::binary_op::BinaryOp;
    for (op, text) in [
      (Op::StrictEquals, "==="),
      (Op::StrictNotEquals, "!=="),
      (Op::And, "&&"),
      (Op::Or, "||"),
      (Op::InstanceOf, "instanceof"),
      (Op::Add, "+"),
    ] {
      let left = std::format!("(a ? b : c) {text} x");
      let right = std::format!("x {text} (a ? b : c)");
      pins(&bin(op, value(), name("x")), &left, &left);
      pins(&bin(op, name("x"), value()), &right, &right);
    }
    let or = Op::Or;
    pins(
      &cond(bin(or, name("a"), name("b")), name("c"), name("d")),
      "a || b ? c : d",
      "a || b ? c : d",
    );
  }

  #[test]
  fn an_assignment_or_an_arrow_is_grouped_as_a_test_but_never_in_a_branch() {
    // Test: an assignment as the test prints `(a = b) ? c : d`; an assignment in the consequent prints
    // `x ? a = b : c` and an arrow in the alternate prints `x ? a : () => {}`; a conditional as an assignment's
    // value prints `a = b ? c : d`; an arrow with a return annotation in the consequent prints
    // `x ? (): void => {} : y` in TypeScript and `x ? () => {} : y` in JavaScript.
    // Justification: the test is a short-circuit expression in the grammar and the branches are
    // assignment-level, so grouping the branches would add parentheses the grammar does not need, and not
    // grouping the test would assign `b ? c : d` to `a`. The annotated arrow is the one place an erased slot
    // sits beside the conditional's own `:`; the oracle's parse of the TypeScript (which the property feeds) is
    // what shows the text reads back as the tree.
    let assign = || crate::domain::ts_module::expr::Expr::assign(place("a"), name("b"));
    pins(
      &cond(assign(), name("c"), name("d")),
      "(a = b) ? c : d",
      "(a = b) ? c : d",
    );
    pins(
      &cond(name("x"), assign(), name("c")),
      "x ? a = b : c",
      "x ? a = b : c",
    );
    let arrow = |returns: std::option::Option<crate::domain::ts_module::types::TsType>| {
      crate::domain::ts_module::expr::Expr::arrow(std::vec![], returns, std::vec![])
    };
    pins(
      &cond(name("x"), name("a"), arrow(std::option::Option::None)),
      "x ? a : () => {}",
      "x ? a : () => {}",
    );
    pins(
      &crate::domain::ts_module::expr::Expr::assign(
        place("a"),
        cond(name("b"), name("c"), name("d")),
      ),
      "a = b ? c : d",
      "a = b ? c : d",
    );
    let void = std::option::Option::Some(crate::domain::ts_module::types::TsType::Void);
    pins(
      &cond(name("x"), arrow(void), name("y")),
      "x ? (): void => {} : y",
      "x ? () => {} : y",
    );
  }

  /// `expr` printed in `projection` under `style`.
  fn printed_in(
    expr: &crate::domain::ts_module::expr::Expr,
    projection: crate::domain::ts_module::projection::Projection,
    style: crate::domain::ts_module::print_style::PrintStyle,
  ) -> std::string::String {
    let mut writer = crate::domain::ts_module::script_writer::ScriptWriter::new(style);
    super::print_expr(&mut writer, expr, projection);
    writer.finish()
  }

  /// `new callee(args…)`.
  fn fresh(
    callee: crate::domain::ts_module::expr::Expr,
    args: std::vec::Vec<crate::domain::ts_module::expr::Expr>,
  ) -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::construct(callee, args)
  }

  /// `callee(args…)`.
  fn invoke(
    callee: crate::domain::ts_module::expr::Expr,
    args: std::vec::Vec<crate::domain::ts_module::expr::Expr>,
  ) -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::call(callee, args)
  }

  /// `[items…]`.
  fn items(
    items: std::vec::Vec<crate::domain::ts_module::expr::Expr>,
  ) -> crate::domain::ts_module::expr::Expr {
    crate::domain::ts_module::expr::Expr::array(items)
  }

  #[test]
  fn a_construct_prints_new_callee_and_its_arguments_in_both_projections() {
    // Test: `new Foo(a, b)`, `new Foo()` with no arguments, `new a.b.C()` over a member path and
    // `new Foo('x', 1)` over literals.
    // Justification: `new` is a keyword the writer spaces from the callee, the arguments are a call's (one
    // separator, assignment level), a name or a member path needs no group, and an empty argument list still
    // prints its `()`.
    pins(
      &fresh(name("Foo"), std::vec![name("a"), name("b")]),
      "new Foo(a, b)",
      "new Foo(a, b)",
    );
    pins(&fresh(name("Foo"), std::vec![]), "new Foo()", "new Foo()");
    pins(
      &fresh(dot(dot(name("a"), "b"), "C"), std::vec![]),
      "new a.b.C()",
      "new a.b.C()",
    );
    let literals = std::vec![
      crate::domain::ts_module::expr::Expr::string("x"),
      crate::domain::ts_module::expr::Expr::number(1.0),
    ];
    pins(
      &fresh(name("Foo"), literals),
      "new Foo('x', 1)",
      "new Foo('x', 1)",
    );
  }

  #[test]
  fn a_construct_callee_that_reaches_a_call_is_grouped_and_a_name_or_member_path_is_not() {
    // Test: `new (f())()`, `new (f().x)()` and `new (f().x.y)(a)` group the callee; `new Foo(f())` (a call in the
    // ARGUMENTS), `new new Foo().bar()` and `new new Foo()()` (a construct in the callee chain) do not.
    // Justification: `new` takes a member expression, so without the group `new f()()` is `(new f())()` and
    // `new f().x` is `(new f()).x`, a different tree; the group goes exactly where a call heads the callee, and a
    // construct heading it parses as the callee without one (`new new Foo().bar()` is `new (new Foo().bar)()`).
    pins(
      &fresh(invoke(name("f"), std::vec![]), std::vec![]),
      "new (f())()",
      "new (f())()",
    );
    let first = dot(invoke(name("f"), std::vec![]), "x");
    pins(&fresh(first, std::vec![]), "new (f().x)()", "new (f().x)()");
    let deep = dot(dot(invoke(name("f"), std::vec![]), "x"), "y");
    pins(
      &fresh(deep, std::vec![name("a")]),
      "new (f().x.y)(a)",
      "new (f().x.y)(a)",
    );
    let in_args = fresh(name("Foo"), std::vec![invoke(name("f"), std::vec![])]);
    pins(&in_args, "new Foo(f())", "new Foo(f())");
    let chain = fresh(dot(fresh(name("Foo"), std::vec![]), "bar"), std::vec![]);
    pins(&chain, "new new Foo().bar()", "new new Foo().bar()");
    let nested = fresh(fresh(name("Foo"), std::vec![]), std::vec![]);
    pins(&nested, "new new Foo()()", "new new Foo()()");
  }

  #[test]
  fn a_construct_callee_that_binds_loosely_is_grouped_like_any_callee() {
    // Test: `new (a || b)()` and `new (a ? b : c)()` group a callee looser than a call.
    // Justification: the construct's callee follows the callee rule every call follows (parenthesized when it
    // binds more loosely than a call), on top of the call-reaching rule; without the group `new a || b()` is an `||`
    // of a construct and a call.
    let or = bin(
      crate::domain::ts_module::binary_op::BinaryOp::Or,
      name("a"),
      name("b"),
    );
    pins(&fresh(or, std::vec![]), "new (a || b)()", "new (a || b)()");
    let pick = crate::domain::ts_module::expr::Expr::conditional(name("a"), name("b"), name("c"));
    pins(
      &fresh(pick, std::vec![]),
      "new (a ? b : c)()",
      "new (a ? b : c)()",
    );
  }

  #[test]
  fn a_construct_is_never_grouped_as_a_member_object_a_callee_or_an_operand() {
    // Test: `new Foo().bar`, `new Foo().go()`, `new Foo()(a)`, `!new Foo()` and `new Foo() + 1`.
    // Justification: a `new` with arguments is a member expression, as tight as a call, so the printer adds no
    // group around it as an object, a callee or an operand; a group there would print `(new Foo()).bar`, which is
    // the same tree but not the one model value's one text (injective, ch15 §151).
    let new_foo = || fresh(name("Foo"), std::vec![]);
    pins(&dot(new_foo(), "bar"), "new Foo().bar", "new Foo().bar");
    let go =
      crate::domain::ts_module::expr::Expr::method_call(new_foo(), member("go"), std::vec![]);
    pins(&go, "new Foo().go()", "new Foo().go()");
    pins(
      &invoke(new_foo(), std::vec![name("a")]),
      "new Foo()(a)",
      "new Foo()(a)",
    );
    let not = crate::domain::ts_module::expr::Expr::logical_not(new_foo());
    pins(&not, "!new Foo()", "!new Foo()");
    let sum = bin(
      crate::domain::ts_module::binary_op::BinaryOp::Add,
      new_foo(),
      crate::domain::ts_module::expr::Expr::number(1.0),
    );
    pins(&sum, "new Foo() + 1", "new Foo() + 1");
  }

  #[test]
  fn an_array_prints_its_items_in_order_with_the_one_separator() {
    // Test: `[]`, `[a]`, `[a, b]`, `[a, [b]]` and `[[]]`.
    // Justification: the items are an ordered list joined by `LIST_SEPARATOR` (a comma and one space, no trailing
    // comma), an empty array prints `[]`, and a nested array prints its own brackets without a group.
    pins(&items(std::vec![]), "[]", "[]");
    pins(&items(std::vec![name("a")]), "[a]", "[a]");
    pins(&items(std::vec![name("a"), name("b")]), "[a, b]", "[a, b]");
    let nested = items(std::vec![name("a"), items(std::vec![name("b")])]);
    pins(&nested, "[a, [b]]", "[a, [b]]");
    pins(&items(std::vec![items(std::vec![])]), "[[]]", "[[]]");
  }

  #[test]
  fn array_items_are_assignment_level_and_an_array_is_a_primary() {
    // Test: an assignment, an arrow and a conditional are array items with no group; an array is a member object
    // (`[a].b`) and a callee (`[a]()`) with none; an array holds a string in the house single quote.
    // Justification: the grammar takes an assignment-level expression for an element, so the printer never groups
    // one (a comma expression would, but the model has no such node), and an array binds as a primary.
    let assign = crate::domain::ts_module::expr::Expr::assign(place("a"), name("b"));
    let arrow = crate::domain::ts_module::expr::Expr::arrow(
      std::vec![],
      std::option::Option::None,
      std::vec![],
    );
    let pick = crate::domain::ts_module::expr::Expr::conditional(name("c"), name("d"), name("e"));
    pins(
      &items(std::vec![assign, arrow, pick]),
      "[a = b, () => {}, c ? d : e]",
      "[a = b, () => {}, c ? d : e]",
    );
    pins(&dot(items(std::vec![name("a")]), "b"), "[a].b", "[a].b");
    pins(
      &invoke(items(std::vec![name("a")]), std::vec![]),
      "[a]()",
      "[a]()",
    );
    let quoted = items(std::vec![crate::domain::ts_module::expr::Expr::string("y")]);
    pins(&quoted, "['y']", "['y']");
  }

  #[test]
  fn greater_than_prints_at_the_relational_level_and_is_left_associative() {
    // Test: `a > b`; `a + b > c` and `a > b + c` (the sum needs no group); `(a === b) > c` and `a === b > c`
    // (equality is looser, so it groups on the left and not on the right); `a > b > c` for a left-nested `>` and
    // `a > (b > c)` for a right-nested one; `x > -1`.
    // Justification: `>` is at `instanceof`'s level and every operator here is left-associative, so the right
    // operand groups when it binds equally and the left only when it binds more loosely.
    type Op = crate::domain::ts_module::binary_op::BinaryOp;
    let sum = |left, right| bin(Op::Add, left, right);
    pins(
      &bin(Op::GreaterThan, name("a"), name("b")),
      "a > b",
      "a > b",
    );
    let left_sum = bin(Op::GreaterThan, sum(name("a"), name("b")), name("c"));
    pins(&left_sum, "a + b > c", "a + b > c");
    let right_sum = bin(Op::GreaterThan, name("a"), sum(name("b"), name("c")));
    pins(&right_sum, "a > b + c", "a > b + c");
    let eq_left = bin(
      Op::GreaterThan,
      bin(Op::StrictEquals, name("a"), name("b")),
      name("c"),
    );
    pins(&eq_left, "(a === b) > c", "(a === b) > c");
    let eq_right = bin(
      Op::StrictEquals,
      name("a"),
      bin(Op::GreaterThan, name("b"), name("c")),
    );
    pins(&eq_right, "a === b > c", "a === b > c");
    let nested_left = bin(
      Op::GreaterThan,
      bin(Op::GreaterThan, name("a"), name("b")),
      name("c"),
    );
    pins(&nested_left, "a > b > c", "a > b > c");
    let nested_right = bin(
      Op::GreaterThan,
      name("a"),
      bin(Op::GreaterThan, name("b"), name("c")),
    );
    pins(&nested_right, "a > (b > c)", "a > (b > c)");
    let minus_one = crate::domain::ts_module::expr::Expr::number(-1.0);
    let negative = bin(Op::GreaterThan, name("x"), minus_one);
    pins(&negative, "x > -1", "x > -1");
  }

  #[test]
  fn a_template_prints_its_text_through_the_encoder_and_its_holes_ungrouped() {
    // Test: one hole and two; an empty head and tail; a hole holding a sum, an assignment and a nested template
    // (none grouped); text holding a backtick, `${`, a backslash, a line feed and a script close tag; a text part
    // that ends in a letter directly before a hole; and a template after `typeof`.
    // Justification: the text is caller text, so each of those characters must be neutralised by the one
    // encoder; a space inside a template is text, so the writer must add none at a hole; and a hole holds a
    // full expression, so nothing in one needs parentheses.
    let template = crate::domain::ts_module::expr::Expr::template;
    let one = template("Hello, ", name("who"), "!");
    pins(&one, "`Hello, ${who}!`", "`Hello, ${who}!`");
    let two = template("", name("a"), "").and_hole(name("b"), "");
    pins(&two, "`${a}${b}`", "`${a}${b}`");
    let sum = bin(
      crate::domain::ts_module::binary_op::BinaryOp::Add,
      name("a"),
      name("b"),
    );
    let assigned = crate::domain::ts_module::expr::Expr::assign(place("c"), name("d"));
    let nested = template("x", sum, "y")
      .and_hole(assigned, "")
      .and_hole(template("[", name("e"), "]"), "z");
    pins(
      &nested,
      "`x${a + b}y${c = d}${`[${e}]`}z`",
      "`x${a + b}y${c = d}${`[${e}]`}z`",
    );
    let hostile = template("a`b${c\\d\n</script>", name("e"), "word");
    pins(
      &hostile,
      "`a\\`b\\${c\\\\d\\n\\u003c/script>${e}word`",
      "`a\\`b\\${c\\\\d\\n\\u003c/script>${e}word`",
    );
    let before_hole = template("abc", name("d"), "");
    pins(&before_hole, "`abc${d}`", "`abc${d}`");
    let kind = crate::domain::ts_module::expr::Expr::type_of(template("", name("a"), ""));
    pins(&kind, "typeof `${a}`", "typeof `${a}`");
    let untouched = name("a").and_hole(name("b"), "c");
    pins(&untouched, "a", "a");
  }

  #[test]
  fn an_optional_link_prints_its_chain_and_is_grouped_where_a_chain_may_not_stand() {
    // Test: `a?.b`; `a?.b.c` and `a?.b()` continue the chain with no group; `a.b?.c`; a loose object is
    // grouped, `(a || b)?.c`; a chain as a `new` callee and as the object of an assignment target is grouped.
    // Justification: `new a?.b()` and `a?.b.c = d` are SyntaxErrors, so those two groups are required, and
    // a group anywhere else would end the chain early and change what is skipped.
    let member = |text: &str| match crate::domain::ts_module::member_name::MemberName::new(text) {
      std::result::Result::Ok(name) => name,
      std::result::Result::Err(refusal) => std::panic!("{refusal}"),
    };
    let opt = |object, text: &str| {
      crate::domain::ts_module::expr::Expr::optional_member(object, member(text))
    };
    pins(&opt(name("a"), "b"), "a?.b", "a?.b");
    pins(&dot(opt(name("a"), "b"), "c"), "a?.b.c", "a?.b.c");
    let called = crate::domain::ts_module::expr::Expr::call(opt(name("a"), "b"), std::vec![]);
    pins(&called, "a?.b()", "a?.b()");
    pins(&opt(dot(name("a"), "b"), "c"), "a.b?.c", "a.b?.c");
    let either = bin(
      crate::domain::ts_module::binary_op::BinaryOp::Or,
      name("a"),
      name("b"),
    );
    pins(&opt(either, "c"), "(a || b)?.c", "(a || b)?.c");
    let made = crate::domain::ts_module::expr::Expr::construct(opt(name("a"), "b"), std::vec![]);
    pins(&made, "new (a?.b)()", "new (a?.b)()");
    let place = crate::domain::ts_module::reference::Reference::Member {
      object: std::boxed::Box::new(opt(name("a"), "b")),
      property: member("c"),
    };
    let assigned = crate::domain::ts_module::expr::Expr::assign(place, name("d"));
    pins(&assigned, "(a?.b).c = d", "(a?.b).c = d");
  }

  #[test]
  fn an_optional_call_prints_its_chain_and_is_grouped_where_a_chain_may_not_stand() {
    // Test: `a?.()` and `a?.(b, c)`; `a.b?.()` keeps the member callee; `a?.().b` and `a?.()()` continue the chain
    // with no group; a loose callee is grouped, `(a || b)?.()`; a chain as a `new` callee and as the object of an
    // assignment target is grouped.
    // Justification: an optional call is a link of the chain, so what follows it is skipped with it; `new a?.()()`
    // and `a?.().b = c` are SyntaxErrors, so those two groups are required, and a group anywhere else would end
    // the chain early.
    let member = |text: &str| match crate::domain::ts_module::member_name::MemberName::new(text) {
      std::result::Result::Ok(name) => name,
      std::result::Result::Err(refusal) => std::panic!("{refusal}"),
    };
    let opt = |callee, args| crate::domain::ts_module::expr::Expr::optional_call(callee, args);
    pins(&opt(name("a"), std::vec![]), "a?.()", "a?.()");
    pins(
      &opt(name("a"), std::vec![name("b"), name("c")]),
      "a?.(b, c)",
      "a?.(b, c)",
    );
    pins(&opt(dot(name("a"), "b"), std::vec![]), "a.b?.()", "a.b?.()");
    pins(&dot(opt(name("a"), std::vec![]), "b"), "a?.().b", "a?.().b");
    let called =
      crate::domain::ts_module::expr::Expr::call(opt(name("a"), std::vec![]), std::vec![]);
    pins(&called, "a?.()()", "a?.()()");
    let either = bin(
      crate::domain::ts_module::binary_op::BinaryOp::Or,
      name("a"),
      name("b"),
    );
    pins(&opt(either, std::vec![]), "(a || b)?.()", "(a || b)?.()");
    let made =
      crate::domain::ts_module::expr::Expr::construct(opt(name("a"), std::vec![]), std::vec![]);
    pins(&made, "new (a?.())()", "new (a?.())()");
    let place = crate::domain::ts_module::reference::Reference::Member {
      object: std::boxed::Box::new(opt(name("a"), std::vec![])),
      property: member("b"),
    };
    let assigned = crate::domain::ts_module::expr::Expr::assign(place, name("c"));
    pins(&assigned, "(a?.()).b = c", "(a?.()).b = c");
  }

  #[test]
  fn a_spread_prints_where_an_argument_or_an_item_stands_and_is_never_grouped() {
    // Test: `f(...a)`, `f(a, ...b, c)`, `new F(...a)`, `a?.(...b)`, `[...a, b]`; a spread of a conditional, of an
    // assignment and of an arrow is not grouped.
    // Justification: a spread's operand is an AssignmentExpression, so `...a ? b : c` spreads the whole
    // conditional; a group there would be harmless but is not the printer's rule, and the pins fix the bytes.
    type Arg = crate::domain::ts_module::argument::Argument;
    let call = |items| crate::domain::ts_module::expr::Expr::call_with(name("f"), items);
    pins(
      &call(std::vec![Arg::Spread(name("a"))]),
      "f(...a)",
      "f(...a)",
    );
    pins(
      &call(std::vec![
        Arg::Value(name("a")),
        Arg::Spread(name("b")),
        Arg::Value(name("c")),
      ]),
      "f(a, ...b, c)",
      "f(a, ...b, c)",
    );
    let made = crate::domain::ts_module::expr::Expr::construct_with(
      name("F"),
      std::vec![Arg::Spread(name("a"))],
    );
    pins(&made, "new F(...a)", "new F(...a)");
    let maybe = crate::domain::ts_module::expr::Expr::optional_call_with(
      name("a"),
      std::vec![Arg::Spread(name("b"))],
    );
    pins(&maybe, "a?.(...b)", "a?.(...b)");
    let items = crate::domain::ts_module::expr::Expr::array_with(std::vec![
      Arg::Spread(name("a")),
      Arg::Value(name("b")),
    ]);
    pins(&items, "[...a, b]", "[...a, b]");
    let either = crate::domain::ts_module::expr::Expr::conditional(name("a"), name("b"), name("c"));
    pins(
      &call(std::vec![Arg::Spread(either)]),
      "f(...a ? b : c)",
      "f(...a ? b : c)",
    );
    let set = crate::domain::ts_module::expr::Expr::assign(place("a"), name("b"));
    pins(
      &call(std::vec![Arg::Spread(set)]),
      "f(...a = b)",
      "f(...a = b)",
    );
  }

  #[test]
  fn coalesce_is_always_grouped_beside_and_and_or() {
    // Test: `a ?? b`; `a ?? b ?? c` (left-associative, no group); a `??` on either side of `||` or `&&`, and an
    // `||` or `&&` on either side of `??`, is always grouped; an equality beside `??` is not.
    // Justification: `a ?? b || c` is a SyntaxError in every engine, so precedence alone cannot decide these.
    type Op = crate::domain::ts_module::binary_op::BinaryOp;
    let co = |l, r| bin(Op::Coalesce, l, r);
    pins(&co(name("a"), name("b")), "a ?? b", "a ?? b");
    pins(
      &co(co(name("a"), name("b")), name("c")),
      "a ?? b ?? c",
      "a ?? b ?? c",
    );
    pins(
      &co(name("a"), co(name("b"), name("c"))),
      "a ?? (b ?? c)",
      "a ?? (b ?? c)",
    );
    for (op, text) in [(Op::Or, "||"), (Op::And, "&&")] {
      let inner = bin(op, name("a"), name("b"));
      let left = std::format!("(a {text} b) ?? c");
      pins(&co(inner.clone(), name("c")), &left, &left);
      let right = std::format!("c ?? (a {text} b)");
      pins(&co(name("c"), inner), &right, &right);
      let outer_left = std::format!("(a ?? b) {text} c");
      pins(
        &bin(op, co(name("a"), name("b")), name("c")),
        &outer_left,
        &outer_left,
      );
      let outer_right = std::format!("c {text} (a ?? b)");
      pins(
        &bin(op, name("c"), co(name("a"), name("b"))),
        &outer_right,
        &outer_right,
      );
    }
    let eq = bin(Op::StrictEquals, name("a"), name("b"));
    pins(&co(eq, name("c")), "a === b ?? c", "a === b ?? c");
  }

  #[test]
  fn an_async_arrow_and_an_await_print_their_keywords() {
    // Test: `async () => {}`, an async arrow with a typed parameter and a return annotation (TypeScript only),
    // `await a`, `await a.b()`, `await (a + b)` and `await (a = b)` (a looser operand is grouped), `!await a`
    // and `await !a` (prefix operators nest without a group), and `(await a).b` (a member of an awaited value).
    // Justification: `async` and `await` are keywords the printer writes; `await` binds like `typeof`, so an
    // operand that binds more loosely is grouped and a member access on the awaited value is too.
    let arrow = crate::domain::ts_module::expr::Expr::async_arrow;
    let wait = crate::domain::ts_module::expr::Expr::await_of;
    let empty = arrow(std::vec![], std::option::Option::None, std::vec![]);
    pins(&empty, "async () => {}", "async () => {}");
    let number = crate::domain::ts_module::types::TsType::Number;
    let param = crate::domain::ts_module::binding::Binding::typed(
      match crate::domain::js_literal::js_ident::JsIdent::new("n") {
        std::result::Result::Ok(ident) => ident,
        std::result::Result::Err(refusal) => std::panic!("{refusal}"),
      },
      number.clone(),
    );
    let typed = arrow(
      std::vec![param],
      std::option::Option::Some(number),
      std::vec![],
    );
    pins(&typed, "async (n: number): number => {}", "async (n) => {}");
    pins(&wait(name("a")), "await a", "await a");
    let called = crate::domain::ts_module::expr::Expr::call(dot(name("a"), "b"), std::vec![]);
    pins(&wait(called), "await a.b()", "await a.b()");
    let sum = bin(
      crate::domain::ts_module::binary_op::BinaryOp::Add,
      name("a"),
      name("b"),
    );
    pins(&wait(sum), "await (a + b)", "await (a + b)");
    let assigned = crate::domain::ts_module::expr::Expr::assign(place("a"), name("b"));
    pins(&wait(assigned), "await (a = b)", "await (a = b)");
    let not = crate::domain::ts_module::expr::Expr::logical_not;
    pins(&not(wait(name("a"))), "!await a", "!await a");
    pins(&wait(not(name("a"))), "await !a", "await !a");
    pins(&dot(wait(name("a")), "b"), "(await a).b", "(await a).b");
    let in_sum = bin(
      crate::domain::ts_module::binary_op::BinaryOp::Add,
      wait(name("a")),
      name("b"),
    );
    pins(&in_sum, "await a + b", "await a + b");
    // An async arrow binds like an arrow, so as a callee and as a conditional's test it is grouped.
    let called = crate::domain::ts_module::expr::Expr::call(
      arrow(std::vec![], std::option::Option::None, std::vec![]),
      std::vec![],
    );
    pins(&called, "(async () => {})()", "(async () => {})()");
    let tested = crate::domain::ts_module::expr::Expr::conditional(
      arrow(std::vec![], std::option::Option::None, std::vec![]),
      name("a"),
      name("b"),
    );
    pins(
      &tested,
      "(async () => {}) ? a : b",
      "(async () => {}) ? a : b",
    );
  }

  #[test]
  fn less_than_always_prints_inside_its_own_parentheses() {
    // Test: `(a < b)` alone, as an operand of `>`, as two call arguments beside a `>` whose right operand is
    // grouped, as a conditional's test, nested in itself on either side, and with a sum on each side.
    // Justification: TypeScript reads `a < b > (c)` and `f(a < b, c > (d))` as a call with type arguments and
    // JavaScript reads comparisons (measured with oxc). Inside its own parentheses a `<` can never be read as
    // the start of a type-argument list, so both projections stay one program; and because it is its own
    // group, no holder ever adds a second pair.
    type Op = crate::domain::ts_module::binary_op::BinaryOp;
    let less = |left, right| bin(Op::LessThan, left, right);
    let more = |left, right| bin(Op::GreaterThan, left, right);
    let assign =
      |target: &str, value| crate::domain::ts_module::expr::Expr::assign(place(target), value);
    pins(&less(name("a"), name("b")), "(a < b)", "(a < b)");
    let chained = more(less(name("a"), name("b")), assign("c", name("d")));
    pins(&chained, "(a < b) > (c = d)", "(a < b) > (c = d)");
    let two_arguments = crate::domain::ts_module::expr::Expr::call(
      name("f"),
      std::vec![
        less(name("a"), name("b")),
        more(name("c"), assign("d", name("e")))
      ],
    );
    pins(
      &two_arguments,
      "f((a < b), c > (d = e))",
      "f((a < b), c > (d = e))",
    );
    let test = crate::domain::ts_module::expr::Expr::conditional(
      less(name("a"), name("b")),
      name("c"),
      name("d"),
    );
    pins(&test, "(a < b) ? c : d", "(a < b) ? c : d");
    pins(
      &less(less(name("a"), name("b")), name("c")),
      "((a < b) < c)",
      "((a < b) < c)",
    );
    pins(
      &less(name("a"), less(name("b"), name("c"))),
      "(a < (b < c))",
      "(a < (b < c))",
    );
    let sums = less(
      bin(Op::Add, name("a"), name("b")),
      bin(Op::Add, name("c"), name("d")),
    );
    pins(&sums, "(a + b < c + d)", "(a + b < c + d)");
    let loose = less(assign("a", name("b")), name("c"));
    pins(&loose, "((a = b) < c)", "((a = b) < c)");
  }

  #[test]
  fn the_other_comparisons_print_at_the_relational_level() {
    // Test: `a <= b` and `a >= b`; a sum on either side needs no group; equality groups on the left only; the
    // right operand groups when it binds equally.
    // Justification: `<=` and `>=` are relational like `>`, left-associative, and hold no `<` hazard: neither
    // can open a type-argument list.
    type Op = crate::domain::ts_module::binary_op::BinaryOp;
    for (op, text) in [(Op::LessThanOrEqual, "<="), (Op::GreaterThanOrEqual, ">=")] {
      let plain = std::format!("a {text} b");
      pins(&bin(op, name("a"), name("b")), &plain, &plain);
      let sums = std::format!("a + b {text} c + d");
      let both = bin(
        op,
        bin(Op::Add, name("a"), name("b")),
        bin(Op::Add, name("c"), name("d")),
      );
      pins(&both, &sums, &sums);
      let eq_left = std::format!("(a === b) {text} c");
      pins(
        &bin(op, bin(Op::StrictEquals, name("a"), name("b")), name("c")),
        &eq_left,
        &eq_left,
      );
      let nested_right = std::format!("a {text} (b {text} c)");
      pins(
        &bin(op, name("a"), bin(op, name("b"), name("c"))),
        &nested_right,
        &nested_right,
      );
      let nested_left = std::format!("a {text} b {text} c");
      pins(
        &bin(op, bin(op, name("a"), name("b")), name("c")),
        &nested_left,
        &nested_left,
      );
    }
  }

  #[test]
  fn the_two_tokens_that_hold_a_less_than_are_always_spaced() {
    // Test: whatever the right operand starts with (`!`, a name, a string holding `/script`, a negative number,
    // a group), `<` and `<=` are followed by exactly one space.
    // Justification: the token table lets these two tokens hold a `<` only because nothing can follow it
    // directly: `<!--`, `<script` and `</script` would otherwise form across the boundary.
    type Op = crate::domain::ts_module::binary_op::BinaryOp;
    let not = crate::domain::ts_module::expr::Expr::logical_not(name("b"));
    let rights = [
      not,
      name("script"),
      crate::domain::ts_module::expr::Expr::string("/script"),
      crate::domain::ts_module::expr::Expr::number(-1.0),
      bin(Op::LessThan, name("b"), name("c")),
    ];
    for op in [Op::LessThan, Op::LessThanOrEqual] {
      for right in &rights {
        let text = printed(
          &bin(op, name("a"), right.clone()),
          crate::domain::ts_module::projection::Projection::JavaScript,
        );
        let after: std::vec::Vec<&str> = text.split("a <").skip(1).collect();
        std::assert_eq!(after.len(), 1, "{text}");
        std::assert!(
          after[0].starts_with(' ') || after[0].starts_with("= "),
          "{text}"
        );
        std::assert!(
          !text.to_ascii_lowercase().contains("<!") && !text.contains("</"),
          "{text}"
        );
      }
    }
  }

  #[test]
  fn arithmetic_prints_at_its_levels_and_is_left_associative() {
    // Test: `a - b`, `a * b`, `a / b`, `a % b`; `a - b - c` for a left-nested `-` and `a - (b - c)` and `a - (b + c)` for
    // right-nested ones; `a + b * c` and `a * b + c` (the product needs no group), `(a + b) * c` and `a * (b + c)` (the
    // sum does); `a / (b * c)` and `a * b / c`; `a % b === 0`; `x * -1`, `-1 - x` and `a - -1` (a negative literal is a
    // prefix, tighter than both levels, and the spaced operator keeps `-` from meeting `-`).
    // Justification: `-` is at `+`'s level and `*`, `/`, `%` at one level above it, every one left-associative, so the
    // right operand groups when it binds equally and the left only when it binds more loosely; a wrong level or a
    // wrong side prints a program that parses into a different tree (and a different number).
    type Op = crate::domain::ts_module::binary_op::BinaryOp;
    pins(&bin(Op::Subtract, name("a"), name("b")), "a - b", "a - b");
    pins(&bin(Op::Multiply, name("a"), name("b")), "a * b", "a * b");
    pins(&bin(Op::Divide, name("a"), name("b")), "a / b", "a / b");
    pins(&bin(Op::Remainder, name("a"), name("b")), "a % b", "a % b");
    let left_minus = bin(
      Op::Subtract,
      bin(Op::Subtract, name("a"), name("b")),
      name("c"),
    );
    pins(&left_minus, "a - b - c", "a - b - c");
    let right_minus = bin(
      Op::Subtract,
      name("a"),
      bin(Op::Subtract, name("b"), name("c")),
    );
    pins(&right_minus, "a - (b - c)", "a - (b - c)");
    let right_sum = bin(Op::Subtract, name("a"), bin(Op::Add, name("b"), name("c")));
    pins(&right_sum, "a - (b + c)", "a - (b + c)");
    let sum_of_product = bin(Op::Add, name("a"), bin(Op::Multiply, name("b"), name("c")));
    pins(&sum_of_product, "a + b * c", "a + b * c");
    let product_then_sum = bin(Op::Add, bin(Op::Multiply, name("a"), name("b")), name("c"));
    pins(&product_then_sum, "a * b + c", "a * b + c");
    let product_of_left_sum = bin(Op::Multiply, bin(Op::Add, name("a"), name("b")), name("c"));
    pins(&product_of_left_sum, "(a + b) * c", "(a + b) * c");
    let product_of_right_sum = bin(Op::Multiply, name("a"), bin(Op::Add, name("b"), name("c")));
    pins(&product_of_right_sum, "a * (b + c)", "a * (b + c)");
    let product_of_difference = bin(
      Op::Multiply,
      bin(Op::Subtract, name("a"), name("b")),
      name("c"),
    );
    pins(&product_of_difference, "(a - b) * c", "(a - b) * c");
    let over_product = bin(
      Op::Divide,
      name("a"),
      bin(Op::Multiply, name("b"), name("c")),
    );
    pins(&over_product, "a / (b * c)", "a / (b * c)");
    let product_over = bin(
      Op::Divide,
      bin(Op::Multiply, name("a"), name("b")),
      name("c"),
    );
    pins(&product_over, "a * b / c", "a * b / c");
    let zero = crate::domain::ts_module::expr::Expr::number(0.0);
    let even = bin(
      Op::StrictEquals,
      bin(Op::Remainder, name("a"), name("b")),
      zero,
    );
    pins(&even, "a % b === 0", "a % b === 0");
    let minus_one = || crate::domain::ts_module::expr::Expr::number(-1.0);
    pins(
      &bin(Op::Multiply, name("x"), minus_one()),
      "x * -1",
      "x * -1",
    );
    pins(
      &bin(Op::Subtract, minus_one(), name("x")),
      "-1 - x",
      "-1 - x",
    );
    pins(
      &bin(Op::Subtract, name("a"), minus_one()),
      "a - -1",
      "a - -1",
    );
  }

  #[test]
  fn double_quote_quotes_a_string_double_and_escapes_its_own_quote() {
    // Test: under `DoubleQuote` a string is `"x"`, a string holding a double quote escapes it and one holding a
    // single quote leaves it raw, strings inside a construct and an array are double-quoted, and an object key
    // that needs quoting is double-quoted; under `SingleQuote` the same strings are single-quoted.
    // Justification: the style reaches every string literal through the writer's one quote, so each place a
    // string can sit (a literal, an argument, an item, a key) must print in it, and the old style must not move.
    let double = crate::domain::ts_module::print_style::PrintStyle::DoubleQuote;
    let classic = crate::domain::ts_module::print_style::PrintStyle::SingleQuote;
    let js = crate::domain::ts_module::projection::Projection::JavaScript;
    let text = |value: &str| crate::domain::ts_module::expr::Expr::string(value);
    std::assert_eq!(printed_in(&text("x"), js, double), "\"x\"");
    std::assert_eq!(printed_in(&text("x"), js, classic), "'x'");
    std::assert_eq!(
      printed_in(&text("say \"hi\""), js, double),
      "\"say \\\"hi\\\"\""
    );
    std::assert_eq!(printed_in(&text("it's"), js, double), "\"it's\"");
    let inner = fresh(
      name("Foo"),
      std::vec![text("x"), items(std::vec![text("y")])],
    );
    std::assert_eq!(printed_in(&inner, js, double), "new Foo(\"x\", [\"y\"])");
    std::assert_eq!(printed_in(&inner, js, classic), "new Foo('x', ['y'])");
    let object = crate::domain::ts_module::expr::Expr::object(std::vec![("a-b", text("v"))]);
    match object {
      std::result::Result::Ok(object) => {
        std::assert_eq!(printed_in(&object, js, double), "{ \"a-b\": \"v\" }")
      }
      std::result::Result::Err(refusal) => std::panic!("fixture object: {refusal}"),
    }
  }
  #[test]
  fn a_computed_member_prints_its_literal_key_in_brackets() {
    // Test: a string key through the encoder, an integer key, a call on an index, an index of a call, an
    // index inside an optional chain, an assignment to an index and to an index whose object is a chain.
    // Justification: the object groups as a member's does, `a?.b['c']` stays one chain, and a chain as the
    // object of an assignment target is grouped, because `a?.b['c'] = d` is a SyntaxError.
    let key = |text: &str| match crate::domain::ts_module::index_key::IndexKey::string(text) {
      std::result::Result::Ok(key) => key,
      std::result::Result::Err(refusal) => std::panic!("fixture key {text:?}: {refusal}"),
    };
    let index = crate::domain::ts_module::expr::Expr::index;
    let position = crate::domain::ts_module::index_key::IndexKey::position;
    pins(
      &index(name("a"), key("data-id")),
      "a['data-id']",
      "a['data-id']",
    );
    pins(&index(name("items"), position(0)), "items[0]", "items[0]");
    pins(
      &index(name("a"), key("</script>")),
      "a['\\u003c/script>']",
      "a['\\u003c/script>']",
    );
    let called =
      crate::domain::ts_module::expr::Expr::call(index(name("on"), key("load-end")), std::vec![]);
    pins(&called, "on['load-end']()", "on['load-end']()");
    let of_call = index(
      crate::domain::ts_module::expr::Expr::call(name("list"), std::vec![]),
      position(2),
    );
    pins(&of_call, "list()[2]", "list()[2]");
    let chain = || crate::domain::ts_module::expr::Expr::optional_member(name("a"), member("b"));
    pins(&index(chain(), key("c-d")), "a?.b['c-d']", "a?.b['c-d']");
    let write = crate::domain::ts_module::expr::Expr::assign(
      crate::domain::ts_module::reference::Reference::index(name("a"), key("c-d")),
      name("e"),
    );
    pins(&write, "a['c-d'] = e", "a['c-d'] = e");
    let chained_write = crate::domain::ts_module::expr::Expr::assign(
      crate::domain::ts_module::reference::Reference::index(chain(), key("c-d")),
      name("e"),
    );
    pins(&chained_write, "(a?.b)['c-d'] = e", "(a?.b)['c-d'] = e");
    // An index continues the chain, so a member written through it is grouped, and so is a `new` callee.
    let through = crate::domain::ts_module::expr::Expr::assign(
      crate::domain::ts_module::reference::Reference::member(
        index(chain(), key("c-d")),
        member("e"),
      ),
      name("f"),
    );
    pins(&through, "(a?.b['c-d']).e = f", "(a?.b['c-d']).e = f");
    let built =
      crate::domain::ts_module::expr::Expr::construct(index(chain(), key("c-d")), std::vec![]);
    pins(&built, "new (a?.b['c-d'])()", "new (a?.b['c-d'])()");
  }
  #[test]
  fn negation_power_and_in_group_as_the_grammar_requires() {
    // Test: `-a`, the negation of a number, of a negative number and of a negation; `**` nesting both ways;
    // a prefix operator and a negative number on the left of `**` (grouped) and on its right (bare); `in`.
    // Justification: `-a ** b` is a SyntaxError and `a ** b ** c` is `a ** (b ** c)`; `- -1` and `- -a` must not glue
    // into `--`, the decrement.
    let neg = crate::domain::ts_module::expr::Expr::negate;
    let num = crate::domain::ts_module::expr::Expr::number;
    let pow = |left, right| {
      bin(
        crate::domain::ts_module::binary_op::BinaryOp::Exponent,
        left,
        right,
      )
    };
    pins(&neg(name("a")), "-a", "-a");
    pins(&neg(num(1.0)), "-1", "-1");
    pins(&neg(num(-1.0)), "- -1", "- -1");
    pins(&neg(neg(name("a"))), "- -a", "- -a");
    pins(&neg(num(f64::NAN)), "-NaN", "-NaN");
    pins(&neg(num(f64::INFINITY)), "-Infinity", "-Infinity");
    pins(
      &pow(name("a"), pow(name("b"), name("c"))),
      "a ** b ** c",
      "a ** b ** c",
    );
    pins(
      &pow(pow(name("a"), name("b")), name("c")),
      "(a ** b) ** c",
      "(a ** b) ** c",
    );
    pins(&pow(neg(name("a")), name("b")), "(-a) ** b", "(-a) ** b");
    pins(&pow(num(-2.0), name("b")), "(-2) ** b", "(-2) ** b");
    pins(&pow(name("a"), neg(name("b"))), "a ** -b", "a ** -b");
    let product = bin(
      crate::domain::ts_module::binary_op::BinaryOp::Multiply,
      name("a"),
      name("b"),
    );
    pins(&pow(product, name("c")), "(a * b) ** c", "(a * b) ** c");
    let times_power = bin(
      crate::domain::ts_module::binary_op::BinaryOp::Multiply,
      name("a"),
      pow(name("b"), name("c")),
    );
    pins(&times_power, "a * b ** c", "a * b ** c");
    let has = bin(
      crate::domain::ts_module::binary_op::BinaryOp::In,
      crate::domain::ts_module::expr::Expr::string("k"),
      name("o"),
    );
    pins(&has, "'k' in o", "'k' in o");
    let in_sum = bin(
      crate::domain::ts_module::binary_op::BinaryOp::In,
      crate::domain::ts_module::expr::Expr::string("k"),
      bin(
        crate::domain::ts_module::binary_op::BinaryOp::Add,
        name("a"),
        name("b"),
      ),
    );
    pins(&in_sum, "'k' in a + b", "'k' in a + b");
    pins(
      &crate::domain::ts_module::expr::Expr::logical_not(has),
      "!('k' in o)",
      "!('k' in o)",
    );
  }

  #[test]
  fn an_assertion_prints_in_its_own_parentheses_in_both_projections() {
    // Test: `(a as string)`; a member of an assertion; an assertion of a sum (bare inside), of a comparison and
    // of an assignment (grouped inside); an assertion as a product's operand; an assertion of an optional chain
    // with a member after it; an assertion of an object literal.
    // Justification: the JavaScript keeps the TypeScript's parentheses, so erasing `as T` never changes what
    // groups with what: `(a + b as number) * 2` must not become `a + b * 2`. A value at comparison level or looser
    // is grouped inside, where `as` would otherwise bind to part of it.
    let string = crate::domain::ts_module::types::TsType::String;
    let number = crate::domain::ts_module::types::TsType::Number;
    let assert = crate::domain::ts_module::expr::Expr::as_type;
    pins(&assert(name("a"), string.clone()), "(a as string)", "(a)");
    let element = crate::domain::ts_module::types::TsType::Dom(
      crate::domain::ts_module::dom_interface::DomInterface::HtmlElement,
    );
    pins(
      &dot(assert(name("a"), element), "b"),
      "(a as HTMLElement).b",
      "(a).b",
    );
    let sum = bin(
      crate::domain::ts_module::binary_op::BinaryOp::Add,
      name("a"),
      name("b"),
    );
    pins(
      &assert(sum.clone(), number.clone()),
      "(a + b as number)",
      "(a + b)",
    );
    let product = bin(
      crate::domain::ts_module::binary_op::BinaryOp::Multiply,
      assert(sum, number.clone()),
      crate::domain::ts_module::expr::Expr::number(2.0),
    );
    pins(&product, "(a + b as number) * 2", "(a + b) * 2");
    let greater = bin(
      crate::domain::ts_module::binary_op::BinaryOp::GreaterThan,
      name("a"),
      name("b"),
    );
    pins(
      &assert(greater, crate::domain::ts_module::types::TsType::Boolean),
      "((a > b) as boolean)",
      "((a > b))",
    );
    let assigned = crate::domain::ts_module::expr::Expr::assign(place("a"), name("b"));
    pins(
      &assert(assigned, number),
      "((a = b) as number)",
      "((a = b))",
    );
    let chain = crate::domain::ts_module::expr::Expr::optional_member(name("a"), member("b"));
    pins(
      &dot(assert(chain, string), "c"),
      "(a?.b as string).c",
      "(a?.b).c",
    );
    pins(
      &assert(
        match crate::domain::ts_module::expr::Expr::object(std::vec![]) {
          std::result::Result::Ok(empty) => empty,
          std::result::Result::Err(refusal) => std::panic!("fixture object: {refusal}"),
        },
        crate::domain::ts_module::types::TsType::record(
          crate::domain::ts_module::types::TsType::Number,
        ),
      ),
      "({} as Record< string, number>)",
      "({})",
    );
  }

  #[test]
  fn undefined_and_a_run_time_key_print_as_written() {
    // Test: `undefined` prints `undefined` in both projections; a run-time key prints `a[i]`; a key that is a sum
    // prints `a[i + 1]`, ungrouped inside the brackets; an array literal keeps its brackets as the object,
    // `['x'][i]`; and the read compared with `undefined` prints `a[i] === undefined`.
    // Justification: the typed layer's array read and its guard print through these arms. A grouped key would
    // still parse, but the pins say the brackets alone delimit it, and a lost key would read another property.
    pins(
      &crate::domain::ts_module::expr::Expr::undefined(),
      "undefined",
      "undefined",
    );
    let at = |object: crate::domain::ts_module::expr::Expr,
              key: crate::domain::ts_module::expr::Expr| {
      crate::domain::ts_module::expr::Expr::index(
        object,
        crate::domain::ts_module::index_key::IndexKey::computed(key),
      )
    };
    pins(&at(name("a"), name("i")), "a[i]", "a[i]");
    pins(
      &at(
        name("a"),
        bin(
          crate::domain::ts_module::binary_op::BinaryOp::Add,
          name("i"),
          crate::domain::ts_module::expr::Expr::number(1.0),
        ),
      ),
      "a[i + 1]",
      "a[i + 1]",
    );
    pins(
      &at(
        crate::domain::ts_module::expr::Expr::array(std::vec![
          crate::domain::ts_module::expr::Expr::string("x")
        ]),
        name("i"),
      ),
      "['x'][i]",
      "['x'][i]",
    );
    pins(
      &bin(
        crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
        at(name("a"), name("i")),
        crate::domain::ts_module::expr::Expr::undefined(),
      ),
      "a[i] === undefined",
      "a[i] === undefined",
    );
  }

  #[test]
  fn a_crossing_mark_prints_its_value_alone_and_changes_no_grouping() {
    // Test: each of eight expressions prints byte for byte as its unmarked twin in both projections: a marked
    // arrow; `new (f())()` with the call marked; `(1).toString` with the number marked; `a ?? (b || c)` with
    // the `||` marked; `new (a?.b)()` with the chain marked; `new (1)()` with the number marked;
    // `a * (b + c)` with the sum marked; and a mark inside a mark.
    // Justification: the marker is for the capability audit only (the owner's ruling "Typed crossing marker"), so
    // a grouping check that saw the mark instead of its value would print a different program: `new f()()`,
    // `1.toString`, `a ?? b || c` (a SyntaxError), `new a?.b()` (a SyntaxError) or `a * b + c`.
    type Expr = crate::domain::ts_module::expr::Expr;
    type Op = crate::domain::ts_module::binary_op::BinaryOp;
    /// A read of `text`.
    fn read(text: &str) -> Expr {
      Expr::ident(crate::domain::js_literal::js_ident::JsIdent::new(text).expect("a fixture name"))
    }
    /// The member name `text`.
    fn member(text: &str) -> crate::domain::ts_module::member_name::MemberName {
      crate::domain::ts_module::member_name::MemberName::new(text).expect("a fixture member")
    }
    let none = std::vec::Vec::new;
    /// One expression built around a marking function: the identity, or a crossing mark.
    type Shape = fn(&dyn Fn(Expr) -> Expr) -> Expr;
    let shapes: [Shape; 8] = [
      |mark| {
        mark(Expr::arrow(
          std::vec::Vec::new(),
          std::option::Option::None,
          std::vec::Vec::new(),
        ))
      },
      |mark| {
        Expr::construct(
          mark(Expr::call(read("f"), std::vec::Vec::new())),
          std::vec::Vec::new(),
        )
      },
      |mark| Expr::member(mark(Expr::number(1.0)), member("toString")),
      |mark| {
        Expr::binary(
          Op::Coalesce,
          read("a"),
          mark(Expr::binary(Op::Or, read("b"), read("c"))),
        )
      },
      |mark| {
        Expr::construct(
          mark(Expr::optional_member(read("a"), member("b"))),
          std::vec::Vec::new(),
        )
      },
      |mark| Expr::construct(mark(Expr::number(1.0)), std::vec::Vec::new()),
      |mark| {
        Expr::binary(
          Op::Multiply,
          read("a"),
          mark(Expr::binary(Op::Add, read("b"), read("c"))),
        )
      },
      |mark| mark(mark(read("x"))),
    ];
    let page = crate::domain::environment::target_environment::Environment::Page;
    for shape in shapes {
      let unmarked = shape(&|value| value);
      let marked = shape(&|value| Expr::crossing(page, value));
      std::assert_ne!(marked, unmarked);
      for projection in [
        crate::domain::ts_module::projection::Projection::TypeScript,
        crate::domain::ts_module::projection::Projection::JavaScript,
      ] {
        std::assert_eq!(
          printed(&marked, projection),
          printed(&unmarked, projection),
          "{unmarked:?}"
        );
      }
    }
    let grouped = Expr::construct(Expr::crossing(page, Expr::call(read("f"), none())), none());
    pins(&grouped, "new (f())()", "new (f())()");
    let number = Expr::member(Expr::crossing(page, Expr::number(1.0)), member("toString"));
    pins(&number, "(1).toString", "(1).toString");
    let mixed = Expr::binary(
      Op::Coalesce,
      read("a"),
      Expr::crossing(page, Expr::binary(Op::Or, read("b"), read("c"))),
    );
    pins(&mixed, "a ?? (b || c)", "a ?? (b || c)");
    let chain = Expr::construct(
      Expr::crossing(page, Expr::optional_member(read("a"), member("b"))),
      none(),
    );
    pins(&chain, "new (a?.b)()", "new (a?.b)()");
    let numbered = Expr::construct(Expr::crossing(page, Expr::number(1.0)), none());
    pins(&numbered, "new (1)()", "new (1)()");
    let product = Expr::binary(
      Op::Multiply,
      read("a"),
      Expr::crossing(page, Expr::binary(Op::Add, read("b"), read("c"))),
    );
    pins(&product, "a * (b + c)", "a * (b + c)");
  }

  #[test]
  fn a_value_arrow_prints_its_value_as_its_body_wrapped_only_when_it_begins_with_a_brace() {
    // Test: `(item: number): number => item` in TypeScript and `(item) => item` in JavaScript; an object literal value
    // is `() => ({ a: 1 })` and a member of one `() => ({ a: 1 }.a)`, each wrapped whole; a conditional value and a
    // nested value arrow print bare; a value arrow called at once is `(() => 1)()`.
    // Justification: a body that begins with `{` is a block, so `() => { a: 1 }` would be a block holding a label,
    // returning `undefined`; every other value the model builds is an assignment expression, which a body may be.
    // As an operand the arrow binds as loosely as an assignment, so a callee is grouped.
    let item = match crate::domain::js_literal::js_ident::JsIdent::new("item") {
      std::result::Result::Ok(ident) => ident,
      std::result::Result::Err(refusal) => std::panic!("fixture name: {refusal}"),
    };
    let number = std::option::Option::Some(crate::domain::ts_module::types::TsType::Number);
    let identity = crate::domain::ts_module::expr::Expr::value_arrow(
      std::vec![crate::domain::ts_module::binding::Binding::typed(
        item,
        crate::domain::ts_module::types::TsType::Number,
      )],
      number,
      name("item"),
    );
    pins(
      &identity,
      "(item: number): number => item",
      "(item) => item",
    );
    let literal = match crate::domain::ts_module::expr::Expr::object(std::vec![(
      "a",
      crate::domain::ts_module::expr::Expr::number(1.0)
    )]) {
      std::result::Result::Ok(expr) => expr,
      std::result::Result::Err(refusal) => std::panic!("fixture object: {refusal}"),
    };
    let none = std::option::Option::None;
    let object =
      crate::domain::ts_module::expr::Expr::value_arrow(std::vec![], none.clone(), literal.clone());
    pins(&object, "() => ({ a: 1 })", "() => ({ a: 1 })");
    let read = crate::domain::ts_module::expr::Expr::value_arrow(
      std::vec![],
      none.clone(),
      dot(literal, "a"),
    );
    pins(&read, "() => ({ a: 1 }.a)", "() => ({ a: 1 }.a)");
    let choice = crate::domain::ts_module::expr::Expr::value_arrow(
      std::vec![],
      none.clone(),
      crate::domain::ts_module::expr::Expr::conditional(name("a"), name("b"), name("c")),
    );
    pins(&choice, "() => a ? b : c", "() => a ? b : c");
    let one = crate::domain::ts_module::expr::Expr::value_arrow(
      std::vec![],
      none.clone(),
      crate::domain::ts_module::expr::Expr::number(1.0),
    );
    let curried = crate::domain::ts_module::expr::Expr::value_arrow(std::vec![], none, one.clone());
    pins(&curried, "() => () => 1", "() => () => 1");
    let called = crate::domain::ts_module::expr::Expr::call(one, std::vec![]);
    pins(&called, "(() => 1)()", "(() => 1)()");
  }

  #[test]
  fn a_marked_left_operand_beside_coalesce_is_grouped_as_its_unmarked_twin() {
    // Test: `(a || b) ?? c`, `(a && b) ?? c` and `(a ?? b) || c` print with their left operand grouped in both
    // projections, its value marked for a crossing or not.
    // Justification: a left operand at its operator's own level is grouped only because `??` may not stand bare
    // beside `&&` or `||`; a check that saw the mark instead of its value would print `a || b ?? c`, a SyntaxError.
    type Expr = crate::domain::ts_module::expr::Expr;
    type Op = crate::domain::ts_module::binary_op::BinaryOp;
    /// A read of `text`.
    fn read(text: &str) -> Expr {
      Expr::ident(crate::domain::js_literal::js_ident::JsIdent::new(text).expect("a fixture name"))
    }
    let page = crate::domain::environment::target_environment::Environment::Page;
    for (inner, outer, spelled) in [
      (Op::Or, Op::Coalesce, "(a || b) ?? c"),
      (Op::And, Op::Coalesce, "(a && b) ?? c"),
      (Op::Coalesce, Op::Or, "(a ?? b) || c"),
    ] {
      let unmarked = Expr::binary(inner, read("a"), read("b"));
      for left in [unmarked.clone(), Expr::crossing(page, unmarked)] {
        pins(&Expr::binary(outer, left, read("c")), spelled, spelled);
      }
    }
  }

  #[test]
  fn a_dynamic_import_is_its_own_group_and_asserts_a_promise_of_unknown_in_typescript() {
    // Test: a constant specifier prints `(import('./a.js') as Promise<unknown>)` in TypeScript and
    // `(import('./a.js'))` in JavaScript; an extension URL prints the `chrome.runtime.getURL` call inside; as an
    // `await` operand and as a member object it adds no second group.
    // Justification: the assertion is what makes TypeScript type the namespace `unknown` (a bare `import()` is
    // `Promise<any>`), and the group keeps `as` from reaching past the call it asserts.
    type Expr = crate::domain::ts_module::expr::Expr;
    struct Module;
    impl crate::domain::ts_module::static_path::StaticPath for Module {
      const PATH: &'static str = "./a.js";
    }
    let literal = Expr::dynamic_import(
      crate::domain::ts_module::import_specifier::ImportSpecifier::literal::<Module>(),
    );
    pins(
      &literal,
      "(import('./a.js') as Promise< unknown>)",
      "(import('./a.js'))",
    );
    let url = Expr::dynamic_import(
      crate::domain::ts_module::import_specifier::ImportSpecifier::extension_url(
        crate::domain::ts_module::extension_url::ExtensionUrl::get_url::<Module>(),
      ),
    );
    pins(
      &url,
      "(import(chrome.runtime.getURL('./a.js')) as Promise< unknown>)",
      "(import(chrome.runtime.getURL('./a.js')))",
    );
    pins(
      &Expr::await_of(literal.clone()),
      "await (import('./a.js') as Promise< unknown>)",
      "await (import('./a.js'))",
    );
    pins(
      &dot(literal, "then"),
      "(import('./a.js') as Promise< unknown>).then",
      "(import('./a.js')).then",
    );
  }

  #[test]
  fn a_computed_specifier_prints_whole_inside_the_one_import_call() {
    // Test: the import of `base + 'a.js'` prints `(import(base + 'a.js') as Promise< unknown>)` in TypeScript and
    // `(import(base + 'a.js'))` in JavaScript; a conditional specifier, the loosest the model makes, is not grouped;
    // a string holding a quote, `</script>` and `<!--` prints through the one encoder; as an `await` operand and as
    // a member object the import adds no second group.
    // Justification: the argument of `import(…)` is an assignment expression, so a group there would be a second
    // spelling of one tree, and a missing outer group would let the `as` reach past the call; the specifier's text
    // is evaluated when the program runs, so the only guard on a string in it is the encoder.
    type Expr = crate::domain::ts_module::expr::Expr;
    let add = crate::domain::ts_module::binary_op::BinaryOp::Add;
    let joined = Expr::dynamic_import_computed(bin(add, name("base"), Expr::string("a.js")));
    pins(
      &joined,
      "(import(base + 'a.js') as Promise< unknown>)",
      "(import(base + 'a.js'))",
    );
    pins(
      &Expr::dynamic_import_computed(cond(
        name("flag"),
        Expr::string("a.js"),
        Expr::string("b.js"),
      )),
      "(import(flag ? 'a.js' : 'b.js') as Promise< unknown>)",
      "(import(flag ? 'a.js' : 'b.js'))",
    );
    let hazard = Expr::dynamic_import_computed(bin(add, name("base"), Expr::string(HAZARD)));
    pins(
      &hazard,
      &std::format!("(import(base + {ENCODED}) as Promise< unknown>)"),
      &std::format!("(import(base + {ENCODED}))"),
    );
    pins(
      &Expr::await_of(joined.clone()),
      "await (import(base + 'a.js') as Promise< unknown>)",
      "await (import(base + 'a.js'))",
    );
    pins(
      &dot(joined, "then"),
      "(import(base + 'a.js') as Promise< unknown>).then",
      "(import(base + 'a.js')).then",
    );
  }

  #[test]
  fn an_optional_index_prints_its_chain_and_is_grouped_where_a_chain_may_not_stand() {
    // Test: `a?.['2fa']`; `S0?.STORE?.['2fa']`, `a?.['2fa'].b` and `a?.['2fa']()` continue the chain with no group;
    // `a.b?.['2fa']`; a loose object is grouped, `(a || b)?.['2fa']`; a chain as a `new` callee and as the object of
    // an assignment target is grouped.
    // Justification: an optional index is a link of the chain, so what follows it is skipped with it; `new
    // a?.['2fa']()` and `a?.['2fa'].b = c` are SyntaxErrors, so those two groups are required, and a group anywhere
    // else would end the chain early.
    let member = |text: &str| match crate::domain::ts_module::member_name::MemberName::new(text) {
      std::result::Result::Ok(name) => name,
      std::result::Result::Err(refusal) => std::panic!("{refusal}"),
    };
    let opt = |object| match crate::domain::ts_module::index_key::IndexKey::string("2fa") {
      std::result::Result::Ok(key) => {
        crate::domain::ts_module::expr::Expr::optional_index(object, key)
      }
      std::result::Result::Err(refusal) => std::panic!("{refusal}"),
    };
    pins(&opt(name("a")), "a?.['2fa']", "a?.['2fa']");
    let store = crate::domain::ts_module::expr::Expr::optional_member(name("S0"), member("STORE"));
    pins(&opt(store), "S0?.STORE?.['2fa']", "S0?.STORE?.['2fa']");
    pins(&dot(opt(name("a")), "b"), "a?.['2fa'].b", "a?.['2fa'].b");
    let called = crate::domain::ts_module::expr::Expr::call(opt(name("a")), std::vec![]);
    pins(&called, "a?.['2fa']()", "a?.['2fa']()");
    pins(&opt(dot(name("a"), "b")), "a.b?.['2fa']", "a.b?.['2fa']");
    let either = bin(
      crate::domain::ts_module::binary_op::BinaryOp::Or,
      name("a"),
      name("b"),
    );
    pins(&opt(either), "(a || b)?.['2fa']", "(a || b)?.['2fa']");
    let made = crate::domain::ts_module::expr::Expr::construct(opt(name("a")), std::vec![]);
    pins(&made, "new (a?.['2fa'])()", "new (a?.['2fa'])()");
    let place = crate::domain::ts_module::reference::Reference::Member {
      object: std::boxed::Box::new(opt(name("a"))),
      property: member("b"),
    };
    let assigned = crate::domain::ts_module::expr::Expr::assign(place, name("c"));
    pins(&assigned, "(a?.['2fa']).b = c", "(a?.['2fa']).b = c");
  }
}
