//! Timers through the one Boa harness: `setTimeout`, `setInterval`, `clearTimeout`, `clearInterval`, and the
//! `AdvanceTime` kickoff that moves virtual time.
//!
//! Virtual time never moves on its own: a timer runs only when a vector advances time to or past it, so each
//! test names exactly how much time passes. Every script is a `TsModule` the generator printed (built from
//! the model by the helpers in `common`); nothing here is hand-written JavaScript. Behaviour is read back
//! through globals the script sets, mostly a `log` string the callbacks append to, which makes the ORDER the
//! timers ran in visible.
//!
//! Revision History
//! - 2026-10-24T05:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:10:00Z @AI(typewright-v1 P1): moved into the one `suite` test binary (one Boa link instead of twelve); `mod common;` and the `extern crate` markers live in `suite/main.rs` and `common::` paths are `crate::common::`. No test and no expected value changed.
//! - 2026-10-25T08:20:00Z @AI(typewright-v1 P1): the firing limit is 1,000 (the owner's ruling): the ONE pinned assertion that changed is the number in `an_interval_over_a_long_span_hits_the_firing_limit` ("more than 10000" to "more than 1000"); and a new boundary test, `exactly_the_limit_of_callbacks_runs_and_one_more_fails`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

// The harness's dependencies are used by the library; the house marker keeps
// `unused_crate_dependencies` quiet for this test target.

type Failure = crate::common::Failure;
type Expr = crate::common::Expr;
type Stmt = crate::common::Stmt;
type Kickoff = typewright::domain::vectors::kickoff::Kickoff;

/// `globalThis.<property>` as an expression.
fn at(property: &str) -> Result<Expr, Failure> {
  crate::common::dot(crate::common::name("globalThis")?, property)
}

/// `globalThis.log = globalThis.log + '<text>';`
fn append(text: &str) -> Result<Stmt, Failure> {
  crate::common::set_global(
    "log",
    Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::Add,
      at("log")?,
      crate::common::text(text),
    ),
  )
}

/// `setTimeout(() => { body }, delay);`
fn after(delay: f64, body: Vec<Stmt>) -> Result<Stmt, Failure> {
  Ok(crate::common::run(Expr::call(
    crate::common::name("setTimeout")?,
    vec![crate::common::thunk(body), Expr::number(delay)],
  )))
}

/// A kickoff that advances virtual time by `millis`.
fn advance(millis: u64) -> Kickoff {
  Kickoff::AdvanceTime { millis }
}

/// Runs a script that starts with `log = ''`, then `body`, then the kickoffs, and returns `log`.
fn log_after(body: Vec<Stmt>, kickoffs: Vec<Kickoff>) -> Result<String, Failure> {
  let mut all = vec![crate::common::set_global("log", crate::common::text(""))?];
  all.extend(body);
  let session = crate::common::session(all, kickoffs, &["log"])?;
  let outcome = typewright_boa::run_session::run_session(&session)?;
  match &outcome.values[0].value {
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::Value::String(text)) => {
      Ok(text.clone())
    }
    other => Err(Failure::from(std::format!("`log` read as {other:?}"))),
  }
}

/// The failure a session ends in.
fn failure(
  session: &typewright::domain::vectors::script_session::ScriptSession,
) -> Result<typewright_boa::harness_error::HarnessError, Failure> {
  match typewright_boa::run_session::run_session(session) {
    Err(error) => Ok(error),
    Ok(outcome) => Err(Failure::from(std::format!(
      "expected a failure, got {outcome:?}"
    ))),
  }
}

#[test]
fn a_timeout_fires_only_when_time_reaches_it() -> Result<(), Failure> {
  // Test: a 10 ms timeout has not run after 9 ms and has after 10 (9 then 1 more).
  // Justification: the span is inclusive at its end and the timer is due at its absolute time; an off-by-one
  // would fire a timer a millisecond early or late.
  std::assert_eq!(
    log_after(vec![after(10.0, vec![append("a")?])?], vec![advance(9)])?,
    ""
  );
  std::assert_eq!(
    log_after(
      vec![after(10.0, vec![append("a")?])?],
      vec![advance(9), advance(1)]
    )?,
    "a"
  );
  Ok(())
}

#[test]
fn a_zero_delay_timeout_runs_at_advance_zero_and_never_without_it() -> Result<(), Failure> {
  // Test: `setTimeout(f, 0)` has not run when the script finishes loading, and runs on `AdvanceTime(0)`.
  // Justification: time never moves by itself, so a vector says exactly which timers run; a host that ran
  // zero-delay timers at load would run them before the vector's first step.
  std::assert_eq!(
    log_after(vec![after(0.0, vec![append("z")?])?], vec![])?,
    ""
  );
  std::assert_eq!(
    log_after(vec![after(0.0, vec![append("z")?])?], vec![advance(0)])?,
    "z"
  );
  Ok(())
}

#[test]
fn a_negative_or_nan_delay_is_zero() -> Result<(), Failure> {
  // Test: delays of -5 and NaN both run on `AdvanceTime(0)`.
  // Justification: the delay converts as WebIDL's `long` (NaN is 0) and a negative delay is 0, so neither
  // is a timer that can never run.
  let body = vec![
    after(-5.0, vec![append("n")?])?,
    after(f64::NAN, vec![append("n")?])?,
  ];
  std::assert_eq!(log_after(body, vec![advance(0)])?, "nn");
  Ok(())
}

#[test]
fn timers_run_in_due_order_and_ties_in_creation_order() -> Result<(), Failure> {
  // Test: timers set as (5 ms 'b'), (1 ms 'a'), (5 ms 'c') run a, b, c.
  // Justification: the earliest due time runs first and equal delays run in the order they were set, which
  // is the order a browser runs them in.
  let body = vec![
    after(5.0, vec![append("b")?])?,
    after(1.0, vec![append("a")?])?,
    after(5.0, vec![append("c")?])?,
  ];
  std::assert_eq!(log_after(body, vec![advance(10)])?, "abc");
  Ok(())
}

#[test]
fn an_interval_repeats_every_period_and_a_callback_can_clear_itself() -> Result<(), Failure> {
  // Test: a 10 ms interval runs at 10, 20 and 30 within 35 ms; and one that clears itself on its third run
  // stops there however long time advances.
  // Justification: the interval is rescheduled one period on; the table is written BEFORE the callback runs,
  // so a callback that clears its own id removes the row that was just rescheduled.
  let count = |body_extra: Vec<Stmt>| -> Result<Vec<Stmt>, Failure> {
    let mut body = vec![crate::common::set_global(
      "log",
      Expr::binary(
        typewright::domain::ts_module::binary_op::BinaryOp::Add,
        at("log")?,
        crate::common::text("x"),
      ),
    )?];
    body.extend(body_extra);
    Ok(body)
  };
  let plain = vec![crate::common::run(Expr::call(
    crate::common::name("setInterval")?,
    vec![crate::common::thunk(count(vec![])?), Expr::number(10.0)],
  ))];
  std::assert_eq!(log_after(plain, vec![advance(35)])?, "xxx");
  // `const id = setInterval(() => { log += 'x'; if (log === 'xxx') clearInterval(id); }, 10);`
  let stop_at_three = Stmt::If {
    test: crate::common::same(at("log")?, crate::common::text("xxx")),
    consequent: vec![crate::common::run(Expr::call(
      crate::common::name("clearInterval")?,
      vec![crate::common::name("id")?],
    ))],
    alternate: None,
  };
  let cleared = vec![crate::common::bind(
    "id",
    Expr::call(
      crate::common::name("setInterval")?,
      vec![
        crate::common::thunk(count(vec![stop_at_three])?),
        Expr::number(10.0),
      ],
    ),
  )?];
  std::assert_eq!(log_after(cleared, vec![advance(100)])?, "xxx");
  Ok(())
}

#[test]
fn clear_timeout_cancels_a_pending_timer() -> Result<(), Failure> {
  // Test: a timer cleared before its time never runs, while a sibling that was not cleared does.
  // Justification: `clearTimeout(id)` removes exactly that id.
  let body = vec![
    crate::common::bind(
      "id",
      Expr::call(
        crate::common::name("setTimeout")?,
        vec![crate::common::thunk(vec![append("x")?]), Expr::number(5.0)],
      ),
    )?,
    after(6.0, vec![append("y")?])?,
    crate::common::run(Expr::call(
      crate::common::name("clearTimeout")?,
      vec![crate::common::name("id")?],
    )),
  ];
  std::assert_eq!(log_after(body, vec![advance(10)])?, "y");
  Ok(())
}

#[test]
fn clear_timeout_and_clear_interval_are_one_id_space() -> Result<(), Failure> {
  // Test: `clearInterval` clears a timeout and `clearTimeout` clears an interval.
  // Justification: the standard gives them one list of active timers; a host that kept two lists would run a
  // timer the script believed it had cleared.
  let body = vec![
    crate::common::bind(
      "t",
      Expr::call(
        crate::common::name("setTimeout")?,
        vec![crate::common::thunk(vec![append("t")?]), Expr::number(1.0)],
      ),
    )?,
    crate::common::bind(
      "i",
      Expr::call(
        crate::common::name("setInterval")?,
        vec![crate::common::thunk(vec![append("i")?]), Expr::number(1.0)],
      ),
    )?,
    crate::common::run(Expr::call(
      crate::common::name("clearInterval")?,
      vec![crate::common::name("t")?],
    )),
    crate::common::run(Expr::call(
      crate::common::name("clearTimeout")?,
      vec![crate::common::name("i")?],
    )),
  ];
  std::assert_eq!(log_after(body, vec![advance(5)])?, "");
  Ok(())
}

#[test]
fn the_ids_are_one_sequence_shared_by_timeouts_and_intervals() -> Result<(), Failure> {
  // Test: a timeout, an interval and a timeout are given ids 1, 2 and 3.
  // Justification: ids come from one counter; the first is 1 (not 0, which `clearTimeout` treats as no timer).
  let make = |name: &str, function: &str| -> Result<Stmt, Failure> {
    crate::common::set_global(
      name,
      Expr::call(
        crate::common::name(function)?,
        vec![crate::common::thunk(vec![]), Expr::number(1.0)],
      ),
    )
  };
  let values = crate::common::values(
    vec![
      make("a", "setTimeout")?,
      make("b", "setInterval")?,
      make("c", "setTimeout")?,
    ],
    &["a", "b", "c"],
  )?;
  std::assert_eq!(
    values,
    [
      serde_json::json!(1),
      serde_json::json!(2),
      serde_json::json!(3)
    ]
  );
  Ok(())
}

#[test]
fn extra_arguments_reach_the_callback() -> Result<(), Failure> {
  // Test: `setTimeout((a, b) => { got = a + b }, 1, 'x', 'y')` stores `xy`.
  // Justification: the arguments after the delay are kept with the timer and passed to the callback.
  let callback = Expr::arrow(
    vec![
      typewright::domain::ts_module::binding::Binding::untyped(crate::common::ident("a")?),
      typewright::domain::ts_module::binding::Binding::untyped(crate::common::ident("b")?),
    ],
    None,
    vec![crate::common::set_global(
      "got",
      Expr::binary(
        typewright::domain::ts_module::binary_op::BinaryOp::Add,
        crate::common::name("a")?,
        crate::common::name("b")?,
      ),
    )?],
  );
  let mut session = crate::common::session(
    vec![crate::common::run(Expr::call(
      crate::common::name("setTimeout")?,
      vec![
        callback,
        Expr::number(1.0),
        crate::common::text("x"),
        crate::common::text("y"),
      ],
    ))],
    vec![advance(1)],
    &["got"],
  )?;
  session.reads = vec![crate::common::path("got")?];
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(
    outcome.values[0].value,
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!("xy"))
  );
  Ok(())
}

#[test]
fn date_now_moves_with_virtual_time() -> Result<(), Failure> {
  // Test: `Date.now()` read at load, in a 50 ms timer and in an 80 ms timer differs by exactly 50 and 80.
  // Justification: the virtual clock is the one source of time, so a script that measures elapsed time
  // across timers sees the time the vector advanced, not a frozen clock.
  let now = || crate::common::call(crate::common::name("Date")?, "now", vec![]);
  let session = crate::common::session(
    vec![
      crate::common::set_global("t0", now()?)?,
      after(50.0, vec![crate::common::set_global("t1", now()?)?])?,
      after(80.0, vec![crate::common::set_global("t2", now()?)?])?,
    ],
    vec![advance(100)],
    &["t0", "t1", "t2"],
  )?;
  let outcome = typewright_boa::run_session::run_session(&session)?;
  let number = |index: usize| -> Result<f64, Failure> {
    match &outcome.values[index].value {
      typewright::domain::vectors::read_value::ReadValue::Json(value) => {
        value.as_f64().ok_or_else(|| Failure::from("not a number"))
      }
      other => Err(Failure::from(std::format!("read {other:?}"))),
    }
  };
  std::assert_eq!(number(1)? - number(0)?, 50.0);
  std::assert_eq!(number(2)? - number(0)?, 80.0);
  Ok(())
}

#[test]
fn a_timer_created_in_a_callback_runs_in_the_same_span_only_if_it_falls_due_in_it()
-> Result<(), Failure> {
  // Test: a 10 ms timer that sets a 5 ms timer runs the inner one when 15 ms pass, not when 14 do.
  // Justification: the new timer is due at (10 + 5) = 15, an absolute time; the span is processed until
  // nothing more is due by its end.
  let body = || -> Result<Vec<Stmt>, Failure> {
    Ok(vec![after(
      10.0,
      vec![append("a")?, after(5.0, vec![append("b")?])?],
    )?])
  };
  std::assert_eq!(log_after(body()?, vec![advance(15)])?, "ab");
  std::assert_eq!(log_after(body()?, vec![advance(14)])?, "a");
  Ok(())
}

#[test]
fn promise_jobs_run_between_timers() -> Result<(), Failure> {
  // Test: a timer that queues a microtask has it run BEFORE the next timer due at the same time.
  // Justification: the microtask checkpoint follows each timer task; a host that drained jobs only at the
  // end of the span would let the second timer read state the first one's promise had not yet set.
  let queue = crate::common::run(crate::common::call(
    crate::common::call(crate::common::name("Promise")?, "resolve", vec![])?,
    "then",
    vec![crate::common::thunk(vec![crate::common::set_global(
      "m",
      Expr::number(1.0),
    )?])],
  )?);
  let body = vec![
    after(5.0, vec![queue])?,
    after(5.0, vec![crate::common::set_global("seen", at("m")?)?])?,
  ];
  let session = crate::common::session(body, vec![advance(5)], &["seen"])?;
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(
    outcome.values[0].value,
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!(1))
  );
  Ok(())
}

#[test]
fn a_throwing_timer_fails_the_session_at_its_kickoff() -> Result<(), Failure> {
  // Test: a timer whose callback reads a member of `null` fails the session at stage `kickoff 0` with the
  // TypeError.
  // Justification: a callback that throws is a failed run, never a swallowed one, and the stage names the
  // step that advanced time.
  let throws = vec![crate::common::run(crate::common::dot(Expr::null(), "x")?)];
  let session = crate::common::session(vec![after(1.0, throws)?], vec![advance(1)], &[])?;
  match failure(&session)? {
    typewright_boa::harness_error::HarnessError::ScriptFailed { stage, message } => {
      std::assert_eq!(stage, "kickoff 0");
      std::assert!(message.contains("TypeError"), "{message}");
    }
    other => std::panic!("expected ScriptFailed, got {other:?}"),
  }
  Ok(())
}

#[test]
fn a_string_callback_is_refused_as_a_code_sink() -> Result<(), Failure> {
  // Test: `setTimeout('x', 1)` fails the session, saying the callback must be a function.
  // Justification: a string would be evaluated as script, which this host does not bind (no script text is
  // evaluated to drive a run); coercing it would run code the vector never declared.
  let session = crate::common::session(
    vec![crate::common::run(Expr::call(
      crate::common::name("setTimeout")?,
      vec![crate::common::text("x"), Expr::number(1.0)],
    ))],
    vec![],
    &[],
  )?;
  match failure(&session)? {
    typewright_boa::harness_error::HarnessError::ScriptFailed { message, .. } => {
      std::assert!(message.contains("must be a function"), "{message}");
    }
    other => std::panic!("expected ScriptFailed, got {other:?}"),
  }
  Ok(())
}

#[test]
fn an_interval_over_a_long_span_hits_the_firing_limit() -> Result<(), Failure> {
  // Test: `setInterval(f, 0)` (clamped to 1 ms) over a million milliseconds fails the session, naming the
  // limit.
  // Justification: an interval over a long span is an unbounded loop in virtual time; the cap turns it into
  // an error that names itself instead of a hang.
  let session = crate::common::session(
    vec![crate::common::run(Expr::call(
      crate::common::name("setInterval")?,
      vec![crate::common::thunk(vec![]), Expr::number(0.0)],
    ))],
    vec![advance(1_000_000)],
    &[],
  )?;
  match failure(&session)? {
    typewright_boa::harness_error::HarnessError::ScriptFailed { stage, message } => {
      std::assert_eq!(stage, "kickoff 0");
      std::assert!(
        message.contains("more than 1000 timer callbacks"),
        "{message}"
      );
    }
    other => std::panic!("expected ScriptFailed, got {other:?}"),
  }
  Ok(())
}

#[test]
fn advancing_time_with_no_timers_is_fine() -> Result<(), Failure> {
  // Test: `AdvanceTime(10)` on a session with no timers succeeds and changes nothing.
  // Justification: advancing time is always legal; a vector may advance past the end of every timer.
  std::assert_eq!(log_after(vec![], vec![advance(10)])?, "");
  Ok(())
}

#[test]
fn a_timer_set_for_a_later_time_than_any_advance_is_never_run_and_is_not_an_error()
-> Result<(), Failure> {
  // Test: a 100 ms timer with only 50 ms advanced does not run, and the session still succeeds.
  // Justification: an unfired timer at the end of a run is a page closed first, not a failure.
  std::assert_eq!(
    log_after(vec![after(100.0, vec![append("a")?])?], vec![advance(50)])?,
    ""
  );
  Ok(())
}

#[test]
fn a_timer_session_run_twice_gives_equal_outcomes() -> Result<(), Failure> {
  // Test: a session with timers, an interval and a clear gives two equal outcomes.
  // Justification: determinism (N_BOOK Code Generation :535-537): timers add no source of variation.
  let build = || -> Result<_, Failure> {
    crate::common::session(
      vec![
        crate::common::set_global("log", crate::common::text(""))?,
        after(5.0, vec![append("a")?])?,
        crate::common::run(Expr::call(
          crate::common::name("setInterval")?,
          vec![crate::common::thunk(vec![append("i")?]), Expr::number(3.0)],
        )),
      ],
      vec![advance(20)],
      &["log"],
    )
  };
  std::assert_eq!(
    typewright_boa::run_session::run_session(&build()?)?,
    typewright_boa::run_session::run_session(&build()?)?
  );
  Ok(())
}

#[test]
fn an_object_that_is_not_a_function_is_refused_too() -> Result<(), Failure> {
  // Test: `setTimeout({}, 1)` fails the session like a string does.
  // Justification: the refusal is for anything that is not callable, not only for strings; an object
  // accepted here would fail later, inside `AdvanceTime`, far from the call that made it.
  let session = crate::common::session(
    vec![crate::common::run(Expr::call(
      crate::common::name("setTimeout")?,
      vec![Expr::object(vec![])?, Expr::number(1.0)],
    ))],
    vec![],
    &[],
  )?;
  match failure(&session)? {
    typewright_boa::harness_error::HarnessError::ScriptFailed { stage, message } => {
      std::assert_eq!(stage, "artifact");
      std::assert!(message.contains("must be a function"), "{message}");
    }
    other => std::panic!("expected ScriptFailed, got {other:?}"),
  }
  Ok(())
}

#[test]
fn an_interval_of_zero_runs_at_once_and_then_once_per_millisecond() -> Result<(), Failure> {
  // Test: `setInterval(f, 0)` runs four times in 3 ms: at 0, 1, 2 and 3.
  // Justification: the FIRST run is due after the delay, which is 0, so it runs at once; the PERIOD is at
  // least 1 ms, because a period of 0 would never let virtual time advance. Without the clamp this is an
  // unbounded loop at one instant that only the firing limit stops.
  let body = vec![crate::common::run(Expr::call(
    crate::common::name("setInterval")?,
    vec![crate::common::thunk(vec![append("x")?]), Expr::number(0.0)],
  ))];
  std::assert_eq!(log_after(body, vec![advance(3)])?, "xxxx");
  Ok(())
}

#[test]
fn ids_do_not_skip_when_an_interval_reschedules() -> Result<(), Failure> {
  // Test: after an interval (id 1) has run three times, a timer created next gets id 2.
  // Justification: a reschedule changes a timer's creation ORDER, never the id counter; the two are kept
  // apart so ids stay 1, 2, 3, ... whatever has run.
  let session = crate::common::session(
    vec![
      crate::common::run(Expr::call(
        crate::common::name("setInterval")?,
        vec![crate::common::thunk(vec![]), Expr::number(1.0)],
      )),
      crate::common::set_global(
        "make",
        crate::common::thunk(vec![crate::common::set_global(
          "second",
          Expr::call(
            crate::common::name("setTimeout")?,
            vec![crate::common::thunk(vec![]), Expr::number(1.0)],
          ),
        )?]),
      )?,
    ],
    vec![
      advance(3),
      Kickoff::Call {
        path: crate::common::path("make")?,
        args: vec![],
      },
    ],
    &["second"],
  )?;
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(
    outcome.values[0].value,
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!(2))
  );
  Ok(())
}

#[test]
fn time_advances_to_the_target_even_when_nothing_is_due() -> Result<(), Failure> {
  // Test: after `AdvanceTime(100)` with no timers, a function called next reads `Date.now()` exactly 100 ms
  // after the load-time reading.
  // Justification: the clock moves to the end of the span whether or not a timer fell due in it; a host that
  // moved it only when a timer ran would freeze `Date.now()` across a quiet span.
  let now = || crate::common::call(crate::common::name("Date")?, "now", vec![]);
  let session = crate::common::session(
    vec![
      crate::common::set_global("t0", now()?)?,
      crate::common::set_global(
        "stamp",
        crate::common::thunk(vec![crate::common::set_global("t1", now()?)?]),
      )?,
    ],
    vec![
      advance(100),
      Kickoff::Call {
        path: crate::common::path("stamp")?,
        args: vec![],
      },
    ],
    &["t0", "t1"],
  )?;
  let outcome = typewright_boa::run_session::run_session(&session)?;
  let number = |index: usize| -> Result<f64, Failure> {
    match &outcome.values[index].value {
      typewright::domain::vectors::read_value::ReadValue::Json(value) => {
        value.as_f64().ok_or_else(|| Failure::from("not a number"))
      }
      other => Err(Failure::from(std::format!("read {other:?}"))),
    }
  };
  std::assert_eq!(number(1)? - number(0)?, 100.0);
  Ok(())
}

#[test]
fn exactly_the_limit_of_callbacks_runs_and_one_more_fails() -> Result<(), Failure> {
  // Test: `setInterval(f, 1)` over 1000 ms runs its callback 1000 times (the limit) and the session passes;
  // over 1001 ms it would run 1001 and fails, naming the limit.
  // Justification: the cap is "MORE than 1000", so 1000 is allowed and 1001 is not. The long-span test above
  // cannot see which side of the boundary the comparison sits on (it overshoots by a factor of a thousand), so
  // a `>=` or an off-by-one in the cap passed it.
  let interval = |millis: u64| -> Result<_, Failure> {
    crate::common::session(
      vec![
        crate::common::set_global("log", crate::common::text(""))?,
        crate::common::run(Expr::call(
          crate::common::name("setInterval")?,
          vec![crate::common::thunk(vec![append("x")?]), Expr::number(1.0)],
        )),
      ],
      vec![advance(millis)],
      &["log"],
    )
  };
  let outcome = typewright_boa::run_session::run_session(&interval(1000)?)?;
  std::assert_eq!(
    outcome.values[0].value,
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::Value::String(
      "x".repeat(1000)
    ))
  );
  match failure(&interval(1001)?)? {
    typewright_boa::harness_error::HarnessError::ScriptFailed { message, .. } => {
      std::assert!(
        message.contains("more than 1000 timer callbacks"),
        "{message}"
      );
    }
    other => std::panic!("expected ScriptFailed, got {other:?}"),
  }
  Ok(())
}
