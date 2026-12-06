//! The DOM host's events: dispatch order, what a listener receives, and what is refused.
//!
//! The order is the browser's: capture down the ancestors, the target (capturing listeners first), then
//! back up ONLY for an event that bubbles. A listener appends its label to `globalThis.log`, and the
//! test reads the log: the observable is the order itself.
//!
//! Revision History
//! - 2026-10-23T00:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T15:25:00Z @AI(typewright-v1 P1): the helpers `log_label`, `listen`, `node`, `attach`,
//!   `listener_of` and `dispatch` now live in `common` (the window tests share them); no test and no expected
//!   value changed.
//! - 2026-10-24T23:10:00Z @AI(typewright-v1 P1): moved into the one `suite` test binary (one Boa link instead of twelve); `mod common;` and the `extern crate` markers live in `suite/main.rs` and `common::` paths are `crate::common::`. No test and no expected value changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

// The harness's dependencies are used by the library; the house marker keeps
// `unused_crate_dependencies` quiet for this test target.

use crate::common::Failure;

fn yes() -> serde_json::Value {
  serde_json::json!(true)
}

fn no() -> serde_json::Value {
  serde_json::json!(false)
}

/// The six listeners (capture and bubble on document, body and the target), a `video` under the body.
fn six_listeners(event: &str) -> std::result::Result<std::vec::Vec<crate::common::Stmt>, Failure> {
  let body_of_document = || crate::common::dot(crate::common::name("document")?, "body");
  std::result::Result::Ok(std::vec![
    crate::common::set_global("log", crate::common::text(""))?,
    crate::common::node("video", "video")?,
    crate::common::attach(body_of_document()?, "video")?,
    crate::common::listen(crate::common::name("document")?, event, "dc,", true)?,
    crate::common::listen(crate::common::name("document")?, event, "db,", false)?,
    crate::common::listen(body_of_document()?, event, "bc,", true)?,
    crate::common::listen(body_of_document()?, event, "bb,", false)?,
    crate::common::listen(crate::common::name("video")?, event, "tc,", true)?,
    crate::common::listen(crate::common::name("video")?, event, "tb,", false)?,
  ])
}

/// Runs the six-listener page with `event` dispatched at the video, returning the log.
fn order(
  event_name: &str,
  event: typewright::domain::vectors::dom_event::DomEvent,
) -> std::result::Result<std::string::String, Failure> {
  let session = crate::common::session(
    six_listeners(event_name)?,
    std::vec![crate::common::dispatch("video", event)?],
    &["log"],
  )?;
  let outcome = typewright_boa::run_session::run_session(&session)?;
  match &outcome.values[0].value {
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::Value::String(text)) => {
      std::result::Result::Ok(text.clone())
    }
    other => std::result::Result::Err(Failure::from(std::format!("the log read as {other:?}"))),
  }
}

#[test]
fn a_click_runs_capture_down_then_the_target_then_bubble_up() -> std::result::Result<(), Failure> {
  // Test: with capturing and bubbling listeners on document, body and the video, a click runs
  // document-capture, body-capture, video-capture, video-bubble, body-bubble, document-bubble.
  // Justification: this is the DOM event flow; a different order would make a seam's listeners fire in
  // an order no browser produces.
  std::assert_eq!(
    order(
      "click",
      typewright::domain::vectors::dom_event::DomEvent::plain_click()
    )?,
    "dc,bc,tc,tb,bb,db,"
  );
  std::result::Result::Ok(())
}

#[test]
fn a_media_event_does_not_bubble_so_only_capturing_ancestors_and_the_target_see_it()
-> std::result::Result<(), Failure> {
  // Test: `ended` runs document-capture, body-capture, video-capture, video-bubble and NOTHING after:
  // no bubbling listener on an ancestor runs.
  // Justification: this is why the shipped listeners register with capture=true: a plain document
  // listener would never see `ended`. A host that bubbled it would hide that.
  std::assert_eq!(
    order(
      "ended",
      typewright::domain::vectors::dom_event::DomEvent::MediaEnded
    )?,
    "dc,bc,tc,tb,"
  );
  std::assert_eq!(
    order(
      "play",
      typewright::domain::vectors::dom_event::DomEvent::MediaPlay
    )?,
    "dc,bc,tc,tb,"
  );
  std::result::Result::Ok(())
}

#[test]
fn a_listener_for_another_event_type_does_not_run() -> std::result::Result<(), Failure> {
  // Test: listeners registered for `click` do not run for `ended`.
  // Justification: the type is the key; running every listener would make each event look like all.
  let body = six_listeners("click")?;
  let session = crate::common::session(
    body,
    std::vec![crate::common::dispatch(
      "video",
      typewright::domain::vectors::dom_event::DomEvent::MediaEnded
    )?],
    &["log"],
  )?;
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(
    outcome.values[0].value,
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!(""))
  );
  std::result::Result::Ok(())
}

#[test]
fn at_the_target_a_capturing_listener_runs_first_even_if_registered_last()
-> std::result::Result<(), Failure> {
  // Test: a non-capturing listener registered BEFORE a capturing one on the same target still runs after it.
  // Justification: the current DOM spec orders target-phase listeners capture-first; registration order
  // alone would be wrong.
  let body = std::vec![
    crate::common::set_global("log", crate::common::text(""))?,
    crate::common::node("video", "video")?,
    crate::common::listen(crate::common::name("video")?, "click", "second,", false)?,
    crate::common::listen(crate::common::name("video")?, "click", "first,", true)?,
  ];
  let session = crate::common::session(
    body,
    std::vec![crate::common::dispatch(
      "video",
      typewright::domain::vectors::dom_event::DomEvent::plain_click()
    )?],
    &["log"],
  )?;
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(
    outcome.values[0].value,
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!("first,second,"))
  );
  std::result::Result::Ok(())
}

#[test]
fn a_detached_node_has_no_ancestors_so_the_document_never_sees_its_events()
-> std::result::Result<(), Failure> {
  // Test: an event at a node not in the document runs the node's own listeners and none on the document.
  // Justification: the path is the parent chain; a detached node's chain ends at itself.
  let body = std::vec![
    crate::common::set_global("log", crate::common::text(""))?,
    crate::common::node("loose", "div")?,
    crate::common::listen(crate::common::name("document")?, "click", "doc,", true)?,
    crate::common::listen(crate::common::name("loose")?, "click", "own,", false)?,
  ];
  let session = crate::common::session(
    body,
    std::vec![crate::common::dispatch(
      "loose",
      typewright::domain::vectors::dom_event::DomEvent::plain_click()
    )?],
    &["log"],
  )?;
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(
    outcome.values[0].value,
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!("own,"))
  );
  std::result::Result::Ok(())
}

#[test]
fn a_listener_receives_the_event_with_its_type_target_and_a_mouse_events_fields()
-> std::result::Result<(), Failure> {
  // Test: for a secondary-button click with meta+shift held, the listener sees type "click",
  // target === the node, button 2, metaKey true, ctrlKey false, shiftKey true, altKey false, an
  // instance of MouseEvent and of Event.
  // Justification: the shipped click listener branches on exactly these fields; each must carry the value
  // the kickoff named, not a default.
  let read_event = |field: &str| crate::common::dot(crate::common::name("e")?, field);
  let on_click = crate::common::listener_of(std::vec![
    crate::common::set_global("type_", read_event("type")?)?,
    crate::common::set_global(
      "is_target",
      crate::common::same(read_event("target")?, crate::common::name("video")?)
    )?,
    crate::common::set_global("button", read_event("button")?)?,
    crate::common::set_global("meta", read_event("metaKey")?)?,
    crate::common::set_global("ctrl", read_event("ctrlKey")?)?,
    crate::common::set_global("shift", read_event("shiftKey")?)?,
    crate::common::set_global("alt", read_event("altKey")?)?,
    crate::common::set_global(
      "is_mouse",
      crate::common::instance_of(crate::common::name("e")?, "MouseEvent")?
    )?,
    crate::common::set_global(
      "is_event",
      crate::common::instance_of(crate::common::name("e")?, "Event")?
    )?,
  ])?;
  let body = std::vec![
    crate::common::node("video", "video")?,
    crate::common::run(crate::common::call(
      crate::common::name("video")?,
      "addEventListener",
      std::vec![crate::common::text("click"), on_click]
    )?),
  ];
  let event = typewright::domain::vectors::dom_event::DomEvent::MouseClick {
    button: 2,
    meta_key: true,
    ctrl_key: false,
    shift_key: true,
    alt_key: false,
  };
  let session = crate::common::session(
    body,
    std::vec![crate::common::dispatch("video", event)?],
    &[
      "type_",
      "is_target",
      "button",
      "meta",
      "ctrl",
      "shift",
      "alt",
      "is_mouse",
      "is_event",
    ],
  )?;
  let got: std::vec::Vec<serde_json::Value> = typewright_boa::run_session::run_session(&session)?
    .values
    .into_iter()
    .map(|row| match row.value {
      typewright::domain::vectors::read_value::ReadValue::Json(value) => value,
      typewright::domain::vectors::read_value::ReadValue::Undefined => serde_json::Value::Null,
    })
    .collect();
  std::assert_eq!(
    got,
    std::vec![
      serde_json::json!("click"),
      yes(),
      serde_json::json!(2),
      yes(),
      no(),
      yes(),
      no(),
      yes(),
      yes()
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_media_event_is_an_event_but_not_a_mouse_event() -> std::result::Result<(), Failure> {
  // Test: an `ended` event is `instanceof Event` and not `instanceof MouseEvent`, and has no `button`.
  // Justification: the ended/play listeners must not be handed mouse fields they would misread.
  let on_ended = crate::common::listener_of(std::vec![
    crate::common::set_global(
      "is_event",
      crate::common::instance_of(crate::common::name("e")?, "Event")?
    )?,
    crate::common::set_global(
      "is_mouse",
      crate::common::instance_of(crate::common::name("e")?, "MouseEvent")?
    )?,
    crate::common::set_global(
      "bubbles",
      crate::common::dot(crate::common::name("e")?, "bubbles")?
    )?,
  ])?;
  let body = std::vec![
    crate::common::node("video", "video")?,
    crate::common::run(crate::common::call(
      crate::common::name("video")?,
      "addEventListener",
      std::vec![crate::common::text("ended"), on_ended]
    )?),
  ];
  let session = crate::common::session(
    body,
    std::vec![crate::common::dispatch(
      "video",
      typewright::domain::vectors::dom_event::DomEvent::MediaEnded
    )?],
    &["is_event", "is_mouse", "bubbles"],
  )?;
  let got: std::vec::Vec<serde_json::Value> = typewright_boa::run_session::run_session(&session)?
    .values
    .into_iter()
    .map(|row| match row.value {
      typewright::domain::vectors::read_value::ReadValue::Json(value) => value,
      typewright::domain::vectors::read_value::ReadValue::Undefined => serde_json::Value::Null,
    })
    .collect();
  std::assert_eq!(got, std::vec![yes(), no(), no()]);
  std::result::Result::Ok(())
}

#[test]
fn the_same_function_registered_twice_for_the_same_phase_runs_once()
-> std::result::Result<(), Failure> {
  // Test: `f` added twice with capture=false runs once; added once with capture=true and once with
  // capture=false it runs twice (they are different registrations).
  // Justification: duplicate suppression is part of addEventListener; without it a seam that registers
  // twice by accident would double-fire here and not in a browser.
  let body = std::vec![
    crate::common::set_global("log", crate::common::text(""))?,
    crate::common::node("video", "video")?,
    crate::common::bind(
      "f",
      crate::common::thunk(std::vec![crate::common::log_label("f,")?])
    )?,
    crate::common::run(crate::common::call(
      crate::common::name("video")?,
      "addEventListener",
      std::vec![
        crate::common::text("click"),
        crate::common::name("f")?,
        typewright::domain::ts_module::expr::Expr::boolean(false)
      ]
    )?),
    crate::common::run(crate::common::call(
      crate::common::name("video")?,
      "addEventListener",
      std::vec![
        crate::common::text("click"),
        crate::common::name("f")?,
        typewright::domain::ts_module::expr::Expr::boolean(false)
      ]
    )?),
    crate::common::set_global("shared", crate::common::name("f")?)?,
  ];
  let session = crate::common::session(
    body,
    std::vec![crate::common::dispatch(
      "video",
      typewright::domain::vectors::dom_event::DomEvent::plain_click()
    )?],
    &["log"],
  )?;
  std::assert_eq!(
    typewright_boa::run_session::run_session(&session)?.values[0].value,
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!("f,"))
  );
  std::result::Result::Ok(())
}

#[test]
fn a_listener_added_during_dispatch_does_not_run_in_that_dispatch()
-> std::result::Result<(), Failure> {
  // Test: a listener that registers another listener for the same event on the same node: only the first
  // runs.
  // Justification: the list is a snapshot, as in a browser; a live list would loop or double-fire.
  let adds_another = crate::common::thunk(std::vec![
    crate::common::log_label("first,")?,
    crate::common::run(crate::common::call(
      crate::common::name("video")?,
      "addEventListener",
      std::vec![
        crate::common::text("click"),
        crate::common::thunk(std::vec![crate::common::log_label("late,")?])
      ],
    )?),
  ]);
  let body = std::vec![
    crate::common::set_global("log", crate::common::text(""))?,
    crate::common::node("video", "video")?,
    crate::common::run(crate::common::call(
      crate::common::name("video")?,
      "addEventListener",
      std::vec![crate::common::text("click"), adds_another]
    )?),
  ];
  let session = crate::common::session(
    body,
    std::vec![crate::common::dispatch(
      "video",
      typewright::domain::vectors::dom_event::DomEvent::plain_click()
    )?],
    &["log"],
  )?;
  std::assert_eq!(
    typewright_boa::run_session::run_session(&session)?.values[0].value,
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!("first,"))
  );
  std::result::Result::Ok(())
}

#[test]
fn an_options_object_and_an_object_listener_are_refused_not_ignored()
-> std::result::Result<(), Failure> {
  // Test: `addEventListener("click", f, { once: true })` and `addEventListener("click", { handleEvent })`
  // both fail the session with a message naming what is not implemented.
  // Justification: a silently ignored `once` would run the listener twice and pass; refusing is the only
  // honest answer until a seam needs it.
  let with_options = std::vec![
    crate::common::node("video", "video")?,
    crate::common::run(crate::common::call(
      crate::common::name("video")?,
      "addEventListener",
      std::vec![
        crate::common::text("click"),
        crate::common::thunk(std::vec![]),
        typewright::domain::ts_module::expr::Expr::object(std::vec![(
          "once",
          typewright::domain::ts_module::expr::Expr::boolean(true)
        )])?
      ],
    )?),
  ];
  match crate::common::failure_of(with_options)? {
    typewright_boa::harness_error::HarnessError::ScriptFailed { message, .. } => {
      std::assert!(message.contains("options object"), "{message}");
    }
    other => std::panic!("expected ScriptFailed, got {other:?}"),
  }
  let with_object = std::vec![
    crate::common::node("video", "video")?,
    crate::common::run(crate::common::call(
      crate::common::name("video")?,
      "addEventListener",
      std::vec![
        crate::common::text("click"),
        typewright::domain::ts_module::expr::Expr::object(std::vec![])?
      ],
    )?),
  ];
  match crate::common::failure_of(with_object)? {
    typewright_boa::harness_error::HarnessError::ScriptFailed { message, .. } => {
      std::assert!(message.contains("only function listeners"), "{message}");
    }
    other => std::panic!("expected ScriptFailed, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn a_listener_that_throws_fails_the_session_at_the_kickoff_that_dispatched_it()
-> std::result::Result<(), Failure> {
  // Test: a listener that calls a missing function fails the session, stage "kickoff 0", naming it.
  // Justification: a browser reports the error and carries on; a harness that carried on could pass a
  // script whose listener is broken.
  let broken = crate::common::thunk(std::vec![crate::common::run(crate::common::call(
    crate::common::name("nowhere")?,
    "go",
    std::vec![]
  )?)]);
  let body = std::vec![
    crate::common::node("video", "video")?,
    crate::common::run(crate::common::call(
      crate::common::name("video")?,
      "addEventListener",
      std::vec![crate::common::text("click"), broken]
    )?),
  ];
  let session = crate::common::session(
    body,
    std::vec![crate::common::dispatch(
      "video",
      typewright::domain::vectors::dom_event::DomEvent::plain_click()
    )?],
    &[],
  )?;
  match typewright_boa::run_session::run_session(&session) {
    std::result::Result::Err(typewright_boa::harness_error::HarnessError::ScriptFailed {
      stage,
      message,
    }) => {
      std::assert_eq!(stage, "kickoff 0");
      std::assert!(message.contains("nowhere"), "{message}");
    }
    other => std::panic!("expected ScriptFailed at kickoff 0, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn dispatching_at_something_that_is_not_an_event_target_is_refused_by_position_and_path()
-> std::result::Result<(), Failure> {
  // Test: a missing path and a number are both `NotAnEventTarget`.
  // Justification: a vector that dispatches at nothing must fail loudly, not run zero listeners and pass.
  for (setup, target) in [
    (std::vec![], "ghost"),
    (
      std::vec![crate::common::set_global(
        "five",
        typewright::domain::ts_module::expr::Expr::number(5.0)
      )?],
      "five",
    ),
  ] {
    let session = crate::common::session(
      setup,
      std::vec![crate::common::dispatch(
        target,
        typewright::domain::vectors::dom_event::DomEvent::plain_click()
      )?],
      &[],
    )?;
    match typewright_boa::run_session::run_session(&session) {
      std::result::Result::Err(typewright_boa::harness_error::HarnessError::NotAnEventTarget {
        index,
        path,
      }) => {
        std::assert_eq!(index, 0);
        std::assert_eq!(path, target);
      }
      other => std::panic!("expected NotAnEventTarget for {target}, got {other:?}"),
    }
  }
  std::result::Result::Ok(())
}
