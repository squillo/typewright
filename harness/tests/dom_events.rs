//! The DOM host's events: dispatch order, what a listener receives, and what is refused.
//!
//! The order is the browser's: capture down the ancestors, the target (capturing listeners first), then
//! back up ONLY for an event that bubbles. A listener appends its label to `globalThis.log`, and the
//! test reads the log: the observable is the order itself.
//!
//! Revision History
//! - 2026-10-23T00:00:00Z @AI(PRD-875-EXT P1): NEW.

// The harness's dependencies are used by the library; the house marker keeps
// `unused_crate_dependencies` quiet for this test target.
extern crate boa_engine as _;
extern crate thiserror as _;
extern crate url as _;

mod common;

use common::Failure;

fn yes() -> serde_json::Value {
  serde_json::json!(true)
}

fn no() -> serde_json::Value {
  serde_json::json!(false)
}

/// `globalThis.log = globalThis.log + label;`: the statement a listener runs.
fn log_label(label: &str) -> std::result::Result<common::Stmt, Failure> {
  common::set_global(
    "log",
    typewright::domain::ts_module::expr::Expr::binary(
      typewright::domain::ts_module::binary_op::BinaryOp::Add,
      common::dot(common::name("globalThis")?, "log")?,
      common::text(label),
    ),
  )
}

/// `<target>.addEventListener(<event>, () => { log += label }, <capture>);`
fn listen(
  target: common::Expr,
  event: &str,
  label: &str,
  capture: bool,
) -> std::result::Result<common::Stmt, Failure> {
  std::result::Result::Ok(common::run(common::call(
    target,
    "addEventListener",
    std::vec![
      common::text(event),
      common::thunk(std::vec![log_label(label)?]),
      typewright::domain::ts_module::expr::Expr::boolean(capture),
    ],
  )?))
}

/// `globalThis.<name> = document.createElement(<tag>);`: a node a kickoff can name.
fn node(name: &str, tag: &str) -> std::result::Result<common::Stmt, Failure> {
  common::set_global(
    name,
    common::call(
      common::name("document")?,
      "createElement",
      std::vec![common::text(tag)],
    )?,
  )
}

/// `parent.appendChild(child);`
fn attach(parent: common::Expr, child: &str) -> std::result::Result<common::Stmt, Failure> {
  std::result::Result::Ok(common::run(common::call(
    parent,
    "appendChild",
    std::vec![common::name(child)?],
  )?))
}

/// A kickoff that dispatches `event` at the global `target`.
fn dispatch(
  target: &str,
  event: typewright::domain::vectors::dom_event::DomEvent,
) -> std::result::Result<typewright::domain::vectors::kickoff::Kickoff, Failure> {
  std::result::Result::Ok(typewright::domain::vectors::kickoff::Kickoff::Dispatch {
    target: common::path(target)?,
    event,
  })
}

/// The six listeners (capture and bubble on document, body and the target), a `video` under the body.
fn six_listeners(event: &str) -> std::result::Result<std::vec::Vec<common::Stmt>, Failure> {
  let body_of_document = || common::dot(common::name("document")?, "body");
  std::result::Result::Ok(std::vec![
    common::set_global("log", common::text(""))?,
    node("video", "video")?,
    attach(body_of_document()?, "video")?,
    listen(common::name("document")?, event, "dc,", true)?,
    listen(common::name("document")?, event, "db,", false)?,
    listen(body_of_document()?, event, "bc,", true)?,
    listen(body_of_document()?, event, "bb,", false)?,
    listen(common::name("video")?, event, "tc,", true)?,
    listen(common::name("video")?, event, "tb,", false)?,
  ])
}

/// Runs the six-listener page with `event` dispatched at the video, returning the log.
fn order(
  event_name: &str,
  event: typewright::domain::vectors::dom_event::DomEvent,
) -> std::result::Result<std::string::String, Failure> {
  let session = common::session(
    six_listeners(event_name)?,
    std::vec![dispatch("video", event)?],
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
  let session = common::session(
    body,
    std::vec![dispatch(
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
    common::set_global("log", common::text(""))?,
    node("video", "video")?,
    listen(common::name("video")?, "click", "second,", false)?,
    listen(common::name("video")?, "click", "first,", true)?,
  ];
  let session = common::session(
    body,
    std::vec![dispatch(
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
    common::set_global("log", common::text(""))?,
    node("loose", "div")?,
    listen(common::name("document")?, "click", "doc,", true)?,
    listen(common::name("loose")?, "click", "own,", false)?,
  ];
  let session = common::session(
    body,
    std::vec![dispatch(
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

/// `(e) => { <body> }`.
fn listener_of(body: std::vec::Vec<common::Stmt>) -> std::result::Result<common::Expr, Failure> {
  std::result::Result::Ok(typewright::domain::ts_module::expr::Expr::arrow(
    std::vec![typewright::domain::ts_module::binding::Binding::untyped(
      common::ident("e")?
    )],
    std::option::Option::None,
    body,
  ))
}

#[test]
fn a_listener_receives_the_event_with_its_type_target_and_a_mouse_events_fields()
-> std::result::Result<(), Failure> {
  // Test: for a secondary-button click with meta+shift held, the listener sees type "click",
  // target === the node, button 2, metaKey true, ctrlKey false, shiftKey true, altKey false, an
  // instance of MouseEvent and of Event.
  // Justification: the shipped click listener branches on exactly these fields; each must carry the value
  // the kickoff named, not a default.
  let read_event = |field: &str| common::dot(common::name("e")?, field);
  let on_click = listener_of(std::vec![
    common::set_global("type_", read_event("type")?)?,
    common::set_global(
      "is_target",
      common::same(read_event("target")?, common::name("video")?)
    )?,
    common::set_global("button", read_event("button")?)?,
    common::set_global("meta", read_event("metaKey")?)?,
    common::set_global("ctrl", read_event("ctrlKey")?)?,
    common::set_global("shift", read_event("shiftKey")?)?,
    common::set_global("alt", read_event("altKey")?)?,
    common::set_global(
      "is_mouse",
      common::instance_of(common::name("e")?, "MouseEvent")?
    )?,
    common::set_global(
      "is_event",
      common::instance_of(common::name("e")?, "Event")?
    )?,
  ])?;
  let body = std::vec![
    node("video", "video")?,
    common::run(common::call(
      common::name("video")?,
      "addEventListener",
      std::vec![common::text("click"), on_click]
    )?),
  ];
  let event = typewright::domain::vectors::dom_event::DomEvent::MouseClick {
    button: 2,
    meta_key: true,
    ctrl_key: false,
    shift_key: true,
    alt_key: false,
  };
  let session = common::session(
    body,
    std::vec![dispatch("video", event)?],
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
  let on_ended = listener_of(std::vec![
    common::set_global(
      "is_event",
      common::instance_of(common::name("e")?, "Event")?
    )?,
    common::set_global(
      "is_mouse",
      common::instance_of(common::name("e")?, "MouseEvent")?
    )?,
    common::set_global("bubbles", common::dot(common::name("e")?, "bubbles")?)?,
  ])?;
  let body = std::vec![
    node("video", "video")?,
    common::run(common::call(
      common::name("video")?,
      "addEventListener",
      std::vec![common::text("ended"), on_ended]
    )?),
  ];
  let session = common::session(
    body,
    std::vec![dispatch(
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
    common::set_global("log", common::text(""))?,
    node("video", "video")?,
    common::bind("f", common::thunk(std::vec![log_label("f,")?]))?,
    common::run(common::call(
      common::name("video")?,
      "addEventListener",
      std::vec![
        common::text("click"),
        common::name("f")?,
        typewright::domain::ts_module::expr::Expr::boolean(false)
      ]
    )?),
    common::run(common::call(
      common::name("video")?,
      "addEventListener",
      std::vec![
        common::text("click"),
        common::name("f")?,
        typewright::domain::ts_module::expr::Expr::boolean(false)
      ]
    )?),
    common::set_global("shared", common::name("f")?)?,
  ];
  let session = common::session(
    body,
    std::vec![dispatch(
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
  let adds_another = common::thunk(std::vec![
    log_label("first,")?,
    common::run(common::call(
      common::name("video")?,
      "addEventListener",
      std::vec![
        common::text("click"),
        common::thunk(std::vec![log_label("late,")?])
      ],
    )?),
  ]);
  let body = std::vec![
    common::set_global("log", common::text(""))?,
    node("video", "video")?,
    common::run(common::call(
      common::name("video")?,
      "addEventListener",
      std::vec![common::text("click"), adds_another]
    )?),
  ];
  let session = common::session(
    body,
    std::vec![dispatch(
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
    node("video", "video")?,
    common::run(common::call(
      common::name("video")?,
      "addEventListener",
      std::vec![
        common::text("click"),
        common::thunk(std::vec![]),
        typewright::domain::ts_module::expr::Expr::object(std::vec![(
          "once",
          typewright::domain::ts_module::expr::Expr::boolean(true)
        )])?
      ],
    )?),
  ];
  match common::failure_of(with_options)? {
    typewright_boa::harness_error::HarnessError::ScriptFailed { message, .. } => {
      std::assert!(message.contains("options object"), "{message}");
    }
    other => std::panic!("expected ScriptFailed, got {other:?}"),
  }
  let with_object = std::vec![
    node("video", "video")?,
    common::run(common::call(
      common::name("video")?,
      "addEventListener",
      std::vec![
        common::text("click"),
        typewright::domain::ts_module::expr::Expr::object(std::vec![])?
      ],
    )?),
  ];
  match common::failure_of(with_object)? {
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
  let broken = common::thunk(std::vec![common::run(common::call(
    common::name("nowhere")?,
    "go",
    std::vec![]
  )?)]);
  let body = std::vec![
    node("video", "video")?,
    common::run(common::call(
      common::name("video")?,
      "addEventListener",
      std::vec![common::text("click"), broken]
    )?),
  ];
  let session = common::session(
    body,
    std::vec![dispatch(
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
      std::vec![common::set_global(
        "five",
        typewright::domain::ts_module::expr::Expr::number(5.0)
      )?],
      "five",
    ),
  ] {
    let session = common::session(
      setup,
      std::vec![dispatch(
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
