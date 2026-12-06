//! Element attributes through the DOM host: `classList`, `className`, `id`, `removeAttribute`,
//! `hasAttribute` and `document.getElementById`.
//!
//! The class attribute is the one source of truth: `classList`, `className`, `getAttribute('class')` and the
//! selector engine all read it, so a change through any of them is seen through all the others. The rules
//! are the DOM Standard's: a token list is an ORDERED SET (parsed on ASCII whitespace, first occurrence
//! wins), `add` and `remove` always run the update steps (which rewrite a messy attribute into its normal
//! form), but an update that would leave an attribute that was never there EMPTY does not create it.
//! A refusal is observed through a promise, so the state a failed call leaves behind can be read afterwards:
//! `Promise.resolve().then(() => { ... }).catch((e) => { ... })`. Every script is a `TsModule` the generator
//! printed (built from the model by the helpers in `common`); nothing here is hand-written JavaScript.
//!
//! Revision History
//! - 2026-10-24T16:30:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:10:00Z @AI(typewright-v1 P1): moved into the one `suite` test binary (one Boa link instead of twelve); `mod common;` and the `extern crate` markers live in `suite/main.rs` and `common::` paths are `crate::common::`. No test and no expected value changed.
//! - 2026-10-24T22:20:00Z @AI(typewright-v1 P1): the local `put` and `refusal_of` delegate to `common::put` and `common::refusal` (same behaviour).
//! - 2026-10-24T20:45:00Z @AI(typewright-v1 P1): the local `caught` helper moved to `common` (same body); its four call sites became `crate::common::caught`. No test and no expected value changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

// The harness's dependencies are used by the library; the house marker keeps
// `unused_crate_dependencies` quiet for this test target.

type Failure = crate::common::Failure;
type Expr = crate::common::Expr;
type Stmt = crate::common::Stmt;

fn el() -> Result<Expr, Failure> {
  crate::common::name("el")
}

fn class_list() -> Result<Expr, Failure> {
  crate::common::dot(el()?, "classList")
}

/// `el.classList.<method>(args...)`.
fn on_list(method: &str, args: Vec<Expr>) -> Result<Expr, Failure> {
  crate::common::call(class_list()?, method, args)
}

/// `el.getAttribute(name)`.
fn attr(name: &str) -> Result<Expr, Failure> {
  crate::common::call(el()?, "getAttribute", vec![crate::common::text(name)])
}

/// `object.property = value;`
fn put(object: Expr, property: &str, value: Expr) -> Result<Stmt, Failure> {
  crate::common::put(object, property, value)
}

/// `el = document.createElement('div')`, then (if given) `el.setAttribute('class', class)`.
fn page(class: Option<&str>) -> Result<Vec<Stmt>, Failure> {
  let mut body = vec![crate::common::node("el", "div")?];
  if let Some(class) = class {
    body.push(crate::common::run(crate::common::call(
      el()?,
      "setAttribute",
      vec![crate::common::text("class"), crate::common::text(class)],
    )?));
  }
  Ok(body)
}

/// `globalThis.<name> = value;`
fn keep(name: &str, value: Expr) -> Result<Stmt, Failure> {
  crate::common::set_global(name, value)
}

/// The refusal of `body` on the one-`div` page (`common::refusal`).
fn refusal_of(body: Vec<Stmt>) -> Result<(String, String), Failure> {
  crate::common::refusal(page(None)?, body)
}

#[test]
fn add_appends_in_order_and_skips_tokens_already_present() -> Result<(), Failure> {
  // Test: `add('a','b')` then `add('a','c')` on an element with no class leaves the attribute `a b c`.
  // Justification: a token list is an ORDERED SET: order is the order of first occurrence, and a token is
  // never listed twice; 59 seam call sites rely on `add` being idempotent.
  let mut body = page(None)?;
  body.push(crate::common::run(on_list(
    "add",
    vec![crate::common::text("a"), crate::common::text("b")],
  )?));
  body.push(crate::common::run(on_list(
    "add",
    vec![crate::common::text("a"), crate::common::text("c")],
  )?));
  body.push(keep("a", attr("class")?)?);
  std::assert_eq!(
    crate::common::values(body, &["a"])?,
    vec![serde_json::json!("a b c")]
  );
  Ok(())
}

#[test]
fn remove_drops_tokens_and_collapses_duplicates_in_the_attribute() -> Result<(), Failure> {
  // Test: `remove('b')` on the attribute `a b c a` leaves `a c`.
  // Justification: the set is parsed before it is changed, so the repeated `a` is already one token; an
  // implementation that edited the attribute TEXT would leave `a c a`.
  let mut body = page(Some("a b c a"))?;
  body.push(crate::common::run(on_list(
    "remove",
    vec![crate::common::text("b")],
  )?));
  body.push(keep("a", attr("class")?)?);
  std::assert_eq!(
    crate::common::values(body, &["a"])?,
    vec![serde_json::json!("a c")]
  );
  Ok(())
}

#[test]
fn contains_answers_for_the_parsed_tokens_and_never_refuses() -> Result<(), Failure> {
  // Test: on the attribute ` a  b<TAB>`, `contains` answers true for `a` and `b`, false for `c`, and false (not
  // an error) for the empty string.
  // Justification: whitespace of every kind separates tokens, and `contains` is the one method that does not
  // validate its argument, so a seam may ask about a token it built from user input.
  let mut body = page(Some(" a  b\t"))?;
  for (name, token) in [("a", "a"), ("b", "b"), ("c", "c"), ("d", "")] {
    body.push(keep(
      name,
      on_list("contains", vec![crate::common::text(token)])?,
    )?);
  }
  std::assert_eq!(
    crate::common::values(body, &["a", "b", "c", "d"])?,
    vec![
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!(false),
      serde_json::json!(false)
    ]
  );
  Ok(())
}

#[test]
fn add_and_remove_rewrite_a_messy_attribute_even_when_nothing_changes() -> Result<(), Failure> {
  // Test: `add('a')` on `  a   b ` leaves `a b`, and `remove('zzz')` on `  c   d ` leaves `c d`.
  // Justification: the DOM runs the update steps on every call, and the update steps serialize the set; a
  // seam that compares `getAttribute('class')` to a string after a no-op `add` sees the normalized form.
  let mut body = page(Some("  a   b "))?;
  body.push(crate::common::run(on_list(
    "add",
    vec![crate::common::text("a")],
  )?));
  body.push(keep("a", attr("class")?)?);
  body.push(crate::common::run(crate::common::call(
    el()?,
    "setAttribute",
    vec![
      crate::common::text("class"),
      crate::common::text("  c   d "),
    ],
  )?));
  body.push(crate::common::run(on_list(
    "remove",
    vec![crate::common::text("zzz")],
  )?));
  body.push(keep("b", attr("class")?)?);
  std::assert_eq!(
    crate::common::values(body, &["a", "b"])?,
    vec![serde_json::json!("a b"), serde_json::json!("c d")]
  );
  Ok(())
}

#[test]
fn a_change_that_would_leave_a_missing_attribute_empty_does_not_create_it() -> Result<(), Failure> {
  // Test: on an element with no class attribute, `add()` (no tokens), `remove('x')` and `toggle('x', false)`
  // leave `getAttribute('class')` null and `hasAttribute('class')` false.
  // Justification: the update steps return early when the attribute is absent and the set is empty, so a
  // seam that tests `hasAttribute('class')` to mean "was ever styled" is not misled by a harmless call.
  let mut body = page(None)?;
  body.push(crate::common::run(on_list("add", vec![])?));
  body.push(crate::common::run(on_list(
    "remove",
    vec![crate::common::text("x")],
  )?));
  body.push(keep(
    "t",
    on_list(
      "toggle",
      vec![crate::common::text("x"), Expr::boolean(false)],
    )?,
  )?);
  body.push(keep("a", attr("class")?)?);
  body.push(keep(
    "b",
    crate::common::call(el()?, "hasAttribute", vec![crate::common::text("class")])?,
  )?);
  std::assert_eq!(
    crate::common::values(body, &["t", "a", "b"])?,
    vec![
      serde_json::json!(false),
      serde_json::Value::Null,
      serde_json::json!(false)
    ]
  );
  Ok(())
}

#[test]
fn removing_the_last_token_leaves_an_empty_attribute() -> Result<(), Failure> {
  // Test: `remove('a')` on the attribute `a` leaves `getAttribute('class')` equal to the empty string, and
  // `hasAttribute('class')` true.
  // Justification: the attribute existed, so the update steps write the (empty) serialization; null and ''
  // are different answers to `getAttribute`, and a seam can tell them apart.
  let mut body = page(Some("a"))?;
  body.push(crate::common::run(on_list(
    "remove",
    vec![crate::common::text("a")],
  )?));
  body.push(keep("a", attr("class")?)?);
  body.push(keep(
    "b",
    crate::common::call(el()?, "hasAttribute", vec![crate::common::text("class")])?,
  )?);
  std::assert_eq!(
    crate::common::values(body, &["a", "b"])?,
    vec![serde_json::json!(""), serde_json::json!(true)]
  );
  Ok(())
}

#[test]
fn toggle_without_force_flips_and_reports_the_new_state() -> Result<(), Failure> {
  // Test: `toggle('a')` returns true and lists `a`; a second `toggle('a')` returns false and lists nothing.
  // Justification: the return value is "is the token now present", which a seam uses to set an
  // `aria-pressed` attribute in step.
  let mut body = page(None)?;
  body.push(keep(
    "r1",
    on_list("toggle", vec![crate::common::text("a")])?,
  )?);
  body.push(keep("a1", attr("class")?)?);
  body.push(keep(
    "r2",
    on_list("toggle", vec![crate::common::text("a")])?,
  )?);
  body.push(keep("a2", attr("class")?)?);
  std::assert_eq!(
    crate::common::values(body, &["r1", "a1", "r2", "a2"])?,
    vec![
      serde_json::json!(true),
      serde_json::json!("a"),
      serde_json::json!(false),
      serde_json::json!("")
    ]
  );
  Ok(())
}

#[test]
fn toggle_with_force_sets_the_state_and_does_not_flip() -> Result<(), Failure> {
  // Test: `toggle('b', true)` twice returns true both times and lists `b` once; `toggle('b', false)` returns
  // false and removes it; `toggle('c', false)` on a token that is absent returns false and adds nothing.
  // Justification: `force` makes the call idempotent, which is the whole reason a seam passes it.
  let mut body = page(None)?;
  let toggle = |token: &str, force: bool| {
    on_list(
      "toggle",
      vec![crate::common::text(token), Expr::boolean(force)],
    )
  };
  body.push(keep("r1", toggle("b", true)?)?);
  body.push(keep("r2", toggle("b", true)?)?);
  body.push(keep("a1", attr("class")?)?);
  body.push(keep("r3", toggle("b", false)?)?);
  body.push(keep("r4", toggle("c", false)?)?);
  body.push(keep("a2", attr("class")?)?);
  std::assert_eq!(
    crate::common::values(body, &["r1", "r2", "a1", "r3", "r4", "a2"])?,
    vec![
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!("b"),
      serde_json::json!(false),
      serde_json::json!(false),
      serde_json::json!("")
    ]
  );
  Ok(())
}

#[test]
fn toggle_treats_an_undefined_force_as_no_force() -> Result<(), Failure> {
  // Test: `toggle('a', undefined)` flips like `toggle('a')`: it adds `a`, and a second call removes it.
  // Justification: `force` is an optional boolean, and an optional argument passed as `undefined` is the same
  // as one left out (WebIDL); reading `undefined` as `false` would make the first call add nothing.
  let mut body = page(None)?;
  body.push(keep(
    "r1",
    on_list(
      "toggle",
      vec![
        crate::common::text("a"),
        crate::common::dot(crate::common::name("globalThis")?, "never_set")?,
      ],
    )?,
  )?);
  body.push(keep(
    "r2",
    on_list(
      "toggle",
      vec![
        crate::common::text("a"),
        crate::common::dot(crate::common::name("globalThis")?, "never_set")?,
      ],
    )?,
  )?);
  std::assert_eq!(
    crate::common::values(body, &["r1", "r2"])?,
    vec![serde_json::json!(true), serde_json::json!(false)]
  );
  Ok(())
}

#[test]
fn an_empty_token_is_a_syntax_error_and_a_token_with_whitespace_is_refused() -> Result<(), Failure>
{
  // Test: `add('')`, `remove('')` and `toggle('')` throw a `SyntaxError` whose message names the method; `add('a b')`
  // and `toggle('a<TAB>b')` throw an error whose message names the method and says whitespace.
  // Justification: the DOM refuses both (SyntaxError and InvalidCharacterError); a silent accept would add a
  // token that `contains` could never find again. The whitespace case is a `TypeError` here because Boa has no
  // `DOMException`; the message, not the class, is what a seam author reads.
  for (method, token) in [("add", ""), ("remove", ""), ("toggle", "")] {
    let (name, message) = refusal_of(vec![crate::common::run(on_list(
      method,
      vec![crate::common::text(token)],
    )?)])?;
    std::assert_eq!(name, "SyntaxError", "{method}('')");
    std::assert!(
      message.contains(&std::format!("classList.{method}")) && message.contains("empty"),
      "{method}('') said {message:?}"
    );
  }
  for (method, token) in [("add", "a b"), ("toggle", "a\tb")] {
    let (_, message) = refusal_of(vec![crate::common::run(on_list(
      method,
      vec![crate::common::text(token)],
    )?)])?;
    std::assert!(
      message.contains(&std::format!("classList.{method}")) && message.contains("whitespace"),
      "{method}({token:?}) said {message:?}"
    );
  }
  Ok(())
}

#[test]
fn a_refused_call_changes_nothing() -> Result<(), Failure> {
  // Test: `add('x', '')` throws and `x` is NOT added; `remove('a', 'b c')` throws and `a` is NOT removed.
  // Justification: the DOM validates every token before it changes any; checking as it goes would leave the
  // element half updated by a call that reported failure. The two refusals are also asserted by error name
  // (SyntaxError, then TypeError), so the test cannot pass because a call failed for some other reason.
  let mut body = page(Some("a"))?;
  let record = |global: &str| -> Result<Vec<Stmt>, Failure> {
    Ok(vec![keep(
      global,
      crate::common::dot(crate::common::name("e")?, "name")?,
    )?])
  };
  body.push(crate::common::caught(
    vec![crate::common::run(on_list(
      "add",
      vec![crate::common::text("x"), crate::common::text("")],
    )?)],
    record("first")?,
  )?);
  body.push(crate::common::caught(
    vec![crate::common::run(on_list(
      "remove",
      vec![crate::common::text("a"), crate::common::text("b c")],
    )?)],
    record("second")?,
  )?);
  body.push(crate::common::caught(
    vec![keep("after", attr("class")?)?],
    vec![],
  )?);
  std::assert_eq!(
    crate::common::values(body, &["first", "second", "after"])?,
    vec![
      serde_json::json!("SyntaxError"),
      serde_json::json!("TypeError"),
      serde_json::json!("a")
    ]
  );
  Ok(())
}

#[test]
fn class_list_is_one_dom_token_list_per_element_and_not_a_node() -> Result<(), Failure> {
  // Test: `el.classList === el.classList`; it is an instance of `DOMTokenList` and not of `Node` or `Array`;
  // a second element has a different list.
  // Justification: `classList` is [SameObject], so a seam may cache it; it is not an array (no `map`), and a
  // list shared across elements would make one element's change appear on the other.
  let mut body = page(None)?;
  body.push(crate::common::node("other", "div")?);
  body.push(keep(
    "a",
    crate::common::same(class_list()?, class_list()?),
  )?);
  body.push(keep(
    "b",
    crate::common::instance_of(class_list()?, "DOMTokenList")?,
  )?);
  body.push(keep(
    "c",
    crate::common::instance_of(class_list()?, "Node")?,
  )?);
  body.push(keep(
    "d",
    crate::common::instance_of(class_list()?, "Array")?,
  )?);
  body.push(keep(
    "e",
    crate::common::same(
      class_list()?,
      crate::common::dot(crate::common::name("other")?, "classList")?,
    ),
  )?);
  std::assert_eq!(
    crate::common::values(body, &["a", "b", "c", "d", "e"])?,
    vec![
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!(false),
      serde_json::json!(false),
      serde_json::json!(false)
    ]
  );
  Ok(())
}

#[test]
fn a_token_list_method_refuses_a_foreign_receiver() -> Result<(), Failure> {
  // Test: `DOMTokenList.prototype.add.call({}, 'x')` throws a `TypeError` that says "Illegal invocation".
  // Justification: the methods belong to a list, and a plain object must not be treated as one (it would have
  // no element to change); the same brand check the storage and location objects have.
  let method = crate::common::dot(
    crate::common::dot(crate::common::name("DOMTokenList")?, "prototype")?,
    "add",
  )?;
  let (name, message) = refusal_of(vec![crate::common::run(crate::common::call(
    method,
    "call",
    vec![Expr::object(vec![])?, crate::common::text("x")],
  )?)])?;
  std::assert_eq!(name, "TypeError");
  std::assert!(message.contains("Illegal invocation"), "{message:?}");
  Ok(())
}

#[test]
fn class_name_reads_and_writes_the_class_attribute() -> Result<(), Failure> {
  // Test: `className` is '' with no attribute; after `className = 'x y'` the attribute is `x y` and
  // `classList.contains('y')` is true; after `classList.add('z')` the `className` is `x y z`.
  // Justification: the three are views of one attribute; a `className` that kept its own copy would drift
  // from `classList` after the first write.
  let mut body = page(None)?;
  body.push(keep("a", crate::common::dot(el()?, "className")?)?);
  body.push(put(el()?, "className", crate::common::text("x y"))?);
  body.push(keep("b", attr("class")?)?);
  body.push(keep(
    "c",
    on_list("contains", vec![crate::common::text("y")])?,
  )?);
  body.push(crate::common::run(on_list(
    "add",
    vec![crate::common::text("z")],
  )?));
  body.push(keep("d", crate::common::dot(el()?, "className")?)?);
  std::assert_eq!(
    crate::common::values(body, &["a", "b", "c", "d"])?,
    vec![
      serde_json::json!(""),
      serde_json::json!("x y"),
      serde_json::json!(true),
      serde_json::json!("x y z")
    ]
  );
  Ok(())
}

#[test]
fn id_reads_and_writes_the_id_attribute() -> Result<(), Failure> {
  // Test: `id` is '' with no attribute; `id = 'k'` sets the attribute; `setAttribute('id', 'm')` shows as `id`.
  // Justification: `id` is a reflected attribute; `getElementById` and the selector engine read the attribute,
  // so a property that kept its own copy would not be found.
  let mut body = page(None)?;
  body.push(keep("a", crate::common::dot(el()?, "id")?)?);
  body.push(put(el()?, "id", crate::common::text("k"))?);
  body.push(keep("b", attr("id")?)?);
  body.push(crate::common::run(crate::common::call(
    el()?,
    "setAttribute",
    vec![crate::common::text("id"), crate::common::text("m")],
  )?));
  body.push(keep("c", crate::common::dot(el()?, "id")?)?);
  std::assert_eq!(
    crate::common::values(body, &["a", "b", "c"])?,
    vec![
      serde_json::json!(""),
      serde_json::json!("k"),
      serde_json::json!("m")
    ]
  );
  Ok(())
}

#[test]
fn has_attribute_and_remove_attribute_work_on_lowercased_names() -> Result<(), Failure> {
  // Test: after `setAttribute('DATA-Y', '1')`, `hasAttribute('data-y')` is true; `removeAttribute('Data-Y')`
  // returns undefined, `hasAttribute('data-y')` is then false and `getAttribute('data-y')` null; removing an
  // attribute that is not there is not an error.
  // Justification: on an HTML element attribute names are matched in lower case, as `setAttribute` and
  // `getAttribute` already do; `removeAttribute` and `hasAttribute` must agree with them.
  let mut body = page(None)?;
  body.push(crate::common::run(crate::common::call(
    el()?,
    "setAttribute",
    vec![crate::common::text("DATA-Y"), crate::common::text("1")],
  )?));
  let has = || crate::common::call(el()?, "hasAttribute", vec![crate::common::text("data-y")]);
  body.push(keep("a", has()?)?);
  body.push(keep(
    "r",
    Expr::type_of(crate::common::call(
      el()?,
      "removeAttribute",
      vec![crate::common::text("Data-Y")],
    )?),
  )?);
  body.push(keep("b", has()?)?);
  body.push(keep("c", attr("data-y")?)?);
  body.push(crate::common::run(crate::common::call(
    el()?,
    "removeAttribute",
    vec![crate::common::text("never-there")],
  )?));
  std::assert_eq!(
    crate::common::values(body, &["a", "r", "b", "c"])?,
    vec![
      serde_json::json!(true),
      serde_json::json!("undefined"),
      serde_json::json!(false),
      serde_json::Value::Null
    ]
  );
  Ok(())
}

#[test]
fn removing_the_class_attribute_empties_every_view_of_it() -> Result<(), Failure> {
  // Test: after `removeAttribute('class')` on `a b`, `classList.contains('a')` is false, `className` is '' and
  // `getAttribute('class')` is null; a following `add('c')` starts a fresh attribute `c`.
  // Justification: the token list holds no copy of its own (it re-reads the attribute on every call), so a
  // removal through the attribute API is seen at once, and the list can be used again afterwards.
  let mut body = page(Some("a b"))?;
  body.push(crate::common::run(crate::common::call(
    el()?,
    "removeAttribute",
    vec![crate::common::text("class")],
  )?));
  body.push(keep(
    "a",
    on_list("contains", vec![crate::common::text("a")])?,
  )?);
  body.push(keep("b", crate::common::dot(el()?, "className")?)?);
  body.push(keep("c", attr("class")?)?);
  body.push(crate::common::run(on_list(
    "add",
    vec![crate::common::text("c")],
  )?));
  body.push(keep("d", attr("class")?)?);
  std::assert_eq!(
    crate::common::values(body, &["a", "b", "c", "d"])?,
    vec![
      serde_json::json!(false),
      serde_json::json!(""),
      serde_json::Value::Null,
      serde_json::json!("c")
    ]
  );
  Ok(())
}

#[test]
fn a_class_change_is_seen_by_the_selector_engine() -> Result<(), Failure> {
  // Test: after `classList.add('a')` and `classList.add('b')`, `body.querySelector('[class="a b"]')` is the
  // element.
  // Justification: the selector engine reads the same attribute the token list writes; this is the
  // seam between the two (a token list that kept its own tokens would leave the attribute stale).
  let mut body = page(None)?;
  let page_body = || crate::common::dot(crate::common::name("document")?, "body");
  body.push(crate::common::attach(page_body()?, "el")?);
  body.push(crate::common::run(on_list(
    "add",
    vec![crate::common::text("a"), crate::common::text("b")],
  )?));
  body.push(keep(
    "a",
    crate::common::same(
      crate::common::call(
        page_body()?,
        "querySelector",
        vec![crate::common::text("[class=\"a b\"]")],
      )?,
      el()?,
    ),
  )?);
  std::assert_eq!(
    crate::common::values(body, &["a"])?,
    vec![serde_json::json!(true)]
  );
  Ok(())
}

/// `document.getElementById(id)`.
fn by_id(id: &str) -> Result<Expr, Failure> {
  crate::common::call(
    crate::common::name("document")?,
    "getElementById",
    vec![crate::common::text(id)],
  )
}

/// `globalThis.<global> = document.createElement(tag)` with the id attribute `id`.
fn with_id(global: &str, tag: &str, id: &str) -> Result<Vec<Stmt>, Failure> {
  Ok(vec![
    crate::common::node(global, tag)?,
    crate::common::run(crate::common::call(
      crate::common::name(global)?,
      "setAttribute",
      vec![crate::common::text("id"), crate::common::text(id)],
    )?),
  ])
}

#[test]
fn get_element_by_id_finds_the_first_attached_element_in_document_order() -> Result<(), Failure> {
  // Test: two attached elements share the id `x`; `getElementById('x')` is the one that comes first in the
  // document, whichever was created first. A third, nested element with id `n` is found too.
  // Justification: ids should be unique, but a page is not obliged to keep them so, and the standard says the
  // FIRST in tree order wins; `a` was created before `b` and appended after it, so creation order and
  // document order give different answers.
  let mut body = with_id("a", "div", "x")?;
  body.extend(with_id("b", "span", "x")?);
  body.extend(with_id("n", "i", "n")?);
  let page_body = || crate::common::dot(crate::common::name("document")?, "body");
  body.push(crate::common::attach(page_body()?, "b")?);
  body.push(crate::common::attach(page_body()?, "a")?);
  body.push(crate::common::attach(crate::common::name("a")?, "n")?);
  body.push(keep(
    "first",
    crate::common::same(by_id("x")?, crate::common::name("b")?),
  )?);
  body.push(keep(
    "nested",
    crate::common::same(by_id("n")?, crate::common::name("n")?),
  )?);
  std::assert_eq!(
    crate::common::values(body, &["first", "nested"])?,
    vec![serde_json::json!(true), serde_json::json!(true)]
  );
  Ok(())
}

#[test]
fn get_element_by_id_ignores_detached_elements_and_answers_null() -> Result<(), Failure> {
  // Test: an element with id `d` that was never attached is not found; an id nothing has is null; the empty
  // id is null.
  // Justification: the lookup is over the document's tree, so a detached element is invisible to it; the
  // empty string never matches (an element with `id=""` has no id).
  let mut body = with_id("d", "div", "d")?;
  body.extend(with_id("e", "div", "")?);
  let page_body = || crate::common::dot(crate::common::name("document")?, "body");
  body.push(crate::common::attach(page_body()?, "e")?);
  body.push(keep(
    "detached",
    crate::common::same(by_id("d")?, Expr::null()),
  )?);
  body.push(keep(
    "unknown",
    crate::common::same(by_id("zzz")?, Expr::null()),
  )?);
  body.push(keep(
    "empty",
    crate::common::same(by_id("")?, Expr::null()),
  )?);
  std::assert_eq!(
    crate::common::values(body, &["detached", "unknown", "empty"])?,
    vec![serde_json::json!(true); 3]
  );
  Ok(())
}

#[test]
fn get_element_by_id_is_a_method_of_the_document_only() -> Result<(), Failure> {
  // Test: `typeof document.getElementById` is "function" and `typeof el.getElementById` is "undefined".
  // Justification: an element has `querySelector` but no `getElementById`; adding it to `Element` would let
  // a seam that is wrong in a browser pass here.
  let mut body = page(None)?;
  body.push(keep(
    "a",
    Expr::type_of(crate::common::dot(
      crate::common::name("document")?,
      "getElementById",
    )?),
  )?);
  body.push(keep(
    "b",
    Expr::type_of(crate::common::dot(el()?, "getElementById")?),
  )?);
  std::assert_eq!(
    crate::common::values(body, &["a", "b"])?,
    vec![
      serde_json::json!("function"),
      serde_json::json!("undefined")
    ]
  );
  Ok(())
}

#[test]
fn toggle_with_a_force_that_already_holds_leaves_the_attribute_as_it_was() -> Result<(), Failure> {
  // Test: on the attribute `  a   b `, `toggle('a', true)` returns true and `toggle('c', false)` returns false,
  // and the attribute is still `  a   b ` (its spacing is not normalized).
  // Justification: unlike `add` and `remove`, `toggle` runs the update steps only when it changes the set;
  // a seam that toggles with `force` on every render would otherwise rewrite the attribute each time.
  let mut body = page(Some("  a   b "))?;
  body.push(keep(
    "r1",
    on_list(
      "toggle",
      vec![crate::common::text("a"), Expr::boolean(true)],
    )?,
  )?);
  body.push(keep(
    "r2",
    on_list(
      "toggle",
      vec![crate::common::text("c"), Expr::boolean(false)],
    )?,
  )?);
  body.push(keep("a", attr("class")?)?);
  std::assert_eq!(
    crate::common::values(body, &["r1", "r2", "a"])?,
    vec![
      serde_json::json!(true),
      serde_json::json!(false),
      serde_json::json!("  a   b ")
    ]
  );
  Ok(())
}

#[test]
fn toggle_keeps_the_other_tokens_in_order() -> Result<(), Failure> {
  // Test: on the attribute `x a y`, `toggle('a')` returns false and leaves `x y`; then `toggle('z')` returns
  // true and leaves `x y z`.
  // Justification: only the named token goes and a new one joins at the END; clearing the set, or putting
  // the new token first, would pass every test that starts from an empty or one-token list.
  let mut body = page(Some("x a y"))?;
  body.push(keep(
    "r1",
    on_list("toggle", vec![crate::common::text("a")])?,
  )?);
  body.push(keep("a1", attr("class")?)?);
  body.push(keep(
    "r2",
    on_list("toggle", vec![crate::common::text("z")])?,
  )?);
  body.push(keep("a2", attr("class")?)?);
  std::assert_eq!(
    crate::common::values(body, &["r1", "a1", "r2", "a2"])?,
    vec![
      serde_json::json!(false),
      serde_json::json!("x y"),
      serde_json::json!(true),
      serde_json::json!("x y z")
    ]
  );
  Ok(())
}

/// `Object.getOwnPropertyDescriptor(Element.prototype, property)`.
fn element_descriptor(property: &str) -> Result<Expr, Failure> {
  crate::common::call(
    crate::common::name("Object")?,
    "getOwnPropertyDescriptor",
    vec![
      crate::common::dot(crate::common::name("Element")?, "prototype")?,
      crate::common::text(property),
    ],
  )
}

#[test]
fn the_element_accessors_refuse_a_receiver_that_is_not_an_element() -> Result<(), Failure> {
  // Test: calling the getter of `classList`, `className` or `id` on a plain object throws a `TypeError` that
  // says the receiver is not an element.
  // Justification: the accessors are shared by every element through the prototype, so a plain object (or the
  // prototype itself) must be refused and not given a token list or an attribute value.
  for property in ["classList", "className", "id"] {
    let getter = crate::common::dot(element_descriptor(property)?, "get")?;
    let (name, message) = refusal_of(vec![crate::common::run(crate::common::call(
      getter,
      "call",
      vec![Expr::object(vec![])?],
    )?)])?;
    std::assert_eq!(name, "TypeError", "{property}");
    std::assert!(
      message.contains("not an element"),
      "{property}: {message:?}"
    );
  }
  Ok(())
}

#[test]
fn the_element_accessors_are_enumerable_configurable_accessors() -> Result<(), Failure> {
  // Test: on `Element.prototype`, `classList` is an enumerable, configurable accessor with a getter and no
  // setter; `className` and `id` have both a getter and a setter.
  // Justification: a prototype accessor of the DOM is enumerable and configurable, and `classList` is
  // read-only here (the forwarding of an assignment to `classList.value` is not bound), so a seam that
  // assigns it fails visibly instead of being silently ignored.
  let mut body = vec![];
  for (prefix, property) in [("c", "classList"), ("n", "className"), ("i", "id")] {
    body.push(keep(
      &std::format!("{prefix}_enumerable"),
      crate::common::dot(element_descriptor(property)?, "enumerable")?,
    )?);
    body.push(keep(
      &std::format!("{prefix}_configurable"),
      crate::common::dot(element_descriptor(property)?, "configurable")?,
    )?);
    body.push(keep(
      &std::format!("{prefix}_get"),
      Expr::type_of(crate::common::dot(element_descriptor(property)?, "get")?),
    )?);
    body.push(keep(
      &std::format!("{prefix}_set"),
      Expr::type_of(crate::common::dot(element_descriptor(property)?, "set")?),
    )?);
  }
  let reads = [
    "c_enumerable",
    "c_configurable",
    "c_get",
    "c_set",
    "n_enumerable",
    "n_configurable",
    "n_get",
    "n_set",
    "i_enumerable",
    "i_configurable",
    "i_get",
    "i_set",
  ];
  let values = crate::common::values(body, &reads)?;
  let accessor = |setter: &str| {
    vec![
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!("function"),
      serde_json::json!(setter),
    ]
  };
  let mut expected = accessor("undefined");
  expected.extend(accessor("function"));
  expected.extend(accessor("function"));
  std::assert_eq!(values, expected);
  Ok(())
}

#[test]
fn get_element_by_id_refuses_a_receiver_that_is_not_the_document() -> Result<(), Failure> {
  // Test: `document.getElementById.call(el, 'x')` throws a `TypeError` that says "Illegal invocation".
  // Justification: the method belongs to the document; borrowed onto an element it would search that
  // element's subtree, which a browser refuses.
  let method = crate::common::dot(crate::common::name("document")?, "getElementById")?;
  let (name, message) = refusal_of(vec![crate::common::run(crate::common::call(
    method,
    "call",
    vec![el()?, crate::common::text("x")],
  )?)])?;
  std::assert_eq!(name, "TypeError");
  std::assert!(message.contains("Illegal invocation"), "{message:?}");
  Ok(())
}
