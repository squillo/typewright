//! Kickoffs, the strict reader's refusals, the runtime limits, the fixed clock, and what the harness
//! refuses to run at all.
//!
//! The strict reader is the harness's honesty: a value JSON cannot hold, or one `JSON.stringify` would
//! silently reshape, is REFUSED by variant, with its reason, never coerced into something a vector could
//! match by accident.
//!
//! Revision History
//! - 2026-10-23T15:07:42Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-23T19:55:00Z @AI(typewright-v1 P1): REMOVED `an_es_module_artifact_is_refused_until_modules_are_bound`,
//!   with the owner's per-edit permission (asked on a card this session; CLAUDE.md forbids changing an
//!   expected value without it). The test pinned `Unsupported` for any module artifact and its own name
//!   said it expired when modules were bound; they are bound now. Its replacement is `modules.rs`
//!   (a module runs as a module, a declared stub is served, an undeclared specifier is refused and
//!   recorded, a malformed stub is reported). No other test in this file changed.
//! - 2026-10-24T04:10:00Z @AI(typewright-v1 P1): `a_seeded_host_is_refused_not_silently_ignored` now seeds a
//!   FETCH ROW instead of localStorage, with the owner's per-edit permission (asked on a card). Storage and
//!   cookies are bound (`host_state.rs` holds their tests), so seeding them is no longer refused; the
//!   test's expected value (`Unsupported`) is unchanged and its seed moved to what is still unbound.
//! - 2026-10-24T23:10:00Z @AI(typewright-v1 P1): moved into the one `suite` test binary (one Boa link instead of twelve); `mod common;` and the `extern crate` markers live in `suite/main.rs` and `common::` paths are `crate::common::`. No test and no expected value changed.
//! - 2026-10-24T23:30:00Z @AI(typewright-v1 P1): `a_seeded_host_is_refused_not_silently_ignored` is REPLACED by `a_seeded_fetch_row_is_served_not_refused`, with the owner's per-edit permission (a card, 2026-10-24): the old test expected a seeded fetch row to be `Unsupported` "until the fetch host is bound", and it is bound. The ONE expected value that changed is that `Unsupported` became a successful run that serves the scripted body with no refusal. No other test in this file changed.
//! - 2026-11-02T03:08:48Z @AI(typewright-v1 P11 step A1 closure, found by the Rust runner's bootstrap run): ADDED `nested_arrays` and `a_value_nested_at_the_limit_reads_and_one_level_deeper_is_refused` (the reader's depth limit, exact on both sides). No existing test or expected value changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

// The harness's dependencies are used by the library; the house marker keeps
// `unused_crate_dependencies` quiet for this test target.

use crate::common::Failure;

/// The harness's refusal for `session`, expecting one.
fn refusal(
  session: &typewright::domain::vectors::script_session::ScriptSession,
) -> std::result::Result<typewright_boa::harness_error::HarnessError, Failure> {
  match typewright_boa::run_session::run_session(session) {
    std::result::Result::Err(error) => std::result::Result::Ok(error),
    std::result::Result::Ok(outcome) => std::result::Result::Err(Failure::from(std::format!(
      "expected a refusal, got {outcome:?}"
    ))),
  }
}

/// `globalThis.<property> = <value>;`, reading back `property`, and the reason it is refused.
fn unreadable_reason(
  property: &str,
  setup: std::vec::Vec<typewright::domain::ts_module::stmt::Stmt>,
) -> std::result::Result<std::string::String, Failure> {
  match refusal(&crate::common::session(setup, std::vec![], &[property])?)? {
    typewright_boa::harness_error::HarnessError::UnreadableValue { path, reason } => {
      std::assert_eq!(path, property);
      std::result::Result::Ok(reason)
    }
    other => std::result::Result::Err(Failure::from(std::format!(
      "expected UnreadableValue for {property}, got {other:?}"
    ))),
  }
}

#[test]
fn a_kickoff_passes_object_members_in_ascending_key_order_whatever_the_map_order()
-> std::result::Result<(), Failure> {
  // Test: an argument built with members inserted b-then-a reaches the script with keys a,b.
  // Justification: the conversion rule every executor shares (the core's Kickoff docs). This crate builds
  // serde_json with preserve_order, so the map iterates b,a: the assertion on the precondition proves the
  // test is not vacuous, and a converter that followed map order would read b,a.
  let mut argument = serde_json::Map::new();
  argument.insert(std::string::String::from("b"), serde_json::json!(1));
  argument.insert(std::string::String::from("a"), serde_json::json!(2));
  std::assert_eq!(
    argument.keys().next().map(std::string::String::as_str),
    std::option::Option::Some("b"),
    "preserve_order must be on, or this test proves nothing"
  );
  let keys_of_x = typewright::domain::ts_module::expr::Expr::method_call(
    typewright::domain::ts_module::expr::Expr::method_call(
      crate::common::name("Object")?,
      typewright::domain::ts_module::member_name::MemberName::new("keys")?,
      std::vec![crate::common::name("x")?],
    ),
    typewright::domain::ts_module::member_name::MemberName::new("join")?,
    std::vec![typewright::domain::ts_module::expr::Expr::string(",")],
  );
  let store = typewright::domain::ts_module::expr::Expr::arrow(
    std::vec![typewright::domain::ts_module::binding::Binding::untyped(
      crate::common::ident("x")?
    )],
    std::option::Option::None,
    std::vec![crate::common::set_global("order", keys_of_x)?],
  );
  let kickoff = typewright::domain::vectors::kickoff::Kickoff::Call {
    path: crate::common::path("store")?,
    args: std::vec![serde_json::Value::Object(argument)],
  };
  let session = crate::common::session(
    std::vec![crate::common::set_global("store", store)?],
    std::vec![kickoff],
    &["order"],
  )?;
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(
    outcome.values[0].value,
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!("a,b"))
  );
  std::result::Result::Ok(())
}

#[test]
fn a_kickoff_naming_nothing_callable_is_refused_by_position_and_path()
-> std::result::Result<(), Failure> {
  // Test: a kickoff at position 0 whose path resolves to nothing is `NotCallable { index: 0, path }`.
  // Justification: a vector that starts nothing must fail loudly, not run zero steps and pass.
  let kickoff = typewright::domain::vectors::kickoff::Kickoff::Call {
    path: crate::common::path("nowhere")?,
    args: std::vec![],
  };
  let error = refusal(&crate::common::session(
    std::vec![],
    std::vec![kickoff],
    &[],
  )?)?;
  std::assert_eq!(
    error,
    typewright_boa::harness_error::HarnessError::NotCallable {
      index: 0,
      path: std::string::String::from("nowhere"),
    }
  );
  std::result::Result::Ok(())
}

#[test]
fn a_function_is_refused_as_a_value_not_read_as_an_empty_object() -> std::result::Result<(), Failure>
{
  // Test: a global that holds a function is `UnreadableValue` with the reason "a function".
  // Justification: Boa's own to_json turns a function into an object of its own properties; the strict
  // reader refuses it, which is the whole reason it is not used.
  let arrow = typewright::domain::ts_module::expr::Expr::arrow(
    std::vec![],
    std::option::Option::None,
    std::vec![],
  );
  let reason = unreadable_reason("held", std::vec![crate::common::set_global("held", arrow)?])?;
  std::assert_eq!(reason, "a function");
  std::result::Result::Ok(())
}

#[test]
fn a_non_finite_number_is_refused_not_printed_as_null() -> std::result::Result<(), Failure> {
  // Test: NaN is `UnreadableValue`, naming the number.
  // Justification: JSON.stringify prints NaN as null, which would let a script that computed NaN match a
  // vector expecting null.
  // The model refuses to name NaN (RestrictedGlobal), so the value is computed: Number("x") is NaN.
  let not_a_number = typewright::domain::ts_module::expr::Expr::call(
    crate::common::name("Number")?,
    std::vec![typewright::domain::ts_module::expr::Expr::string("x")],
  );
  let reason = unreadable_reason(
    "bad",
    std::vec![crate::common::set_global("bad", not_a_number)?],
  )?;
  std::assert!(reason.contains("non-finite"), "{reason}");
  std::result::Result::Ok(())
}

#[test]
fn a_symbol_and_a_bigint_are_refused() -> std::result::Result<(), Failure> {
  // Test: Symbol("s") and BigInt(1) are each `UnreadableValue`, with their own reasons.
  // Justification: neither has a JSON form; coercing either would invent one.
  let symbol = typewright::domain::ts_module::expr::Expr::call(
    crate::common::name("Symbol")?,
    std::vec![typewright::domain::ts_module::expr::Expr::string("s")],
  );
  std::assert_eq!(
    unreadable_reason("sym", std::vec![crate::common::set_global("sym", symbol)?])?,
    "a symbol"
  );
  let bigint = typewright::domain::ts_module::expr::Expr::call(
    crate::common::name("BigInt")?,
    std::vec![typewright::domain::ts_module::expr::Expr::number(1.0)],
  );
  std::assert_eq!(
    unreadable_reason("big", std::vec![crate::common::set_global("big", bigint)?])?,
    "a bigint"
  );
  std::result::Result::Ok(())
}

#[test]
fn a_nested_undefined_is_refused_but_its_own_path_reads_undefined()
-> std::result::Result<(), Failure> {
  // Test: `{a: undefined}` is refused with a reason that points at the member's own path.
  // Justification: JSON.stringify would drop the member, hiding the wrong answer; the exact answer is
  // available by reading the member's path, which reads Undefined.
  // The model refuses to name undefined (RestrictedGlobal), so it is produced by reading a missing
  // member of an empty object.
  let missing = typewright::domain::ts_module::expr::Expr::member(
    typewright::domain::ts_module::expr::Expr::object(std::vec![])?,
    typewright::domain::ts_module::member_name::MemberName::new("nothing")?,
  );
  let literal = typewright::domain::ts_module::expr::Expr::object(std::vec![("a", missing)])?;
  let reason = unreadable_reason("obj", std::vec![crate::common::set_global("obj", literal)?])?;
  std::assert!(reason.contains("nested undefined"), "{reason}");
  std::result::Result::Ok(())
}

#[test]
fn a_cycle_is_refused() -> std::result::Result<(), Failure> {
  // Test: an object that holds itself is refused as "a cycle", not walked forever.
  // Justification: a naive walker would overflow the stack; the harness must answer.
  let make = typewright::domain::ts_module::stmt::Stmt::Const {
    binding: typewright::domain::ts_module::binding::Binding::untyped(crate::common::ident("o")?),
    init: typewright::domain::ts_module::expr::Expr::object(std::vec![])?,
  };
  let close = typewright::domain::ts_module::stmt::Stmt::Expression(
    typewright::domain::ts_module::expr::Expr::assign(
      typewright::domain::ts_module::reference::Reference::member(
        crate::common::name("o")?,
        typewright::domain::ts_module::member_name::MemberName::new("self")?,
      ),
      crate::common::name("o")?,
    ),
  );
  let reason = unreadable_reason(
    "cyc",
    std::vec![
      make,
      close,
      crate::common::set_global("cyc", crate::common::name("o")?)?
    ],
  )?;
  std::assert_eq!(reason, "a cycle");
  std::result::Result::Ok(())
}

/// `levels` arrays nested in each other, BUILT AT RUN TIME: `Array.from({length: levels}).reduce((inner) => { return
/// Array(inner); }, "leaf")`. The source stays shallow on purpose: `Array(Array(...))` written out `levels` deep makes
/// the engine's PARSER recurse that far, and in a debug build that alone overflows a test thread's stack before the
/// reader under test is ever reached.
fn nested_arrays(
  levels: u32,
) -> std::result::Result<typewright::domain::ts_module::expr::Expr, Failure> {
  let wrap = typewright::domain::ts_module::expr::Expr::arrow(
    std::vec![typewright::domain::ts_module::binding::Binding::untyped(
      crate::common::ident("inner")?
    )],
    std::option::Option::None,
    std::vec![typewright::domain::ts_module::stmt::Stmt::Return(
      std::option::Option::Some(typewright::domain::ts_module::expr::Expr::call(
        crate::common::name("Array")?,
        std::vec![crate::common::name("inner")?],
      ))
    )],
  );
  let counted = typewright::domain::ts_module::expr::Expr::method_call(
    crate::common::name("Array")?,
    typewright::domain::ts_module::member_name::MemberName::new("from")?,
    std::vec![typewright::domain::ts_module::expr::Expr::object(
      std::vec![(
        "length",
        typewright::domain::ts_module::expr::Expr::number(f64::from(levels))
      )]
    )?],
  );
  std::result::Result::Ok(typewright::domain::ts_module::expr::Expr::method_call(
    counted,
    typewright::domain::ts_module::member_name::MemberName::new("reduce")?,
    std::vec![
      wrap,
      typewright::domain::ts_module::expr::Expr::string("leaf")
    ],
  ))
}

#[test]
fn a_value_nested_at_the_limit_reads_and_one_level_deeper_is_refused()
-> std::result::Result<(), Failure> {
  // Test: 64 arrays nested in each other read back as an array; 65 are refused as "nested deeper than 64 levels".
  // Justification: the walk is bounded by an exact limit, not by the process stack. A limit one too tight refuses a
  // real value; one too loose, or none, leaves the stack to decide and aborts the whole test process.
  let outcome = typewright_boa::run_session::run_session(&crate::common::session(
    std::vec![crate::common::set_global("deep", nested_arrays(64)?)?],
    std::vec![],
    &["deep"],
  )?)?;
  std::assert!(
    matches!(
      outcome.values[0].value,
      typewright::domain::vectors::read_value::ReadValue::Json(serde_json::Value::Array(_))
    ),
    "{:?}",
    outcome.values[0].value
  );
  let reason = unreadable_reason(
    "deep",
    std::vec![crate::common::set_global("deep", nested_arrays(65)?)?],
  )?;
  std::assert_eq!(reason, "nested deeper than 64 levels");
  std::result::Result::Ok(())
}

#[test]
fn a_promise_is_refused_as_a_non_plain_object() -> std::result::Result<(), Failure> {
  // Test: `Promise.resolve(1)` is refused as a non-plain object.
  // Justification: only plain objects and arrays are JSON-shaped; a Date, Map or class instance would
  // otherwise read as `{}` and match an empty-object expectation.
  let promise = typewright::domain::ts_module::expr::Expr::method_call(
    crate::common::name("Promise")?,
    typewright::domain::ts_module::member_name::MemberName::new("resolve")?,
    std::vec![typewright::domain::ts_module::expr::Expr::number(1.0)],
  );
  let reason = unreadable_reason("p", std::vec![crate::common::set_global("p", promise)?])?;
  std::assert!(reason.contains("non-plain object"), "{reason}");
  std::result::Result::Ok(())
}

#[test]
fn an_array_reads_back_in_order() -> std::result::Result<(), Failure> {
  // Test: `Array(1, 2, 3)` reads back as [1, 2, 3].
  // Justification: arrays are the other half of the JSON shape and keep element order.
  let array = typewright::domain::ts_module::expr::Expr::call(
    crate::common::name("Array")?,
    std::vec![
      typewright::domain::ts_module::expr::Expr::number(1.0),
      typewright::domain::ts_module::expr::Expr::number(2.0),
      typewright::domain::ts_module::expr::Expr::number(3.0),
    ],
  );
  let outcome = typewright_boa::run_session::run_session(&crate::common::session(
    std::vec![crate::common::set_global("list", array)?],
    std::vec![],
    &["list"],
  )?)?;
  std::assert_eq!(
    outcome.values[0].value,
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!([1, 2, 3]))
  );
  std::result::Result::Ok(())
}

#[test]
fn runaway_recursion_fails_the_session_instead_of_hanging() -> std::result::Result<(), Failure> {
  // Test: a function that calls itself fails the kickoff with a ScriptFailed, within the limits.
  // Justification: a script that never ends must fail the gate, not hang it.
  let again = typewright::domain::ts_module::expr::Expr::arrow(
    std::vec![],
    std::option::Option::None,
    std::vec![typewright::domain::ts_module::stmt::Stmt::Expression(
      typewright::domain::ts_module::expr::Expr::call(crate::common::name("again")?, std::vec![]),
    )],
  );
  let kickoff = typewright::domain::vectors::kickoff::Kickoff::Call {
    path: crate::common::path("again")?,
    args: std::vec![],
  };
  let error = refusal(&crate::common::session(
    std::vec![crate::common::set_global("again", again)?],
    std::vec![kickoff],
    &[],
  )?)?;
  match error {
    typewright_boa::harness_error::HarnessError::ScriptFailed { stage, message } => {
      std::assert_eq!(stage, "kickoff 0");
      std::assert!(!message.is_empty());
    }
    other => std::panic!("expected ScriptFailed at kickoff 0, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn the_clock_is_fixed_so_a_script_sees_the_same_time_every_run() -> std::result::Result<(), Failure>
{
  // Test: `Date.now()` equals the harness's fixed start, on two runs.
  // Justification: a real clock would make any time-reading seam flaky across machines and runs.
  let now = typewright::domain::ts_module::expr::Expr::method_call(
    crate::common::name("Date")?,
    typewright::domain::ts_module::member_name::MemberName::new("now")?,
    std::vec![],
  );
  let session = crate::common::session(
    std::vec![crate::common::set_global("now", now)?],
    std::vec![],
    &["now"],
  )?;
  let expected = typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!(
    typewright_boa::limits::CLOCK_START_MILLIS
  ));
  for _ in 0..2 {
    let outcome = typewright_boa::run_session::run_session(&session)?;
    std::assert_eq!(outcome.values[0].value, expected);
  }
  std::result::Result::Ok(())
}

#[test]
fn a_seeded_fetch_row_is_served_not_refused() -> std::result::Result<(), Failure> {
  // Test: a session that seeds a fetch row RUNS (it is not `Unsupported`), and the script's `fetch` of that URL
  // gets the scripted body: `fetch(url).then(r => r.text()).then(t => out = t)` leaves `out === 'ok'`, and no
  // refusal is recorded.
  // Justification: this REPLACES `a_seeded_host_is_refused_not_silently_ignored`, which expected `Unsupported`
  // "until the fetch host is bound". The host is bound now; the owner allowed the replacement on a card
  // (2026-10-24), and the fixture row is the same one the old test seeded.
  let text_of = crate::common::listener_of(std::vec![
    typewright::domain::ts_module::stmt::Stmt::Return(std::option::Option::Some(
      crate::common::call(crate::common::name("e")?, "text", std::vec![],)?
    ),)
  ])?;
  let keep_it = crate::common::listener_of(std::vec![crate::common::set_global(
    "out",
    crate::common::name("e")?,
  )?])?;
  let chain = crate::common::call(
    crate::common::call(
      typewright::domain::ts_module::expr::Expr::call(
        crate::common::name("fetch")?,
        std::vec![crate::common::text("https://example.test/data")],
      ),
      "then",
      std::vec![text_of],
    )?,
    "then",
    std::vec![keep_it],
  )?;
  let mut session =
    crate::common::session(std::vec![crate::common::run(chain)], std::vec![], &["out"])?;
  session
    .host
    .fetch
    .rows
    .push(typewright::domain::vectors::host::fetch_row::FetchRow::new(
      typewright::domain::vectors::host::fetch_method::FetchMethod::Get,
      "https://example.test/data",
      200,
      "ok",
    )?);
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(
    outcome.values[0].value,
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!("ok"))
  );
  std::assert!(outcome.refusals.is_empty(), "{:?}", outcome.refusals);
  std::result::Result::Ok(())
}

#[test]
fn the_same_session_run_twice_gives_equal_outcomes() -> std::result::Result<(), Failure> {
  // Test: two runs of one session are equal.
  // Justification: determinism (N_BOOK Code Generation :535-537): nothing about the run may vary.
  let body = std::vec![
    crate::common::set_global("n", typewright::domain::ts_module::expr::Expr::number(7.0))?,
    crate::common::call_method(
      "console",
      "info",
      std::vec![typewright::domain::ts_module::expr::Expr::string("hi")]
    )?,
  ];
  let session = crate::common::session(body, std::vec![], &["n"])?;
  std::assert_eq!(
    typewright_boa::run_session::run_session(&session)?,
    typewright_boa::run_session::run_session(&session)?
  );
  std::result::Result::Ok(())
}

#[test]
fn a_path_through_members_is_walked_and_a_break_in_it_reads_undefined()
-> std::result::Result<(), Failure> {
  // Test: `cfg.inner.value` reads 5; a missing middle member and a path that continues THROUGH a
  // primitive both read Undefined, never an error and never the parent.
  // Justification: every other read is a one-segment path; the walk itself, and its two ways of falling
  // off the end, need their own proof.
  let cfg = typewright::domain::ts_module::expr::Expr::object(std::vec![(
    "inner",
    typewright::domain::ts_module::expr::Expr::object(std::vec![(
      "value",
      typewright::domain::ts_module::expr::Expr::number(5.0)
    )])?
  )])?;
  let mut session = crate::common::session(
    std::vec![crate::common::set_global("cfg", cfg)?],
    std::vec![],
    &[],
  )?;
  session.reads = std::vec![
    crate::common::path_of("cfg", &["inner", "value"])?,
    crate::common::path_of("cfg", &["nope", "value"])?,
    crate::common::path_of("cfg", &["inner", "value", "deeper"])?,
  ];
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(
    outcome.values[0].value,
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!(5))
  );
  std::assert_eq!(
    outcome.values[1].value,
    typewright::domain::vectors::read_value::ReadValue::Undefined
  );
  std::assert_eq!(
    outcome.values[2].value,
    typewright::domain::vectors::read_value::ReadValue::Undefined
  );
  std::result::Result::Ok(())
}
