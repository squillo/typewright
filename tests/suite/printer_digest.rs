//! The model-side structural digest, pinned node by node.
//!
//! The digest (`corpus/digest.rs`, grammar at its head) is one half of the printer-correctness check: the
//! oracle computes the other half from oxc's parse of the printed text, and the two must be byte-equal.
//! If this half were wrong the comparison would fail, or worse pass, for the wrong reason, so each node
//! kind is pinned here against the GRAMMAR, with the expected text derived by hand from it and not copied
//! from the walker's output (a number's bits are the IEEE-754 pattern: 1.5 is 0x3ff8..., -0 is 0x8000...).
//!
//! Revision History
//! - 2026-10-23T22:05:00Z @AI(typewright-v1 P2): NEW.
//! - 2026-11-01T15:18:50Z @AI(typewright-v1 P11 step A1): one test pins the `(cond ...)` node, hand-derived from the grammar; no existing test changed.
//! - 2026-11-08T20:58:53Z @AI(typewright-v1 W6 landing lane E): three tests pin `(new ...)`, `(array ...)` and the operator word `gt`, hand-derived from the grammar; no existing test changed.
//! - 2026-11-09T15:47:49Z @AI(typewright-v1 /loop X3 pre-check): rustfmt reflow only (`cargo fmt` on the pinned stable 1.98.1, as verify.sh step 1 checks it); no token, string literal or expected value changed.
//! - 2026-11-14T15:05:00Z @AI(a consumer calculator seam, the owner 2026-11-14: "Fold it into rung-6"): one test pins the operator words `sub`, `mul`, `div` and `rem` over their operands in source order, and the two nestings of `-` apart; no existing test changed.
//! - 2026-11-15T03:05:00Z @AI(typewright-v1 TW-11 S1, L6): `the_comparisons_digest_with_the_words_lt_le_ge`.
//! - 2026-11-15T03:40:00Z @AI(typewright-v1 TW-11 S1, L1): `a_function_declaration_digests_with_its_name_its_parameters_and_its_body`.
//! - 2026-11-15T04:15:00Z @AI(typewright-v1 TW-11 S1, L2): `async_and_await_digest_with_their_own_words`.
//! - 2026-11-15T05:30:00Z @AI(typewright-v1 TW-11 S1, L14): the markers for the two new dependencies (`unicode-ident`, `unicode-normalization`).
//! - 2026-11-15T06:20:00Z @AI(typewright-v1 TW-11 L9): `a_default_export_and_the_import_forms_digest_with_their_own_words`.
//! - 2026-11-15T10:20:00Z @AI(typewright-v1 phase 0): `an_exported_function_declaration_digests_as_an_export`, found missing by the mutation gate (row X110 survived).
//! - 2026-11-17T01:00:00Z @AI(typewright-v1 TW-11 L3): the template literal test for this file (TW-11 L3).
//! - 2026-11-17T20:30:00Z @AI(typewright-v1 TW-11 L5, L7, L10): hand pins for `coalesce`, the optional chain, `throw`/`try`/`forof`/`while`/`break`/`continue` and the container types. Their digest mutants (X159, X163, X164, X169-X171, X175, X176) survived on the M1 without them.
//! - 2026-11-17T21:40:00Z @AI(typewright-v1 TW-11 L4): the hand pin for `(index EXPR KEY)`.
//! - 2026-11-17T23:00:00Z @AI(typewright-v1 TW-11 L6): the hand pin for `neg`, `pow` and `in`.
//! - 2026-11-18T00:00:00Z @AI(typewright-v1 TW-11 L7): the hand pin for `switch`.
//! - 2026-11-18T01:00:00Z @AI(typewright-v1 TW-11 L10): the hand pin for `any`, function types and object types.
//! - 2026-11-18T02:00:00Z @AI(typewright-v1 TW-11 L10): the hand pin for `as`, in both readings.
//! - 2026-11-18T02:30:00Z @AI(typewright-v1 TW-11 L8): the hand pin for a class, in both readings.
//! - 2026-11-18T02:50:00Z @AI(typewright-v1 TW-11 L10): the hand pin for `NodeListOf`.
//! - 2026-11-18T03:20:00Z @AI(typewright-v1 TW-11 L8): the hand pin for `export class`.
//! - 2026-11-18T04:40:00Z @AI(typewright-v1 TW-11 L5 follow-up): the hand pin for an optional call.
//! - 2026-11-18T05:06:00Z @AI(typewright-v1 TW-11, spread): the hand pin for a spread in a call, a `new` and an array.
//! - 2026-11-18T12:55:00Z @AI(typewright-v1 TW-11 L10, on the owner's ruling (2026-11-18, "One neutral word")): two expected digests re-pinned from `(ty dom NAME)` to `(ty name NAME)`; nothing else changed.
//! - 2026-11-18T13:04:00Z @AI(typewright-v1 TW-11 L10, named types): the hand pin for a named type and a generic.
//! - 2026-11-18T13:22:00Z @AI(typewright-v1 TW-11 L9, type imports): the hand pin for a type import in both readings.
//! - 2026-11-18T13:32:00Z @AI(typewright-v1 TW-11 L8, destructuring): the hand pin for a destructuring in both readings.
//! - 2026-11-18T14:03:00Z @AI(typewright-v1 TW-11 L12, the Svelte oracle): the component digest (`corpus/component.rs`) is pinned here by hand, and this target writes the Svelte components the oracle reads (`the_svelte_components_are_written_for_the_oracle`).
//! - 2026-11-18T14:32:00Z @AI(typewright-v1 TW-11, Unicode names, on the owner's ruling "A name enum per position"): `a_unicode_name_digests_as_its_text` pins a `UnicodeIdent` binding, write and read.
//! - 2026-11-18T18:40:00Z @AI(typewright-v1 TW-11, the Svelte content model, on the owner's ruling "Refuse both, Svelte's rules"): `structure()` and `the_structure_the_content_model_admits_is_printed_and_written_for_the_oracle`, the positive control written as `svelte_structure`.
//! - 2026-11-18T19:58:38Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Always", whose card re-pinned this crate's sink pins): the sink digest test expects the markup inside `(call (name typewright$html) ...)` after the wrapper's `const`, and one typed row with the ambient declaration.
//! - 2026-11-18T20:05:46Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's rulings "Module script, declare var" and "One wrapper per component"): two components pinned by hand and emitted for the oracle: one whose script writes a sink (`svelte_sink_script`), one whose markup alone does (`svelte_sink_markup`, a script holding the wrapper alone).
//! - 2026-11-18T20:20:09Z @AI(typewright-v1 TW-11, Trusted Types): a module that writes a sink digests its declaration and wrapper after its imports (`declare global` beside an import, `declare var` for a run alone), by hand.
//! - 2026-11-18T21:50:53Z @AI(typewright-v1 TW-11, typed index): `undefined` digests as `(name undefined)`. A typed array read digests its run-time key as `(index (name items) (name index))`.
//! - 2026-11-19T04:02:31Z @AI(typewright-v1, declaration slice, on the owner's rulings "Both" and "Next, after keyed record"): `an_interface_and_a_type_alias_digest_in_the_typescript_reading_only`, written by hand from the grammar.
//! - 2026-11-19T04:44:06Z @AI(typewright-v1, literal types, for the a consumer lane's ports): `a_literal_type_digests_as_its_one_value`, written by hand from the grammar.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): the `serde-trace` feature's two crates marked, present only on an `--all-features` leg.
//! - 2026-11-19T23:16:55Z @AI(typewright-v1, Svelte imports for a consumer's Layout-by-route, on the owner's ruling "Typed imports field"): every component built here gains `imports: vec![]`; two tests pin a component's imports, in both projections with hand-written digests, and write `svelte_imports` and `svelte_type_import` for the oracle. No expected value changed.
//! - 2026-11-19T23:40:58Z @AI(typewright-v1, Svelte blocks for a consumer's Layout-by-route): `if_branch` and one test pinning an `{#if}` block (`{:else if}`, `{:else}`, a nested block) in both projections with hand-written digests, written as `svelte_if_blocks` for the oracle; one test that a sink written in a block's condition or branch is served by the component's wrapper, written as `svelte_sink_block_condition` and `svelte_sink_block_branch`. No expected value changed.
//! - 2026-11-20T03:16:00Z @AI(typewright-v1, Svelte component and render tags for a consumer's Layout-by-route): one test pins a consumer's Layout, `$props()` destructured to its typed `children`, then `<Fill_HOME_HEADER />{@render children()}`, in both projections with hand-written digests, and writes `svelte_layout` for the oracle. No expected value changed.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-26T13:34:45Z @AI(typewright-v1 TW-7 arrays, on the owner's ruling "New TsReadonlyArray<T>"): a hand pin for `(ty readonlyarray TYPE)`, appended last.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-5, on the owner's ruling "One reductive landing first"): `HtmlSinkWrite::DocumentWrite` is deleted. The sink digest test loses its `document.write` row, and its typed row writes `el.innerHTML`; `write_p` is `el.innerHTML = '<p>w</p>'`, so the four tests that write it expect `(assign (member (name el) innerHTML) ...)` and print `el.innerHTML = typewright$html('<p>w</p>');`. Pinned values edited with the owner's permission, derived by hand from the grammar.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): moved from `tests/printer_digest.rs` into the one suite (`tests/suite/main.rs`) as a module; the dependency markers are in `main.rs` once, the `mod` lines of the shared corpus modules are gone (`main.rs` declares each once) and each call names its module by path (`crate::corpus`, `crate::corpus::digest`, `crate::component`); no test body or expected value changes otherwise.
//! - 2026-11-28T20:40:46Z @AI(typewright-v1 iteration landing I1, on the owner's ruling "Expression body when it can"): a test that a value arrow digests as `(valuearrow ...)`, appended last.
//! - 2026-11-28T20:41:39Z @AI(typewright-v1 iteration landing I4, on the owner's ruling "Replace with a match"): pin the switch tree of a match.
//! - 2026-11-28T21:05:33Z @AI(typewright-v1 TW-11 L8, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): pin and emit all four forms in a projected class.
//! - 2026-11-28T22:21:02Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): convert the ASCII fixture names at widened pattern positions.
//! - 2026-11-28T22:33:37Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): use checked names for loop items and catch parameters.
//! - 2026-11-29T00:09:27Z @AI(typewright-v1 TW-11 take-in, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): the L8 pattern leaves convert their checked identifier `.into()` a `Name`, the binding type of pattern leaves and rests since the Unicode binding landing.
//! - 2026-11-29T00:23:23Z @AI(typewright-v1 retiring Switch, on the owner's ruling "Retire it now (Recommended)"): the `Switch` digest test is deleted; the `Match` digest test reads the same grammar.
//! - 2026-11-29T19:38:10Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): pin both node-list trees and the generic HTML collection reading.
//! - 2026-11-29T19:27:46Z @AI(typewright-v1 TW-4 audit projection, per the PRD's §3.6 "The audit projection" and §3.2 "derived, never supplied"): pin both audit script tags when a component writes a sink.
//! - 2026-12-03T20:33:56Z @AI(typewright-v1 G8, on the owner's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T02:55:40Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): a hand pin for `(ty qualified NAME NAME+)`, appended last.
//! - 2026-12-22T03:48:16Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): a hand pin for `(ty import STR NAME)`, appended last.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): a hand pin for `(ty typeof NAME)`, appended last.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).
//! - 2026-12-31T03:17:17Z @AI(typewright-v1 0.2.0 Phase D step (b), the optional index the web i18n store asked for (ICONS ask 2), under TW-11's optional chaining): a test that an optional index digests as a link of its chain, appended LAST.

type Failure = std::boxed::Box<dyn std::error::Error>;
type Expr = typewright::domain::ts_module::expr::Expr;
type Stmt = typewright::domain::ts_module::stmt::Stmt;
type Ty = typewright::domain::ts_module::types::TsType;

/// A checked name.
fn id(text: &str) -> Result<typewright::domain::js_literal::js_ident::JsIdent, Failure> {
  Ok(typewright::domain::js_literal::js_ident::JsIdent::new(
    text,
  )?)
}

/// The read of the name `text`.
fn name(text: &str) -> Result<Expr, Failure> {
  Ok(Expr::ident(id(text)?))
}

/// `object.property`.
fn member(object: Expr, property: &str) -> Result<Expr, Failure> {
  Ok(Expr::member(
    object,
    typewright::domain::ts_module::member_name::MemberName::new(property)?,
  ))
}

/// An untyped binding.
fn plain(text: &str) -> Result<typewright::domain::ts_module::binding::Binding, Failure> {
  Ok(typewright::domain::ts_module::binding::Binding::untyped(
    id(text)?,
  ))
}

/// A binding annotated `ty`.
fn typed(text: &str, ty: Ty) -> Result<typewright::domain::ts_module::binding::Binding, Failure> {
  Ok(typewright::domain::ts_module::binding::Binding::typed(
    id(text)?,
    ty,
  ))
}

/// The digest of the house IIFE of `body`, in the TypeScript (`true`) or JavaScript (`false`) reading.
fn of_body(body: Vec<Stmt>, typed: bool) -> String {
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    body,
  );
  crate::corpus::digest::digest(&module, typed)
}

/// The digest of the ES module of `items`.
fn of_items(
  items: Vec<typewright::domain::ts_module::module_item::ModuleItem>,
  typed: bool,
) -> String {
  let module = typewright::domain::ts_module::module::TsModule::module(
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    items,
  );
  crate::corpus::digest::digest(&module, typed)
}

/// The digest of one expression statement, JavaScript reading.
fn of_expr(value: Expr) -> String {
  of_body(vec![Stmt::Expression(value)], false)
}

#[test]
fn a_run_time_key_digests_as_its_expression() -> Result<(), Failure> {
  // Test: a typed array read at a declared index digests as `(index (name items) (name index))`, and its guard as
  // the test `(binary eq (name item) (name undefined))`.
  // Justification: only the typed layer builds a run-time key, so this is the one way to reach that arm of the
  // digest; the oracle compares the same form, read from oxc's parse of the printed `items[index]`.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let one = b.number(1.0);
      let list = b.array(&one, &[])?;
      let items = b.constant("items", &list)?;
      let zero = b.number(0.0);
      let index = b.constant("index", &zero)?;
      let read = items.index(&index);
      let item = b.constant("item", &read)?;
      b.guard_defined(&item)?;
      std::result::Result::Ok(())
    },
  )?;
  let digest = crate::corpus::digest::digest(module.module(), false);
  std::assert!(
    digest.contains("(index (name items) (name index))"),
    "{digest}"
  );
  std::assert!(
    digest.contains("(binary eq (name item) (name undefined))"),
    "{digest}"
  );
  Ok(())
}

#[test]
fn undefined_digests_as_the_name_oxc_reads() {
  // Test: the model's `undefined` digests as `(name undefined)`, the same as the read of a name.
  // Justification: the model holds it as a literal, because no `Name` may spell it, but oxc parses the printed
  // `undefined` as an identifier read. The two digests must agree, or the oracle reports a difference that is not
  // in the program.
  std::assert_eq!(
    of_expr(Expr::undefined()),
    "(program (iife (expr (name undefined))))"
  );
}

#[test]
fn literals_are_digested_by_value_with_one_string_quoting() {
  // Test: a string with a quote, a backslash, a newline and a non-ASCII char; the numbers 1.5, 0, -0, NaN,
  // +infinity and -infinity; both booleans; null.
  // Justification: the digest compares VALUES, so a string is quoted one way (`\u{hex}` for anything
  // outside printable ASCII), and a number is its bit pattern so that 0 and -0 differ and NaN is one word.
  std::assert_eq!(
    of_expr(Expr::string("a\"b\\c\n\u{e9}")),
    "(program (iife (expr (str \"a\\\"b\\\\c\\u{a}\\u{e9}\"))))"
  );
  for (value, bits) in [
    (1.5, "0x3ff8000000000000"),
    (0.0, "0x0000000000000000"),
    (-0.0, "0x8000000000000000"),
    (f64::INFINITY, "0x7ff0000000000000"),
    (f64::NEG_INFINITY, "0xfff0000000000000"),
  ] {
    std::assert_eq!(
      of_expr(Expr::number(value)),
      std::format!("(program (iife (expr (num {bits}))))")
    );
  }
  std::assert_eq!(
    of_expr(Expr::number(f64::NAN)),
    "(program (iife (expr (num NaN))))"
  );
  std::assert_eq!(
    of_expr(Expr::boolean(true)),
    "(program (iife (expr (bool true))))"
  );
  std::assert_eq!(
    of_expr(Expr::boolean(false)),
    "(program (iife (expr (bool false))))"
  );
  std::assert_eq!(of_expr(Expr::null()), "(program (iife (expr (null))))");
}

#[test]
fn names_members_calls_and_assignments_keep_their_shape() -> Result<(), Failure> {
  // Test: `a.b`, `f('x', 1)`, `a.m()` and `a.b = true`.
  // Justification: a call is the callee then its arguments; a method call is a call of a member; an
  // assignment target is digested as the expression it is, so `a.b = ...` is `(assign (member ...) ...)`.
  std::assert_eq!(
    of_expr(member(name("a")?, "b")?),
    "(program (iife (expr (member (name a) b))))"
  );
  std::assert_eq!(
    of_expr(Expr::call(
      name("f")?,
      vec![Expr::string("x"), Expr::number(1.5)]
    )),
    "(program (iife (expr (call (name f) (str \"x\") (num 0x3ff8000000000000)))))"
  );
  std::assert_eq!(
    of_expr(Expr::method_call(
      name("a")?,
      typewright::domain::ts_module::member_name::MemberName::new("m")?,
      vec![]
    )),
    "(program (iife (expr (call (member (name a) m)))))"
  );
  std::assert_eq!(
    of_expr(Expr::assign(
      typewright::domain::ts_module::reference::Reference::member(
        name("a")?,
        typewright::domain::ts_module::member_name::MemberName::new("b")?
      ),
      Expr::boolean(true)
    )),
    "(program (iife (expr (assign (member (name a) b) (bool true)))))"
  );
  Ok(())
}

#[test]
fn every_operator_has_its_own_word() -> Result<(), Failure> {
  // Test: the six binary operators and the two unary ones digest as eq, ne, and, or, instanceof, add and
  // not, typeof, each over the operands in source order.
  // Justification: a digest that spelled two operators alike would let a printer swap them unnoticed.
  type Op = typewright::domain::ts_module::binary_op::BinaryOp;
  for (op, word) in [
    (Op::StrictEquals, "eq"),
    (Op::StrictNotEquals, "ne"),
    (Op::And, "and"),
    (Op::Or, "or"),
    (Op::InstanceOf, "instanceof"),
    (Op::Add, "add"),
  ] {
    std::assert_eq!(
      of_expr(Expr::binary(op, name("l")?, name("r")?)),
      std::format!("(program (iife (expr (binary {word} (name l) (name r)))))")
    );
  }
  std::assert_eq!(
    of_expr(Expr::logical_not(name("a")?)),
    "(program (iife (expr (unary not (name a)))))"
  );
  std::assert_eq!(
    of_expr(Expr::type_of(name("a")?)),
    "(program (iife (expr (unary typeof (name a)))))"
  );
  Ok(())
}

#[test]
fn an_object_and_a_dom_class_read_digest_as_the_model_says() -> Result<(), Failure> {
  // Test: `{ k: 1, 'a-b': null }` and the class read `MouseEvent`.
  // Justification: entries keep their order and their keys as strings; a DOM class is printed as a global
  // read, so it digests as a name (the canonicalisation the grammar documents).
  std::assert_eq!(
    of_expr(Expr::object(vec![
      ("k", Expr::number(1.5)),
      ("a-b", Expr::null())
    ])?),
    "(program (iife (expr (object (entry \"k\" (num 0x3ff8000000000000)) (entry \"a-b\" (null))))))"
  );
  std::assert_eq!(
    of_expr(Expr::dom_class(
      typewright::domain::ts_module::dom_interface::DomInterface::MouseEvent
    )),
    "(program (iife (expr (name MouseEvent))))"
  );
  Ok(())
}

#[test]
fn an_arrow_keeps_its_types_only_in_the_typescript_reading() -> Result<(), Failure> {
  // Test: `(event: MouseEvent): void => { return; }`, read as TypeScript and as JavaScript.
  // Justification: the TypeScript reading carries the parameter annotation and the return type; the
  // JavaScript reading is the same program with both erased, which is what the printer promises.
  let arrow = Expr::arrow(
    vec![typed(
      "event",
      Ty::Dom(typewright::domain::ts_module::dom_interface::DomInterface::MouseEvent),
    )?],
    Some(Ty::Void),
    vec![Stmt::Return(None)],
  );
  let body = vec![Stmt::Expression(arrow)];
  std::assert_eq!(
    of_body(body.clone(), true),
    "(program (iife (expr (arrow (params (bind event (ty name MouseEvent))) (returns (ty void)) (body (return))))))"
  );
  std::assert_eq!(
    of_body(body, false),
    "(program (iife (expr (arrow (params (bind event)) (body (return))))))"
  );
  Ok(())
}

#[test]
fn statements_keep_their_shape() -> Result<(), Failure> {
  // Test: const, let with and without an initializer, if with no else / an empty else / a real else,
  // return with and without a value, and a nested block.
  // Justification: `else {}` is an alternate that exists and is empty, which is not the same program as no
  // else; the digest must tell them apart or a printer could drop it unnoticed.
  std::assert_eq!(
    of_body(
      vec![
        Stmt::Const {
          binding: plain("a")?,
          init: Expr::number(1.5)
        },
        Stmt::Let {
          binding: plain("b")?,
          init: None
        },
        Stmt::Let {
          binding: plain("c")?,
          init: Some(Expr::null())
        },
        Stmt::Return(Some(Expr::boolean(false))),
        Stmt::Block(vec![Stmt::Return(None)]),
      ],
      false
    ),
    "(program (iife (const (bind a) (num 0x3ff8000000000000)) (let (bind b)) (let (bind c) (null)) (return (bool false)) (block (return))))"
  );
  let branch = |alternate| Stmt::If {
    test: Expr::boolean(true),
    consequent: vec![Stmt::Return(None)],
    alternate,
  };
  std::assert_eq!(
    of_body(vec![branch(None)], false),
    "(program (iife (if (bool true) (then (return)))))"
  );
  std::assert_eq!(
    of_body(vec![branch(Some(vec![]))], false),
    "(program (iife (if (bool true) (then (return)) (else))))"
  );
  std::assert_eq!(
    of_body(vec![branch(Some(vec![Stmt::Return(None)]))], false),
    "(program (iife (if (bool true) (then (return)) (else (return)))))"
  );
  Ok(())
}

#[test]
fn a_nested_union_is_flattened_whichever_side_it_nests_on() -> Result<(), Failure> {
  // Test: `number | (string | boolean)` and `(number | string) | boolean` digest the same flat union.
  // Justification: `A | B | C` has no associativity in the language; oxc reads one flat list, so the
  // digest flattens either nesting to the same text, and an annotation is dropped from the JS reading.
  let left = Ty::Union(
    Box::new(Ty::Union(Box::new(Ty::Number), Box::new(Ty::String))),
    Box::new(Ty::Boolean),
  );
  let right = Ty::Union(
    Box::new(Ty::Number),
    Box::new(Ty::Union(Box::new(Ty::String), Box::new(Ty::Boolean))),
  );
  for union in [left, right] {
    let body = vec![Stmt::Let {
      binding: typed("u", union)?,
      init: None,
    }];
    std::assert_eq!(
      of_body(body.clone(), true),
      "(program (iife (let (bind u (ty union (ty number) (ty string) (ty boolean))))))"
    );
    std::assert_eq!(of_body(body, false), "(program (iife (let (bind u))))");
  }
  Ok(())
}

#[test]
fn module_items_digest_in_order() -> Result<(), Failure> {
  // Test: a side-effect import, a named import with a rename, a typed export const, an export let and a run.
  // Justification: the ES module form has no wrapper, so the program is the item list in order; a `Run`
  // is the same `(iife ...)` as the house IIFE form.
  type Item = typewright::domain::ts_module::module_item::ModuleItem;
  let names = vec![
    typewright::domain::ts_module::import_name::ImportName::new(id("a")?, id("a")?),
    typewright::domain::ts_module::import_name::ImportName::new(id("b")?, id("c")?),
  ];
  let items = vec![
    Item::Import {
      specifier: String::from("x"),
      clause: typewright::domain::ts_module::import_clause::ImportClause::SideEffect,
    },
    Item::Import {
      specifier: String::from("y"),
      clause: typewright::domain::ts_module::import_clause::ImportClause::Named(names),
    },
    Item::ExportConst {
      binding: typed("n", Ty::Number)?,
      init: Expr::number(1.5),
    },
    Item::ExportLet {
      binding: plain("m")?,
      init: None,
    },
    Item::Run(vec![Stmt::Return(None)]),
  ];
  std::assert_eq!(
    of_items(items.clone(), true),
    "(program (import \"x\") (import \"y\" (names (a a) (b c))) (export const (bind n (ty number)) (num 0x3ff8000000000000)) (export let (bind m)) (iife (return)))"
  );
  std::assert_eq!(
    of_items(items, false),
    "(program (import \"x\") (import \"y\" (names (a a) (b c))) (export const (bind n) (num 0x3ff8000000000000)) (export let (bind m)) (iife (return)))"
  );
  std::assert_eq!(of_items(vec![], false), "(program)");
  Ok(())
}

#[test]
fn a_typed_html_sink_digests_as_the_expression_statement_it_prints_as() -> Result<(), Failure> {
  // Test: the three sink writes digest as the assignment or call they print as, the markup through the Trusted
  // Types wrapper: `el.innerHTML = typewright$html('<b>')`, `el.outerHTML = typewright$html('<b>')` and
  // `el.insertAdjacentHTML('beforeend', typewright$html('<b>'))`, each after the wrapper's `const`, first in the
  // IIFE; and in the TypeScript reading the ambient declaration comes before the IIFE.
  // Justification: the oracle reads the printed text and has no node for "sink", so the model-side digest of
  // a sink must be exactly the digest of its printed form; the expected text is derived by hand from the
  // grammar (`(expr (assign (member OBJ NAME) (call (name typewright$html) STR)))` and the call form), not
  // copied from the walker. The wrapper's digest is the hand-spelled `trusted_types_prelude`, which the oracle
  // checks against oxc's reading of every corpus program that writes a sink.
  type Sink = typewright::domain::ts_module::html_sink::HtmlSinkWrite;
  let html = || typewright::domain::ts_module::html_sink::TrustedHtml::constant("<b>");
  let write = |sink: Sink| of_body(vec![Stmt::HtmlSink(sink)], false);
  let program = |statement: &str| {
    std::format!(
      "(program (iife {} {statement}))",
      crate::corpus::digest::trusted_types_prelude(false)
    )
  };
  std::assert_eq!(
    write(Sink::InnerHtml {
      target: name("el")?,
      html: html()?
    }),
    program(
      "(expr (assign (member (name el) innerHTML) (call (name typewright$html) (str \"<b>\"))))"
    )
  );
  std::assert_eq!(
    write(Sink::OuterHtml {
      target: name("el")?,
      html: html()?
    }),
    program(
      "(expr (assign (member (name el) outerHTML) (call (name typewright$html) (str \"<b>\"))))"
    )
  );
  std::assert_eq!(
    write(Sink::InsertAdjacentHtml {
      target: name("el")?,
      position: typewright::domain::vectors::host::adjacent_position::AdjacentPosition::BeforeEnd,
      html: html()?
    }),
    program(
      "(expr (call (member (name el) insertAdjacentHTML) (str \"beforeend\") (call (name typewright$html) (str \"<b>\"))))"
    )
  );
  std::assert_eq!(
    of_body(
      vec![Stmt::HtmlSink(Sink::InnerHtml {
        target: name("el")?,
        html: html()?
      })],
      true
    ),
    std::format!(
      "(program (declare var {}) (iife {} (expr (assign (member (name el) innerHTML) (call (name typewright$html) (str \"<b>\"))))))",
      crate::corpus::digest::trusted_types_bind(),
      crate::corpus::digest::trusted_types_prelude(true)
    )
  );
  Ok(())
}

#[test]
fn a_conditional_digests_as_cond_with_its_three_parts_in_order() -> Result<(), Failure> {
  // Test: `a ? b : c` digests as `(cond (name a) (name b) (name c))`; a conditional in the alternate, in the
  // consequent and as the test digest as three different texts, each with the inner `(cond ...)` where the model
  // put it.
  // Justification: the digest is the model-side half of the printer check, derived here by hand from the grammar
  // (`(cond EXPR EXPR EXPR)`); a digest that crossed the branches, or flattened a nested conditional, would let a
  // printer that mis-grouped one pass the comparison for the wrong reason.
  let abc =
    || -> Result<Expr, Failure> { Ok(Expr::conditional(name("a")?, name("b")?, name("c")?)) };
  std::assert_eq!(
    of_expr(abc()?),
    "(program (iife (expr (cond (name a) (name b) (name c)))))"
  );
  let chain = Expr::conditional(
    name("a")?,
    name("b")?,
    Expr::conditional(name("c")?, name("d")?, name("e")?),
  );
  std::assert_eq!(
    of_expr(chain),
    "(program (iife (expr (cond (name a) (name b) (cond (name c) (name d) (name e))))))"
  );
  let in_consequent = Expr::conditional(
    name("a")?,
    Expr::conditional(name("b")?, name("c")?, name("d")?),
    name("e")?,
  );
  std::assert_eq!(
    of_expr(in_consequent),
    "(program (iife (expr (cond (name a) (cond (name b) (name c) (name d)) (name e)))))"
  );
  let in_test = Expr::conditional(abc()?, name("d")?, name("e")?);
  std::assert_eq!(
    of_expr(in_test),
    "(program (iife (expr (cond (cond (name a) (name b) (name c)) (name d) (name e)))))"
  );
  Ok(())
}

#[test]
fn greater_than_digests_with_the_word_gt_over_its_operands_in_source_order() -> Result<(), Failure>
{
  // Test: `l > r` and the nested `(a > b) > c` and `a > (b > c)` digest as `(binary gt ...)` with the operands in
  // the order the model holds them.
  // Justification: the digest word is the operator's identity, so `gt` must be its own word (the existing six are
  // eq, ne, and, or, instanceof, add); the expected text is derived by hand from the grammar (`(binary OP EXPR
  // EXPR)`), and the two nestings must differ or a printer that dropped the group could pass unnoticed.
  type Op = typewright::domain::ts_module::binary_op::BinaryOp;
  std::assert_eq!(
    of_expr(Expr::binary(Op::GreaterThan, name("l")?, name("r")?)),
    "(program (iife (expr (binary gt (name l) (name r)))))"
  );
  let left = Expr::binary(
    Op::GreaterThan,
    Expr::binary(Op::GreaterThan, name("a")?, name("b")?),
    name("c")?,
  );
  let right = Expr::binary(
    Op::GreaterThan,
    name("a")?,
    Expr::binary(Op::GreaterThan, name("b")?, name("c")?),
  );
  std::assert_eq!(
    of_expr(left),
    "(program (iife (expr (binary gt (binary gt (name a) (name b)) (name c)))))"
  );
  std::assert_eq!(
    of_expr(right),
    "(program (iife (expr (binary gt (name a) (binary gt (name b) (name c))))))"
  );
  Ok(())
}

#[test]
fn a_construct_digests_as_new_with_its_callee_then_its_arguments_in_order() -> Result<(), Failure> {
  // Test: `new Foo(a, 'x')`, `new Foo()`, `new (f())()` and `new a.b.C()`, and that a construct and a call of
  // the same callee and arguments digest differently.
  // Justification: the digest is `(new CALLEE ARG*)` by the grammar; the callee is one expression (a call, a
  // member path), the arguments follow in order, and `new` must be its own word or a printer that printed a
  // construct as a call would pass the comparison for the wrong reason.
  std::assert_eq!(
    of_expr(Expr::construct(
      name("Foo")?,
      vec![name("a")?, Expr::string("x")]
    )),
    "(program (iife (expr (new (name Foo) (name a) (str \"x\")))))"
  );
  std::assert_eq!(
    of_expr(Expr::construct(name("Foo")?, vec![])),
    "(program (iife (expr (new (name Foo)))))"
  );
  std::assert_eq!(
    of_expr(Expr::construct(Expr::call(name("f")?, vec![]), vec![])),
    "(program (iife (expr (new (call (name f))))))"
  );
  std::assert_eq!(
    of_expr(Expr::construct(
      member(member(name("a")?, "b")?, "C")?,
      vec![]
    )),
    "(program (iife (expr (new (member (member (name a) b) C)))))"
  );
  std::assert_ne!(
    of_expr(Expr::construct(name("Foo")?, vec![name("a")?])),
    of_expr(Expr::call(name("Foo")?, vec![name("a")?]))
  );
  Ok(())
}

#[test]
fn an_array_digests_as_array_with_its_items_in_order() -> Result<(), Failure> {
  // Test: `[]`, `[a, [b]]` and `[1.5, null]`, and that swapping two items changes the digest.
  // Justification: the digest is `(array ITEM*)` by the grammar: an empty array is `(array)`, a nested array
  // nests, a number is its bit pattern, and the items keep their order, which the digest must show.
  std::assert_eq!(
    of_expr(Expr::array(vec![])),
    "(program (iife (expr (array))))"
  );
  std::assert_eq!(
    of_expr(Expr::array(vec![name("a")?, Expr::array(vec![name("b")?])])),
    "(program (iife (expr (array (name a) (array (name b))))))"
  );
  std::assert_eq!(
    of_expr(Expr::array(vec![Expr::number(1.5), Expr::null()])),
    "(program (iife (expr (array (num 0x3ff8000000000000) (null)))))"
  );
  std::assert_ne!(
    of_expr(Expr::array(vec![name("a")?, name("b")?])),
    of_expr(Expr::array(vec![name("b")?, name("a")?]))
  );
  Ok(())
}

#[test]
fn arithmetic_digests_with_the_words_sub_mul_div_rem_over_its_operands_in_source_order()
-> Result<(), Failure> {
  // Test: `l - r`, `l * r`, `l / r` and `l % r` digest as `(binary sub|mul|div|rem ...)` with the operands in the order the
  // model holds them, and `(a - b) - c` and `a - (b - c)` digest differently.
  // Justification: the digest word is the operator's identity, so each needs its own word (the existing seven are eq, ne,
  // and, or, instanceof, add, gt); the expected text is derived by hand from the grammar (`(binary OP EXPR EXPR)`), and the
  // two nestings must differ or a printer that dropped the group could pass unnoticed.
  type Op = typewright::domain::ts_module::binary_op::BinaryOp;
  for (op, word) in [
    (Op::Subtract, "sub"),
    (Op::Multiply, "mul"),
    (Op::Divide, "div"),
    (Op::Remainder, "rem"),
  ] {
    std::assert_eq!(
      of_expr(Expr::binary(op, name("l")?, name("r")?)),
      std::format!("(program (iife (expr (binary {word} (name l) (name r)))))")
    );
  }
  let left = Expr::binary(
    Op::Subtract,
    Expr::binary(Op::Subtract, name("a")?, name("b")?),
    name("c")?,
  );
  let right = Expr::binary(
    Op::Subtract,
    name("a")?,
    Expr::binary(Op::Subtract, name("b")?, name("c")?),
  );
  std::assert_eq!(
    of_expr(left),
    "(program (iife (expr (binary sub (binary sub (name a) (name b)) (name c)))))"
  );
  std::assert_eq!(
    of_expr(right),
    "(program (iife (expr (binary sub (name a) (binary sub (name b) (name c))))))"
  );
  Ok(())
}

#[test]
fn the_comparisons_digest_with_the_words_lt_le_ge() -> Result<(), Failure> {
  // Test: `l < r`, `l <= r` and `l >= r` digest as `(binary lt|le|ge ...)` with the operands in the order the model
  // holds them, and a `<` nested on the left of a `>` digests as the comparison it is.
  // Justification: each operator needs its own word, written by hand from the grammar; and the nested case is the
  // one TypeScript would read as a call with type arguments if the printer did not group the `<`.
  type Op = typewright::domain::ts_module::binary_op::BinaryOp;
  for (op, word) in [
    (Op::LessThan, "lt"),
    (Op::LessThanOrEqual, "le"),
    (Op::GreaterThanOrEqual, "ge"),
  ] {
    std::assert_eq!(
      of_expr(Expr::binary(op, name("l")?, name("r")?)),
      std::format!("(program (iife (expr (binary {word} (name l) (name r)))))")
    );
  }
  let nested = Expr::binary(
    Op::GreaterThan,
    Expr::binary(Op::LessThan, name("a")?, name("b")?),
    name("c")?,
  );
  std::assert_eq!(
    of_expr(nested),
    "(program (iife (expr (binary gt (binary lt (name a) (name b)) (name c)))))"
  );
  Ok(())
}

#[test]
fn a_function_declaration_digests_with_its_name_its_parameters_and_its_body() -> Result<(), Failure>
{
  // Test: a declaration digests as `(function NAME (params ...) [(returns TYPE)] (body ...))`; the annotations
  // appear in the TypeScript reading only; and it is not the digest of the same arrow bound with `const`.
  // Justification: the word and the name are the declaration's identity, written by hand from the grammar. A
  // declaration is hoisted and a `const` arrow is not, so a printer that wrote one for the other must differ.
  let declared = typewright::domain::ts_module::function_decl::FunctionDecl::new(
    id("add")?,
    vec![typed("left", Ty::Number)?, plain("right")?],
    Some(Ty::Number),
    vec![Stmt::Return(Some(name("left")?))],
  );
  std::assert_eq!(
    of_body(vec![Stmt::Function(declared.clone())], true),
    "(program (iife (function add (params (bind left (ty number)) (bind right)) (returns (ty number)) (body (return (name left))))))"
  );
  std::assert_eq!(
    of_body(vec![Stmt::Function(declared.clone())], false),
    "(program (iife (function add (params (bind left) (bind right)) (body (return (name left))))))"
  );
  let bound = Stmt::Const {
    binding: plain("add")?,
    init: Expr::arrow(declared.params, declared.returns, declared.body),
  };
  std::assert_eq!(
    of_body(vec![bound], false),
    "(program (iife (const (bind add) (arrow (params (bind left) (bind right)) (body (return (name left)))))))"
  );
  Ok(())
}

#[test]
fn async_and_await_digest_with_their_own_words() -> Result<(), Failure> {
  // Test: an async arrow is `(asyncarrow ...)` and never `(arrow ...)`; `await a` is `(await (name a))`; an
  // async declaration is `(async function NAME ...)`.
  // Justification: each word is the node's identity, written by hand from the grammar. An async function
  // returns a promise and a plain one does not, so the two must never digest alike.
  let body =
    || -> Result<Vec<Stmt>, Failure> { Ok(vec![Stmt::Return(Some(Expr::await_of(name("a")?)))]) };
  std::assert_eq!(
    of_expr(Expr::async_arrow(vec![plain("p")?], None, body()?)),
    "(program (iife (expr (asyncarrow (params (bind p)) (body (return (await (name a))))))))"
  );
  std::assert_eq!(
    of_expr(Expr::arrow(vec![plain("p")?], None, vec![])),
    "(program (iife (expr (arrow (params (bind p)) (body)))))"
  );
  let declared = typewright::domain::ts_module::function_decl::FunctionDecl::new(
    id("f")?,
    vec![],
    None,
    body()?,
  );
  std::assert_eq!(
    of_body(vec![Stmt::Function(declared.clone().asynchronous())], false),
    "(program (iife (async function f (params) (body (return (await (name a)))))))"
  );
  std::assert_eq!(
    of_body(vec![Stmt::Function(declared)], false),
    "(program (iife (function f (params) (body (return (await (name a)))))))"
  );
  Ok(())
}

#[test]
fn a_default_export_and_the_import_forms_digest_with_their_own_words() -> Result<(), Failure> {
  // Test: `import a from`, `import * as a from` and `export default EXPR` digest as `(import STR (default a))`,
  // `(import STR (namespace a))` and `(export default EXPR)`, and none is the digest of the named form.
  // Justification: written by hand from the grammar. A default import binds the module's default export and a
  // named import binds an export called by that name, so the two must never digest alike.
  type Item = typewright::domain::ts_module::module_item::ModuleItem;
  type Clause = typewright::domain::ts_module::import_clause::ImportClause;
  let of_items = |items: Vec<Item>| {
    crate::corpus::digest::digest(
      &typewright::domain::ts_module::module::TsModule::module(
        typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
        items,
      ),
      false,
    )
  };
  let import = |clause: Clause| Item::Import {
    specifier: "x".to_string(),
    clause,
  };
  std::assert_eq!(
    of_items(vec![import(Clause::Default(id("a")?))]),
    "(program (import \"x\" (default a)))"
  );
  std::assert_eq!(
    of_items(vec![import(Clause::Namespace(id("a")?))]),
    "(program (import \"x\" (namespace a)))"
  );
  std::assert_eq!(
    of_items(vec![Item::ExportDefault(name("a")?)]),
    "(program (export default (name a)))"
  );
  Ok(())
}

#[test]
fn an_exported_function_declaration_digests_as_an_export() -> Result<(), Failure> {
  // Test: `export function f() {}` digests as `(export function f ...)`, an async one as
  // `(export async function f ...)`, and neither is the digest of the same declaration as a statement.
  // Justification: an export changes what a module offers; a digest that dropped the word would let a printer
  // that forgot `export` pass. Found missing by the mutation gate (row X110 survived).
  type Item = typewright::domain::ts_module::module_item::ModuleItem;
  let of_item = |item: Item| {
    crate::corpus::digest::digest(
      &typewright::domain::ts_module::module::TsModule::module(
        typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
        vec![item],
      ),
      false,
    )
  };
  let declared =
    typewright::domain::ts_module::function_decl::FunctionDecl::new(id("f")?, vec![], None, vec![]);
  std::assert_eq!(
    of_item(Item::ExportFunction(declared.clone())),
    "(program (export function f (params) (body)))"
  );
  std::assert_eq!(
    of_item(Item::ExportFunction(declared.clone().asynchronous())),
    "(program (export async function f (params) (body)))"
  );
  std::assert_eq!(
    of_body(vec![Stmt::Function(declared)], false),
    "(program (iife (function f (params) (body))))"
  );
  Ok(())
}

#[test]
fn a_template_digests_with_its_text_parts_and_its_holes_in_order() -> Result<(), Failure> {
  // Test: `` `a${x}b${y}` `` digests as `(template "a" (name x) "b" (name y) "")`, and is not the digest of the
  // concatenation `'a' + x + 'b' + y`.
  // Justification: written by hand from the grammar. A template and a concatenation evaluate alike for strings
  // and differently for other values, so a printer that wrote one for the other must be seen.
  let template = Expr::template("a", name("x")?, "b").and_hole(name("y")?, "");
  std::assert_eq!(
    of_expr(template),
    "(program (iife (expr (template \"a\" (name x) \"b\" (name y) \"\"))))"
  );
  Ok(())
}

#[test]
fn coalesce_and_an_optional_chain_digest_with_their_own_words() -> Result<(), Failure> {
  // Test: `a ?? b` is `(binary coalesce ...)`; `a?.b` is `(chain (optmember (name a) b))`; `a?.b.c` keeps the
  // later member inside the one chain.
  // Justification: written by hand from the grammar. `??` under the word `or`, or an optional link under the
  // word `member`, would let a printer that wrote `||` or `.` agree with the model.
  let property = typewright::domain::ts_module::member_name::MemberName::new;
  let coalesce = Expr::binary(
    typewright::domain::ts_module::binary_op::BinaryOp::Coalesce,
    name("a")?,
    name("b")?,
  );
  std::assert_eq!(
    of_expr(coalesce),
    "(program (iife (expr (binary coalesce (name a) (name b)))))"
  );
  let link = || -> Result<Expr, Failure> { Ok(Expr::optional_member(name("a")?, property("b")?)) };
  std::assert_eq!(
    of_expr(link()?),
    "(program (iife (expr (chain (optmember (name a) b)))))"
  );
  std::assert_eq!(
    of_expr(member(link()?, "c")?),
    "(program (iife (expr (chain (member (optmember (name a) b) c)))))"
  );
  Ok(())
}

#[test]
fn throw_try_the_loops_and_the_jumps_digest_with_their_own_words() -> Result<(), Failure> {
  // Test: a `try` around a `throw` with a named `catch` and a `finally`; a `for`..`of` that continues; a
  // `while` that breaks.
  // Justification: written by hand from the grammar: `(throw EXPR)`, `(try (block STMT*) [(catch [NAME] STMT*)]
  // [(finally STMT*)])`, `(forof NAME EXPR (body STMT*))`, `(while EXPR (body STMT*))`, `(break)`, `(continue)`.
  // A `finally` under the word `catch`, or the two jumps under one word, would hide a printer that swapped them.
  let guarded = Stmt::Try {
    block: vec![Stmt::Throw(name("a")?)],
    rest: typewright::domain::ts_module::try_rest::TryRest::CatchFinally(
      typewright::domain::ts_module::try_rest::CatchClause {
        param: Some(id("e")?.into()),
        body: vec![Stmt::Return(None)],
      },
      vec![Stmt::Expression(name("b")?)],
    ),
  };
  let each = Stmt::ForOf {
    item: id("x")?.into(),
    iterable: name("xs")?,
    body: vec![Stmt::Continue],
  };
  let looped = Stmt::While {
    test: name("c")?,
    body: vec![Stmt::Break],
  };
  std::assert_eq!(
    of_body(vec![guarded, each, looped], false),
    "(program (iife (try (block (throw (name a))) (catch e (return)) (finally (expr (name b)))) (forof x (name xs) (body (continue))) (while (name c) (body (break)))))"
  );
  Ok(())
}

#[test]
fn the_container_types_digest_with_their_own_words() -> Result<(), Failure> {
  // Test: a `let` typed `undefined`, `unknown`, an array, a promise and a record, in the TypeScript reading.
  // Justification: written by hand from the grammar: `(ty array TYPE)`, `(ty promise TYPE)`, `(ty record TYPE)`.
  // Two of them under one word would let a printer that wrote `Promise` for `Record` agree with the model.
  let declare = |text: &str, ty: Ty| -> Result<Stmt, Failure> {
    Ok(Stmt::Let {
      binding: typed(text, ty)?,
      init: None,
    })
  };
  let body = vec![
    declare("a", Ty::Undefined)?,
    declare("b", Ty::Unknown)?,
    declare("c", Ty::array(Ty::String))?,
    declare("d", Ty::promise(Ty::Void))?,
    declare("e", Ty::record(Ty::Number))?,
  ];
  std::assert_eq!(
    of_body(body, true),
    "(program (iife (let (bind a (ty undefined))) (let (bind b (ty unknown))) (let (bind c (ty array (ty string)))) (let (bind d (ty promise (ty void)))) (let (bind e (ty record (ty number))))))"
  );
  Ok(())
}

#[test]
fn a_computed_member_digests_as_index_with_its_literal_key() -> Result<(), Failure> {
  // Test: `a['b-c']` is `(index (name a) (str "b-c"))`, `a[1]` is `(index (name a) (num ..))` with 1's bits,
  // and an index on an optional link is inside the one chain.
  // Justification: written by hand from the grammar. An index under the word `member`, or a key digested
  // without its kind, would let a printer that wrote `a.b` or `a['1']` agree with the model.
  let key = typewright::domain::ts_module::index_key::IndexKey::string("b-c")?;
  std::assert_eq!(
    of_expr(Expr::index(name("a")?, key.clone())),
    "(program (iife (expr (index (name a) (str \"b-c\")))))"
  );
  std::assert_eq!(
    of_expr(Expr::index(
      name("a")?,
      typewright::domain::ts_module::index_key::IndexKey::position(1)
    )),
    "(program (iife (expr (index (name a) (num 0x3ff0000000000000)))))"
  );
  let link = Expr::optional_member(
    name("a")?,
    typewright::domain::ts_module::member_name::MemberName::new("b")?,
  );
  std::assert_eq!(
    of_expr(Expr::index(link, key)),
    "(program (iife (expr (chain (index (optmember (name a) b) (str \"b-c\"))))))"
  );
  Ok(())
}

#[test]
fn negation_power_and_in_digest_with_their_own_words() -> Result<(), Failure> {
  // Test: `-a` is `(unary neg (name a))`, `-1` built as a negation of 1 is the number -1, `- -1` is a negation, `a ** b`
  // is `(binary pow ..)`, `'k' in o` is `(binary in ..)`.
  // Justification: written by hand from the grammar. `pow` under the word `mul` would let a printer that wrote `*` agree with the
  // model, and `- -1` folded to a number would let one that dropped a minus agree.
  std::assert_eq!(
    of_expr(Expr::negate(name("a")?)),
    "(program (iife (expr (unary neg (name a)))))"
  );
  std::assert_eq!(
    of_expr(Expr::negate(Expr::number(1.0))),
    "(program (iife (expr (num 0xbff0000000000000))))"
  );
  std::assert_eq!(
    of_expr(Expr::negate(Expr::number(-1.0))),
    "(program (iife (expr (unary neg (num 0xbff0000000000000)))))"
  );
  std::assert_eq!(
    of_expr(Expr::negate(Expr::number(f64::NAN))),
    "(program (iife (expr (unary neg (num NaN)))))"
  );
  std::assert_eq!(
    of_expr(Expr::negate(Expr::number(f64::INFINITY))),
    "(program (iife (expr (num 0xfff0000000000000))))"
  );
  std::assert_eq!(
    of_expr(Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::Exponent,
      name("a")?,
      name("b")?
    )),
    "(program (iife (expr (binary pow (name a) (name b)))))"
  );
  std::assert_eq!(
    of_expr(Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::In,
      Expr::string("k"),
      name("o")?
    )),
    "(program (iife (expr (binary in (str \"k\") (name o)))))"
  );
  Ok(())
}

#[test]
fn any_function_and_object_types_digest_with_their_own_words() -> Result<(), Failure> {
  // Test: a `let` typed `any`, a function type, a function type in a union and an object type with a required
  // and an optional member, in the TypeScript reading.
  // Justification: written by hand from the grammar: `(ty any)`, `(ty fn (params (bind NAME TYPE)*) (returns
  // TYPE))`, `(ty object ((prop|opt) NAME TYPE)*)`. An optional member under the word `prop` would let a printer
  // that dropped the `?` agree with the model.
  let declare = |text: &str, ty: Ty| -> Result<Stmt, Failure> {
    Ok(Stmt::Let {
      binding: typed(text, ty)?,
      init: None,
    })
  };
  let member = typewright::domain::ts_module::member_name::MemberName::new;
  let callback = Ty::function(vec![(id("x")?, Ty::String)], Ty::Void);
  let body = vec![
    declare("a", Ty::Any)?,
    declare("b", callback.clone())?,
    declare("c", callback.or_null())?,
    declare(
      "d",
      Ty::object(vec![
        typewright::domain::ts_module::type_member::TypeMember::required(member("e")?, Ty::String),
        typewright::domain::ts_module::type_member::TypeMember::optional(member("f")?, Ty::Number),
      ]),
    )?,
  ];
  std::assert_eq!(
    of_body(body, true),
    "(program (iife (let (bind a (ty any))) (let (bind b (ty fn (params (bind x (ty string))) (returns (ty void))))) (let (bind c (ty union (ty fn (params (bind x (ty string))) (returns (ty void))) (ty null)))) (let (bind d (ty object (prop e (ty string)) (opt f (ty number)))))))"
  );
  Ok(())
}

#[test]
fn an_assertion_digests_in_the_typescript_reading_only() -> Result<(), Failure> {
  // Test: `(a as string)` and `(a?.b as string).c`, read as TypeScript and as JavaScript.
  // Justification: written by hand from the grammar: `(as EXPR TYPE)` in the TypeScript reading and the value
  // alone in the JavaScript one. The assertion ends the chain, so `c` is a member OF the chain, `(member (as
  // (chain ..) ..) c)`, never a link inside it.
  let member = typewright::domain::ts_module::member_name::MemberName::new;
  let body = || -> Result<Vec<Stmt>, Failure> {
    Ok(vec![
      Stmt::Expression(Expr::as_type(name("a")?, Ty::String)),
      Stmt::Expression(Expr::member(
        Expr::as_type(Expr::optional_member(name("a")?, member("b")?), Ty::String),
        member("c")?,
      )),
    ])
  };
  std::assert_eq!(
    of_body(body()?, true),
    "(program (iife (expr (as (name a) (ty string))) (expr (member (as (chain (optmember (name a) b)) (ty string)) c))))"
  );
  std::assert_eq!(
    of_body(body()?, false),
    "(program (iife (expr (name a)) (expr (member (chain (optmember (name a) b)) c))))"
  );
  Ok(())
}

#[test]
fn a_class_digests_its_members_in_print_order_and_its_super_call_first() -> Result<(), Failure> {
  // Test: a class extending `B` with a typed static field that has a value, an instance field with none, a
  // constructor whose body is `super(p)` then `this`, and a static async method with a typed parameter and a
  // return type, in both readings.
  // Justification: written by hand from the grammar: `(class NAME [(extends EXPR)] (field [static] NAME [TYPE]
  // [(init EXPR)])* [(constructor (params BIND*) (body [(expr (super EXPR*))] STMT*))] (method [static] [async]
  // NAME (params BIND*) [(returns TYPE)] BODY)*)`. The super call as the body's first statement is where oxc
  // reads it; a field without its `static` word would let a printer that dropped the keyword agree with the model.
  let key = typewright::domain::ts_module::member_name::MemberName::new;
  let declared = typewright::domain::ts_module::class_decl::ClassDecl::new(
    id("A")?,
    Some(name("B")?),
    vec![
      typewright::domain::ts_module::class_field::ClassField {
        name: key("x")?,
        is_static: true,
        ty: Some(Ty::Number),
        init: Some(Expr::number(1.0)),
      },
      typewright::domain::ts_module::class_field::ClassField {
        name: key("y")?,
        is_static: false,
        ty: None,
        init: None,
      },
    ],
    Some(
      typewright::domain::ts_module::class_constructor::ClassConstructor {
        params: vec![plain("p")?],
        super_args: Some(vec![name("p")?]),
        body: vec![Stmt::Expression(Expr::This)],
      },
    ),
    vec![typewright::domain::ts_module::class_method::ClassMethod {
      name: key("m")?,
      is_static: true,
      is_async: true,
      params: vec![typed("q", Ty::String)?],
      returns: Some(Ty::Void),
      body: vec![Stmt::Return(None)],
    }],
  )?;
  std::assert_eq!(
    of_body(vec![Stmt::Class(declared.clone())], true),
    "(program (iife (class A (extends (name B)) (field static x (ty number) (init (num 0x3ff0000000000000))) (field y) (constructor (params (bind p)) (body (expr (super (name p))) (expr (this)))) (method static async m (params (bind q (ty string))) (returns (ty void)) (body (return))))))"
  );
  std::assert_eq!(
    of_body(vec![Stmt::Class(declared)], false),
    "(program (iife (class A (extends (name B)) (field static x (init (num 0x3ff0000000000000))) (field y) (constructor (params (bind p)) (body (expr (super (name p))) (expr (this)))) (method static async m (params (bind q)) (body (return))))))"
  );
  Ok(())
}

#[test]
fn a_node_list_type_digests_with_its_own_word() -> Result<(), Failure> {
  // Test: a `let` typed `NodeListOf<HTMLElement>`, in the TypeScript reading.
  // Justification: written by hand from the grammar: `(ty nodelist (ty name NAME))`. The element is a DOM type's
  // own digest, so a printer that wrote another interface, or another container, disagrees with the model.
  let list = Ty::node_list(
    typewright::domain::ts_module::node_interface::NodeInterface::new(
      typewright::domain::ts_module::dom_interface::DomInterface::HtmlElement,
    )?,
  );
  std::assert_eq!(
    of_body(
      vec![Stmt::Let {
        binding: typed("u", list)?,
        init: None,
      }],
      true
    ),
    "(program (iife (let (bind u (ty nodelist (ty name HTMLElement))))))"
  );
  Ok(())
}

#[test]
fn a_named_type_digests_as_a_name_and_a_generic_with_its_arguments_in_order() -> Result<(), Failure>
{
  // Test: a `let` typed `Point` and one typed `Map<string, Point>`, in the TypeScript reading.
  // Justification: written by hand from the grammar: `(ty name NAME)` and `(ty generic NAME TYPE+)`. A named type
  // has the word a DOM interface has, since the parse cannot tell them apart, and the arguments keep their order.
  let name = |text: &str| -> Result<typewright::domain::ts_module::type_name::TypeName, Failure> {
    Ok(typewright::domain::ts_module::type_name::TypeName::new(
      typewright::domain::js_literal::js_ident::JsIdent::new(text)?,
    )?)
  };
  let map = typewright::domain::ts_module::generic_type::GenericType::new(
    name("Map")?,
    vec![Ty::String, Ty::Named(name("Point")?)],
  )?;
  std::assert_eq!(
    of_body(
      vec![
        Stmt::Let {
          binding: typed("u", Ty::Named(name("Point")?))?,
          init: None,
        },
        Stmt::Let {
          binding: typed("v", Ty::Generic(map))?,
          init: None,
        },
      ],
      true
    ),
    "(program (iife (let (bind u (ty name Point))) (let (bind v (ty generic Map (ty string) (ty name Point))))))"
  );
  Ok(())
}

#[test]
fn a_destructuring_digests_each_place_in_order() -> Result<(), Failure> {
  // Test: `const { a: b = 1, ...c }: T = d;` and `let [, e] = f;`, in both readings.
  // Justification: written by hand from the grammar: `(const (destructure PAT [TYPE]) EXPR)`, a property as
  // `(prop KEY TARGET [(default EXPR)])`, a hole as `(hole)`, a rest as `(rest NAME)`. The annotation is in the
  // TypeScript reading only.
  type Pattern = typewright::domain::ts_module::pattern::Pattern;
  let object = typewright::domain::ts_module::destructuring::Destructuring::new(Pattern::Object {
    properties: vec![
      typewright::domain::ts_module::pattern_property::PatternProperty {
        key: typewright::domain::ts_module::member_name::MemberName::new("a")?,
        value: Pattern::Name(id("b")?.into()),
        default: Some(Expr::number(1.0)),
      },
    ],
    rest: Some(id("c")?.into()),
  })?;
  let array = typewright::domain::ts_module::destructuring::Destructuring::new(Pattern::Array {
    elements: vec![
      None,
      Some(
        typewright::domain::ts_module::pattern_element::PatternElement {
          value: Pattern::Name(id("e")?.into()),
          default: None,
        },
      ),
    ],
    rest: None,
  })?;
  let body = vec![
    Stmt::ConstPattern {
      pattern: object,
      annotation: Some(Ty::Named(
        typewright::domain::ts_module::type_name::TypeName::new(id("T")?)?,
      )),
      init: name("d")?,
    },
    Stmt::LetPattern {
      pattern: array,
      annotation: None,
      init: name("f")?,
    },
  ];
  std::assert_eq!(
    of_body(body.clone(), true),
    "(program (iife (const (destructure (object (prop a (bind b) (default (num 0x3ff0000000000000))) (rest c)) (ty name T)) (name d)) (let (destructure (array (hole) (elem (bind e)))) (name f))))"
  );
  std::assert_eq!(
    of_body(body, false),
    "(program (iife (const (destructure (object (prop a (bind b) (default (num 0x3ff0000000000000))) (rest c))) (name d)) (let (destructure (array (hole) (elem (bind e)))) (name f))))"
  );
  Ok(())
}

#[test]
fn a_type_import_digests_in_the_typescript_reading_only() -> Result<(), Failure> {
  // Test: a module of a type import taking `A` and `B as C`, then a run, in both readings.
  // Justification: written by hand from the grammar: `(import type STR (names (NAME NAME)*))` in the TypeScript
  // reading; the JavaScript erases the import, so its reading is the run alone (the trailing `export {};` the
  // printer adds is read as nothing).
  let items = vec![
    typewright::domain::ts_module::module_item::ModuleItem::ImportType {
      specifier: String::from("x"),
      names: vec![
        typewright::domain::ts_module::import_name::ImportName::new(id("A")?, id("A")?),
        typewright::domain::ts_module::import_name::ImportName::new(id("B")?, id("C")?),
      ],
    },
    typewright::domain::ts_module::module_item::ModuleItem::Run(vec![]),
  ];
  std::assert_eq!(
    of_items(items.clone(), true),
    "(program (import type \"x\" (names (A A) (B C))) (iife))"
  );
  std::assert_eq!(of_items(items, false), "(program (iife))");
  Ok(())
}

#[test]
fn an_interface_and_a_type_alias_digest_in_the_typescript_reading_only() -> Result<(), Failure> {
  // Test: a module of an exported interface (a required and an optional member) and an exported type alias, then
  // a run, in both readings.
  // Justification: written by hand from the grammar: `(export interface NAME ((prop|opt) NAME TYPE)*)` and
  // `(export type NAME TYPE)` in the TypeScript reading; the JavaScript erases both, so its reading is the run
  // alone (the trailing `export {};` the printer adds is read as nothing).
  let name = |text: &str| -> Result<typewright::domain::ts_module::type_name::TypeName, Failure> {
    Ok(typewright::domain::ts_module::type_name::TypeName::new(
      id(text)?,
    )?)
  };
  let items = vec![
    typewright::domain::ts_module::module_item::ModuleItem::ExportInterface(
      typewright::domain::ts_module::interface_decl::InterfaceDecl::new(
        name("Port")?,
        vec![
          typewright::domain::ts_module::type_member::TypeMember::required(
            typewright::domain::ts_module::member_name::MemberName::new("a")?,
            typewright::domain::ts_module::types::TsType::Number,
          ),
          typewright::domain::ts_module::type_member::TypeMember::optional(
            typewright::domain::ts_module::member_name::MemberName::new("b")?,
            typewright::domain::ts_module::types::TsType::String,
          ),
        ],
      )?,
    ),
    typewright::domain::ts_module::module_item::ModuleItem::ExportTypeAlias(
      typewright::domain::ts_module::type_alias_decl::TypeAliasDecl::new(
        name("Id")?,
        typewright::domain::ts_module::types::TsType::Boolean,
      ),
    ),
    typewright::domain::ts_module::module_item::ModuleItem::Run(vec![]),
  ];
  std::assert_eq!(
    of_items(items.clone(), true),
    "(program (export interface Port (prop a (ty number)) (opt b (ty string))) (export type Id (ty boolean)) (iife))"
  );
  std::assert_eq!(of_items(items, false), "(program (iife))");
  Ok(())
}

#[test]
fn a_literal_type_digests_as_its_one_value() -> Result<(), Failure> {
  // Test: a type alias of the union of the string literal type `a` and the boolean literal types `true` and
  // `false`, in the TypeScript reading.
  // Justification: written by hand from the grammar: `(ty literal STR)`, `(ty literal true)` and
  // `(ty literal false)`, the union flattened.
  let items = vec![
    typewright::domain::ts_module::module_item::ModuleItem::ExportTypeAlias(
      typewright::domain::ts_module::type_alias_decl::TypeAliasDecl::new(
        typewright::domain::ts_module::type_name::TypeName::new(id("Tag")?)?,
        typewright::domain::ts_module::types::TsType::union(
          typewright::domain::ts_module::types::TsType::union(
            typewright::domain::ts_module::types::TsType::StringLiteral(String::from("a")),
            typewright::domain::ts_module::types::TsType::BooleanLiteral(true),
          ),
          typewright::domain::ts_module::types::TsType::BooleanLiteral(false),
        ),
      ),
    ),
  ];
  std::assert_eq!(
    of_items(items, true),
    "(program (export type Tag (ty union (ty literal \"a\") (ty literal true) (ty literal false))))"
  );
  Ok(())
}

#[test]
fn an_exported_class_digests_as_an_export() -> Result<(), Failure> {
  // Test: a module exporting an empty class extending `B`, in both readings.
  // Justification: written by hand from the grammar: as a module item a class is `(export class NAME ...)`, as a
  // function is `(export function NAME ...)`, so a printer that dropped the `export` disagrees with the model.
  let declared = typewright::domain::ts_module::class_decl::ClassDecl::new(
    id("A")?,
    Some(name("B")?),
    vec![],
    None,
    vec![],
  )?;
  for typed in [true, false] {
    std::assert_eq!(
      of_items(
        vec![typewright::domain::ts_module::module_item::ModuleItem::ExportClass(declared.clone())],
        typed
      ),
      "(program (export class A (extends (name B))))"
    );
  }
  Ok(())
}

#[test]
fn an_optional_call_digests_as_a_link_of_its_chain() -> Result<(), Failure> {
  // Test: `a?.()` is `(chain (optcall (name a)))`; `a.b?.(c)` keeps its member callee and its argument; `a?.().d`
  // keeps the later member inside the one chain.
  // Justification: written by hand from the grammar. An optional call under the word `call`, or outside its
  // chain, would let a printer that wrote `a()` or `(a?.()).d` agree with the model.
  std::assert_eq!(
    of_expr(Expr::optional_call(name("a")?, vec![])),
    "(program (iife (expr (chain (optcall (name a))))))"
  );
  std::assert_eq!(
    of_expr(Expr::optional_call(
      member(name("a")?, "b")?,
      vec![name("c")?]
    )),
    "(program (iife (expr (chain (optcall (member (name a) b) (name c))))))"
  );
  std::assert_eq!(
    of_expr(member(Expr::optional_call(name("a")?, vec![]), "d")?),
    "(program (iife (expr (chain (member (optcall (name a)) d)))))"
  );
  Ok(())
}

#[test]
fn a_spread_digests_with_its_own_word_where_it_stands() -> Result<(), Failure> {
  // Test: `f(a, ...b)` is `(call (name f) (name a) (spread (name b)))`; `new F(...a)` is `(new (name F) (spread
  // (name a)))`; `[...a, b]` is `(array (spread (name a)) (name b))`.
  // Justification: written by hand from the grammar's `ARG := EXPR | (spread EXPR)`. A spread digested as its bare
  // operand would let a printer that dropped the `...` agree with the model.
  type Arg = typewright::domain::ts_module::argument::Argument;
  std::assert_eq!(
    of_expr(Expr::call_with(
      name("f")?,
      vec![Arg::Value(name("a")?), Arg::Spread(name("b")?)]
    )),
    "(program (iife (expr (call (name f) (name a) (spread (name b))))))"
  );
  std::assert_eq!(
    of_expr(Expr::construct_with(
      name("F")?,
      vec![Arg::Spread(name("a")?)]
    )),
    "(program (iife (expr (new (name F) (spread (name a))))))"
  );
  std::assert_eq!(
    of_expr(Expr::array_with(vec![
      Arg::Spread(name("a")?),
      Arg::Value(name("b")?)
    ])),
    "(program (iife (expr (array (spread (name a)) (name b)))))"
  );
  Ok(())
}

type Node = typewright::domain::svelte::node::Node;
type Attribute = typewright::domain::svelte::attribute::Attribute;
type Component = typewright::domain::svelte::component::SvelteComponent;

/// The text a script close tag, a quote, an expression and a raw-HTML tag would need to break out.
const HOSTILE: &str = "</script><img src=x onerror=alert(1)>\" onclick=\"x {@html y}";
/// `HOSTILE` in the digest's quoting, written by hand: its two `"` are backslash-escaped.
const HOSTILE_STR: &str = "\"</script><img src=x onerror=alert(1)>\\\" onclick=\\\"x {@html y}\"";

/// `<tag attributes>children</tag>`.
fn element(tag: &str, attributes: Vec<Attribute>, children: Vec<Node>) -> Result<Node, Failure> {
  Ok(Node::Element(
    typewright::domain::svelte::element::Element::new(
      typewright::domain::svelte::tag_name::TagName::new(tag)?,
      attributes,
      children,
    )?,
  ))
}

/// `name="value"`.
fn text_attribute(name: &str, value: &str) -> Result<Attribute, Failure> {
  Ok(Attribute::Text {
    name: typewright::domain::svelte::attribute_name::AttributeName::new(name)?,
    value: value.to_string(),
  })
}

/// `name={value}`.
fn dynamic(name: &str, value: Expr) -> Result<Attribute, Failure> {
  Ok(Attribute::Dynamic {
    name: typewright::domain::svelte::attribute_name::AttributeName::new(name)?,
    value,
  })
}

/// Structure the content model admits: a description list, a table with its body, a list holding inline markup, and
/// the two text-only elements holding text and an expression.
fn structure() -> Result<Component, Failure> {
  Ok(Component {
    imports: vec![],
    script: vec![],
    markup: vec![
      element(
        "dl",
        vec![],
        vec![
          element("dt", vec![], vec![Node::Text("Term".to_string())])?,
          element("dd", vec![], vec![Node::Text("Meaning".to_string())])?,
        ],
      )?,
      element(
        "table",
        vec![],
        vec![element(
          "tbody",
          vec![],
          vec![element(
            "tr",
            vec![],
            vec![
              element("th", vec![], vec![Node::Text("Head".to_string())])?,
              element("td", vec![], vec![Node::Expression(name("cell")?)])?,
            ],
          )?],
        )?],
      )?,
      element(
        "ul",
        vec![],
        vec![element(
          "li",
          vec![],
          vec![
            Node::Text("one ".to_string()),
            element("em", vec![], vec![Node::Text("two".to_string())])?,
          ],
        )?],
      )?,
      element(
        "textarea",
        vec![],
        vec![
          Node::Text("note: ".to_string()),
          Node::Expression(name("draft")?),
        ],
      )?,
      element("title", vec![], vec![Node::Text("a <b> & c".to_string())])?,
    ],
  })
}

/// A typed counter: a script, a class, text around an expression, a link, a void element, a handler and a computed
/// attribute.
fn counter() -> Result<Component, Failure> {
  Ok(Component {
    imports: vec![],
    script: vec![Stmt::Const {
      binding: typed("count", Ty::Number)?,
      init: Expr::number(1.0),
    }],
    markup: vec![element(
      "p",
      vec![text_attribute("class", "note")?],
      vec![
        Node::Text("Count: ".to_string()),
        Node::Expression(name("count")?),
        element(
          "a",
          vec![Attribute::Url {
            name: typewright::domain::svelte::url_attribute::UrlAttribute::Href,
            value: typewright::domain::svelte::url_value::UrlValue::new("/docs?a=1&b=2")?,
          }],
          vec![Node::Text("docs".to_string())],
        )?,
        element("br", vec![], vec![])?,
        element(
          "button",
          vec![
            Attribute::On {
              event: typewright::domain::svelte::event_name::EventName::new("click")?,
              handler: typewright::domain::ts_module::reference::Reference::name(id("save")?),
            },
            dynamic("disabled", Expr::logical_not(name("ready")?))?,
          ],
          vec![Node::Text("Save".to_string())],
        )?,
      ],
    )?],
  })
}

/// The hostile label in the script's string, a text attribute, text, a string expression in text, a link and a
/// computed attribute.
fn hostile() -> Result<Component, Failure> {
  Ok(Component {
    imports: vec![],
    script: vec![Stmt::Const {
      binding: typed("label", Ty::String)?,
      init: Expr::string(HOSTILE),
    }],
    markup: vec![
      element(
        "p",
        vec![text_attribute("title", HOSTILE)?],
        vec![
          Node::Text(HOSTILE.to_string()),
          Node::Expression(Expr::string(HOSTILE)),
        ],
      )?,
      element(
        "a",
        vec![Attribute::Url {
          name: typewright::domain::svelte::url_attribute::UrlAttribute::Href,
          value: typewright::domain::svelte::url_value::UrlValue::new(HOSTILE)?,
        }],
        vec![Node::Text("x".to_string())],
      )?,
      element(
        "span",
        vec![dynamic("data-label", Expr::string(HOSTILE))?],
        vec![],
      )?,
    ],
  })
}

/// No script; nesting, adjacent and empty text, and expressions holding braces: an object, a template literal, a
/// conditional, an `as` and an arrow with a block body, whose types markup never holds.
fn nested() -> Result<Component, Failure> {
  Ok(Component {
    imports: vec![],
    script: vec![],
    markup: vec![
      element(
        "ul",
        vec![],
        vec![
          element("li", vec![], vec![Node::Text("one".to_string())])?,
          element(
            "li",
            vec![],
            vec![Node::Expression(Expr::member(
              name("items")?,
              typewright::domain::ts_module::member_name::MemberName::new("length")?,
            ))],
          )?,
        ],
      )?,
      element(
        "section",
        vec![dynamic(
          "data-config",
          Expr::object(vec![("a", Expr::number(1.0)), ("b", Expr::string("}"))])?,
        )?],
        vec![
          element("h2", vec![], vec![Node::Text("Title".to_string())])?,
          element(
            "p",
            vec![],
            vec![
              Node::Text("a".to_string()),
              Node::Text("b".to_string()),
              Node::Text(String::new()),
              Node::Expression(name("c")?),
              Node::Text("d".to_string()),
              Node::Expression(Expr::template("", name("e")?, "!")),
              Node::Expression(Expr::conditional(
                name("f")?,
                Expr::string("x"),
                Expr::string("y"),
              )),
              Node::Expression(Expr::as_type(name("g")?, Ty::String)),
            ],
          )?,
          element(
            "button",
            vec![dynamic(
              "data-run",
              Expr::arrow(
                vec![typed("n", Ty::Number)?],
                Some(Ty::Number),
                vec![Stmt::Return(Some(name("n")?))],
              ),
            )?],
            vec![Node::Text("Run".to_string())],
          )?,
        ],
      )?,
    ],
  })
}

/// A script and no markup.
fn script_only() -> Result<Component, Failure> {
  Ok(Component {
    imports: vec![],
    script: vec![
      Stmt::Const {
        binding: typed("label", Ty::String)?,
        init: Expr::string("a"),
      },
      Stmt::Expression(Expr::call(
        Expr::member(
          name("console")?,
          typewright::domain::ts_module::member_name::MemberName::new("log")?,
        ),
        vec![name("label")?],
      )),
    ],
    markup: vec![],
  })
}

#[test]
fn a_component_digests_its_script_and_its_markup_tree() -> Result<(), Failure> {
  // Test: the counter, in both readings, is the digest written by hand from the grammar in `corpus/component.rs`:
  // the script with its annotation in the TypeScript reading only, a text and a URL attribute as `attr`, a handler
  // and a computed attribute as `attr-expr`, text around an expression, and a void element with no children.
  // Justification: the oracle's reading of the printed file must equal this; if this half were wrong the check
  // would fail, or pass, for the wrong reason.
  let tree = " (markup (element p (attrs (attr class \"note\")) (text \"Count: \") (expr (name count)) (element a (attrs (attr href \"/docs?a=1&b=2\")) (text \"docs\")) (element br (attrs)) (element button (attrs (attr-expr onclick (name save)) (attr-expr disabled (unary not (name ready)))) (text \"Save\")))))";
  std::assert_eq!(
    crate::component::digest(&counter()?, true),
    [
      "(component (script ts (program (const (bind count (ty number)) (num 0x3ff0000000000000))))",
      tree
    ]
    .concat()
  );
  std::assert_eq!(
    crate::component::digest(&counter()?, false),
    [
      "(component (script js (program (const (bind count) (num 0x3ff0000000000000))))",
      tree
    ]
    .concat()
  );
  Ok(())
}

#[test]
fn a_component_digest_holds_text_as_the_model_does_and_merges_adjacent_text() -> Result<(), Failure>
{
  // Test: the hostile label is digested unencoded wherever it stands; adjacent text nodes are one text and an empty
  // one is nothing; expressions keep their own digests (an object, a template literal, a conditional, and an `as`
  // and an arrow whose types are read in neither projection, since markup is printed in the JavaScript one);
  // a component with no markup has an empty `(markup)`, and an empty component is `(component (markup))`.
  // Justification: a browser's parse decodes entities and cannot see where one text node of the model ended and the
  // next began, so the model's half must read text the same way, or every correct print would differ.
  let h = HOSTILE_STR;
  std::assert_eq!(
    crate::component::digest(&hostile()?, true),
    std::format!(
      "(component (script ts (program (const (bind label (ty string)) (str {h})))) (markup (element p (attrs (attr title {h})) (text {h}) (expr (str {h}))) (element a (attrs (attr href {h})) (text \"x\")) (element span (attrs (attr-expr data-label (str {h}))))))"
    )
  );
  let nested_digest = "(component (markup (element ul (attrs) (element li (attrs) (text \"one\")) (element li (attrs) (expr (member (name items) length)))) (element section (attrs (attr-expr data-config (object (entry \"a\" (num 0x3ff0000000000000)) (entry \"b\" (str \"}\"))))) (element h2 (attrs) (text \"Title\")) (element p (attrs) (text \"ab\") (expr (name c)) (text \"d\") (expr (template \"\" (name e) \"!\")) (expr (cond (name f) (str \"x\") (str \"y\"))) (expr (name g))) (element button (attrs (attr-expr data-run (arrow (params (bind n)) (body (return (name n)))))) (text \"Run\")))))";
  std::assert_eq!(crate::component::digest(&nested()?, true), nested_digest);
  std::assert_eq!(crate::component::digest(&nested()?, false), nested_digest);
  std::assert_eq!(
    crate::component::digest(&script_only()?, false),
    "(component (script js (program (const (bind label) (str \"a\")) (expr (call (member (name console) log) (name label))))) (markup))"
  );
  std::assert_eq!(
    crate::component::digest(
      &Component {
        imports: vec![],
        script: vec![],
        markup: vec![]
      },
      true
    ),
    "(component (markup))"
  );
  Ok(())
}

#[test]
fn the_svelte_components_are_written_for_the_oracle() -> Result<(), Failure> {
  // Test: the counter, the hostile label, the nested markup, a script alone and the empty component are written to
  // the corpus, each projection holding what the one Svelte printer prints for it.
  // Justification: the oracle (`check_svelte_corpus`) reads these files with html5ever and oxc and compares its
  // reading with the digests written beside them; it refuses a corpus with no component, so this is its input.
  let components = [
    ("svelte_counter", counter()?),
    ("svelte_hostile", hostile()?),
    ("svelte_nested", nested()?),
    ("svelte_script_only", script_only()?),
    (
      "svelte_empty",
      Component {
        imports: vec![],
        script: vec![],
        markup: vec![],
      },
    ),
  ];
  for (corpus_name, built) in &components {
    let (typescript, javascript) = crate::component::emit(corpus_name, built)?;
    std::assert_eq!(
      std::fs::read_to_string(&typescript)?,
      typewright::domain::svelte::print_component::print_component(
        built,
        typewright::domain::ts_module::projection::Projection::TypeScript
      )
    );
    std::assert_eq!(
      std::fs::read_to_string(&javascript)?,
      typewright::domain::svelte::print_component::print_component(
        built,
        typewright::domain::ts_module::projection::Projection::JavaScript
      )
    );
  }
  Ok(())
}

#[test]
fn a_unicode_name_digests_as_its_text() -> Result<(), Failure> {
  // Test: `let größe: number = 2; größe = größe;` digests its name as the text `größe` where it is bound, written
  // and read, with the annotation in the TypeScript reading only.
  // Justification: NAME is the identifier text in the grammar, for a Unicode name as for an ASCII one; the oracle
  // writes the text oxc parsed, so the two halves meet on the same bytes.
  let size = typewright::domain::js_literal::unicode_ident::UnicodeIdent::new("größe")?;
  let body = || {
    vec![
      Stmt::Let {
        binding: typewright::domain::ts_module::binding::Binding::typed(size.clone(), Ty::Number),
        init: Some(Expr::number(2.0)),
      },
      Stmt::Expression(Expr::assign(
        typewright::domain::ts_module::reference::Reference::name(size.clone()),
        Expr::ident(size.clone()),
      )),
    ]
  };
  std::assert_eq!(
    of_body(body(), true),
    "(program (iife (let (bind größe (ty number)) (num 0x4000000000000000)) (expr (assign (name größe) (name größe)))))"
  );
  std::assert_eq!(
    of_body(body(), false),
    "(program (iife (let (bind größe) (num 0x4000000000000000)) (expr (assign (name größe) (name größe)))))"
  );
  Ok(())
}

#[test]
fn the_structure_the_content_model_admits_is_printed_and_written_for_the_oracle()
-> Result<(), Failure> {
  // Test: a description list, a table with its body, a list holding inline markup, a `textarea` holding text and
  // an expression and a `title` holding text with markup characters print as these bytes, digest as the model's
  // tree, and are written to the corpus as `svelte_structure`.
  // Justification: the content model's positive control: every nesting here is one Svelte and the HTML parser
  // keep as written, so the oracle's html5ever reading of the bytes must be this model's tree; a rule that refused
  // any of them, or a parse that repaired one, fails here or in the oracle's corpus check.
  let built = structure()?;
  std::assert_eq!(
    typewright::domain::svelte::print_component::print_component(
      &built,
      typewright::domain::ts_module::projection::Projection::JavaScript
    ),
    "<dl><dt>Term</dt><dd>Meaning</dd></dl><table><tbody><tr><th>Head</th><td>{cell}</td></tr></tbody></table><ul><li>one <em>two</em></li></ul><textarea>note: {draft}</textarea><title>a &lt;b&gt; &amp; c</title>\n"
  );
  std::assert_eq!(
    crate::component::digest(&built, false),
    "(component (markup (element dl (attrs) (element dt (attrs) (text \"Term\")) (element dd (attrs) (text \"Meaning\"))) (element table (attrs) (element tbody (attrs) (element tr (attrs) (element th (attrs) (text \"Head\")) (element td (attrs) (expr (name cell)))))) (element ul (attrs) (element li (attrs) (text \"one \") (element em (attrs) (text \"two\")))) (element textarea (attrs) (text \"note: \") (expr (name draft))) (element title (attrs) (text \"a <b> & c\"))))"
  );
  crate::component::emit("svelte_structure", &built)?;
  Ok(())
}

/// The Trusted Types wrapper's `const` as an instance script prints it (indented once), typed or not.
fn script_prelude(typed: bool) -> &'static str {
  match typed {
    true => {
      "  const typewright$html = ((policy: { createHTML: (html: string) => string } | null) => {\n    return (html: string): string => {\n      return policy === null ? html : policy.createHTML(html);\n    };\n  })(typeof trustedTypes === 'undefined' ? null : trustedTypes.createPolicy('typewright', { createHTML: (html: string): string => {\n    return html;\n  } }));\n"
    }
    false => {
      "  const typewright$html = ((policy) => {\n    return (html) => {\n      return policy === null ? html : policy.createHTML(html);\n    };\n  })(typeof trustedTypes === 'undefined' ? null : trustedTypes.createPolicy('typewright', { createHTML: (html) => {\n    return html;\n  } }));\n"
    }
  }
}

/// The module script a TypeScript component that writes a sink begins with.
const MODULE_SCRIPT: &str = "<script module lang=\"ts\">\n  declare var trustedTypes: { createPolicy: (name: string, rules: { createHTML: (html: string) => string }) => { createHTML: (html: string) => string } } | undefined;\n</script>\n";

/// `el.innerHTML = '<p>w</p>'` as a typed sink write.
fn write_p() -> Result<Stmt, Failure> {
  Ok(Stmt::HtmlSink(
    typewright::domain::ts_module::html_sink::HtmlSinkWrite::InnerHtml {
      target: name("el")?,
      html: typewright::domain::ts_module::html_sink::TrustedHtml::constant("<p>w</p>")?,
    },
  ))
}

/// The digest of `write_p`'s statement as printed.
const WRITE_P: &str =
  "(expr (assign (member (name el) innerHTML) (call (name typewright$html) (str \"<p>w</p>\"))))";

#[test]
fn a_component_whose_script_writes_a_sink_declares_trusted_types_in_a_module_script()
-> Result<(), Failure> {
  // Test: a component whose script writes a sink prints, in TypeScript, the module script declaring `trustedTypes`,
  // then the instance script with the wrapper first, then the markup; in JavaScript no module script. Both digest
  // as written here by hand, and are written to the corpus as `svelte_sink_script`.
  // Justification: the owner's ruling "Module script, declare var" (2026-11-18): a `declare` in the instance script is
  // refused where svelte-check puts it (inside its render function), and Svelte refuses `declare global`; a module
  // script is read at module scope and its `declare var` is dropped by Svelte's own strip.
  let built = Component {
    imports: vec![],
    script: vec![write_p()?],
    markup: vec![element("p", vec![], vec![Node::Text(String::from("x"))])?],
  };
  let script = |typed: bool| {
    [
      if typed {
        "<script lang=\"ts\">\n"
      } else {
        "<script>\n"
      },
      script_prelude(typed),
      "  el.innerHTML = typewright$html('<p>w</p>');\n</script>\n<p>x</p>\n",
    ]
    .concat()
  };
  std::assert_eq!(
    typewright::domain::svelte::print_component::print_component(
      &built,
      typewright::domain::ts_module::projection::Projection::TypeScript
    ),
    [MODULE_SCRIPT, &script(true)].concat()
  );
  std::assert_eq!(
    typewright::domain::svelte::print_component::print_component(
      &built,
      typewright::domain::ts_module::projection::Projection::JavaScript
    ),
    script(false)
  );
  std::assert_eq!(
    crate::component::digest(&built, true),
    std::format!(
      "(component (module ts (program (declare var {}))) (script ts (program {} {WRITE_P})) (markup (element p (attrs) (text \"x\"))))",
      crate::corpus::digest::trusted_types_bind(),
      crate::corpus::digest::trusted_types_prelude(true)
    )
  );
  std::assert_eq!(
    crate::component::digest(&built, false),
    std::format!(
      "(component (script js (program {} {WRITE_P})) (markup (element p (attrs) (text \"x\"))))",
      crate::corpus::digest::trusted_types_prelude(false)
    )
  );
  crate::component::emit("svelte_sink_script", &built)?;
  Ok(())
}

#[test]
fn a_component_whose_markup_alone_writes_a_sink_gets_a_script_holding_the_wrapper()
-> Result<(), Failure> {
  // Test: a component with no statements whose markup holds an arrow writing a sink prints an instance script
  // holding the wrapper alone (and, in TypeScript, the module script before it), and the arrow calls the wrapper by
  // name; a component with no sink anywhere prints no script at all (`svelte_structure`, above). Written to the
  // corpus as `svelte_sink_markup`.
  // Justification: the owner's ruling "One wrapper per component" (2026-11-18): Svelte compiles the markup in the
  // instance script's scope, so the markup's sink writes are served by the script's one wrapper.
  let arrow = Expr::arrow(vec![], None, vec![write_p()?]);
  let built = Component {
    imports: vec![],
    script: vec![],
    markup: vec![element("p", vec![], vec![Node::Expression(arrow)])?],
  };
  let markup = "<p>{() => {\n  el.innerHTML = typewright$html('<p>w</p>');\n}}</p>\n";
  std::assert_eq!(
    typewright::domain::svelte::print_component::print_component(
      &built,
      typewright::domain::ts_module::projection::Projection::TypeScript
    ),
    [
      MODULE_SCRIPT,
      "<script lang=\"ts\">\n",
      script_prelude(true),
      "</script>\n",
      markup
    ]
    .concat()
  );
  std::assert_eq!(
    typewright::domain::svelte::print_component::print_component(
      &built,
      typewright::domain::ts_module::projection::Projection::JavaScript
    ),
    ["<script>\n", script_prelude(false), "</script>\n", markup].concat()
  );
  let tree =
    std::format!(" (markup (element p (attrs) (expr (arrow (params) (body {WRITE_P}))))))");
  std::assert_eq!(
    crate::component::digest(&built, true),
    std::format!(
      "(component (module ts (program (declare var {}))) (script ts (program {})){tree}",
      crate::corpus::digest::trusted_types_bind(),
      crate::corpus::digest::trusted_types_prelude(true)
    )
  );
  std::assert_eq!(
    crate::component::digest(&built, false),
    std::format!(
      "(component (script js (program {})){tree}",
      crate::corpus::digest::trusted_types_prelude(false)
    )
  );
  crate::component::emit("svelte_sink_markup", &built)?;
  Ok(())
}

#[test]
fn a_module_that_writes_a_sink_digests_its_declaration_and_wrapper_after_its_imports()
-> Result<(), Failure> {
  // Test: a module of a side-effect import, a type import and a run writing a sink digests, typed, as both imports,
  // `(declare global (var BIND))`, the wrapper's `const`, then the run; untyped, the type import is erased and the
  // wrapper follows the one import left. A module of the run alone declares with `(declare var BIND)`.
  // Justification: written by hand from the grammar and the book's table of where the wrapper goes; a walker that
  // put the wrapper before the imports, or chose the declaration's form by anything but the file's own syntax,
  // would disagree with the printer and pass nothing here.
  let run = typewright::domain::ts_module::module_item::ModuleItem::Run(vec![write_p()?]);
  let items = vec![
    typewright::domain::ts_module::module_item::ModuleItem::Import {
      specifier: String::from("x"),
      clause: typewright::domain::ts_module::import_clause::ImportClause::SideEffect,
    },
    typewright::domain::ts_module::module_item::ModuleItem::ImportType {
      specifier: String::from("y"),
      names: vec![typewright::domain::ts_module::import_name::ImportName::new(
        id("A")?,
        id("A")?,
      )],
    },
    run.clone(),
  ];
  std::assert_eq!(
    of_items(items.clone(), true),
    std::format!(
      "(program (import \"x\") (import type \"y\" (names (A A))) (declare global (var {})) {} (iife {WRITE_P}))",
      crate::corpus::digest::trusted_types_bind(),
      crate::corpus::digest::trusted_types_prelude(true)
    )
  );
  std::assert_eq!(
    of_items(items, false),
    std::format!(
      "(program (import \"x\") {} (iife {WRITE_P}))",
      crate::corpus::digest::trusted_types_prelude(false)
    )
  );
  std::assert_eq!(
    of_items(vec![run], true),
    std::format!(
      "(program (declare var {}) {} (iife {WRITE_P}))",
      crate::corpus::digest::trusted_types_bind(),
      crate::corpus::digest::trusted_types_prelude(true)
    )
  );
  Ok(())
}

/// `import { … } from 'specifier';` of names each imported under its own name.
fn import_named(
  specifier: &str,
  names: &[&str],
) -> Result<typewright::domain::svelte::script_import::ScriptImport, Failure> {
  let mut list = Vec::new();
  for one in names {
    list.push(typewright::domain::ts_module::import_name::ImportName::new(
      id(one)?,
      id(one)?,
    ));
  }
  Ok(
    typewright::domain::svelte::script_import::ScriptImport::Value {
      specifier: specifier.to_string(),
      clause: typewright::domain::ts_module::import_clause::ImportClause::Named(list),
    },
  )
}

/// `import type { Snippet } from 'svelte';`.
fn import_snippet() -> Result<typewright::domain::svelte::script_import::ScriptImport, Failure> {
  Ok(
    typewright::domain::svelte::script_import::ScriptImport::Type {
      specifier: "svelte".to_string(),
      names: vec![typewright::domain::ts_module::import_name::ImportName::new(
        id("Snippet")?,
        id("Snippet")?,
      )],
    },
  )
}

#[test]
fn a_components_imports_print_first_and_are_written_for_the_oracle() -> Result<(), Failure> {
  // Test: a component importing `page` by name, the type `Snippet` and a sibling component by default prints the
  // three imports first in its script, then a `const` annotated with the imported type, then markup reading
  // `page.route.id`; the JavaScript drops the type import and the annotation. Both digest as written here by hand,
  // and are written to the corpus as `svelte_imports`.
  // Justification: the owner's ruling "Typed imports field" (2026-11-19), for a consumer's Layout-by-route: the imports are
  // the module printer's, so the oracle reads them as it reads a module's; a type import kept in the JavaScript, a
  // value import dropped from it, or an import printed after a statement differs here or in the oracle.
  let built = Component {
    script: vec![Stmt::Const {
      binding: typed(
        "view",
        Ty::Named(typewright::domain::ts_module::type_name::TypeName::new(
          id("Snippet")?,
        )?)
        .or_null(),
      )?,
      init: Expr::null(),
    }],
    markup: vec![element(
      "p",
      vec![],
      vec![Node::Expression(member(
        member(name("page")?, "route")?,
        "id",
      )?)],
    )?],
    imports: vec![
      import_named("$app/state", &["page"])?,
      import_snippet()?,
      typewright::domain::svelte::script_import::ScriptImport::Value {
        specifier: "./Fill_HOME_HEADER.svelte".to_string(),
        clause: typewright::domain::ts_module::import_clause::ImportClause::Default(id(
          "Fill_HOME_HEADER",
        )?),
      },
    ],
  };
  std::assert_eq!(
    typewright::domain::svelte::print_component::print_component(
      &built,
      typewright::domain::ts_module::projection::Projection::TypeScript
    ),
    "<script lang=\"ts\">\n  import { page } from '$app/state';\n  import type { Snippet } from 'svelte';\n  import Fill_HOME_HEADER from './Fill_HOME_HEADER.svelte';\n  const view: Snippet | null = null;\n</script>\n<p>{page.route.id}</p>\n"
  );
  std::assert_eq!(
    typewright::domain::svelte::print_component::print_component(
      &built,
      typewright::domain::ts_module::projection::Projection::JavaScript
    ),
    "<script>\n  import { page } from '$app/state';\n  import Fill_HOME_HEADER from './Fill_HOME_HEADER.svelte';\n  const view = null;\n</script>\n<p>{page.route.id}</p>\n"
  );
  std::assert_eq!(
    crate::component::digest(&built, true),
    "(component (script ts (program (import \"$app/state\" (names (page page))) (import type \"svelte\" (names (Snippet Snippet))) (import \"./Fill_HOME_HEADER.svelte\" (default Fill_HOME_HEADER)) (const (bind view (ty union (ty name Snippet) (ty null))) (null)))) (markup (element p (attrs) (expr (member (member (name page) route) id)))))"
  );
  std::assert_eq!(
    crate::component::digest(&built, false),
    "(component (script js (program (import \"$app/state\" (names (page page))) (import \"./Fill_HOME_HEADER.svelte\" (default Fill_HOME_HEADER)) (const (bind view) (null)))) (markup (element p (attrs) (expr (member (member (name page) route) id)))))"
  );
  crate::component::emit("svelte_imports", &built)?;
  Ok(())
}

#[test]
fn a_component_whose_only_import_is_a_type_has_an_empty_script_in_javascript() -> Result<(), Failure>
{
  // Test: a component with one type import and no statement prints the import in a TypeScript script and an empty
  // `<script>` in JavaScript; both digest as written here by hand, and are written to the corpus as
  // `svelte_type_import`.
  // Justification: whether a component has a script does not depend on the projection, so the oracle's rule "a
  // script in both projections or in neither" holds, and the JavaScript script is the TypeScript one with its
  // types erased: nothing.
  let built = Component {
    script: vec![],
    markup: vec![element("p", vec![], vec![Node::Text(String::from("x"))])?],
    imports: vec![import_snippet()?],
  };
  std::assert_eq!(
    typewright::domain::svelte::print_component::print_component(
      &built,
      typewright::domain::ts_module::projection::Projection::TypeScript
    ),
    "<script lang=\"ts\">\n  import type { Snippet } from 'svelte';\n</script>\n<p>x</p>\n"
  );
  std::assert_eq!(
    typewright::domain::svelte::print_component::print_component(
      &built,
      typewright::domain::ts_module::projection::Projection::JavaScript
    ),
    "<script>\n</script>\n<p>x</p>\n"
  );
  std::assert_eq!(
    crate::component::digest(&built, true),
    "(component (script ts (program (import type \"svelte\" (names (Snippet Snippet))))) (markup (element p (attrs) (text \"x\"))))"
  );
  std::assert_eq!(
    crate::component::digest(&built, false),
    "(component (script js (program)) (markup (element p (attrs) (text \"x\"))))"
  );
  crate::component::emit("svelte_type_import", &built)?;
  Ok(())
}

/// `{#if condition}nodes` or `{:else if condition}nodes`.
fn if_branch(condition: Expr, nodes: Vec<Node>) -> typewright::domain::svelte::if_branch::IfBranch {
  typewright::domain::svelte::if_branch::IfBranch { condition, nodes }
}

#[test]
fn an_if_block_prints_its_branches_in_place_and_is_written_for_the_oracle() -> Result<(), Failure> {
  // Test: a `header` holding text, an `{#if}` block and text prints the block in place with no whitespace added:
  // `{#if page.route.id === '/'}` holding an `h1`, `{:else if …}` whose condition is the hostile label holding an
  // expression, and `{:else}` holding text and a nested block with one empty branch. The markup is the same in both
  // projections; both digest as written here by hand, and are written to the corpus as `svelte_if_blocks`.
  // Justification: a consumer's Layout-by-route chooses its markup by route. The conditions are the one expression
  // printer's, so a quote or brace in one cannot end the block, and the oracle reads the markers in the printer's
  // order among one element's children: a lost marker, a branch printed out of order or text merged across a block
  // differs here or there.
  let block = Node::If(typewright::domain::svelte::if_block::IfBlock {
    first: if_branch(
      Expr::binary(
        typewright::domain::ts_module::binary_op::BinaryOp::StrictEquals,
        member(member(name("page")?, "route")?, "id")?,
        Expr::string("/"),
      ),
      vec![element("h1", vec![], vec![Node::Text("Home".to_string())])?],
    ),
    else_ifs: vec![if_branch(
      Expr::string(HOSTILE),
      vec![Node::Expression(name("x")?)],
    )],
    otherwise: Some(vec![
      Node::Text("Other".to_string()),
      Node::If(typewright::domain::svelte::if_block::IfBlock {
        first: if_branch(name("y")?, vec![]),
        else_ifs: vec![],
        otherwise: None,
      }),
    ]),
  });
  let built = Component {
    script: vec![],
    markup: vec![element(
      "header",
      vec![],
      vec![
        Node::Text("a".to_string()),
        block,
        Node::Text("b".to_string()),
      ],
    )?],
    imports: vec![import_named("$app/state", &["page"])?],
  };
  let markup = "<header>a{#if page.route.id === '/'}<h1>Home</h1>{:else if '\\u003c/script><img src=x onerror=alert(1)>\" onclick=\"x {@html y}'}{x}{:else}Other{#if y}{/if}{/if}b</header>\n";
  std::assert_eq!(
    typewright::domain::svelte::print_component::print_component(
      &built,
      typewright::domain::ts_module::projection::Projection::TypeScript
    ),
    [
      "<script lang=\"ts\">\n  import { page } from '$app/state';\n</script>\n",
      markup
    ]
    .concat()
  );
  std::assert_eq!(
    typewright::domain::svelte::print_component::print_component(
      &built,
      typewright::domain::ts_module::projection::Projection::JavaScript
    ),
    [
      "<script>\n  import { page } from '$app/state';\n</script>\n",
      markup
    ]
    .concat()
  );
  let h = HOSTILE_STR;
  let tree = std::format!(
    " (markup (element header (attrs) (text \"a\") (if (branch (binary eq (member (member (name page) route) id) (str \"/\")) (element h1 (attrs) (text \"Home\"))) (branch (str {h}) (expr (name x))) (else (text \"Other\") (if (branch (name y))))) (text \"b\"))))"
  );
  std::assert_eq!(
    crate::component::digest(&built, true),
    [
      "(component (script ts (program (import \"$app/state\" (names (page page)))))",
      &tree
    ]
    .concat()
  );
  std::assert_eq!(
    crate::component::digest(&built, false),
    [
      "(component (script js (program (import \"$app/state\" (names (page page)))))",
      &tree
    ]
    .concat()
  );
  crate::component::emit("svelte_if_blocks", &built)?;
  Ok(())
}

#[test]
fn a_sink_written_in_a_block_is_served_by_the_components_one_wrapper() -> Result<(), Failure> {
  // Test: three components with no statements, each writing a sink in one place of an `{#if}` block (an arrow as
  // the `{#if}` condition, an arrow in an `{:else if}` branch, an arrow in the `{:else}`), each print an instance
  // script holding the wrapper alone and, in TypeScript, the module script before it, with the block in place. The
  // first two digest as written here by hand and are written to the corpus as `svelte_sink_block_condition` and
  // `svelte_sink_block_branch`.
  // Justification: the owner's ruling "One wrapper per component" (2026-11-18): a sink written anywhere in the markup is
  // served by the script's wrapper, and a block's conditions and branches are markup; a printer that did not count
  // them would print a call to a wrapper no script declares.
  let arrow = || -> Result<Expr, Failure> { Ok(Expr::arrow(vec![], None, vec![write_p()?])) };
  let block = |first, else_ifs, otherwise| {
    Node::If(typewright::domain::svelte::if_block::IfBlock {
      first,
      else_ifs,
      otherwise,
    })
  };
  let written = "() => {\n  el.innerHTML = typewright$html('<p>w</p>');\n}";
  let in_condition = Component {
    imports: vec![],
    script: vec![],
    markup: vec![block(if_branch(arrow()?, vec![]), vec![], None)],
  };
  let in_branch = Component {
    imports: vec![],
    script: vec![],
    markup: vec![block(
      if_branch(name("a")?, vec![]),
      vec![if_branch(name("b")?, vec![Node::Expression(arrow()?)])],
      None,
    )],
  };
  let in_otherwise = Component {
    imports: vec![],
    script: vec![],
    markup: vec![block(
      if_branch(name("a")?, vec![]),
      vec![],
      Some(vec![Node::Expression(arrow()?)]),
    )],
  };
  let cases = [
    (&in_condition, std::format!("{{#if {written}}}{{/if}}\n")),
    (
      &in_branch,
      std::format!("{{#if a}}{{:else if b}}{{{written}}}{{/if}}\n"),
    ),
    (
      &in_otherwise,
      std::format!("{{#if a}}{{:else}}{{{written}}}{{/if}}\n"),
    ),
  ];
  for (built, markup) in cases {
    std::assert_eq!(
      typewright::domain::svelte::print_component::print_component(
        built,
        typewright::domain::ts_module::projection::Projection::TypeScript
      ),
      [
        MODULE_SCRIPT,
        "<script lang=\"ts\">\n",
        script_prelude(true),
        "</script>\n",
        &markup
      ]
      .concat()
    );
    std::assert_eq!(
      typewright::domain::svelte::print_component::print_component(
        built,
        typewright::domain::ts_module::projection::Projection::JavaScript
      ),
      ["<script>\n", script_prelude(false), "</script>\n", &markup].concat()
    );
  }
  let written_digest = std::format!("(arrow (params) (body {WRITE_P}))");
  let trees = [
    (
      "svelte_sink_block_condition",
      &in_condition,
      std::format!(" (markup (if (branch {written_digest}))))"),
    ),
    (
      "svelte_sink_block_branch",
      &in_branch,
      std::format!(" (markup (if (branch (name a)) (branch (name b) (expr {written_digest})))))"),
    ),
  ];
  for (corpus_name, built, tree) in trees {
    std::assert_eq!(
      crate::component::digest(built, true),
      std::format!(
        "(component (module ts (program (declare var {}))) (script ts (program {})){tree}",
        crate::corpus::digest::trusted_types_bind(),
        crate::corpus::digest::trusted_types_prelude(true)
      )
    );
    std::assert_eq!(
      crate::component::digest(built, false),
      std::format!(
        "(component (script js (program {})){tree}",
        crate::corpus::digest::trusted_types_prelude(false)
      )
    );
    crate::component::emit(corpus_name, built)?;
  }
  Ok(())
}

#[test]
fn a_layout_takes_its_children_from_props_and_renders_them_after_a_child_component()
-> Result<(), Failure> {
  // Test: a consumer's Layout: the type `Snippet` and a sibling component imported, `let { children }: { children:
  // Snippet } = $props();`, then markup of the component tag `<Fill_HOME_HEADER />` and `{@render children()}`. The
  // JavaScript drops the type import and the annotation; the markup is the same in both. Both digest as written here
  // by hand, and are written to the corpus as `svelte_layout`.
  // Justification: Svelte 5 hands a layout its page as the `children` snippet from `$props()`, and the layout
  // renders it with `{@render}`; a component tag printed as an element, a render printed as an expression, or the
  // props read with the annotation left in the JavaScript differs here or in the oracle.
  type Pattern = typewright::domain::ts_module::pattern::Pattern;
  let snippet = Ty::Named(typewright::domain::ts_module::type_name::TypeName::new(
    id("Snippet")?,
  )?);
  let built = Component {
    script: vec![Stmt::LetPattern {
      pattern: typewright::domain::ts_module::destructuring::Destructuring::new(Pattern::Object {
        properties: vec![
          typewright::domain::ts_module::pattern_property::PatternProperty {
            key: typewright::domain::ts_module::member_name::MemberName::new("children")?,
            value: Pattern::Name(id("children")?.into()),
            default: None,
          },
        ],
        rest: None,
      })?,
      annotation: Some(Ty::object(vec![
        typewright::domain::ts_module::type_member::TypeMember::required(
          typewright::domain::ts_module::member_name::MemberName::new("children")?,
          snippet,
        ),
      ])),
      init: Expr::call(name("$props")?, vec![]),
    }],
    markup: vec![
      Node::Component(
        typewright::domain::svelte::component_tag::ComponentTag::new(id("Fill_HOME_HEADER")?)?,
      ),
      Node::Render(typewright::domain::svelte::render_tag::RenderTag::new(
        Expr::call(name("children")?, vec![]),
      )?),
    ],
    imports: vec![
      import_snippet()?,
      typewright::domain::svelte::script_import::ScriptImport::Value {
        specifier: "./Fill_HOME_HEADER.svelte".to_string(),
        clause: typewright::domain::ts_module::import_clause::ImportClause::Default(id(
          "Fill_HOME_HEADER",
        )?),
      },
    ],
  };
  let markup = "<Fill_HOME_HEADER />{@render children()}\n";
  std::assert_eq!(
    typewright::domain::svelte::print_component::print_component(
      &built,
      typewright::domain::ts_module::projection::Projection::TypeScript
    ),
    [
      "<script lang=\"ts\">\n  import type { Snippet } from 'svelte';\n  import Fill_HOME_HEADER from './Fill_HOME_HEADER.svelte';\n  let { children }: { children: Snippet } = $props();\n</script>\n",
      markup
    ]
    .concat()
  );
  std::assert_eq!(
    typewright::domain::svelte::print_component::print_component(
      &built,
      typewright::domain::ts_module::projection::Projection::JavaScript
    ),
    [
      "<script>\n  import Fill_HOME_HEADER from './Fill_HOME_HEADER.svelte';\n  let { children } = $props();\n</script>\n",
      markup
    ]
    .concat()
  );
  let tree = " (markup (component-tag Fill_HOME_HEADER) (render (call (name children)))))";
  std::assert_eq!(
    crate::component::digest(&built, true),
    [
      "(component (script ts (program (import type \"svelte\" (names (Snippet Snippet))) (import \"./Fill_HOME_HEADER.svelte\" (default Fill_HOME_HEADER)) (let (destructure (object (prop children (bind children))) (ty object (prop children (ty name Snippet)))) (call (name $props)))))",
      tree
    ]
    .concat()
  );
  std::assert_eq!(
    crate::component::digest(&built, false),
    [
      "(component (script js (program (import \"./Fill_HOME_HEADER.svelte\" (default Fill_HOME_HEADER)) (let (destructure (object (prop children (bind children)))) (call (name $props)))))",
      tree
    ]
    .concat()
  );
  crate::component::emit("svelte_layout", &built)?;
  Ok(())
}

#[test]
fn a_readonly_array_type_digests_with_its_own_word() -> Result<(), Failure> {
  // Test: a `let` typed `readonly string[]` and one typed `string[]`, in the TypeScript reading.
  // Justification: written by hand from the grammar, `(ty readonlyarray TYPE)` beside `(ty array TYPE)`; one word for
  // both would let a printer that dropped `readonly` agree with the model.
  let declare = |text: &str, ty: Ty| -> Result<Stmt, Failure> {
    Ok(Stmt::Let {
      binding: typed(text, ty)?,
      init: None,
    })
  };
  let body = vec![
    declare("a", Ty::readonly_array(Ty::String))?,
    declare("b", Ty::array(Ty::String))?,
  ];
  std::assert_eq!(
    of_body(body, true),
    "(program (iife (let (bind a (ty readonlyarray (ty string)))) (let (bind b (ty array (ty string))))))"
  );
  Ok(())
}

#[test]
fn a_value_arrow_digests_as_valuearrow_with_its_value() -> Result<(), Failure> {
  // Test: `(p) => p` is `(valuearrow (params (bind p)) (name p))`, and never `(arrow ...)` with a body.
  // Justification: written by hand from the grammar. An arrow whose body is a value returns it and a block arrow
  // returns nothing unless it says `return`, so the two must never digest alike.
  std::assert_eq!(
    of_expr(Expr::value_arrow(vec![plain("p")?], None, name("p")?)),
    "(program (iife (expr (valuearrow (params (bind p)) (name p)))))"
  );
  Ok(())
}

#[test]
fn a_match_digests_the_arm_exits_in_both_projections() -> Result<(), Failure> {
  // Test: the first case has a synthesized break, the second throws, and the fallback returns.
  // Justification: the parser sees each exit inside the scoped case body.
  let case = |text, body| typewright::domain::ts_module::switch_case::SwitchCase {
    test: Expr::string(text),
    body,
  };
  let choice = Stmt::Match {
    subject: name("mode")?,
    arms: typewright::domain::ts_module::match_arms::MatchArms::new(
      vec![
        case("idle", vec![]),
        case("fail", vec![Stmt::Throw(name("err")?)]),
      ],
      Some(vec![Stmt::Return(None)]),
    ),
  };
  for typed in [true, false] {
    std::assert_eq!(
      of_body(vec![choice.clone()], typed),
      r#"(program (iife (switch (name mode) (case (str "idle") (body (break))) (case (str "fail") (body (throw (name err)))) (default (body (return))))))"#
    );
  }
  Ok(())
}

#[test]
fn l8_properties_nested_rest_and_static_blocks_round_trip() -> Result<(), Failure> {
  // Test: a typed local inside a static block uses all three object entries, then binds a nested rest.
  // Justification: the source order, lexical nesting and erased annotation must survive both independent parses.
  type Property = typewright::domain::ts_module::object_property::ObjectProperty;
  type Pattern = typewright::domain::ts_module::pattern::Pattern;
  let nested = typewright::domain::ts_module::destructuring::Destructuring::new(Pattern::Object {
    properties: vec![
      typewright::domain::ts_module::pattern_property::PatternProperty {
        key: typewright::domain::ts_module::member_name::MemberName::new("a")?,
        value: Pattern::Object {
          properties: vec![],
          rest: Some(id("r")?.into()),
        },
        default: None,
      },
    ],
    rest: None,
  })?;
  let class = typewright::domain::ts_module::class_decl::ClassDecl::new(
    id("C")?,
    None,
    vec![],
    None,
    vec![],
  )?
  .with_static_block(vec![
    Stmt::Const {
      binding: typed("k", Ty::String)?,
      init: Expr::string("a"),
    },
    Stmt::Const {
      binding: plain("x")?,
      init: Expr::Object(vec![
        Property::named("a", Expr::object(vec![("first", Expr::boolean(true))])?, 0)?,
        Property::Spread(Expr::object(vec![])?),
        Property::Computed {
          key: name("k")?,
          value: Expr::object(vec![])?,
        },
      ]),
    },
    Stmt::ConstPattern {
      pattern: nested,
      annotation: None,
      init: name("x")?,
    },
  ])
  .with_static_block(vec![]);
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    vec![Stmt::Class(class)],
  );
  let artifact = typewright::domain::compile_native::compile_native(&module);
  for (ts, ann, ty, printed) in [
    (true, ": string", " (ty string)", artifact.ts()),
    (false, "", "", artifact.js()),
  ] {
    std::assert_eq!(
      printed,
      std::format!(
        "(function () {{\n  class C {{\n    static {{\n      const k{ann} = 'a';\n      const x = {{ a: {{ first: true }}, ...{{}}, [k]: {{}} }};\n      const {{ a: {{ ...r }} }} = x;\n    }}\n    static {{}}\n  }}\n}})();\n"
      )
    );
    std::assert_eq!(
      crate::corpus::digest::digest(&module, ts),
      std::format!(
        "(program (iife (class C (static-block (const (bind k{ty}) (str \"a\")) (const (bind x) (object (entry \"a\" (object (entry \"first\" (bool true)))) (spread (object)) (computed (name k) (object)))) (const (destructure (object (prop a (object (rest r))))) (name x))) (static-block))))"
      )
    );
  }
  crate::corpus::emit("l8_properties_rest_static", &module)?;
  Ok(())
}

#[test]
fn checked_collection_digest_keeps_the_element_and_erases_the_annotation() -> Result<(), Failure> {
  // Test: the class and type-only node lists use the same digest word. The HTML collection keeps its head.
  // Justification: the independent oxc reading sees only the printed type and JavaScript erases all three annotations.
  type Head = typewright::domain::ts_module::lib_generic::LibGeneric;
  let element = Ty::Dom(typewright::domain::ts_module::dom_interface::DomInterface::Element);
  let child = Ty::Lib(typewright::domain::ts_module::lib_type::LibType::ChildNode);
  for (head, argument, word) in [
    (Head::NodeListOf, child, "(ty nodelist (ty name ChildNode))"),
    (
      Head::NodeListOf,
      element.clone(),
      "(ty nodelist (ty name Element))",
    ),
    (
      Head::HtmlCollectionOf,
      element,
      "(ty generic HTMLCollectionOf (ty name Element))",
    ),
  ] {
    let stmt = Stmt::Let {
      binding: typed("items", Ty::dom_of(head, vec![argument])?)?,
      init: None,
    };
    assert_eq!(
      of_body(vec![stmt.clone()], true),
      std::format!("(program (iife (let (bind items {word}))))")
    );
    assert_eq!(
      of_body(vec![stmt], false),
      "(program (iife (let (bind items))))"
    );
  }
  Ok(())
}

#[test]
fn audit_component_keeps_the_typescript_prelude() -> Result<(), Failure> {
  // Test: a sink needs both the TypeScript module declaration and the instance script.
  // Justification: Svelte uses the same projection switch as standalone scripts.
  let built = Component {
    imports: vec![],
    script: vec![write_p()?],
    markup: vec![],
  };
  let text = typewright::domain::svelte::print_component::print_component(
    &built,
    typewright::domain::ts_module::projection::Projection::AuditTypeScript,
  );
  std::assert!(
    text.starts_with(
      &[
        MODULE_SCRIPT,
        "<script lang=\"ts\">\n",
        script_prelude(true)
      ]
      .concat()
    )
  );
  Ok(())
}

#[test]
fn a_qualified_type_digests_with_its_namespace_and_every_member() -> Result<(), Failure> {
  // Test: a `let` typed `chrome.runtime.Port` and one typed `chrome.runtime`, in the TypeScript reading.
  // Justification: written by hand from the grammar, `(ty qualified NAME NAME+)`: the namespace, then each member in
  // order. A digest that dropped a member or wrote the bare word `name` would let a printer that lost a segment agree
  // with the model.
  let ident = |text: &str| typewright::domain::js_literal::js_ident::JsIdent::new(text);
  let chrome = typewright::domain::ts_module::type_name::TypeName::new(ident("chrome")?)?;
  let runtime = typewright::domain::ts_module::qualified_type_name::QualifiedTypeName::new(
    chrome,
    ident("runtime")?,
  );
  let declare = |text: &str, ty: Ty| -> Result<Stmt, Failure> {
    Ok(Stmt::Let {
      binding: typed(text, ty)?,
      init: None,
    })
  };
  let body = vec![
    declare("a", Ty::Qualified(runtime.clone().member(ident("Port")?)))?,
    declare("b", Ty::Qualified(runtime))?,
  ];
  std::assert_eq!(
    of_body(body, true),
    "(program (iife (let (bind a (ty qualified chrome runtime Port))) (let (bind b (ty qualified chrome runtime)))))"
  );
  Ok(())
}

#[test]
fn an_import_type_digests_with_its_specifier_and_the_name_it_reads() -> Result<(), Failure> {
  // Test: a local alias `type Page = import('./bindings/Page').Page;` and a `let` typed by an import type whose
  // specifier holds a quote, in the TypeScript reading; the JavaScript reading has the `let` alone, untyped.
  // Justification: written by hand from the grammar, `(ty import STR NAME)`: the specifier in the digest's one quoting,
  // then the name. A digest that dropped either, or wrote another word, would let a printer that lost the specifier
  // or the name agree with the model.
  let import = |specifier: &str| -> Result<Ty, Failure> {
    Ok(Ty::Import {
      specifier: specifier.to_owned(),
      name: id("Page")?,
    })
  };
  let body = vec![
    Stmt::LocalAlias(
      typewright::domain::ts_module::type_alias_decl::TypeAliasDecl::new(
        typewright::domain::ts_module::type_name::TypeName::new(id("Page")?)?,
        import("./bindings/Page")?,
      ),
    ),
    Stmt::Let {
      binding: typed("a", import("./it's")?)?,
      init: None,
    },
  ];
  std::assert_eq!(
    of_body(body.clone(), true),
    "(program (iife (type Page (ty import \"./bindings/Page\" Page)) (let (bind a (ty import \"./it's\" Page)))))"
  );
  std::assert_eq!(of_body(body, false), "(program (iife (let (bind a))))");
  Ok(())
}

#[test]
fn a_type_query_digests_as_typeof_with_its_name() -> Result<(), Failure> {
  // Test: a `let` typed `typeof globalThis`, one typed `typeof AbortSignal | null` and one typed `typeof AbortSignal[]`
  // print those three annotations, and in the TypeScript reading digest as `(ty typeof globalThis)`, a union of
  // `(ty typeof AbortSignal)` and `(ty null)`, and an array of `(ty typeof AbortSignal)`.
  // Justification: written by hand from the grammar, `(ty typeof NAME)`, the node the oracle reads `typeof NAME` as
  // (its rows in `oracle/tests/digest.rs` read these texts); a digest that wrote `(ty name ..)` would let a printer
  // that dropped `typeof`, and so named the instance type in place of the class, agree with the model. No program is
  // written to the corpus, so its byte comparison is unchanged.
  let declare = |text: &str, ty: Ty| -> Result<Stmt, Failure> {
    Ok(Stmt::Let {
      binding: typed(text, ty)?,
      init: None,
    })
  };
  let class = || {
    Ty::TypeofClass(
      typewright::domain::ts_module::dom_interface::DomInterface::Lib(
        typewright::domain::ts_module::lib_class::LibClass::AbortSignal,
      ),
    )
  };
  let body = vec![
    declare("a", Ty::TypeofGlobalThis)?,
    declare("b", class().or_null())?,
    declare("c", Ty::array(class()))?,
  ];
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    body.clone(),
  );
  std::assert_eq!(
    typewright::domain::compile_native::compile_native(&module).ts(),
    "(function () {\n  let a: typeof globalThis;\n  let b: typeof AbortSignal | null;\n  let c: typeof AbortSignal[];\n})();\n"
  );
  std::assert_eq!(
    of_body(body, true),
    "(program (iife (let (bind a (ty typeof globalThis))) (let (bind b (ty union (ty typeof AbortSignal) (ty null)))) (let (bind c (ty array (ty typeof AbortSignal))))))"
  );
  Ok(())
}

#[test]
fn an_optional_index_digests_as_a_link_of_its_chain() -> Result<(), Failure> {
  // Test: `a?.['b-c']` is `(chain (optindex (name a) (str "b-c")))`, and `a?.['b-c'].d` is the same link under a
  // member, in one chain.
  // Justification: written by hand from the grammar. An optional index under the word `index` would let a printer that
  // dropped the `?.` agree with the model, and a link outside the chain would let one that ended the chain early agree.
  let link = || -> Result<Expr, Failure> {
    Ok(Expr::optional_index(
      name("a")?,
      typewright::domain::ts_module::index_key::IndexKey::string("b-c")?,
    ))
  };
  std::assert_eq!(
    of_expr(link()?),
    "(program (iife (expr (chain (optindex (name a) (str \"b-c\"))))))"
  );
  std::assert_eq!(
    of_expr(member(link()?, "d")?),
    "(program (iife (expr (chain (member (optindex (name a) (str \"b-c\")) d)))))"
  );
  Ok(())
}
