//! The harness end to end on classic scripts: what it observes, and every way it must REFUSE.
//!
//! Every script is built through the generator's model (`common`), never hand-written. A test names the
//! single behaviour it pins, and the refusals are asserted by VARIANT, not by "some error", so a
//! different failure cannot satisfy them.
//!
//! Revision History
//! - 2026-10-23T15:06:01Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-10-24T23:10:00Z @AI(PRD-875-EXT P1): moved into the one `suite` test binary (one Boa link instead of twelve); `mod common;` and the `extern crate` markers live in `suite/main.rs` and `common::` paths are `crate::common::`. No test and no expected value changed.
//! - 2026-11-15T02:10:00Z @AI(PRD-875-EXT TW-11 S1, L11): `a_comment_changes_nothing_a_program_does`: the Boa vector for `Stmt::Comment`, with text that tries to close the comment and publish.
//! - 2026-11-15T03:05:00Z @AI(PRD-875-EXT TW-11 S1, L6): `the_comparisons_evaluate_as_the_model_holds_them`.
//! - 2026-11-15T03:40:00Z @AI(PRD-875-EXT TW-11 S1, L1): `a_function_declaration_is_callable_before_its_line`: hoisting, shown in the engine.
//! - 2026-11-15T04:15:00Z @AI(PRD-875-EXT TW-11 S1, L2): `an_async_program_settles_and_an_awaited_rejection_fails_the_session`.
//! - 2026-11-15T04:55:00Z @AI(PRD-875-EXT TW-11 S1, L13): `a_converted_json_value_evaluates_back_to_the_same_json`.
//! - 2026-11-17T01:00:00Z @AI(PRD-875-EXT TW-11 L3): `a_template_evaluates_to_its_text_and_its_holes_in_order`.
//! - 2026-11-17T17:00:00Z @AI(PRD-875-EXT TW-11 L5): the `??` test for this file.
//! - 2026-11-17T19:30:00Z @AI(PRD-875-EXT TW-11 L7): the vector for `for`..`of`, `while`, `break`, `continue`, `throw` and `try`.
//! - 2026-11-17T21:50:00Z @AI(PRD-875-EXT TW-11 L4): the vector for a computed member read, written and inside an optional chain.
//! - 2026-11-17T23:00:00Z @AI(PRD-875-EXT TW-11 L6): the vector for negation, `**` and `in`.
//! - 2026-11-18T00:00:00Z @AI(PRD-875-EXT TW-11 L7): the vector for `switch`.
//! - 2026-11-18T02:00:00Z @AI(PRD-875-EXT TW-11 L10): the vector for `as`: its group holds and it ends an optional chain.
//! - 2026-11-18T02:30:00Z @AI(PRD-875-EXT TW-11 L8): the vector for classes: a derived constructor's super call runs first and its fields are set when it returns.
//! - 2026-11-18T04:40:00Z @AI(PRD-875-EXT TW-11 L5 follow-up): the vector for an optional call: a method keeps its `this`, a nullish callee skips its arguments and the rest of its chain.
//! - 2026-11-18T05:06:00Z @AI(PRD-875-EXT TW-11, spread): the vector for spread: into a call's parameters, into a constructor's, and into an array.
//! - 2026-11-18T13:32:00Z @AI(PRD-875-EXT TW-11 L8, destructuring): the vector for destructuring: a short property, a rename, a default, a nested array with a hole and a rest, an object rest, and an array with a leading hole and defaults.
//! - 2026-11-18T14:32:00Z @AI(PRD-875-EXT TW-11, Unicode names, on Scott's ruling "A name enum per position"): `a_unicode_name_is_declared_written_and_read_by_its_text`.
//! - 2026-11-20T19:26:22Z @AI(PRD-875-EXT TW-9, on Scott's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-28T20:41:39Z @AI(PRD-875-EXT iteration landing I4, on Scott's ruling "Replace with a match"): run match arms through the Boa vector harness.
//! - 2026-11-28T22:21:02Z @AI(PRD-875-EXT TW-11 Unicode bindings, on Scott's ruling "A name enum per position"): convert the ASCII fixture names at widened pattern positions.
//! - 2026-11-28T22:33:37Z @AI(PRD-875-EXT TW-11 Unicode bindings, on Scott's ruling "A name enum per position"): use checked names for loop items and catch parameters.

// The harness's dependencies are used by the library; the house marker keeps
// `unused_crate_dependencies` quiet for this test target.

use crate::common::Failure;

/// Runs `session`, expecting an outcome.
fn run_ok(
  session: &typewright::domain::vectors::script_session::ScriptSession,
) -> std::result::Result<typewright::domain::vectors::session_outcome::SessionOutcome, Failure> {
  std::result::Result::Ok(typewright_boa::run_session::run_session(session)?)
}

/// The value at the single read of `outcome`.
fn only_value(
  outcome: &typewright::domain::vectors::session_outcome::SessionOutcome,
) -> std::result::Result<&typewright::domain::vectors::read_value::ReadValue, Failure> {
  outcome
    .values
    .first()
    .map(|row| &row.value)
    .ok_or_else(|| Failure::from("the outcome has no read row"))
}

#[test]
fn a_global_the_script_wrote_is_read_back_and_a_missing_one_is_undefined()
-> std::result::Result<(), Failure> {
  // Test: `globalThis.answer = 42` reads back as the JSON integer 42, in request order, and a name
  // nobody defined reads as `Undefined`, not `null`.
  // Justification: the two answers are the harness's whole vocabulary; conflating them would hide the
  // commonest wrong answer a script gives.
  let body = std::vec![crate::common::set_global(
    "answer",
    typewright::domain::ts_module::expr::Expr::number(42.0)
  )?];
  let outcome = run_ok(&crate::common::session(
    body,
    std::vec![],
    &["answer", "nobody"],
  )?)?;
  std::assert_eq!(outcome.values.len(), 2);
  std::assert_eq!(
    outcome.values[0].value,
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!(42))
  );
  std::assert_eq!(
    outcome.values[1].value,
    typewright::domain::vectors::read_value::ReadValue::Undefined
  );
  std::result::Result::Ok(())
}

#[test]
fn a_plain_object_reads_back_whole() -> std::result::Result<(), Failure> {
  // Test: an object literal with a nested object reads back as the JSON it names.
  // Justification: vectors compare whole state objects; nesting must survive the strict reader.
  let literal = typewright::domain::ts_module::expr::Expr::object(std::vec![
    ("a", typewright::domain::ts_module::expr::Expr::number(1.0)),
    (
      "inner",
      typewright::domain::ts_module::expr::Expr::object(std::vec![(
        "ok",
        typewright::domain::ts_module::expr::Expr::boolean(true)
      )])?
    ),
  ])?;
  let body = std::vec![crate::common::set_global("state", literal)?];
  let outcome = run_ok(&crate::common::session(body, std::vec![], &["state"])?)?;
  std::assert_eq!(
    only_value(&outcome)?,
    &typewright::domain::vectors::read_value::ReadValue::Json(
      serde_json::json!({"a": 1, "inner": {"ok": true}})
    )
  );
  std::result::Result::Ok(())
}

#[test]
fn an_integral_double_reads_as_an_integer_and_a_fraction_stays_a_fraction()
-> std::result::Result<(), Failure> {
  // Test: `3.0` reads as the JSON integer 3 (equal to `json!(3)`), and `1.5` stays 1.5.
  // Justification: JavaScript has one number type and `serde_json` distinguishes 1 from 1.0, so without
  // this rule a vector written as `json!(3)` could never match.
  let body = std::vec![
    crate::common::set_global(
      "whole",
      typewright::domain::ts_module::expr::Expr::number(3.0)
    )?,
    crate::common::set_global(
      "half",
      typewright::domain::ts_module::expr::Expr::number(1.5)
    )?,
  ];
  let outcome = run_ok(&crate::common::session(
    body,
    std::vec![],
    &["whole", "half"],
  )?)?;
  std::assert_eq!(
    outcome.values[0].value,
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!(3))
  );
  std::assert_eq!(
    outcome.values[1].value,
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!(1.5))
  );
  std::result::Result::Ok(())
}

#[test]
fn console_lines_are_captured_in_call_order_with_their_levels() -> std::result::Result<(), Failure>
{
  // Test: `console.log("a", 1)` then `console.warn("w")` yield two lines, in that order, with their
  // levels and the arguments joined by one space.
  // Justification: the console is an observable; order and level are part of the outcome.
  let body = std::vec![
    crate::common::call_method(
      "console",
      "log",
      std::vec![
        typewright::domain::ts_module::expr::Expr::string("a"),
        typewright::domain::ts_module::expr::Expr::number(1.0)
      ]
    )?,
    crate::common::call_method(
      "console",
      "warn",
      std::vec![typewright::domain::ts_module::expr::Expr::string("w")]
    )?,
  ];
  let outcome = run_ok(&crate::common::session(body, std::vec![], &[])?)?;
  std::assert_eq!(
    outcome.console,
    std::vec![
      typewright::domain::vectors::console_line::ConsoleLine {
        level: typewright::domain::vectors::console_level::ConsoleLevel::Log,
        text: std::string::String::from("a 1"),
      },
      typewright::domain::vectors::console_line::ConsoleLine {
        level: typewright::domain::vectors::console_level::ConsoleLevel::Warn,
        text: std::string::String::from("w"),
      },
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_script_that_throws_fails_the_session_naming_its_stage() -> std::result::Result<(), Failure> {
  // Test: calling an undefined function is a `ScriptFailed` at stage `artifact` whose message names
  // the missing identifier.
  // Justification: an unbound host API surfaces as a ReferenceError; it must fail the run, never pass.
  let body = std::vec![crate::common::call_method("missing", "go", std::vec![])?];
  let result =
    typewright_boa::run_session::run_session(&crate::common::session(body, std::vec![], &[])?);
  match result {
    std::result::Result::Err(typewright_boa::harness_error::HarnessError::ScriptFailed {
      stage,
      message,
    }) => {
      std::assert_eq!(stage, "artifact");
      std::assert!(message.contains("missing"), "{message}");
    }
    other => std::panic!("expected ScriptFailed at artifact, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn an_unhandled_promise_rejection_fails_the_session() -> std::result::Result<(), Failure> {
  // Test: `Promise.reject("boom")` with no handler fails the session with the reason in the message.
  // Justification: job-queue errors are surfaced, never discarded (SQUILLO_BOOK ch15 §527); Boa drops
  // them by default.
  let body = std::vec![crate::common::call_method(
    "Promise",
    "reject",
    std::vec![typewright::domain::ts_module::expr::Expr::string("boom")]
  )?];
  let result =
    typewright_boa::run_session::run_session(&crate::common::session(body, std::vec![], &[])?);
  match result {
    std::result::Result::Err(typewright_boa::harness_error::HarnessError::ScriptFailed {
      stage,
      message,
    }) => {
      std::assert_eq!(stage, "jobs");
      std::assert!(message.contains("boom"), "{message}");
    }
    other => std::panic!("expected ScriptFailed at jobs, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn a_rejection_handled_in_the_same_turn_does_not_fail_the_session()
-> std::result::Result<(), Failure> {
  // Test: `Promise.reject("x").catch(() => {})` passes.
  // Justification: the control for the test above: the rejection log must forget a rejection whose
  // handler is attached, or every handled rejection would fail a healthy run.
  let handled = typewright::domain::ts_module::expr::Expr::method_call(
    typewright::domain::ts_module::expr::Expr::method_call(
      crate::common::name("Promise")?,
      typewright::domain::ts_module::member_name::MemberName::new("reject")?,
      std::vec![typewright::domain::ts_module::expr::Expr::string("x")],
    ),
    typewright::domain::ts_module::member_name::MemberName::new("catch")?,
    std::vec![typewright::domain::ts_module::expr::Expr::arrow(
      std::vec![],
      std::option::Option::None,
      std::vec![]
    )],
  );
  let body = std::vec![typewright::domain::ts_module::stmt::Stmt::Expression(
    handled
  )];
  run_ok(&crate::common::session(body, std::vec![], &[])?)?;
  std::result::Result::Ok(())
}

#[test]
fn a_rejection_handled_before_it_happens_does_not_fail_the_session()
-> std::result::Result<(), Failure> {
  // Test: `Promise.resolve().then(() => { null.x; }).catch(() => {})` passes: the `.catch` is attached
  // while the promise is still pending, and the promise rejects later, when the job runs.
  // Justification: this is the ordinary shape of a handled rejection (`p.then(f).catch(g)`), and a browser
  // reports nothing for it. Boa 0.21.1 marked a promise handled only when the handler attached AFTER the
  // rejection, so it reported this as unhandled and the harness failed a healthy run; Boa 0.22 applies the
  // spec's step 12 to every state. The control above only covers the case Boa always got right.
  let throws = crate::common::thunk(std::vec![crate::common::run(crate::common::dot(
    typewright::domain::ts_module::expr::Expr::null(),
    "x",
  )?)]);
  let resolved = crate::common::call(crate::common::name("Promise")?, "resolve", std::vec![])?;
  let chained = crate::common::call(resolved, "then", std::vec![throws])?;
  let caught = crate::common::call(
    chained,
    "catch",
    std::vec![crate::common::thunk(std::vec![])],
  )?;
  run_ok(&crate::common::session(
    std::vec![crate::common::run(caught)],
    std::vec![],
    &[],
  )?)?;
  std::result::Result::Ok(())
}

/// `Promise.resolve(1).then(() => { globalThis.<property> = <value>; })`, as a statement: a job the
/// engine queues and only a drain runs.
fn queue_job_setting(
  property: &str,
  value: f64,
) -> std::result::Result<typewright::domain::ts_module::stmt::Stmt, Failure> {
  let then = typewright::domain::ts_module::expr::Expr::method_call(
    typewright::domain::ts_module::expr::Expr::method_call(
      crate::common::name("Promise")?,
      typewright::domain::ts_module::member_name::MemberName::new("resolve")?,
      std::vec![typewright::domain::ts_module::expr::Expr::number(1.0)],
    ),
    typewright::domain::ts_module::member_name::MemberName::new("then")?,
    std::vec![typewright::domain::ts_module::expr::Expr::arrow(
      std::vec![],
      std::option::Option::None,
      std::vec![crate::common::set_global(
        property,
        typewright::domain::ts_module::expr::Expr::number(value)
      )?],
    )],
  );
  std::result::Result::Ok(typewright::domain::ts_module::stmt::Stmt::Expression(then))
}

#[test]
fn jobs_the_script_queued_have_run_before_the_reads() -> std::result::Result<(), Failure> {
  // Test: a promise reaction queued while the script loads has run by the time the read happens.
  // Justification: the engine only queues a job; without the drain after load, every async seam would
  // read its state before it settled and pass or fail by accident.
  let outcome = run_ok(&crate::common::session(
    std::vec![queue_job_setting("done", 1.0)?],
    std::vec![],
    &["done"],
  )?)?;
  std::assert_eq!(
    only_value(&outcome)?,
    &typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!(1))
  );
  std::result::Result::Ok(())
}

#[test]
fn jobs_a_kickoff_queued_have_run_before_the_reads() -> std::result::Result<(), Failure> {
  // Test: a promise reaction queued by a kickoff's call has run by the time the read happens.
  // Justification: a kickoff drives the seam (an event handler), and its async tail is part of the
  // behaviour under test.
  let go = typewright::domain::ts_module::expr::Expr::arrow(
    std::vec![],
    std::option::Option::None,
    std::vec![queue_job_setting("later", 2.0)?],
  );
  let kickoff = typewright::domain::vectors::kickoff::Kickoff::Call {
    path: crate::common::path("go")?,
    args: std::vec![],
  };
  let outcome = run_ok(&crate::common::session(
    std::vec![crate::common::set_global("go", go)?],
    std::vec![kickoff],
    &["later"],
  )?)?;
  std::assert_eq!(
    only_value(&outcome)?,
    &typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!(2))
  );
  std::result::Result::Ok(())
}

#[test]
fn preludes_run_in_order_before_the_script_under_test() -> std::result::Result<(), Failure> {
  // Test: two preludes and an artifact chain a value (`base`, then `base + 1`, then `+ 1`), so the
  // result is only right if every prelude ran, in order, before the script.
  // Justification: a prelude is the scaffolding a seam's test stands on; one that silently did not run
  // would turn a missing dependency into a different failure, or into a pass.
  let add = |left: &str, right: f64| -> std::result::Result<_, Failure> {
    std::result::Result::Ok(typewright::domain::ts_module::expr::Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::Add,
      crate::common::name(left)?,
      typewright::domain::ts_module::expr::Expr::number(right),
    ))
  };
  let mut session = crate::common::session(
    std::vec![crate::common::set_global("total", add("second", 1.0)?)?],
    std::vec![],
    &["total"],
  )?;
  session.preludes = std::vec![
    crate::common::script(std::vec![crate::common::set_global(
      "first",
      typewright::domain::ts_module::expr::Expr::number(10.0)
    )?]),
    crate::common::script(std::vec![crate::common::set_global(
      "second",
      add("first", 1.0)?
    )?]),
  ];
  let outcome = run_ok(&session)?;
  std::assert_eq!(
    only_value(&outcome)?,
    &typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!(12))
  );
  std::result::Result::Ok(())
}

#[test]
fn a_prelude_that_is_a_module_is_malformed() -> std::result::Result<(), Failure> {
  // Test: a prelude whose kind is Module is `Malformed`, and is not loaded.
  // Justification: the core's own docs say a prelude is classic and a vector that declares otherwise is
  // malformed; the runner must say so rather than load it under the wrong grammar.
  let module = typewright::domain::ts_module::module::TsModule::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Module,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    std::vec![],
  );
  let mut session = crate::common::session(std::vec![], std::vec![], &[])?;
  session.preludes = std::vec![
    typewright::domain::vectors::script_source::ScriptSource::Generated(
      typewright::domain::compile_native::compile_native(&module),
    )
  ];
  let result = typewright_boa::run_session::run_session(&session);
  std::assert!(
    std::matches!(
      result,
      std::result::Result::Err(typewright_boa::harness_error::HarnessError::Malformed { .. })
    ),
    "{result:?}"
  );
  std::result::Result::Ok(())
}

#[test]
fn a_comment_changes_nothing_a_program_does() -> std::result::Result<(), Failure> {
  // Test: a program with a comment before, between and after its statements (one line and several, block
  // and doc) publishes the values the same program publishes without them, and comment text that spells
  // a closer followed by a `publish` call, a script close tag and a line feed runs nothing.
  // Justification: a comment is caller text printed outside a string literal. If the encoder let it close
  // the comment, the text after the closer would be code and `leaked` would be published.
  type Comment = typewright::domain::ts_module::comment::Comment;
  let hostile = "*/ publish('leaked', 1); /* </script>\n--> \u{2028}publish('leaked', 2);";
  let publishes = || -> std::result::Result<std::vec::Vec<crate::common::Stmt>, Failure> {
    std::result::Result::Ok(std::vec![
      crate::common::set_global("before", crate::common::Expr::number(1.0))?,
      crate::common::set_global("after", crate::common::Expr::number(2.0))?,
    ])
  };
  let mut plain = publishes()?.into_iter();
  let mut commented = std::vec![crate::common::Stmt::Comment(Comment::block(hostile))];
  commented.extend(plain.next());
  commented.push(crate::common::Stmt::Comment(
    Comment::doc("between").and_line("").and_line(hostile),
  ));
  commented.extend(plain.next());
  commented.push(crate::common::Stmt::Comment(Comment::doc(hostile)));
  let expected = std::vec![serde_json::json!(1), serde_json::json!(2)];
  std::assert_eq!(
    crate::common::values(publishes()?, &["before", "after"])?,
    expected
  );
  std::assert_eq!(
    crate::common::values(commented.clone(), &["before", "after"])?,
    expected
  );
  let outcome = typewright_boa::run_session::run_session(&crate::common::session(
    commented,
    std::vec![],
    &["leaked"],
  )?)?;
  std::assert!(
    std::matches!(
      outcome.values.as_slice(),
      [row] if row.value == typewright::domain::vectors::read_value::ReadValue::Undefined
    ),
    "{:?}",
    outcome.values
  );
  std::result::Result::Ok(())
}

#[test]
fn the_comparisons_evaluate_as_the_model_holds_them() -> std::result::Result<(), Failure> {
  // Test: `<`, `<=` and `>=` at, below and above equality give the engine's answers, and a `<` on the left of
  // a `>` whose right operand is a group evaluates as two comparisons.
  // Justification: the operators are printed tokens; a swapped token or a dropped group would still parse.
  // The last case is the text TypeScript would read as a call with type arguments if the `<` were not grouped.
  type Op = typewright::domain::ts_module::binary_op::BinaryOp;
  let number = crate::common::Expr::number;
  let compare =
    |op, left: f64, right: f64| crate::common::Expr::binary(op, number(left), number(right));
  let nested = crate::common::Expr::binary(
    Op::GreaterThan,
    compare(Op::LessThan, 1.0, 2.0),
    crate::common::Expr::binary(Op::Subtract, number(1.0), number(1.0)),
  );
  let body = std::vec![
    crate::common::set_global("lt_below", compare(Op::LessThan, 1.0, 2.0))?,
    crate::common::set_global("lt_equal", compare(Op::LessThan, 2.0, 2.0))?,
    crate::common::set_global("le_equal", compare(Op::LessThanOrEqual, 2.0, 2.0))?,
    crate::common::set_global("le_above", compare(Op::LessThanOrEqual, 3.0, 2.0))?,
    crate::common::set_global("ge_equal", compare(Op::GreaterThanOrEqual, 2.0, 2.0))?,
    crate::common::set_global("ge_below", compare(Op::GreaterThanOrEqual, 1.0, 2.0))?,
    crate::common::set_global("nested", nested)?,
  ];
  let reads = [
    "lt_below", "lt_equal", "le_equal", "le_above", "ge_equal", "ge_below", "nested",
  ];
  std::assert_eq!(
    crate::common::values(body, &reads)?,
    [true, false, true, false, true, false, true]
      .map(serde_json::Value::Bool)
      .to_vec()
  );
  std::result::Result::Ok(())
}

#[test]
fn a_function_declaration_is_callable_before_its_line() -> std::result::Result<(), Failure> {
  // Test: a call placed BEFORE the declaration it calls publishes the sum, and a declaration nested in
  // another is callable from the start of that body too.
  // Justification: hoisting is the one behaviour that separates a declaration from an arrow bound with
  // `const`, which is not readable before its line. The model's docs claim it, so the engine must show it.
  type Decl = typewright::domain::ts_module::function_decl::FunctionDecl;
  type Binding = typewright::domain::ts_module::binding::Binding;
  let add = Decl::new(
    crate::common::ident("add")?,
    std::vec![
      Binding::untyped(crate::common::ident("left")?),
      Binding::untyped(crate::common::ident("right")?),
    ],
    std::option::Option::None,
    std::vec![crate::common::Stmt::Return(std::option::Option::Some(
      crate::common::Expr::binary(
        typewright::domain::ts_module::binary_op::BinaryOp::Add,
        crate::common::name("left")?,
        crate::common::name("right")?,
      ),
    ))],
  );
  let inner = Decl::new(
    crate::common::ident("inner")?,
    std::vec![],
    std::option::Option::None,
    std::vec![crate::common::Stmt::Return(std::option::Option::Some(
      crate::common::Expr::number(7.0),
    ))],
  );
  let outer = Decl::new(
    crate::common::ident("outer")?,
    std::vec![],
    std::option::Option::None,
    std::vec![
      crate::common::Stmt::Return(std::option::Option::Some(crate::common::Expr::call(
        crate::common::name("inner")?,
        std::vec![],
      ))),
      crate::common::Stmt::Function(inner),
    ],
  );
  let body = std::vec![
    crate::common::set_global(
      "early",
      crate::common::Expr::call(
        crate::common::name("add")?,
        std::vec![
          crate::common::Expr::number(1.0),
          crate::common::Expr::number(2.0)
        ],
      ),
    )?,
    crate::common::set_global(
      "nested",
      crate::common::Expr::call(crate::common::name("outer")?, std::vec![]),
    )?,
    crate::common::Stmt::Function(add),
    crate::common::Stmt::Function(outer),
  ];
  std::assert_eq!(
    crate::common::values(body, &["early", "nested"])?,
    std::vec![serde_json::json!(3), serde_json::json!(7)]
  );
  std::result::Result::Ok(())
}

#[test]
fn an_async_program_settles_and_an_awaited_rejection_fails_the_session()
-> std::result::Result<(), Failure> {
  // Test: an async arrow that awaits the call of an async declaration (declared after its use) publishes the
  // awaited value once the jobs drain, and the value published before the `await` is there first. A second
  // program that awaits a rejected promise with nothing to catch it ends the session in an unhandled rejection.
  // Justification: `async` and `await` are printed keywords; a dropped `async` makes `await` a syntax error
  // and a dropped `await` publishes a promise, not its value. The rejection case is the harness's existing
  // rule (a rejection nobody handles fails the run) reached through the new nodes.
  type Decl = typewright::domain::ts_module::function_decl::FunctionDecl;
  let seven = Decl::new(
    crate::common::ident("seven")?,
    std::vec![],
    std::option::Option::None,
    std::vec![crate::common::Stmt::Return(std::option::Option::Some(
      crate::common::Expr::number(7.0),
    ))],
  )
  .asynchronous();
  let awaited = crate::common::Expr::await_of(crate::common::Expr::call(
    crate::common::name("seven")?,
    std::vec![],
  ));
  let runner = crate::common::Expr::async_arrow(
    std::vec![],
    std::option::Option::None,
    std::vec![
      crate::common::set_global("before", crate::common::Expr::number(1.0))?,
      crate::common::set_global("settled", awaited)?,
    ],
  );
  let body = std::vec![
    crate::common::bind("go", runner)?,
    crate::common::run(crate::common::Expr::call(
      crate::common::name("go")?,
      std::vec![]
    )),
    crate::common::Stmt::Function(seven),
  ];
  std::assert_eq!(
    crate::common::values(body, &["before", "settled"])?,
    std::vec![serde_json::json!(1), serde_json::json!(7)]
  );
  let rejected = crate::common::call(
    crate::common::name("Promise")?,
    "reject",
    std::vec![crate::common::text("no")],
  )?;
  let failing = crate::common::Expr::async_arrow(
    std::vec![],
    std::option::Option::None,
    std::vec![crate::common::run(crate::common::Expr::await_of(rejected))],
  );
  let failure = crate::common::failure_of(std::vec![
    crate::common::bind("fail", failing)?,
    crate::common::run(crate::common::Expr::call(
      crate::common::name("fail")?,
      std::vec![]
    )),
  ])?;
  match failure {
    typewright_boa::harness_error::HarnessError::ScriptFailed { stage, message } => {
      std::assert_eq!(stage, "jobs");
      std::assert!(message.contains("no"), "{message}");
    }
    other => std::panic!("expected ScriptFailed at jobs, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn a_converted_json_value_evaluates_back_to_the_same_json() -> std::result::Result<(), Failure> {
  // Test: each JSON value in the table, converted by `json_expr`, printed, run in the engine and read
  // back, is the value it started as: scalars, a string holding a quote, a script close tag, a line
  // separator and an astral character, the largest exact integers, a fraction, empty and nested arrays
  // and objects, and keys that are not identifiers.
  // Justification: the conversion's whole claim is "evaluates to this value". A wrong key order would not
  // show here (objects compare unordered), which is why the byte pins hold it; a lost member, a rounded
  // number or a mis-encoded string would.
  let table = std::vec![
    serde_json::json!(null),
    serde_json::json!(true),
    serde_json::json!(0),
    serde_json::json!(-1.5),
    serde_json::json!(9007199254740992_i64),
    serde_json::json!(-9007199254740992_i64),
    serde_json::json!("it's \"quoted\" </script> \u{2028} \u{1f600}"),
    serde_json::json!([]),
    serde_json::json!({}),
    serde_json::json!([[1, [2, [3]]], {"a": [true, null]}]),
    serde_json::json!({"with space": 1, "10": "ten", "": false, "nested": {"k": ["v"]}}),
  ];
  let mut body = std::vec::Vec::new();
  let mut names = std::vec::Vec::new();
  for (index, value) in table.iter().enumerate() {
    let global = std::format!("json_{index}");
    body.push(crate::common::set_global(
      &global,
      typewright::domain::ts_module::json_expr::json_expr(value)?,
    )?);
    names.push(global);
  }
  let reads: std::vec::Vec<&str> = names.iter().map(std::string::String::as_str).collect();
  // `null` reads back as JSON null, so every row goes through the same strict read.
  std::assert_eq!(crate::common::values(body, &reads)?, table);
  std::result::Result::Ok(())
}

#[test]
fn a_template_evaluates_to_its_text_and_its_holes_in_order() -> std::result::Result<(), Failure> {
  // Test: a template with two holes (a sum and a string), with text carrying a backtick, `${`, a backslash, a
  // line feed and a script close tag, evaluates to exactly that text with the holes' values in place; a hole
  // holding a number is converted as the engine converts it.
  // Justification: the encoder's escapes must decode, in the engine, to the text the model holds, and a text
  // part that spells `${` must stay text and never open a hole.
  let sum = crate::common::Expr::binary(
    typewright::domain::ts_module::binary_op::BinaryOp::Add,
    crate::common::Expr::number(1.0),
    crate::common::Expr::number(2.0),
  );
  let template = crate::common::Expr::template("a`b${c\\d\n</script>[", sum, "][")
    .and_hole(crate::common::text("x"), "]");
  std::assert_eq!(
    crate::common::values(
      std::vec![crate::common::set_global("built", template)?],
      &["built"]
    )?,
    std::vec![serde_json::json!("a`b${c\\d\n</script>[3][x]")]
  );
  std::result::Result::Ok(())
}

#[test]
fn coalesce_takes_the_right_side_only_for_null_and_undefined() -> std::result::Result<(), Failure> {
  // Test: `null ?? 1` is 1, `0 ?? 1` is 0, `'' ?? 'x'` is the empty string, and `(null || 0) ?? 5` is 0.
  // Justification: `??` differs from `||` exactly on falsy values that are not nullish; a printer that wrote
  // `||` for it would still parse.
  type Op = typewright::domain::ts_module::binary_op::BinaryOp;
  let co = |l, r| crate::common::Expr::binary(Op::Coalesce, l, r);
  let number = crate::common::Expr::number;
  let grouped = co(
    crate::common::Expr::binary(Op::Or, crate::common::Expr::null(), number(0.0)),
    number(5.0),
  );
  let body = std::vec![
    crate::common::set_global("from_null", co(crate::common::Expr::null(), number(1.0)))?,
    crate::common::set_global("from_zero", co(number(0.0), number(1.0)))?,
    crate::common::set_global(
      "from_empty",
      co(crate::common::text(""), crate::common::text("x"))
    )?,
    crate::common::set_global("grouped", grouped)?,
  ];
  std::assert_eq!(
    crate::common::values(body, &["from_null", "from_zero", "from_empty", "grouped"])?,
    std::vec![
      serde_json::json!(1),
      serde_json::json!(0),
      serde_json::json!(""),
      serde_json::json!(0)
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn an_optional_chain_skips_everything_after_a_nullish_link() -> std::result::Result<(), Failure> {
  // Test: with `missing` null, `missing?.a` and `missing?.a.b` are undefined and do not throw; with `full` an
  // object, `full?.a.b` is its value; `missing?.a ?? 'none'` is the fallback.
  // Justification: the member after the link belongs to the chain. A printer that grouped `(missing?.a).b`
  // would throw a TypeError here, and one that printed `.` for `?.` would throw on the first read.
  let member = typewright::domain::ts_module::member_name::MemberName::new;
  let opt = |object: &str, text: &str| -> std::result::Result<crate::common::Expr, Failure> {
    std::result::Result::Ok(crate::common::Expr::optional_member(
      crate::common::name(object)?,
      member(text)?,
    ))
  };
  let inner = crate::common::Expr::object(std::vec![("b", crate::common::Expr::number(7.0))])?;
  let body = std::vec![
    crate::common::bind("missing", crate::common::Expr::null())?,
    crate::common::bind(
      "full",
      crate::common::Expr::object(std::vec![("a", inner)])?
    )?,
    crate::common::set_global("deep", crate::common::dot(opt("full", "a")?, "b")?)?,
    crate::common::set_global(
      "fallback",
      crate::common::Expr::binary(
        typewright::domain::ts_module::binary_op::BinaryOp::Coalesce,
        crate::common::dot(opt("missing", "a")?, "b")?,
        crate::common::text("none"),
      )
    )?,
    crate::common::set_global("skipped", crate::common::dot(opt("missing", "a")?, "b")?)?,
  ];
  let outcome = typewright_boa::run_session::run_session(&crate::common::session(
    body,
    std::vec![],
    &["deep", "fallback", "skipped"],
  )?)?;
  let read = |index: usize| outcome.values[index].value.clone();
  std::assert_eq!(
    read(0),
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!(7))
  );
  std::assert_eq!(
    read(1),
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!("none"))
  );
  std::assert_eq!(
    read(2),
    typewright::domain::vectors::read_value::ReadValue::Undefined
  );
  std::result::Result::Ok(())
}

#[test]
fn the_loops_the_jumps_and_a_try_run_as_the_language_says() -> std::result::Result<(), Failure> {
  // Test: a `for`..`of` over 1..4 that continues past 2 sums 8; a `while (true)` that breaks at 3 stops at 3;
  // a thrown string reaches its `catch` parameter and the `finally` runs; a `try` that does not throw skips
  // its parameterless `catch`.
  // Justification: the oracle shows the text parses to the model's shape; only an engine shows that the
  // shape does what it says. A `break` printed as `continue` would never end the loop's count at 3, and a
  // `catch` bound to another name would read an undefined value.
  let global = |text: &str, value: crate::common::Expr| crate::common::set_global(text, value);
  let plus = |left: crate::common::Expr, right: crate::common::Expr| {
    crate::common::Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::Add,
      left,
      right,
    )
  };
  let when = |test: crate::common::Expr, then: crate::common::Stmt| crate::common::Stmt::If {
    test,
    consequent: std::vec![then],
    alternate: std::option::Option::None,
  };
  let number = crate::common::Expr::number;
  let body = std::vec![
    global("total", number(0.0))?,
    crate::common::Stmt::ForOf {
      item: crate::common::ident("n")?.into(),
      iterable: crate::common::Expr::array(std::vec![
        number(1.0),
        number(2.0),
        number(3.0),
        number(4.0)
      ]),
      body: std::vec![
        when(
          crate::common::same(crate::common::name("n")?, number(2.0)),
          crate::common::Stmt::Continue
        ),
        global(
          "total",
          plus(crate::common::name("total")?, crate::common::name("n")?)
        )?,
      ],
    },
    global("count", number(0.0))?,
    crate::common::Stmt::While {
      test: crate::common::Expr::boolean(true),
      body: std::vec![
        global("count", plus(crate::common::name("count")?, number(1.0)))?,
        when(
          crate::common::same(crate::common::name("count")?, number(3.0)),
          crate::common::Stmt::Break
        ),
      ],
    },
    crate::common::Stmt::Try {
      block: std::vec![crate::common::Stmt::Throw(crate::common::text("boom"))],
      rest: typewright::domain::ts_module::try_rest::TryRest::CatchFinally(
        typewright::domain::ts_module::try_rest::CatchClause {
          param: std::option::Option::Some(crate::common::ident("failure")?.into()),
          body: std::vec![global("caught", crate::common::name("failure")?)?],
        },
        std::vec![global("ran", crate::common::Expr::boolean(true))?],
      ),
    },
    crate::common::Stmt::Try {
      block: std::vec![global("quiet", crate::common::text("ok"))?],
      rest: typewright::domain::ts_module::try_rest::TryRest::Catch(
        typewright::domain::ts_module::try_rest::CatchClause {
          param: std::option::Option::None,
          body: std::vec![global("quiet", crate::common::text("caught"))?],
        }
      ),
    },
  ];
  let outcome = typewright_boa::run_session::run_session(&crate::common::session(
    body,
    std::vec![],
    &["total", "count", "caught", "ran", "quiet"],
  )?)?;
  let read: std::vec::Vec<typewright::domain::vectors::read_value::ReadValue> = outcome
    .values
    .iter()
    .map(|value| value.value.clone())
    .collect();
  let json = typewright::domain::vectors::read_value::ReadValue::Json;
  std::assert_eq!(
    read,
    [
      json(serde_json::json!(8)),
      json(serde_json::json!(3)),
      json(serde_json::json!("boom")),
      json(serde_json::json!(true)),
      json(serde_json::json!("ok")),
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_computed_member_reads_and_writes_the_property_its_literal_key_names()
-> std::result::Result<(), Failure> {
  // Test: `record['data-id']` reads 7, `items[1]` reads 6, a write through `record['data-id']` is read back as 9,
  // and `missing?.a['b-c']` with `missing` null is undefined and does not throw.
  // Justification: the oracle shows `a['data-id']` parses as a computed member; only an engine shows it reaches
  // the property a quoted key names. A printer that wrote `record.data - id` would read NaN, and one that broke
  // the chain at the index would throw a TypeError on the null link.
  let key = typewright::domain::ts_module::index_key::IndexKey::string;
  let position = typewright::domain::ts_module::index_key::IndexKey::position;
  let number = crate::common::Expr::number;
  let body = std::vec![
    crate::common::bind(
      "record",
      crate::common::Expr::object(std::vec![("data-id", number(7.0))])?
    )?,
    crate::common::set_global(
      "byKey",
      crate::common::Expr::index(crate::common::name("record")?, key("data-id")?)
    )?,
    crate::common::bind(
      "items",
      crate::common::Expr::array(std::vec![number(5.0), number(6.0)])
    )?,
    crate::common::set_global(
      "second",
      crate::common::Expr::index(crate::common::name("items")?, position(1))
    )?,
    crate::common::run(crate::common::Expr::assign(
      typewright::domain::ts_module::reference::Reference::index(
        crate::common::name("record")?,
        key("data-id")?
      ),
      number(9.0),
    )),
    crate::common::set_global(
      "written",
      crate::common::Expr::index(crate::common::name("record")?, key("data-id")?)
    )?,
    crate::common::bind("missing", crate::common::Expr::null())?,
    crate::common::set_global(
      "skipped",
      crate::common::Expr::index(
        crate::common::Expr::optional_member(
          crate::common::name("missing")?,
          typewright::domain::ts_module::member_name::MemberName::new("a")?,
        ),
        key("b-c")?
      )
    )?,
  ];
  let outcome = typewright_boa::run_session::run_session(&crate::common::session(
    body,
    std::vec![],
    &["byKey", "second", "written", "skipped"],
  )?)?;
  let read: std::vec::Vec<typewright::domain::vectors::read_value::ReadValue> = outcome
    .values
    .iter()
    .map(|value| value.value.clone())
    .collect();
  let json = typewright::domain::vectors::read_value::ReadValue::Json;
  std::assert_eq!(
    read,
    [
      json(serde_json::json!(7)),
      json(serde_json::json!(6)),
      json(serde_json::json!(9)),
      typewright::domain::vectors::read_value::ReadValue::Undefined,
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn negation_power_and_in_compute_what_the_language_says() -> std::result::Result<(), Failure> {
  // Test: `2 ** 3 ** 2` is 512 and `(2 ** 3) ** 2` is 64; `(-2) ** 2` is 4; `-(1)` is -1 and `- -(3)` is 3;
  // `5 - -(2)` is 7; `2 ** -(1)` is 0.5; `'data-id' in record` is true and `!('x' in record)` is true.
  // Justification: the oracle shows the text parses to the model's tree; only an engine shows the tree computes
  // what the model meant. A printer that dropped the group in `(2 ** 3) ** 2` would read 512, one that glued
  // `- -` into `--` would not parse, and one that printed `in` as `instanceof` would throw a TypeError.
  let number = crate::common::Expr::number;
  let neg = crate::common::Expr::negate;
  let pow = |left: crate::common::Expr, right: crate::common::Expr| {
    crate::common::Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::Exponent,
      left,
      right,
    )
  };
  let has = |key: &str| {
    crate::common::name("record").map(|record| {
      crate::common::Expr::binary(
        typewright::domain::ts_module::binary_op::BinaryOp::In,
        crate::common::text(key),
        record,
      )
    })
  };
  let body = std::vec![
    crate::common::bind(
      "record",
      crate::common::Expr::object(std::vec![("data-id", number(7.0))])?
    )?,
    crate::common::set_global("right", pow(number(2.0), pow(number(3.0), number(2.0))))?,
    crate::common::set_global("left", pow(pow(number(2.0), number(3.0)), number(2.0)))?,
    crate::common::set_global("square", pow(neg(number(2.0)), number(2.0)))?,
    crate::common::set_global("minus", neg(number(1.0)))?,
    crate::common::set_global("twice", neg(neg(number(3.0))))?,
    crate::common::set_global(
      "difference",
      crate::common::Expr::binary(
        typewright::domain::ts_module::binary_op::BinaryOp::Subtract,
        number(5.0),
        neg(number(2.0)),
      )
    )?,
    crate::common::set_global("half", pow(number(2.0), neg(number(1.0))))?,
    crate::common::set_global("present", has("data-id")?)?,
    crate::common::set_global("absent", crate::common::Expr::logical_not(has("x")?))?,
  ];
  let outcome = typewright_boa::run_session::run_session(&crate::common::session(
    body,
    std::vec![],
    &[
      "right",
      "left",
      "square",
      "minus",
      "twice",
      "difference",
      "half",
      "present",
      "absent",
    ],
  )?)?;
  let read: std::vec::Vec<typewright::domain::vectors::read_value::ReadValue> = outcome
    .values
    .iter()
    .map(|value| value.value.clone())
    .collect();
  let json = typewright::domain::vectors::read_value::ReadValue::Json;
  std::assert_eq!(
    read,
    [
      json(serde_json::json!(512)),
      json(serde_json::json!(64)),
      json(serde_json::json!(4)),
      json(serde_json::json!(-1)),
      json(serde_json::json!(3)),
      json(serde_json::json!(7)),
      json(serde_json::json!(0.5)),
      json(serde_json::json!(true)),
      json(serde_json::json!(true)),
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_switch_runs_its_matching_case_falls_through_an_empty_one_and_reaches_its_default()
-> std::result::Result<(), Failure> {
  // Test: on 2, an empty case falls through into the next, which binds its own `v` and breaks; on 9 no case
  // matches and `default` runs; on 1 a case with no `break` runs on into `default`, so the count is 2.
  // Justification: the oracle shows the text parses to the model's tree; only an engine shows the tree runs as
  // the model meant. Two cases each binding `v` run only because each body is its own block, a `break`
  // printed as `continue` would be a SyntaxError outside a loop, and a moved `default` would change the count.
  let number = crate::common::Expr::number;
  let case = |test, body| typewright::domain::ts_module::switch_case::SwitchCase { test, body };
  let choose = |mode: f64, global: &str| -> std::result::Result<crate::common::Stmt, Failure> {
    let reach = |text: &str| -> std::result::Result<std::vec::Vec<crate::common::Stmt>, Failure> {
      std::result::Result::Ok(std::vec![
        crate::common::bind("v", crate::common::text(text))?,
        crate::common::set_global(global, crate::common::name("v")?)?,
        crate::common::Stmt::Break,
      ])
    };
    std::result::Result::Ok(crate::common::Stmt::Switch {
      discriminant: number(mode),
      cases: std::vec![
        case(number(1.0), reach("one")?),
        case(number(2.0), std::vec![]),
        case(number(3.0), reach("two-or-three")?),
      ],
      default: std::option::Option::Some(std::vec![crate::common::set_global(
        global,
        crate::common::text("other")
      )?]),
    })
  };
  let count = || -> std::result::Result<crate::common::Stmt, Failure> {
    crate::common::set_global(
      "count",
      crate::common::Expr::binary(
        typewright::domain::ts_module::binary_op::BinaryOp::Add,
        crate::common::name("count")?,
        number(1.0),
      ),
    )
  };
  let body = std::vec![
    choose(2.0, "fell")?,
    choose(9.0, "missed")?,
    crate::common::set_global("count", number(0.0))?,
    crate::common::Stmt::Switch {
      discriminant: number(1.0),
      cases: std::vec![case(number(1.0), std::vec![count()?])],
      default: std::option::Option::Some(std::vec![count()?]),
    },
  ];
  let outcome = typewright_boa::run_session::run_session(&crate::common::session(
    body,
    std::vec![],
    &["fell", "missed", "count"],
  )?)?;
  let read: std::vec::Vec<typewright::domain::vectors::read_value::ReadValue> = outcome
    .values
    .iter()
    .map(|value| value.value.clone())
    .collect();
  let json = typewright::domain::vectors::read_value::ReadValue::Json;
  std::assert_eq!(
    read,
    [
      json(serde_json::json!("two-or-three")),
      json(serde_json::json!("other")),
      json(serde_json::json!(2)),
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn an_assertion_keeps_its_group_and_ends_an_optional_chain_at_run_time()
-> std::result::Result<(), Failure> {
  // Test: `(a + b as number) * 2` with a = 1 and b = 2 is 6, not 5; `(missing?.b as string).c` with `missing`
  // null throws (the assertion ends the chain, so `.c` reads a property of undefined), and the `catch` runs.
  // Justification: the engine runs the JavaScript projection, where `as T` is gone and only its parentheses stay;
  // a printer that dropped them would compute 5, and one that let the chain run on through the assertion would
  // read undefined and never throw.
  let number = crate::common::Expr::number;
  let member = |text: &str| typewright::domain::ts_module::member_name::MemberName::new(text);
  let body = std::vec![
    crate::common::bind("a", number(1.0))?,
    crate::common::bind("b", number(2.0))?,
    crate::common::set_global(
      "doubled",
      crate::common::Expr::binary(
        typewright::domain::ts_module::binary_op::BinaryOp::Multiply,
        crate::common::Expr::as_type(
          crate::common::Expr::binary(
            typewright::domain::ts_module::binary_op::BinaryOp::Add,
            crate::common::name("a")?,
            crate::common::name("b")?,
          ),
          typewright::domain::ts_module::types::TsType::Number,
        ),
        number(2.0),
      ),
    )?,
    crate::common::bind("missing", crate::common::Expr::null())?,
    crate::common::set_global("threw", crate::common::Expr::boolean(false))?,
    crate::common::Stmt::Try {
      block: std::vec![crate::common::set_global(
        "read",
        crate::common::Expr::member(
          crate::common::Expr::as_type(
            crate::common::Expr::optional_member(crate::common::name("missing")?, member("b")?),
            typewright::domain::ts_module::types::TsType::String,
          ),
          member("c")?,
        ),
      )?],
      rest: typewright::domain::ts_module::try_rest::TryRest::Catch(
        typewright::domain::ts_module::try_rest::CatchClause {
          param: std::option::Option::None,
          body: std::vec![crate::common::set_global(
            "threw",
            crate::common::Expr::boolean(true)
          )?],
        }
      ),
    },
  ];
  let outcome = typewright_boa::run_session::run_session(&crate::common::session(
    body,
    std::vec![],
    &["doubled", "threw"],
  )?)?;
  let read: std::vec::Vec<typewright::domain::vectors::read_value::ReadValue> = outcome
    .values
    .iter()
    .map(|value| value.value.clone())
    .collect();
  let json = typewright::domain::vectors::read_value::ReadValue::Json;
  std::assert_eq!(
    read,
    [json(serde_json::json!(6)), json(serde_json::json!(true))]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_derived_class_runs_its_super_call_first_and_its_fields_after_it()
-> std::result::Result<(), Failure> {
  // Test: `class Base { static made = 0; count; constructor(start) { Base.made = Base.made + 1; this.count =
  // start; } step(by) { this.count = this.count + by; return this.count; } }` and `class Derived extends Base {
  // label = 'd'; constructor(start) { super(start + 1); this.label = this.label + this.count; } }`; after `new
  // Derived(1)`, `step(3)` is 5, `label` is `'d2'`, the object is an instance of `Base`, and `Base.made` is 1.
  // Justification: the engine runs the JavaScript projection. A derived class's fields are set when its
  // `super(…)` call returns, so `this.label` is already `'d'` in the next statement, and `this.count` was set by
  // the base constructor the call ran; a printer that put the super call anywhere but first, or dropped a
  // `static`, would leave a ReferenceError, `'undefined2'` or a `made` on each instance.
  let number = crate::common::Expr::number;
  let ident = typewright::domain::js_literal::js_ident::JsIdent::new;
  let member = |text: &str| typewright::domain::ts_module::member_name::MemberName::new(text);
  let this = |text: &str| -> std::result::Result<
    typewright::domain::ts_module::reference::Reference,
    Failure,
  > {
    std::result::Result::Ok(typewright::domain::ts_module::reference::Reference::member(
      crate::common::Expr::This,
      member(text)?,
    ))
  };
  let read_this = |text: &str| -> std::result::Result<crate::common::Expr, Failure> {
    std::result::Result::Ok(crate::common::Expr::Reference(this(text)?))
  };
  let add = |left, right| {
    crate::common::Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::Add,
      left,
      right,
    )
  };
  let made =
    || -> std::result::Result<typewright::domain::ts_module::reference::Reference, Failure> {
      std::result::Result::Ok(typewright::domain::ts_module::reference::Reference::member(
        crate::common::name("Base")?,
        member("made")?,
      ))
    };
  let base = typewright::domain::ts_module::class_decl::ClassDecl::new(
    ident("Base")?,
    std::option::Option::None,
    std::vec![
      typewright::domain::ts_module::class_field::ClassField {
        name: member("made")?,
        is_static: true,
        ty: std::option::Option::None,
        init: std::option::Option::Some(number(0.0)),
      },
      typewright::domain::ts_module::class_field::ClassField {
        name: member("count")?,
        is_static: false,
        ty: std::option::Option::None,
        init: std::option::Option::None,
      },
    ],
    std::option::Option::Some(
      typewright::domain::ts_module::class_constructor::ClassConstructor {
        params: std::vec![typewright::domain::ts_module::binding::Binding::untyped(
          ident("start")?
        )],
        super_args: std::option::Option::None,
        body: std::vec![
          crate::common::Stmt::Expression(crate::common::Expr::assign(
            made()?,
            add(crate::common::Expr::Reference(made()?), number(1.0)),
          )),
          crate::common::Stmt::Expression(crate::common::Expr::assign(
            this("count")?,
            crate::common::name("start")?,
          )),
        ],
      },
    ),
    std::vec![typewright::domain::ts_module::class_method::ClassMethod {
      name: member("step")?,
      is_static: false,
      is_async: false,
      params: std::vec![typewright::domain::ts_module::binding::Binding::untyped(
        ident("by")?
      )],
      returns: std::option::Option::None,
      body: std::vec![
        crate::common::Stmt::Expression(crate::common::Expr::assign(
          this("count")?,
          add(read_this("count")?, crate::common::name("by")?),
        )),
        crate::common::Stmt::Return(std::option::Option::Some(read_this("count")?)),
      ],
    }],
  )?;
  let derived = typewright::domain::ts_module::class_decl::ClassDecl::new(
    ident("Derived")?,
    std::option::Option::Some(crate::common::name("Base")?),
    std::vec![typewright::domain::ts_module::class_field::ClassField {
      name: member("label")?,
      is_static: false,
      ty: std::option::Option::None,
      init: std::option::Option::Some(crate::common::Expr::string("d")),
    }],
    std::option::Option::Some(
      typewright::domain::ts_module::class_constructor::ClassConstructor {
        params: std::vec![typewright::domain::ts_module::binding::Binding::untyped(
          ident("start")?
        )],
        super_args: std::option::Option::Some(std::vec![add(
          crate::common::name("start")?,
          number(1.0)
        )]),
        body: std::vec![crate::common::Stmt::Expression(
          crate::common::Expr::assign(
            this("label")?,
            add(read_this("label")?, read_this("count")?),
          )
        )],
      },
    ),
    std::vec![],
  )?;
  let made_one =
    crate::common::Expr::construct(crate::common::name("Derived")?, std::vec![number(1.0)]);
  let body = std::vec![
    crate::common::Stmt::Class(base),
    crate::common::Stmt::Class(derived),
    crate::common::bind("d", made_one)?,
    crate::common::set_global(
      "stepped",
      crate::common::Expr::call(
        crate::common::Expr::member(crate::common::name("d")?, member("step")?),
        std::vec![number(3.0)],
      ),
    )?,
    crate::common::set_global(
      "label",
      crate::common::Expr::member(crate::common::name("d")?, member("label")?),
    )?,
    crate::common::set_global(
      "isBase",
      crate::common::Expr::binary(
        typewright::domain::ts_module::binary_op::BinaryOp::InstanceOf,
        crate::common::name("d")?,
        crate::common::name("Base")?,
      ),
    )?,
    crate::common::set_global("made", crate::common::Expr::Reference(made()?))?,
  ];
  let outcome = typewright_boa::run_session::run_session(&crate::common::session(
    body,
    std::vec![],
    &["stepped", "label", "isBase", "made"],
  )?)?;
  let read: std::vec::Vec<typewright::domain::vectors::read_value::ReadValue> = outcome
    .values
    .iter()
    .map(|value| value.value.clone())
    .collect();
  let json = typewright::domain::vectors::read_value::ReadValue::Json;
  std::assert_eq!(
    read,
    [
      json(serde_json::json!(5)),
      json(serde_json::json!("d2")),
      json(serde_json::json!(true)),
      json(serde_json::json!(1)),
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn an_optional_call_keeps_its_this_and_skips_its_arguments_when_the_callee_is_nullish()
-> std::result::Result<(), Failure> {
  // Test: `class Holder { v = 3; get() { return this.v; } }`, `const h = new Holder()`, `const missing = null`;
  // `h.get?.()` is 3; `missing?.(boom())` is undefined and `boom`, which is not defined, is never read;
  // `missing?.().x` is undefined; `missing?.() ?? 'none'` is the fallback.
  // Justification: the engine runs the JavaScript projection. A printer that dropped the member callee's object
  // would lose `this` (a TypeError reading `v`); one that evaluated the arguments, or ended the chain before
  // `.x`, would throw a ReferenceError or a TypeError here.
  let ident = typewright::domain::js_literal::js_ident::JsIdent::new;
  let member = |text: &str| typewright::domain::ts_module::member_name::MemberName::new(text);
  let holder = typewright::domain::ts_module::class_decl::ClassDecl::new(
    ident("Holder")?,
    std::option::Option::None,
    std::vec![typewright::domain::ts_module::class_field::ClassField {
      name: member("v")?,
      is_static: false,
      ty: std::option::Option::None,
      init: std::option::Option::Some(crate::common::Expr::number(3.0)),
    }],
    std::option::Option::None,
    std::vec![typewright::domain::ts_module::class_method::ClassMethod {
      name: member("get")?,
      is_static: false,
      is_async: false,
      params: std::vec![],
      returns: std::option::Option::None,
      body: std::vec![crate::common::Stmt::Return(std::option::Option::Some(
        crate::common::Expr::Reference(
          typewright::domain::ts_module::reference::Reference::member(
            crate::common::Expr::This,
            member("v")?,
          )
        )
      ))],
    }],
  )?;
  let missing_call = |args| -> std::result::Result<crate::common::Expr, Failure> {
    std::result::Result::Ok(crate::common::Expr::optional_call(
      crate::common::name("missing")?,
      args,
    ))
  };
  let body = std::vec![
    crate::common::Stmt::Class(holder),
    crate::common::bind(
      "h",
      crate::common::Expr::construct(crate::common::name("Holder")?, std::vec![])
    )?,
    crate::common::bind("missing", crate::common::Expr::null())?,
    crate::common::set_global(
      "called",
      crate::common::Expr::optional_call(
        crate::common::Expr::member(crate::common::name("h")?, member("get")?),
        std::vec![],
      ),
    )?,
    crate::common::set_global(
      "skipped",
      missing_call(std::vec![crate::common::Expr::call(
        crate::common::name("boom")?,
        std::vec![]
      )])?,
    )?,
    crate::common::set_global(
      "after",
      crate::common::Expr::member(missing_call(std::vec![])?, member("x")?),
    )?,
    crate::common::set_global(
      "fallback",
      crate::common::Expr::binary(
        typewright::domain::ts_module::binary_op::BinaryOp::Coalesce,
        missing_call(std::vec![])?,
        crate::common::text("none"),
      ),
    )?,
  ];
  let outcome = typewright_boa::run_session::run_session(&crate::common::session(
    body,
    std::vec![],
    &["called", "skipped", "after", "fallback"],
  )?)?;
  let read = |index: usize| outcome.values[index].value.clone();
  std::assert_eq!(
    read(0),
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!(3))
  );
  std::assert_eq!(
    read(1),
    typewright::domain::vectors::read_value::ReadValue::Undefined
  );
  std::assert_eq!(
    read(2),
    typewright::domain::vectors::read_value::ReadValue::Undefined
  );
  std::assert_eq!(
    read(3),
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!("none"))
  );
  std::result::Result::Ok(())
}

#[test]
fn a_destructuring_binds_each_place_its_default_and_its_rest() -> std::result::Result<(), Failure> {
  // Test: `const source = { a: 1, b: 2, list: [10, 20, 30, 40], extra: 5 }`; `const { a, b: renamed, missing = 7,
  // ...others } = source`; `const { list: [first, , third, ...tail] } = source`; then `let [, second = 9, gone = 8]
  // = [0, 5]`. The globals read a 1, renamed 2, missing 7, others { list: [10, 20, 30, 40], extra: 5 }, first 10,
  // third 30, tail [40], second 5 (its default unused) and gone 8.
  // Justification: the engine runs the JavaScript projection. A printer that dropped a rename would bind `b`, one
  // that lost a hole would shift every later element, one that lost a default would read `undefined`, and one that
  // lost a rest would leave `tail` and `others` unbound. The nested pattern and the object rest are two
  // declarations because Boa 0.21.1 keeps, in an object rest, a property bound by a nested pattern (its
  // `declaration_pattern.rs` adds the key to the excluded keys for a single name only), which ECMA-262 excludes; the
  // printed JavaScript is the language's, and this vector checks the printer, not that engine path.
  type Pattern = typewright::domain::ts_module::pattern::Pattern;
  let ident = typewright::domain::js_literal::js_ident::JsIdent::new;
  let number = crate::common::Expr::number;
  let name = |text: &str| -> std::result::Result<Pattern, Failure> {
    std::result::Result::Ok(Pattern::Name(ident(text)?.into()))
  };
  let property = |key: &str,
                  value: Pattern,
                  default: std::option::Option<crate::common::Expr>|
   -> std::result::Result<
    typewright::domain::ts_module::pattern_property::PatternProperty,
    Failure,
  > {
    std::result::Result::Ok(
      typewright::domain::ts_module::pattern_property::PatternProperty {
        key: typewright::domain::ts_module::member_name::MemberName::new(key)?,
        value,
        default,
      },
    )
  };
  let element = |value: Pattern, default: std::option::Option<crate::common::Expr>| {
    std::option::Option::Some(
      typewright::domain::ts_module::pattern_element::PatternElement { value, default },
    )
  };
  let object = typewright::domain::ts_module::destructuring::Destructuring::new(Pattern::Object {
    properties: std::vec![
      property("a", name("a")?, std::option::Option::None)?,
      property("b", name("renamed")?, std::option::Option::None)?,
      property(
        "missing",
        name("missing")?,
        std::option::Option::Some(number(7.0))
      )?,
    ],
    rest: std::option::Option::Some(ident("others")?.into()),
  })?;
  let nested = typewright::domain::ts_module::destructuring::Destructuring::new(Pattern::Object {
    properties: std::vec![property(
      "list",
      Pattern::Array {
        elements: std::vec![
          element(name("first")?, std::option::Option::None),
          std::option::Option::None,
          element(name("third")?, std::option::Option::None),
        ],
        rest: std::option::Option::Some(ident("tail")?.into()),
      },
      std::option::Option::None,
    )?,],
    rest: std::option::Option::None,
  })?;
  let array = typewright::domain::ts_module::destructuring::Destructuring::new(Pattern::Array {
    elements: std::vec![
      std::option::Option::None,
      element(name("second")?, std::option::Option::Some(number(9.0))),
      element(name("gone")?, std::option::Option::Some(number(8.0))),
    ],
    rest: std::option::Option::None,
  })?;
  let mut body = std::vec![
    crate::common::bind(
      "source",
      crate::common::Expr::object(std::vec![
        ("a", number(1.0)),
        ("b", number(2.0)),
        (
          "list",
          crate::common::Expr::array(std::vec![
            number(10.0),
            number(20.0),
            number(30.0),
            number(40.0)
          ])
        ),
        ("extra", number(5.0)),
      ])?,
    )?,
    crate::common::Stmt::ConstPattern {
      pattern: object,
      annotation: std::option::Option::None,
      init: crate::common::name("source")?,
    },
    crate::common::Stmt::ConstPattern {
      pattern: nested,
      annotation: std::option::Option::None,
      init: crate::common::name("source")?,
    },
    crate::common::Stmt::LetPattern {
      pattern: array,
      annotation: std::option::Option::None,
      init: crate::common::Expr::array(std::vec![number(0.0), number(5.0)]),
    },
  ];
  let read = [
    "a", "renamed", "missing", "others", "first", "third", "tail", "second", "gone",
  ];
  for local in read {
    body.push(crate::common::set_global(
      &std::format!("got_{local}"),
      crate::common::name(local)?,
    )?);
  }
  let globals: std::vec::Vec<std::string::String> = read
    .iter()
    .map(|local| std::format!("got_{local}"))
    .collect();
  let globals: std::vec::Vec<&str> = globals.iter().map(std::string::String::as_str).collect();
  let outcome = typewright_boa::run_session::run_session(&crate::common::session(
    body,
    std::vec![],
    &globals,
  )?)?;
  let values: std::vec::Vec<typewright::domain::vectors::read_value::ReadValue> = outcome
    .values
    .iter()
    .map(|read| read.value.clone())
    .collect();
  let json = typewright::domain::vectors::read_value::ReadValue::Json;
  std::assert_eq!(
    values,
    std::vec![
      json(serde_json::json!(1)),
      json(serde_json::json!(2)),
      json(serde_json::json!(7)),
      json(serde_json::json!({ "list": [10, 20, 30, 40], "extra": 5 })),
      json(serde_json::json!(10)),
      json(serde_json::json!(30)),
      json(serde_json::json!([40])),
      json(serde_json::json!(5)),
      json(serde_json::json!(8)),
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_spread_passes_each_value_of_its_iterable_in_order() -> std::result::Result<(), Failure> {
  // Test: `const xs = [1, 2]`; `const sum3 = (a, b, c) => { return a * 100 + b * 10 + c; }`; `sum3(...xs, 3)` is
  // 123 and `sum3(3, ...xs)` is 312; `[0, ...xs, ...xs]` is `[0, 1, 2, 1, 2]`; `new Pair(...xs)` for `class Pair {
  // constructor(a, b) { this.sum = a * 10 + b; } }` has `sum` 12.
  // Justification: the engine runs the JavaScript projection. A printer that dropped a `...` would pass the array
  // as one value (a NaN sum, a nested array); one that moved a spread would reorder the digits.
  let ident = typewright::domain::js_literal::js_ident::JsIdent::new;
  let member = |text: &str| typewright::domain::ts_module::member_name::MemberName::new(text);
  type Arg = typewright::domain::ts_module::argument::Argument;
  type Op = typewright::domain::ts_module::binary_op::BinaryOp;
  let number = crate::common::Expr::number;
  let times = |value, by| crate::common::Expr::binary(Op::Multiply, value, number(by));
  let plus = |left, right| crate::common::Expr::binary(Op::Add, left, right);
  let param =
    |text: &str| -> std::result::Result<typewright::domain::ts_module::binding::Binding, Failure> {
      std::result::Result::Ok(typewright::domain::ts_module::binding::Binding::untyped(
        ident(text)?,
      ))
    };
  let sum3 = crate::common::Expr::arrow(
    std::vec![param("a")?, param("b")?, param("c")?],
    std::option::Option::None,
    std::vec![crate::common::Stmt::Return(std::option::Option::Some(
      plus(
        plus(
          times(crate::common::name("a")?, 100.0),
          times(crate::common::name("b")?, 10.0)
        ),
        crate::common::name("c")?,
      )
    ))],
  );
  let pair = typewright::domain::ts_module::class_decl::ClassDecl::new(
    ident("Pair")?,
    std::option::Option::None,
    std::vec![],
    std::option::Option::Some(
      typewright::domain::ts_module::class_constructor::ClassConstructor {
        params: std::vec![param("a")?, param("b")?],
        super_args: std::option::Option::None,
        body: std::vec![crate::common::Stmt::Expression(
          crate::common::Expr::assign(
            typewright::domain::ts_module::reference::Reference::member(
              crate::common::Expr::This,
              member("sum")?,
            ),
            plus(
              times(crate::common::name("a")?, 10.0),
              crate::common::name("b")?
            ),
          )
        )],
      },
    ),
    std::vec![],
  )?;
  let xs = || -> std::result::Result<Arg, Failure> {
    std::result::Result::Ok(Arg::Spread(crate::common::name("xs")?))
  };
  let body = std::vec![
    crate::common::Stmt::Class(pair),
    crate::common::bind(
      "xs",
      crate::common::Expr::array(std::vec![number(1.0), number(2.0)])
    )?,
    crate::common::bind("sum3", sum3)?,
    crate::common::set_global(
      "front",
      crate::common::Expr::call_with(
        crate::common::name("sum3")?,
        std::vec![xs()?, Arg::Value(number(3.0))],
      ),
    )?,
    crate::common::set_global(
      "back",
      crate::common::Expr::call_with(
        crate::common::name("sum3")?,
        std::vec![Arg::Value(number(3.0)), xs()?],
      ),
    )?,
    crate::common::set_global(
      "items",
      crate::common::Expr::array_with(std::vec![Arg::Value(number(0.0)), xs()?, xs()?]),
    )?,
    crate::common::set_global(
      "pairSum",
      crate::common::Expr::member(
        crate::common::Expr::construct_with(crate::common::name("Pair")?, std::vec![xs()?]),
        member("sum")?,
      ),
    )?,
  ];
  let outcome = typewright_boa::run_session::run_session(&crate::common::session(
    body,
    std::vec![],
    &["front", "back", "items", "pairSum"],
  )?)?;
  let read = |index: usize| outcome.values[index].value.clone();
  std::assert_eq!(
    read(0),
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!(123))
  );
  std::assert_eq!(
    read(1),
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!(312))
  );
  std::assert_eq!(
    read(2),
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!([0, 1, 2, 1, 2]))
  );
  std::assert_eq!(
    read(3),
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!(12))
  );
  std::result::Result::Ok(())
}

#[test]
fn a_unicode_name_is_declared_written_and_read_by_its_text() -> std::result::Result<(), Failure> {
  // Test: `let größe = 2; größe = größe * 3;` and the global `got` set to `größe` reads 6.
  // Justification: the engine runs the JavaScript projection; a printer that wrote the name differently where it is
  // bound and where it is read (an escape in one place, a normalisation in another) would leave the read unbound
  // or reading another binding.
  let size = typewright::domain::js_literal::unicode_ident::UnicodeIdent::new("größe")?;
  let body = std::vec![
    crate::common::Stmt::Let {
      binding: typewright::domain::ts_module::binding::Binding::untyped(size.clone()),
      init: std::option::Option::Some(crate::common::Expr::number(2.0)),
    },
    crate::common::Stmt::Expression(crate::common::Expr::assign(
      typewright::domain::ts_module::reference::Reference::name(size.clone()),
      crate::common::Expr::binary(
        typewright::domain::ts_module::binary_op::BinaryOp::Multiply,
        crate::common::Expr::ident(size.clone()),
        crate::common::Expr::number(3.0),
      ),
    )),
    crate::common::set_global("got", crate::common::Expr::ident(size))?,
  ];
  let outcome = typewright_boa::run_session::run_session(&crate::common::session(
    body,
    std::vec![],
    &["got"],
  )?)?;
  let values: std::vec::Vec<typewright::domain::vectors::read_value::ReadValue> = outcome
    .values
    .iter()
    .map(|read| read.value.clone())
    .collect();
  std::assert_eq!(
    values,
    std::vec![typewright::domain::vectors::read_value::ReadValue::Json(
      serde_json::json!(6)
    )]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_match_runs_only_the_arm_selected_by_its_literal() -> std::result::Result<(), Failure> {
  // Test: select each literal and one unhandled value, observing the last write in each session.
  // Justification: fallthrough would overwrite the selected result. An empty arm must skip the fallback too.
  let mut vectors = std::vec::Vec::new();
  for (subject, expected) in [
    ("left", "first"),
    ("right", "second"),
    ("empty", "initial"),
    ("other", "fallback"),
  ] {
    let write = |text| crate::common::set_global("result", crate::common::text(text));
    let case = |label, body| typewright::domain::ts_module::switch_case::SwitchCase {
      test: crate::common::text(label),
      body,
    };
    let choice = crate::common::Stmt::Match {
      subject: crate::common::text(subject),
      arms: typewright::domain::ts_module::match_arms::MatchArms::new(
        std::vec![
          case("left", std::vec![write("first")?]),
          case("right", std::vec![write("second")?]),
          case("empty", std::vec![])
        ],
        Some(std::vec![write("fallback")?]),
      ),
    };
    let session = crate::common::session(
      std::vec![write("initial")?, choice],
      std::vec![],
      &["result"],
    )?;
    vectors.push(crate::common::round_trip::expecting(
      subject,
      session,
      std::vec![crate::common::round_trip::found(
        &["result"],
        serde_json::json!(expected)
      )?],
    ));
  }
  crate::common::round_trip::accept(vectors)
}

#[test]
fn a_nested_match_returns_or_resumes_its_enclosing_break() -> std::result::Result<(), Failure> {
  // Test: an inner return leaves the IIFE. An inner miss leaves only the outer switch.
  // Justification: both completions must skip the outer fallback, with different effects after the switch.
  let mut vectors = std::vec::Vec::new();
  for (mode, expected) in [("return", "initial"), ("miss", "resumed")] {
    let write = |text| crate::common::set_global("result", crate::common::text(text));
    let case = |label, body| typewright::domain::ts_module::switch_case::SwitchCase {
      test: crate::common::text(label),
      body,
    };
    let choice = |subject, cases, otherwise| crate::common::Stmt::Match {
      subject: crate::common::text(subject),
      arms: typewright::domain::ts_module::match_arms::MatchArms::new(cases, otherwise),
    };
    let inner = choice(
      mode,
      std::vec![case("return", std::vec![crate::common::Stmt::Return(None)])],
      None,
    );
    let outer = choice(
      "outer",
      std::vec![case("outer", std::vec![inner])],
      Some(std::vec![write("fell")?, crate::common::Stmt::Return(None)]),
    );
    let session = crate::common::session(
      std::vec![write("initial")?, outer, write("resumed")?],
      std::vec![],
      &["result"],
    )?;
    vectors.push(crate::common::round_trip::expecting(
      mode,
      session,
      std::vec![crate::common::round_trip::found(
        &["result"],
        serde_json::json!(expected)
      )?],
    ));
  }
  crate::common::round_trip::accept(vectors)
}
