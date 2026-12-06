//! `l0`: the one shared kit the L0 example programs and their tests are built from.
//!
//! "L0" is the body model, `domain::ts_module` (`Expr`, `Stmt`, `Binding`, `Reference`), as opposed
//! to the typed layer, `rust`. This file is the ONE home of the small builders every L0
//! program needs: `id`, `dot`, `call`, `apply`, `eq`, `plus`, `bind`, `arrow`, `on_click` and
//! `page`, the two element lookups `by_id` and `by_id_expr`, and the four MIGRATION POINTS `run`,
//! `set`, `cell` and `replace`. It is the single home on purpose: no example and no test builds a
//! `let`, an assignment or an expression statement itself, so those three constructs are written
//! here and nowhere else. A choice between two values is `Expr::conditional`, never a statement
//! `if`, and no example needs a statement `if`.
//!
//! The four MIGRATION POINTS are exactly the constructs the README `Direction` section slates for
//! removal: `run` builds an expression statement, `set` and `replace` build an assignment (to a
//! property, to a name), and `cell` builds a `let`. When the functional step replaces them, the
//! work is done in this file and in the byte pins; no example body changes, because no example
//! names those constructs. Everything else here (`id`, `dot`, `call`, `apply`, `eq`, `plus`,
//! `bind`, `arrow`, `on_click`, `page`, `by_id`, `by_id_expr`) builds constructs that stay. The
//! lookup `const <name> = document.getElementById(..);` is built by `by_id` (a literal element id)
//! and `by_id_expr` (a computed one) and nowhere else, so no example spells it itself.
//!
//! Every fallible builder returns the one boxed error `Failure`, so a refused name (a reserved
//! word, or a name the model will not let a script access, such as `innerHTML`) surfaces at build
//! time with the model's own message. The harness test support module no longer carries twins:
//! its `name`, `dot`, `call`, `bind`, `run`, `same` and `put` delegate to `id`, `dot`, `call`,
//! `bind` (with no annotation), `run`, `eq` and `set` here, so this file is the one home. The
//! alias `Made<T>`, the result of one fallible build step, is declared here too,
//! so an example names it and does not declare its own.
//!
//! Honest layer statement. A program built with this kit is an L0 program. It is NOT covered by
//! the typed-layer claims (well typed by construction; zero `tsc` diagnostics), because the body
//! model checks names and shapes, not types. What covers it is the printer's well-formedness (an
//! independent `oxc` parse of the printed text, and its erasure compared with the JavaScript
//! projection) and the Boa behaviour vectors that run it against a scripted host. `tsc` and real
//! browsers are not run for any example.
//!
//! Revision History
//! - 2026-11-05T14:25:38Z @AI(typewright-v1 D0): NEW.
//! - 2026-11-05T14:34:21Z @AI(typewright-v1 D0): de-duplication. Added `Made<T>`, `by_id` and
//!   `by_id_expr` (the one home of `const <name> = document.getElementById(..);`) and one test.
//! - 2026-11-05T15:06:14Z @AI(typewright-v1 D0): R-e. The harness `common` builders now delegate to this kit, so the preamble no longer calls them twins.
//! - 2026-11-05T15:06:34Z @AI(typewright-v1 D0): `or` (`||`) joins `eq` and `plus`; the end-to-end S1 matrix needed it and had built it privately.
//! - 2026-11-06T01:05:36Z @AI(typewright-v1 D0): data contracts. `listen::<E>` registers a listener by event TYPE (name from `EventKey::NAME`, member from `host_member`), `Click` aliases the click key, and `getElementById` reads its const; no event or host-member name is a string literal in this kit outside its tests.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Any build-time refusal: a name the model refuses, or a value the model will not build.
pub type Failure = std::boxed::Box<dyn std::error::Error>;

/// The model's expression type, under a short name.
pub type Expr = crate::domain::ts_module::expr::Expr;

/// The model's statement type, under a short name.
pub type Stmt = crate::domain::ts_module::stmt::Stmt;

/// The model's type-annotation type, under a short name.
pub type Ty = crate::domain::ts_module::types::TsType;

/// What an L0 example returns: a program, or the model's refusal to build it.
pub type Built = std::result::Result<crate::domain::ts_module::module::TsModule, Failure>;

/// The `click` event key: the type a click listener is registered by (see `listen`).
pub type Click = crate::rust::click::Click;

/// A declared name with its optional annotation; the one place a `Binding` is made.
fn binding_of(
  name: &str,
  annotation: std::option::Option<Ty>,
) -> std::result::Result<crate::domain::ts_module::binding::Binding, Failure> {
  let ident = crate::domain::js_literal::js_ident::JsIdent::new(name)?;
  std::result::Result::Ok(match annotation {
    std::option::Option::Some(ty) => crate::domain::ts_module::binding::Binding::typed(ident, ty),
    std::option::Option::None => crate::domain::ts_module::binding::Binding::untyped(ident),
  })
}

/// A read of the name `name` (`document`, `Date`, a local); refuses a reserved word.
pub fn id(name: &str) -> std::result::Result<Expr, Failure> {
  let ident = crate::domain::js_literal::js_ident::JsIdent::new(name)?;
  std::result::Result::Ok(Expr::ident(ident))
}

/// `object.property`; refuses a name the model will not let a script access (an HTML sink name).
pub fn dot(object: Expr, property: &str) -> std::result::Result<Expr, Failure> {
  let member = crate::domain::ts_module::member_name::MemberName::new(property)?;
  std::result::Result::Ok(Expr::member(object, member))
}

/// `object.method(args)`: a call whose callee is a member of `object`.
pub fn call(
  object: Expr,
  method: &str,
  args: std::vec::Vec<Expr>,
) -> std::result::Result<Expr, Failure> {
  let member = crate::domain::ts_module::member_name::MemberName::new(method)?;
  std::result::Result::Ok(Expr::method_call(object, member, args))
}

/// `function(args)`: a call of a name, such as `fetch(url)`, `String(value)` or
/// `clearTimeout(timer)`. A free call of a LOCAL arrow named `apply` is `apply("apply", args)`.
pub fn apply(function: &str, args: std::vec::Vec<Expr>) -> std::result::Result<Expr, Failure> {
  std::result::Result::Ok(Expr::call(id(function)?, args))
}

/// `left === right`.
pub fn eq(left: Expr, right: Expr) -> Expr {
  let op = crate::domain::ts_module::binary_op::BinaryOp::StrictEquals;
  Expr::binary(op, left, right)
}

/// `left + right`.
pub fn plus(left: Expr, right: Expr) -> Expr {
  let op = crate::domain::ts_module::binary_op::BinaryOp::Add;
  Expr::binary(op, left, right)
}

/// `left || right`.
pub fn or(left: Expr, right: Expr) -> Expr {
  let op = crate::domain::ts_module::binary_op::BinaryOp::Or;
  Expr::binary(op, left, right)
}

/// `const name = init;`, or `const name: annotation = init;` when `annotation` is `Some` (the
/// annotation prints in the TypeScript projection and is erased from the JavaScript).
pub fn bind(
  name: &str,
  annotation: std::option::Option<Ty>,
  init: Expr,
) -> std::result::Result<Stmt, Failure> {
  let binding = binding_of(name, annotation)?;
  std::result::Result::Ok(Stmt::Const { binding, init })
}

/// An arrow function with a block `body`: `(name: Type, other): returns => { body }`. A parameter
/// is typed when its `Option` is `Some`; `returns` is the return annotation, if any.
pub fn arrow(
  params: std::vec::Vec<(&str, std::option::Option<Ty>)>,
  returns: std::option::Option<Ty>,
  body: std::vec::Vec<Stmt>,
) -> std::result::Result<Expr, Failure> {
  let mut bindings = std::vec::Vec::with_capacity(params.len());
  for (name, annotation) in params {
    bindings.push(binding_of(name, annotation)?);
  }
  std::result::Result::Ok(Expr::arrow(bindings, returns, body))
}

/// A click listener: `(event: MouseEvent): void => { body }`. The parameter is named `event`.
pub fn on_click(body: std::vec::Vec<Stmt>) -> std::result::Result<Expr, Failure> {
  let interface = crate::domain::ts_module::dom_interface::DomInterface::MouseEvent;
  let params = std::vec![("event", std::option::Option::Some(Ty::Dom(interface)))];
  arrow(params, std::option::Option::Some(Ty::Void), body)
}

/// `target.addEventListener(<the event E names>, listener, capture);` as a statement. The event is
/// chosen by TYPE (`Click`), never by a string: its name is `EventKey::NAME` and the member is
/// `host_member::ADD_EVENT_LISTENER`, each defined once.
pub fn listen<E: crate::rust::event_key::EventKey>(
  target: Expr,
  listener: Expr,
  capture: bool,
) -> std::result::Result<Stmt, Failure> {
  let member = crate::domain::ts_module::host_member::ADD_EVENT_LISTENER;
  let event = Expr::string(<E as crate::rust::event_key::EventKey>::NAME);
  let register = call(
    target,
    member,
    std::vec![event, listener, Expr::boolean(capture)],
  )?;
  std::result::Result::Ok(run(register))
}

/// A classic script of `body`, printed in the `SingleQuote` style inside the house IIFE. Infallible.
pub fn page(body: std::vec::Vec<Stmt>) -> crate::domain::ts_module::module::TsModule {
  let kind = crate::domain::artifact::script_kind::ScriptKind::Classic;
  let style = crate::domain::ts_module::print_style::PrintStyle::SingleQuote;
  crate::domain::ts_module::module::TsModule::iife(kind, style, body)
}

/// MIGRATION POINT. An expression statement, `expression;`. Infallible.
pub fn run(expression: Expr) -> Stmt {
  Stmt::Expression(expression)
}

/// MIGRATION POINT. A property assignment statement, `object.property = value;`; refuses a name the
/// model will not let a script access (an HTML sink name).
pub fn set(object: Expr, property: &str, value: Expr) -> std::result::Result<Stmt, Failure> {
  let member = crate::domain::ts_module::member_name::MemberName::new(property)?;
  let place = crate::domain::ts_module::reference::Reference::member(object, member);
  std::result::Result::Ok(Stmt::Expression(Expr::assign(place, value)))
}

/// MIGRATION POINT. A mutable local, `let name: annotation = init;` (the annotation is erased from
/// the JavaScript projection).
pub fn cell(name: &str, annotation: Ty, init: Expr) -> std::result::Result<Stmt, Failure> {
  let binding = binding_of(name, std::option::Option::Some(annotation))?;
  let init = std::option::Option::Some(init);
  std::result::Result::Ok(Stmt::Let { binding, init })
}

/// MIGRATION POINT. A reassignment statement, `name = value;`.
pub fn replace(name: &str, value: Expr) -> std::result::Result<Stmt, Failure> {
  let ident = crate::domain::js_literal::js_ident::JsIdent::new(name)?;
  let place = crate::domain::ts_module::reference::Reference::name(ident);
  std::result::Result::Ok(Stmt::Expression(Expr::assign(place, value)))
}

/// What one fallible build step returns: the built value, or the model's refusal. An example names
/// this alias for its private helpers instead of declaring its own.
pub type Made<T> = std::result::Result<T, Failure>;

/// `const binding = document.getElementById('element_id');`: an untyped constant bound to the page
/// element whose id is the literal `element_id`. The binding and the id are independent, so
/// `by_id("list", "results")` prints `const list = document.getElementById('results');`.
pub fn by_id(binding: &str, element_id: &str) -> std::result::Result<Stmt, Failure> {
  by_id_expr(binding, Expr::string(element_id))
}

/// `const binding = document.getElementById(element_id);` for an id that is itself an expression,
/// such as `button.getAttribute('aria-controls')`. `by_id` is this with a string literal.
pub fn by_id_expr(binding: &str, element_id: Expr) -> std::result::Result<Stmt, Failure> {
  let document = id("document")?;
  let found = call(
    document,
    crate::domain::ts_module::host_member::GET_ELEMENT_BY_ID,
    std::vec![element_id],
  )?;
  bind(binding, std::option::Option::None, found)
}

#[cfg(test)]
mod tests {
  /// What a test returns, so a builder's refusal fails the test with the model's message.
  type Outcome = std::result::Result<(), super::Failure>;

  /// A string literal.
  fn text(value: &str) -> super::Expr {
    super::Expr::string(value)
  }

  /// Asserts the page of `body` prints `ts` in TypeScript and `js` in JavaScript.
  fn pins(body: std::vec::Vec<super::Stmt>, ts: &str, js: &str) {
    let artifact = crate::domain::compile_native::compile_native(&super::page(body));
    std::assert_eq!(artifact.ts(), ts);
    std::assert_eq!(artifact.js(), js);
  }

  #[test]
  fn an_empty_page_prints_the_empty_house_iife() {
    // Test: `page(vec![])` prints exactly the empty IIFE, in both projections.
    // Justification: the empty page is the base every other pin in this module is a body inside;
    // the text is the `TsModule::iife` doctest's.
    pins(
      std::vec![],
      "(function () {})();\n",
      "(function () {})();\n",
    );
  }

  #[test]
  fn run_prints_an_expression_statement() -> Outcome {
    // Test: `run` of the call `start()` prints the statement `start();` inside the page.
    // Justification: `run` is the one place an expression statement is built; its bytes are the
    // pin the functional step will move.
    let start = super::apply("start", std::vec![])?;
    let expected = "(function () {\n  start();\n})();\n";
    pins(std::vec![super::run(start)], expected, expected);
    std::result::Result::Ok(())
  }

  #[test]
  fn set_prints_a_property_assignment() -> Outcome {
    // Test: `set` prints `node.title = 'hi';`.
    // Justification: `set` is the one place a property assignment is built; the house quote is
    // single.
    let node = super::id("node")?;
    let body = std::vec![super::set(node, "title", text("hi"))?];
    let expected = "(function () {\n  node.title = 'hi';\n})();\n";
    pins(body, expected, expected);
    std::result::Result::Ok(())
  }

  #[test]
  fn cell_prints_a_let_and_erases_its_annotation_in_javascript() -> Outcome {
    // Test: `cell` prints `let count: number = 0;` in TypeScript and `let count = 0;` in
    // JavaScript.
    // Justification: `cell` is the one place a `let` is built; the annotation slot is the only
    // difference between the projections.
    let zero = super::Expr::number(0.0);
    let body = std::vec![super::cell("count", super::Ty::Number, zero)?];
    let ts = "(function () {\n  let count: number = 0;\n})();\n";
    let js = "(function () {\n  let count = 0;\n})();\n";
    pins(body, ts, js);
    std::result::Result::Ok(())
  }

  #[test]
  fn replace_prints_a_reassignment_of_a_name() -> Outcome {
    // Test: `replace` prints `count = 1;`.
    // Justification: `replace` is the one place a reassignment of a name is built.
    let one = super::Expr::number(1.0);
    let body = std::vec![super::replace("count", one)?];
    let expected = "(function () {\n  count = 1;\n})();\n";
    pins(body, expected, expected);
    std::result::Result::Ok(())
  }

  #[test]
  fn on_click_prints_the_typed_listener_and_erases_the_types_in_javascript() -> Outcome {
    // Test: a click listener registered with capture prints `(event: MouseEvent): void => {` in
    // TypeScript and `(event) => {` in JavaScript, its body one level deeper.
    // Justification: every click example registers through `listen` and `on_click`; the lines are the shape
    // the existing click-handler pin has.
    let start = super::apply("start", std::vec![])?;
    let listener = super::on_click(std::vec![super::run(start)])?;
    let register = super::listen::<super::Click>(super::id("document")?, listener, true)?;
    let ts = [
      "(function () {\n",
      "  document.addEventListener('click', (event: MouseEvent): void => {\n",
      "    start();\n",
      "  }, true);\n",
      "})();\n",
    ]
    .concat();
    let js = [
      "(function () {\n",
      "  document.addEventListener('click', (event) => {\n",
      "    start();\n",
      "  }, true);\n",
      "})();\n",
    ]
    .concat();
    pins(std::vec![register], &ts, &js);
    std::result::Result::Ok(())
  }

  #[test]
  fn the_model_refuses_a_reserved_word_and_a_sink_name_at_build_time() -> Outcome {
    // Test: `id("class")` is an error and `id("klass")` is not; reading or writing `innerHTML`
    // through `dot` or `set` is an error.
    // Justification: the kit adds no second check; it passes the model's refusal through `Failure`,
    // so an example cannot name a reserved word or reach an HTML sink by accident.
    std::assert!(super::id("class").is_err());
    std::assert!(super::id("klass").is_ok());
    std::assert!(super::dot(super::id("node")?, "innerHTML").is_err());
    std::assert!(super::set(super::id("node")?, "innerHTML", text("x")).is_err());
    std::result::Result::Ok(())
  }

  #[test]
  fn the_expression_builders_compose_into_const_declarations() -> Outcome {
    // Test: `bind` (typed and untyped), `plus`, `eq`, `apply`, `dot`, `call` and `arrow` (a typed
    // and an untyped parameter, a return annotation, an empty body) print the four statements
    // below.
    // Justification: these builders are the shared vocabulary of every L0 example; the operators
    // print with one space each side and no added grouping, the annotations only in TypeScript.
    let string = std::option::Option::Some(super::Ty::String);
    let number = std::option::Option::Some(super::Ty::Number);
    let sum = super::plus(text("a"), text("b"));
    let label = super::bind("label", string.clone(), sum)?;
    let same = super::eq(super::id("label")?, text("ab"));
    let report = super::run(super::apply("report", std::vec![same])?);
    let params = std::vec![("count", number), ("tag", std::option::Option::None)];
    let maker = super::arrow(params, string, std::vec![])?;
    let make = super::bind("make", std::option::Option::None, maker)?;
    let body_of = super::dot(super::id("document")?, "body")?;
    let contains = super::call(body_of, "contains", std::vec![super::id("label")?])?;
    let found = super::bind("found", std::option::Option::None, contains)?;
    let ts = [
      "(function () {\n",
      "  const label: string = 'a' + 'b';\n",
      "  report(label === 'ab');\n",
      "  const make = (count: number, tag): string => {};\n",
      "  const found = document.body.contains(label);\n",
      "})();\n",
    ]
    .concat();
    let js = [
      "(function () {\n",
      "  const label = 'a' + 'b';\n",
      "  report(label === 'ab');\n",
      "  const make = (count, tag) => {};\n",
      "  const found = document.body.contains(label);\n",
      "})();\n",
    ]
    .concat();
    pins(std::vec![label, report, make, found], &ts, &js);
    std::result::Result::Ok(())
  }

  #[test]
  fn by_id_prints_a_const_bound_to_a_document_lookup() -> Outcome {
    // Test: `by_id("greeting", "greeting-id")` prints the line
    // `  const greeting = document.getElementById('greeting-id');` in both projections, and
    // `by_id_expr` of a computed id prints the same lookup around that id.
    // Justification: `by_id` is the one place the lookup is built, so every example's lookup line
    // is this shape: untyped, so the two projections agree, with the binding and the element id
    // independent.
    let named = super::by_id("greeting", "greeting-id")?;
    let button = super::id("button")?;
    let attribute = super::call(button, "getAttribute", std::vec![text("aria-controls")])?;
    let computed = super::by_id_expr("panel", attribute)?;
    let module = super::page(std::vec![named, computed]);
    let artifact = crate::domain::compile_native::compile_native(&module);
    let greeting = "  const greeting = document.getElementById('greeting-id');";
    let panel = "  const panel = document.getElementById(button.getAttribute('aria-controls'));";
    for printed in [artifact.ts(), artifact.js()] {
      std::assert!(printed.lines().any(|line| line == greeting));
      std::assert!(printed.lines().any(|line| line == panel));
    }
    std::result::Result::Ok(())
  }
}
