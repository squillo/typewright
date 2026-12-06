//! `published_name`: the checked name argument of `publish(name, value)`.
//!
//! The name becomes a property of the global object, so it is checked as strictly as a generated binding
//! is, and nothing is coerced: a number, a `String` wrapper object or a symbol that would convert to a
//! valid name is refused instead (a script that passed one has a bug the host must show, not hide). The
//! checks run in a fixed order, and each is a `TypeError`:
//!
//! 1. ARITY: at least two arguments must be present. `publish('x')` is refused, not read as
//!    `publish('x', undefined)`, because a forgotten value must not write a real global (the same reason
//!    `required_string` gives); an explicit `undefined` value stays legal, and extra arguments are ignored.
//! 2. KIND: argument 0 must be a primitive string; the message names its `typeof`.
//! 3. IDENTIFIER: the text must pass the one identifier check, `JsIdent` (ASCII, not a reserved word, not
//!    `undefined`, `NaN` or `Infinity`), and the message carries the check's own refusal.
//! 4. PROTOTYPE: the text must not be `__proto__`. It PASSES `JsIdent` (it starts with `_` and is neither
//!    reserved nor restricted), but assigning it on the global object runs the `__proto__` setter and
//!    re-points the global's prototype chain (`Window.prototype`, `EventTarget.prototype`), which silently
//!    breaks every event path. The rule lives here, in the harness, and not in `JsIdent`: widening what a
//!    shipped validator refuses would change it for every consumer.
//!
//! Revision History
//! - 2026-11-08T22:39:59Z @AI(typewright-v1 A2, lane H): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the test world is cited at its new home, `crate::test_world` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The one identifier-valid spelling whose assignment re-points the global object's prototype.
const PROTO: &str = "__proto__";

/// The name `publish` was called with, checked (arity, kind, identifier, then `__proto__`), or a `TypeError`.
pub fn published_name(
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<std::string::String> {
  if arguments.len() < 2 {
    return std::result::Result::Err(crate::host::type_error::type_error(&std::format!(
      "publish: a name and a value are required, but only {} present.",
      arguments.len()
    )));
  }
  if !arguments[0].is_string() {
    return std::result::Result::Err(crate::host::type_error::type_error(&std::format!(
      "publish: the name must be a string, not {}.",
      arguments[0].type_of()
    )));
  }
  let text = arguments[0].to_string(context)?.to_std_string_escaped();
  let checked = typewright::domain::js_literal::js_ident::JsIdent::new(&text);
  if let std::result::Result::Err(refusal) = checked {
    return std::result::Result::Err(crate::host::type_error::type_error(&std::format!(
      "publish: the name is not a valid identifier: {refusal}"
    )));
  }
  if text == PROTO {
    return std::result::Result::Err(crate::host::type_error::type_error(
      "publish: the name __proto__ is refused: assigning it sets the global object's prototype, it does not publish a value.",
    ));
  }
  std::result::Result::Ok(text)
}

#[cfg(test)]
mod tests {
  fn string(text: &str) -> boa_engine::JsValue {
    boa_engine::JsValue::from(boa_engine::JsString::from(text))
  }

  /// The `(error name, message)` `published_name` refuses `arguments` with; it panics when it accepts them.
  fn refused(
    arguments: &[boa_engine::JsValue],
    context: &mut boa_engine::Context,
  ) -> (std::string::String, std::string::String) {
    let result = super::published_name(arguments, context).map(|text| string(&text));
    crate::test_world::refusal(result, context)
  }

  #[test]
  fn fewer_than_two_arguments_is_a_type_error() {
    // Test: no argument, one string argument and one non-string argument are each a `TypeError` that counts
    // the arguments present.
    // Justification: `publish('x')` must not publish `undefined` (a forgotten value would write a real
    // global); arity is checked FIRST, so a bad kind in the only argument still reports the count.
    let mut context = boa_engine::Context::default();
    for (arguments, present) in [
      (std::vec![], 0),
      (std::vec![string("x")], 1),
      (std::vec![boa_engine::JsValue::from(1)], 1),
    ] {
      let (kind, message) = refused(&arguments, &mut context);
      std::assert_eq!(kind, "TypeError");
      std::assert_eq!(
        message,
        std::format!("publish: a name and a value are required, but only {present} present.")
      );
    }
  }

  #[test]
  fn a_name_that_is_not_a_string_is_refused_with_its_kind() -> boa_engine::JsResult<()> {
    // Test: a number, `undefined`, `null`, a boolean, a bigint, a symbol, a function and a `String` wrapper
    // object are each a `TypeError` that names the value's `typeof`.
    // Justification: the name is never coerced; the `String` wrapper (what `Object('x')` makes) would
    // coerce to the valid name `x` and publish it if the kind guard were skipped, so it is the case that
    // proves the guard runs, and its message names `object`.
    let mut context = boa_engine::Context::default();
    let wrapper = boa_engine::JsValue::from(string("x").to_object(&mut context)?);
    let function = context
      .global_object()
      .get(boa_engine::JsString::from("Object"), &mut context)?;
    let symbol = match boa_engine::JsSymbol::new(std::option::Option::None) {
      std::option::Option::Some(symbol) => boa_engine::JsValue::from(symbol),
      std::option::Option::None => std::panic!("a symbol could not be made"),
    };
    let cases = [
      ("a number", boa_engine::JsValue::from(1), "number"),
      ("undefined", boa_engine::JsValue::undefined(), "undefined"),
      ("null", boa_engine::JsValue::null(), "object"),
      ("a boolean", boa_engine::JsValue::from(false), "boolean"),
      (
        "a bigint",
        boa_engine::JsValue::from(boa_engine::JsBigInt::from(1_i32)),
        "bigint",
      ),
      ("a symbol", symbol, "symbol"),
      ("a function", function, "function"),
      ("a String wrapper object", wrapper, "object"),
    ];
    for (label, name, kind) in cases {
      let (error, message) = refused(&[name, boa_engine::JsValue::from(1)], &mut context);
      std::assert_eq!(error, "TypeError", "{label}");
      std::assert_eq!(
        message,
        std::format!("publish: the name must be a string, not {kind}."),
        "{label}"
      );
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn a_name_that_is_not_an_identifier_is_refused() {
    // Test: the empty string, `a b`, `a.b`, `1x`, a reserved word, a restricted global and a non-ASCII
    // name are each a `TypeError` that carries the identifier check's own refusal; the empty name's
    // message is pinned in full.
    // Justification: the name rule is the one `JsIdent` check, so the host and the printed call agree on
    // what a name is; a name the check refuses (a path, a keyword, `NaN`) would publish a property a
    // script could only reach through `globalThis[...]`.
    let mut context = boa_engine::Context::default();
    for text in ["", "a b", "a.b", "1x", "class", "NaN", "caf\u{e9}"] {
      let reason = match typewright::domain::js_literal::js_ident::JsIdent::new(text) {
        std::result::Result::Err(refusal) => refusal,
        std::result::Result::Ok(ident) => std::panic!("{text:?} is an identifier: {ident}"),
      };
      let (kind, message) = refused(&[string(text), boa_engine::JsValue::from(1)], &mut context);
      std::assert_eq!(kind, "TypeError", "{text:?}");
      std::assert_eq!(
        message,
        std::format!("publish: the name is not a valid identifier: {reason}"),
        "{text:?}"
      );
    }
    let (_, message) = refused(&[string(""), boa_engine::JsValue::from(1)], &mut context);
    std::assert_eq!(
      message,
      "publish: the name is not a valid identifier: an identifier must not be empty: name the binding"
    );
  }

  #[test]
  fn proto_is_refused_and_its_neighbours_are_not() -> boa_engine::JsResult<()> {
    // Test: `__proto__` is a `TypeError` with its own message, while `__proto`, `proto`, `__proto__x`,
    // `x__proto__` and `__Proto__` are returned as given.
    // Justification: `__proto__` passes the identifier check, and a write of it would re-point the global
    // object's prototype instead of publishing a value; the neighbours are ordinary names, so the refusal
    // must be exactly one spelling, not a prefix, a suffix or a case-insensitive match.
    let mut context = boa_engine::Context::default();
    let (kind, message) = refused(
      &[string("__proto__"), boa_engine::JsValue::from(1)],
      &mut context,
    );
    std::assert_eq!(kind, "TypeError");
    std::assert_eq!(
      message,
      "publish: the name __proto__ is refused: assigning it sets the global object's prototype, it does not publish a value."
    );
    for text in ["__proto", "proto", "__proto__x", "x__proto__", "__Proto__"] {
      let accepted =
        super::published_name(&[string(text), boa_engine::JsValue::from(1)], &mut context)?;
      std::assert_eq!(accepted, text);
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn an_identifier_is_returned_verbatim_and_extra_arguments_are_ignored() -> boa_engine::JsResult<()>
  {
    // Test: `x`, `answer`, `_a`, `$`, `a1` and `camelCase` come back unchanged with two arguments, and
    // `x` comes back unchanged with four.
    // Justification: the name is the argument's text exactly (no trimming, no case folding), and a
    // third argument is not an error, so a call shaped `publish(name, value, ...)` still publishes.
    let mut context = boa_engine::Context::default();
    for text in ["x", "answer", "_a", "$", "a1", "camelCase"] {
      let accepted =
        super::published_name(&[string(text), boa_engine::JsValue::from(1)], &mut context)?;
      std::assert_eq!(accepted, text);
    }
    let many = [
      string("x"),
      boa_engine::JsValue::from(1),
      boa_engine::JsValue::from(2),
      boa_engine::JsValue::from(3),
    ];
    std::assert_eq!(super::published_name(&many, &mut context)?, "x");
    std::result::Result::Ok(())
  }
}
