//! `publish(name, value)` through the one Boa harness: the host capability that sets a global.
//!
//! A script that must leave a value for a reader to find (the seam tests, the vectors, the suite's own
//! helpers) does it with `publish('name', value)`, which sets the property `name` on the global object
//! exactly as the assignment `globalThis.name = value` does, and answers `undefined`. These tests pin what
//! the capability adds to the assignment: the two arguments it requires, the name it accepts (a primitive
//! string that is a valid identifier and is not `__proto__`), and the TypeError it throws when the engine
//! refuses the write (a non-writable global such as `window`).
//!
//! Every script is a `TsModule` the generator printed (built from the model by the helpers in `common`);
//! nothing here is hand-written JavaScript. A good publish is `common::set_global`, which publishes through
//! the capability; a bad name, a bad kind of name and a missing argument go through `common::publish_call`,
//! which passes exactly the arguments it is given. A refusal is observed through a promise
//! (`common::caught`), so what a refused call left behind can be read in the same handler, and the error's
//! name and message are asserted exactly: a refusal that says something else is a different refusal.
//!
//! Revision History
//! - 2026-11-08T22:42:43Z @AI(typewright-v1 A2, lane T): NEW.
//! - 2026-11-09T15:47:49Z @AI(typewright-v1 /loop X3 pre-check): rustfmt reflow only (`cargo fmt` on the pinned stable 1.98.1, as verify.sh step 1 checks it); no token, string literal or expected value changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

// The harness's dependencies are used by the library; the house marker keeps
// `unused_crate_dependencies` quiet for this test target.

type Failure = crate::common::Failure;
type Expr = crate::common::Expr;
type Stmt = crate::common::Stmt;

/// `globalThis.<property>` as an expression.
fn at(property: &str) -> std::result::Result<Expr, Failure> {
  crate::common::dot(crate::common::name("globalThis")?, property)
}

/// `undefined`, as `globalThis.undefined`: the model refuses the bare name, which no script can declare.
fn undefined() -> std::result::Result<Expr, Failure> {
  at("undefined")
}

/// `Object.prototype.hasOwnProperty.call(globalThis, '<property>')`: whether the global object owns it.
fn owns(property: &str) -> std::result::Result<Expr, Failure> {
  crate::common::call(
    crate::common::dot(
      crate::common::dot(crate::common::name("Object")?, "prototype")?,
      "hasOwnProperty",
    )?,
    "call",
    std::vec![
      crate::common::name("globalThis")?,
      crate::common::text(property)
    ],
  )
}

/// Runs `attempt` (a call of `publish` that must throw) inside a promise, and returns the value of each
/// probe, evaluated in the handler AFTER the refusal, so what the failed call left behind is visible. The
/// error must be a `TypeError` whose message is exactly `message`; a call that does not throw fails the
/// test (the handler never runs, so its first read is `undefined`).
fn refused_as(
  attempt: Expr,
  message: &str,
  probes: std::vec::Vec<(&str, Expr)>,
) -> std::result::Result<std::vec::Vec<serde_json::Value>, Failure> {
  let mut handler = std::vec![
    crate::common::keep(
      "refused_name",
      crate::common::dot(crate::common::name("e")?, "name")?
    )?,
    crate::common::keep(
      "refused_message",
      crate::common::dot(crate::common::name("e")?, "message")?
    )?,
  ];
  let mut reads = std::vec!["refused_name", "refused_message"];
  for (global, expression) in probes {
    handler.push(crate::common::keep(global, expression)?);
    reads.push(global);
  }
  let attempted = crate::common::caught(std::vec![crate::common::run(attempt)], handler)?;
  let found = crate::common::read(std::vec![attempted], &reads)?;
  std::assert_eq!(found[0], serde_json::json!("TypeError"));
  std::assert_eq!(found[1], serde_json::json!(message));
  std::result::Result::Ok(found[2..].to_vec())
}

/// What `JsIdent` says about `candidate` when it refuses it: the text the host's message carries after its
/// own prefix. Fails if `candidate` is a valid identifier.
fn ident_refusal(candidate: &str) -> std::result::Result<std::string::String, Failure> {
  match typewright::domain::js_literal::js_ident::JsIdent::new(candidate) {
    std::result::Result::Err(error) => std::result::Result::Ok(error.to_string()),
    std::result::Result::Ok(ident) => std::result::Result::Err(Failure::from(std::format!(
      "`{}` is a valid identifier, so the host does not refuse it",
      ident.as_str()
    ))),
  }
}

/// The JSON of every read of `outcome`, in order; a read that is `undefined` fails.
fn json_of(
  outcome: typewright::domain::vectors::session_outcome::SessionOutcome,
) -> std::result::Result<std::vec::Vec<serde_json::Value>, Failure> {
  outcome
    .values
    .into_iter()
    .map(|row| match row.value {
      typewright::domain::vectors::read_value::ReadValue::Json(value) => {
        std::result::Result::Ok(value)
      }
      typewright::domain::vectors::read_value::ReadValue::Undefined => std::result::Result::Err(
        Failure::from(std::format!("`{}` read as undefined", row.path)),
      ),
    })
    .collect()
}

/// `Object.getOwnPropertyDescriptor(globalThis, '<property>')`.
fn descriptor_of(property: &str) -> std::result::Result<Expr, Failure> {
  crate::common::call(
    crate::common::name("Object")?,
    "getOwnPropertyDescriptor",
    std::vec![
      crate::common::name("globalThis")?,
      crate::common::text(property)
    ],
  )
}

/// One of each kind of value, published under its own name, and what is read of each: `obj` (an object)
/// and `fun` (a function) are bound first so the published values can be compared to them by identity.
fn every_kind_published() -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  std::result::Result::Ok(std::vec![
    crate::common::bind("obj", Expr::object(std::vec![("a", Expr::number(1.0))])?)?,
    crate::common::bind("fun", crate::common::thunk(std::vec![]))?,
    crate::common::set_global("object_pub", crate::common::name("obj")?)?,
    crate::common::set_global("function_pub", crate::common::name("fun")?)?,
    crate::common::set_global("undefined_pub", undefined()?)?,
    crate::common::set_global("null_pub", Expr::null())?,
    crate::common::set_global("number_pub", Expr::number(42.0))?,
    crate::common::set_global("string_pub", crate::common::text("text"))?,
    crate::common::set_global("boolean_pub", Expr::boolean(false))?,
    crate::common::set_global(
      "object_same",
      crate::common::same(
        crate::common::name("object_pub")?,
        crate::common::name("obj")?
      )
    )?,
    crate::common::set_global(
      "function_same",
      crate::common::same(
        crate::common::name("function_pub")?,
        crate::common::name("fun")?
      )
    )?,
    crate::common::set_global(
      "undefined_type",
      Expr::type_of(crate::common::name("undefined_pub")?)
    )?,
    crate::common::set_global("undefined_owned", owns("undefined_pub")?)?,
  ])
}

/// A listener on a `button` and a timer, each publishing one global when it runs (not when it is set).
fn deferred_publishers() -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  let on_click = crate::common::thunk(std::vec![crate::common::set_global(
    "from_listener",
    Expr::number(3.0)
  )?]);
  let on_timer = crate::common::thunk(std::vec![crate::common::set_global(
    "from_timer",
    Expr::number(4.0)
  )?]);
  std::result::Result::Ok(std::vec![
    crate::common::node("button", "button")?,
    crate::common::run(crate::common::call(
      crate::common::name("button")?,
      "addEventListener",
      std::vec![crate::common::text("click"), on_click],
    )?),
    crate::common::run(Expr::call(
      crate::common::name("setTimeout")?,
      std::vec![on_timer, Expr::number(5.0)],
    )),
  ])
}

/// Every kind of value that is not a primitive string, each with the `typeof` the host names for it.
/// The `String` wrapper is the one that matters most: it COERCES to a valid name (`x`), so only the kind
/// check keeps it from publishing one.
fn non_string_names() -> std::result::Result<std::vec::Vec<(Expr, &'static str)>, Failure> {
  std::result::Result::Ok(std::vec![
    (Expr::number(5.0), "number"),
    (Expr::null(), "object"),
    (undefined()?, "undefined"),
    (Expr::boolean(true), "boolean"),
    (
      Expr::construct(
        crate::common::name("String")?,
        std::vec![crate::common::text("x")]
      ),
      "object"
    ),
    (
      Expr::call(
        crate::common::name("Object")?,
        std::vec![crate::common::text("x")]
      ),
      "object"
    ),
    (crate::common::thunk(std::vec![]), "function"),
    (
      Expr::call(crate::common::name("Symbol")?, std::vec![]),
      "symbol"
    ),
    (
      Expr::call(crate::common::name("BigInt")?, std::vec![Expr::number(1.0)]),
      "bigint"
    ),
  ])
}

#[test]
fn publish_sets_a_global_the_session_can_read() -> std::result::Result<(), Failure> {
  // Test: two different names published with two different values in one session are read back, each as
  // its own value, and the first is also visible as a bare name.
  // Justification: the name and the value published must be the ones passed. A host that published every
  // value under one fixed name, or every name with one fixed value (null, say), passes any test that
  // publishes a single global; two names with two values is the smallest session that tells them apart.
  let body = std::vec![
    crate::common::set_global("first", Expr::number(1.0))?,
    crate::common::set_global("second", crate::common::text("two"))?,
    crate::common::set_global("bare", crate::common::name("first")?)?,
  ];
  std::assert_eq!(
    crate::common::values(body, &["first", "second", "bare"])?,
    std::vec![
      serde_json::json!(1),
      serde_json::json!("two"),
      serde_json::json!(1)
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_second_publish_of_a_name_replaces_the_first() -> std::result::Result<(), Failure> {
  // Test: `x` published as 1, read, published as 'two', then published as `x + '!'` ends as 'two!', and
  // the read taken between the first and second publish is still 1.
  // Justification: a publish of a name that exists is a plain `[[Set]]`, so it overwrites; and its
  // arguments are evaluated BEFORE it writes (the `log + label` shape every listener test uses), so the
  // third publish sees 'two'. A host that kept the first value, or wrote before it evaluated, differs.
  let body = std::vec![
    crate::common::set_global("x", Expr::number(1.0))?,
    crate::common::set_global("before", at("x")?)?,
    crate::common::set_global("x", crate::common::text("two"))?,
    crate::common::set_global(
      "x",
      Expr::binary(
        typewright::domain::ts_module::binary_op::BinaryOp::Add,
        at("x")?,
        crate::common::text("!"),
      ),
    )?,
  ];
  std::assert_eq!(
    crate::common::values(body, &["before", "x"])?,
    std::vec![serde_json::json!(1), serde_json::json!("two!")]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_published_name_is_an_ordinary_data_property() -> std::result::Result<(), Failure> {
  // Test: the descriptor of a published `x` has the value published and is writable, enumerable and
  // configurable, and its three flags are the same as those of `y` set by `globalThis.y = 7`.
  // Justification: a script reads a published name as any global, and may assign it, delete it or list it;
  // a host that defined it read-only, hidden or sealed would pass a read test and break those. The
  // assignment is the behaviour `publish` stands in for, so it is the reference the flags are compared to.
  let mut body = std::vec![
    crate::common::set_global("x", Expr::number(7.0))?,
    crate::common::put(crate::common::name("globalThis")?, "y", Expr::number(7.0))?,
    crate::common::bind("published", descriptor_of("x")?)?,
    crate::common::bind("assigned", descriptor_of("y")?)?,
    crate::common::set_global(
      "x_value",
      crate::common::dot(crate::common::name("published")?, "value")?,
    )?,
  ];
  for flag in ["writable", "enumerable", "configurable"] {
    let published = crate::common::dot(crate::common::name("published")?, flag)?;
    let assigned = crate::common::dot(crate::common::name("assigned")?, flag)?;
    body.push(crate::common::set_global(
      &std::format!("x_{flag}"),
      published,
    )?);
    body.push(crate::common::set_global(
      &std::format!("same_{flag}"),
      crate::common::same(
        crate::common::dot(crate::common::name("published")?, flag)?,
        assigned,
      ),
    )?);
  }
  let reads = [
    "x_value",
    "x_writable",
    "x_enumerable",
    "x_configurable",
    "same_writable",
    "same_enumerable",
    "same_configurable",
  ];
  let mut expected = std::vec![serde_json::json!(7)];
  expected.extend(crate::common::all_true(6));
  std::assert_eq!(crate::common::values(body, &reads)?, expected);
  std::result::Result::Ok(())
}

#[test]
fn every_kind_of_value_is_published_unchanged() -> std::result::Result<(), Failure> {
  // Test: an object and a function are published by identity (`===` to what was passed), `undefined`
  // makes a property that exists and reads `undefined`, and `null`, a number, a string and `false` read
  // back as themselves.
  // Justification: `publish` passes a value through without converting or copying it. The cases a
  // careless host gets wrong are identity (a copy of the object or function), `undefined` (treated as
  // "no value", so the name is never defined), and `false` and `null` (treated as absent).
  let reads = [
    "object_same",
    "function_same",
    "undefined_type",
    "undefined_owned",
    "null_pub",
    "number_pub",
    "string_pub",
    "boolean_pub",
  ];
  std::assert_eq!(
    crate::common::values(every_kind_published()?, &reads)?,
    std::vec![
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!("undefined"),
      serde_json::json!(true),
      serde_json::Value::Null,
      serde_json::json!(42),
      serde_json::json!("text"),
      serde_json::json!(false),
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn publish_returns_undefined() -> std::result::Result<(), Failure> {
  // Test: `typeof publish('ignored', 1)` is 'undefined', and the inner publish still wrote `ignored`.
  // Justification: the capability is a statement, not an expression; it answers nothing, so a script
  // cannot come to depend on a boolean or on the value echoed back. A host that returned the success flag
  // or the value would turn `typeof` into 'boolean' or 'number'.
  let body = std::vec![crate::common::set_global(
    "returned",
    Expr::type_of(crate::common::publish_call(std::vec![
      crate::common::text("ignored"),
      Expr::number(1.0)
    ])?),
  )?];
  std::assert_eq!(
    crate::common::values(body, &["returned", "ignored"])?,
    std::vec![serde_json::json!("undefined"), serde_json::json!(1)]
  );
  std::result::Result::Ok(())
}

#[test]
fn publish_is_available_to_a_prelude_the_script_a_listener_and_a_timer()
-> std::result::Result<(), Failure> {
  // Test: a prelude publishes `from_prelude`, the script reads it as a bare name and publishes its own,
  // a click listener and a 5 ms timer each publish when they RUN; all five globals read back.
  // Justification: the capability is installed with the host, before the first script of the session
  // (preludes included), and it is a global function, not bound to the script that ran it, so code that
  // runs later (an event, a timer) reaches it too. Each of the four places is a distinct way to run code.
  let mut body = std::vec![
    crate::common::set_global("from_script", Expr::number(2.0))?,
    crate::common::set_global("prelude_seen", crate::common::name("from_prelude")?)?,
  ];
  body.extend(deferred_publishers()?);
  let kickoffs = std::vec![
    crate::common::dispatch(
      "button",
      typewright::domain::vectors::dom_event::DomEvent::plain_click()
    )?,
    typewright::domain::vectors::kickoff::Kickoff::AdvanceTime { millis: 5 },
  ];
  let reads = [
    "from_prelude",
    "prelude_seen",
    "from_script",
    "from_listener",
    "from_timer",
  ];
  let mut session = crate::common::session(body, kickoffs, &reads)?;
  session.preludes = std::vec![crate::common::script(std::vec![crate::common::set_global(
    "from_prelude",
    Expr::number(1.0)
  )?])];
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(
    json_of(outcome)?,
    std::vec![
      serde_json::json!(1),
      serde_json::json!(1),
      serde_json::json!(2),
      serde_json::json!(3),
      serde_json::json!(4)
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_call_with_fewer_than_two_arguments_is_a_type_error() -> std::result::Result<(), Failure> {
  // Test: `publish()` and `publish('x')` each throw a TypeError that says how many arguments were
  // present (0 and 1) and `x` is not defined afterwards; `publish('three', 1, 2)` publishes `three` as 1.
  // Justification: a forgotten value must not publish `undefined` under a real name, so the missing
  // argument is refused, and `publish('x', undefined)` (written out) stays legal (see the kinds test).
  // Two arguments are enough and extras are ignored: a host that demanded exactly two, or accepted one,
  // differs at the boundary this test walks.
  for (arguments, present) in [(std::vec![], 0), (std::vec![crate::common::text("x")], 1)] {
    let probes = refused_as(
      crate::common::publish_call(arguments)?,
      &std::format!("publish: a name and a value are required, but only {present} present."),
      std::vec![("probe_owned", owns("x")?)],
    )?;
    std::assert_eq!(probes, std::vec![serde_json::json!(false)]);
  }
  let three = std::vec![crate::common::run(crate::common::publish_call(std::vec![
    crate::common::text("three"),
    Expr::number(1.0),
    Expr::number(2.0)
  ])?)];
  std::assert_eq!(
    crate::common::values(three, &["three"])?,
    std::vec![serde_json::json!(1)]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_name_that_is_not_a_string_is_refused_with_its_kind() -> std::result::Result<(), Failure> {
  // Test: a number, `null`, `undefined`, a boolean, a `String` wrapper made by `new String('x')`, one made
  // by `Object('x')`, a function, a symbol and a bigint each throw a TypeError whose message names the
  // `typeof` kind of the name, and none of them defines `x`.
  // Justification: the name is never coerced. A `String` wrapper would coerce to the valid name `x` and
  // publish it, which is how a computed name that is not a string reaches the global unnoticed; the
  // message names the kind (a wrapper and `null` are both `object`) so the caller can see what it passed.
  for (name, kind) in non_string_names()? {
    let probes = refused_as(
      crate::common::publish_call(std::vec![name, crate::common::text("v")])?,
      &std::format!("publish: the name must be a string, not {kind}."),
      std::vec![("probe_owned", owns("x")?)],
    )?;
    std::assert_eq!(probes, std::vec![serde_json::json!(false)], "{kind}");
  }
  std::result::Result::Ok(())
}

#[test]
fn a_name_that_is_not_an_identifier_is_refused_and_nothing_is_written()
-> std::result::Result<(), Failure> {
  // Test: the names '' (empty), 'a b', 'a.b', '1x' and 'class' each throw a TypeError whose message is the
  // host's prefix followed by `JsIdent`'s own refusal of that text, and the global object owns no property
  // of that name afterwards; 'NaN', which the global object already owns, throws the same kind of message
  // and is still a number afterwards.
  // Justification: a published name is checked by the one identifier rule the model uses, so a name no
  // generated script could write bare (a space, a dot, a digit first, a reserved word) is not published
  // either. The expected message is built from `JsIdent`'s live refusal, so it moves with that rule and
  // never states it twice. For 'NaN' the engine would ALSO refuse the write (it is not writable), with a
  // different message: a host that skipped the identifier check is caught by the message, not by the throw.
  for bad in ["", "a b", "a.b", "1x", "class"] {
    let probes = refused_as(
      crate::common::publish_call(std::vec![
        crate::common::text(bad),
        crate::common::text("v")
      ])?,
      &std::format!(
        "publish: the name is not a valid identifier: {}",
        ident_refusal(bad)?
      ),
      std::vec![("probe_owned", owns(bad)?)],
    )?;
    std::assert_eq!(probes, std::vec![serde_json::json!(false)], "{bad:?}");
  }
  let probes = refused_as(
    crate::common::publish_call(std::vec![
      crate::common::text("NaN"),
      crate::common::text("v")
    ])?,
    &std::format!(
      "publish: the name is not a valid identifier: {}",
      ident_refusal("NaN")?
    ),
    std::vec![("probe_type", Expr::type_of(at("NaN")?))],
  )?;
  std::assert_eq!(probes, std::vec![serde_json::json!("number")]);
  std::result::Result::Ok(())
}

/// The probes read in the handler after the refused `__proto__` publish: `window` is still a `Window` and
/// an `EventTarget`, the global's prototype is still `Window.prototype`, and it owns no `__proto__`.
fn global_prototype_probes() -> std::result::Result<std::vec::Vec<(&'static str, Expr)>, Failure> {
  let window_is = |class: &str| -> std::result::Result<Expr, Failure> {
    crate::common::instance_of(crate::common::name("window")?, class)
  };
  let prototype_of_global = crate::common::call(
    crate::common::name("Object")?,
    "getPrototypeOf",
    std::vec![crate::common::name("globalThis")?],
  )?;
  std::result::Result::Ok(std::vec![
    ("probe_window", window_is("Window")?),
    ("probe_target", window_is("EventTarget")?),
    (
      "probe_chain",
      crate::common::same(
        prototype_of_global,
        crate::common::dot(crate::common::name("Window")?, "prototype")?,
      ),
    ),
    ("probe_owned", owns("__proto__")?),
  ])
}

#[test]
fn proto_is_refused_and_the_globals_prototype_is_unchanged() -> std::result::Result<(), Failure> {
  // Test: `publish('__proto__', {})` throws a TypeError with the host's `__proto__` message, and
  // afterwards `window` is still a `Window` and an `EventTarget`, the global's prototype is still
  // `Window.prototype`, and no own property `__proto__` exists. The neighbours `__proto`, `proto` and
  // `__proto__x` publish as ordinary names.
  // Justification: `__proto__` is a valid identifier, so the identifier rule lets it through, and the
  // `[[Set]]` of it re-points the GLOBAL OBJECT'S PROTOTYPE (it does not publish a value): `window
  // instanceof Window` turns false and every event path through the window breaks. The value is `{}`, never
  // the global, so a host that does write cannot make a prototype cycle that aborts the run instead.
  let message = "publish: the name __proto__ is refused: assigning it sets the global object's \
                 prototype, it does not publish a value.";
  let probes = refused_as(
    crate::common::publish_call(std::vec![
      crate::common::text("__proto__"),
      Expr::object(std::vec![])?
    ])?,
    message,
    global_prototype_probes()?,
  )?;
  std::assert_eq!(
    probes,
    std::vec![
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!(false)
    ]
  );
  let neighbours = std::vec![
    crate::common::set_global("__proto", Expr::number(1.0))?,
    crate::common::set_global("proto", Expr::number(2.0))?,
    crate::common::set_global("__proto__x", Expr::number(3.0))?,
  ];
  std::assert_eq!(
    crate::common::values(neighbours, &["__proto", "proto", "__proto__x"])?,
    std::vec![
      serde_json::json!(1),
      serde_json::json!(2),
      serde_json::json!(3)
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_write_the_engine_refuses_throws_a_type_error() -> std::result::Result<(), Failure> {
  // Test: publishing onto `window` and onto the host's registry (both non-writable) each throw a
  // TypeError whose message is the engine's own `cannot set non-writable property: <name>`, and both are
  // unchanged afterwards (`window` is still the global object, the registry is still an object); a
  // publish onto `self`, which is writable, does not throw and replaces it.
  // Justification: a capability that answers a write it did not make as if it had made it hides exactly
  // the failure the harness exists to report (a refusal is typed, never a pass). The throw is the engine's
  // refusal passed through, so its message is the engine's, and the writable `self` shows the throw is
  // the refusal of THIS write and not a blanket one.
  let probes = refused_as(
    crate::common::publish_call(std::vec![crate::common::text("window"), Expr::number(1.0)])?,
    "cannot set non-writable property: window",
    std::vec![(
      "probe_same",
      crate::common::same(
        crate::common::name("window")?,
        crate::common::name("globalThis")?
      )
    )],
  )?;
  std::assert_eq!(probes, std::vec![serde_json::json!(true)]);
  let registry = typewright_boa::host::registry::REGISTRY;
  let probes = refused_as(
    crate::common::publish_call(std::vec![crate::common::text(registry), Expr::null()])?,
    &std::format!("cannot set non-writable property: {registry}"),
    std::vec![("probe_type", Expr::type_of(crate::common::name(registry)?))],
  )?;
  std::assert_eq!(probes, std::vec![serde_json::json!("object")]);
  let replaced = std::vec![
    crate::common::set_global("self", Expr::number(1.0))?,
    crate::common::set_global("self_now", crate::common::name("self")?)?,
  ];
  std::assert_eq!(
    crate::common::values(replaced, &["self_now"])?,
    std::vec![serde_json::json!(1)]
  );
  std::result::Result::Ok(())
}
