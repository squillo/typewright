//! `window`: the global object under its browser names, an event target, and the last stop on every event's path.
//!
//! A seam reaches the host through `window.location`, `window.localStorage`, `window.setTimeout` and
//! `window.addEventListener`, so `window` must BE the global object (not a copy of it): a value the script
//! stores through one name has to be the one it reads through the other. As in a browser, the global object
//! is an `EventTarget`, and an event dispatched at a node bubbles up through the document to the window. Every
//! script is a `TsModule` the generator printed (built from the model by the helpers in `common`); nothing
//! here is hand-written JavaScript. Order is read back through the `log` string the listeners append to.
//!
//! Revision History
//! - 2026-10-24T15:30:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:10:00Z @AI(typewright-v1 P1): moved into the one `suite` test binary (one Boa link instead of twelve); `mod common;` and the `extern crate` markers live in `suite/main.rs` and `common::` paths are `crate::common::`. No test and no expected value changed.
//! - 2026-11-08T22:39:21Z @AI(typewright-v1 A2, lane C): `window_cannot_be_replaced_but_self_can` assigns `globalThis.window` and `globalThis.self` itself (`common::put`) instead of through `set_global`, which now publishes and so throws on a write the engine refuses; the assertions and the expected value are unchanged (the owner, 2026-11-01 22:48 ET, per-edit permission).
//! - 2026-11-09T15:47:49Z @AI(typewright-v1 /loop X3 pre-check): rustfmt reflow only (`cargo fmt` on the pinned stable 1.98.1, as verify.sh step 1 checks it); no token, string literal or expected value changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

// The harness's dependencies are used by the library; the house marker keeps
// `unused_crate_dependencies` quiet for this test target.

type Failure = crate::common::Failure;
type Expr = crate::common::Expr;
type Stmt = crate::common::Stmt;
type Event = typewright::domain::vectors::dom_event::DomEvent;

/// The expression `window`.
fn window() -> Result<Expr, Failure> {
  crate::common::name("window")
}

/// `globalThis.<result> = left === right;`
fn same_as(result: &str, left: Expr, right: Expr) -> Result<Stmt, Failure> {
  crate::common::set_global(result, crate::common::same(left, right))
}

/// Runs `body` with `kickoffs` and returns the `log` string the listeners built.
fn log_of(
  body: Vec<Stmt>,
  kickoffs: Vec<typewright::domain::vectors::kickoff::Kickoff>,
) -> Result<String, Failure> {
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

/// The page every event test uses: a `video` under the body, and a capturing and a bubbling listener on the
/// window, the document, the body and the video (labels `wc,` `wb,` `dc,` `db,` `bc,` `bb,` `tc,` `tb,`).
fn page(event: &str) -> Result<Vec<Stmt>, Failure> {
  let body_of_document = || crate::common::dot(crate::common::name("document")?, "body");
  Ok(vec![
    crate::common::node("video", "video")?,
    crate::common::attach(body_of_document()?, "video")?,
    crate::common::listen(window()?, event, "wc,", true)?,
    crate::common::listen(window()?, event, "wb,", false)?,
    crate::common::listen(crate::common::name("document")?, event, "dc,", true)?,
    crate::common::listen(crate::common::name("document")?, event, "db,", false)?,
    crate::common::listen(body_of_document()?, event, "bc,", true)?,
    crate::common::listen(body_of_document()?, event, "bb,", false)?,
    crate::common::listen(crate::common::name("video")?, event, "tc,", true)?,
    crate::common::listen(crate::common::name("video")?, event, "tb,", false)?,
  ])
}

#[test]
fn window_and_self_are_the_global_object() -> Result<(), Failure> {
  // Test: `window === globalThis`, `self === window` and `window.window === window` are all true.
  // Justification: a seam that stores `window.__flag = 1` and reads `__flag` (or the reverse) must see one
  // object; a `window` that is a copy would split the script's state in two.
  let body = vec![
    same_as("a", window()?, crate::common::name("globalThis")?)?,
    same_as("b", crate::common::name("self")?, window()?)?,
    same_as("c", crate::common::dot(window()?, "window")?, window()?)?,
  ];
  std::assert_eq!(
    crate::common::values(body, &["a", "b", "c"])?,
    vec![serde_json::json!(true); 3]
  );
  Ok(())
}

#[test]
fn window_reaches_every_host_global_by_identity() -> Result<(), Failure> {
  // Test: `window.localStorage`, `sessionStorage`, `location`, `setTimeout` and `document` are the very
  // objects the bare globals name.
  // Justification: 56 seam call sites read `window.location` and 25 reach the storage areas through
  // `window`; each must be the host's own object, or a navigation or a write would be recorded on a twin.
  let mut body = vec![];
  for (result, member) in [
    ("a", "localStorage"),
    ("b", "sessionStorage"),
    ("c", "location"),
    ("d", "setTimeout"),
    ("e", "document"),
  ] {
    body.push(same_as(
      result,
      crate::common::dot(window()?, member)?,
      crate::common::name(member)?,
    )?);
  }
  std::assert_eq!(
    crate::common::values(body, &["a", "b", "c", "d", "e"])?,
    vec![serde_json::json!(true); 5]
  );
  Ok(())
}

#[test]
fn window_is_an_event_target_and_a_window_but_not_a_node() -> Result<(), Failure> {
  // Test: `window instanceof EventTarget` and `window instanceof Window` are true, and `window instanceof
  // Node` is false.
  // Justification: `addEventListener` is found through the prototype chain, as in a browser, so the chain
  // (Window -> EventTarget) is the observable; a `window` with its own copied methods would pass a call test
  // and still fail an `instanceof` check a seam makes. A window is not a node (it has no children, no
  // `contains`), and a chain that put `Node` between `Window` and `EventTarget` would still pass the first
  // two checks.
  let body = vec![
    crate::common::set_global("a", crate::common::instance_of(window()?, "EventTarget")?)?,
    crate::common::set_global("b", crate::common::instance_of(window()?, "Window")?)?,
    crate::common::set_global("c", crate::common::instance_of(window()?, "Node")?)?,
  ];
  std::assert_eq!(
    crate::common::values(body, &["a", "b", "c"])?,
    vec![
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!(false)
    ]
  );
  Ok(())
}

#[test]
fn window_cannot_be_replaced_but_self_can() -> Result<(), Failure> {
  // Test: after `globalThis.window = 1` and `globalThis.self = 1`, `window` is still the global object and
  // `self` is 1.
  // Justification: `window` is unforgeable (a script that overwrote it would lose the host), while `self`
  // is [Replaceable] and a page may legitimately assign it; the two attributes differ on purpose.
  // The SCRIPT's own sloppy assignment is the subject, so it assigns `globalThis.window` and
  // `globalThis.self` itself: `publish` throws a TypeError on a write the engine refuses, so publishing
  // them here would test the host's refusal and not the script's assignment.
  let body = vec![
    crate::common::put(
      crate::common::name("globalThis")?,
      "window",
      Expr::number(1.0),
    )?,
    crate::common::put(
      crate::common::name("globalThis")?,
      "self",
      Expr::number(1.0),
    )?,
    same_as("a", window()?, crate::common::name("globalThis")?)?,
    same_as("b", crate::common::name("self")?, Expr::number(1.0))?,
  ];
  std::assert_eq!(
    crate::common::values(body, &["a", "b"])?,
    vec![serde_json::json!(true); 2]
  );
  Ok(())
}

#[test]
fn a_click_bubbles_through_the_document_to_the_window() -> Result<(), Failure> {
  // Test: a click at the video runs window-capture, document-capture, body-capture, video-capture,
  // video-bubble, body-bubble, document-bubble, window-bubble.
  // Justification: the window is the outermost node of the event path, so a capturing window listener runs
  // FIRST and a bubbling one LAST; 10 seam listeners hang off `window` and would never run if the path
  // stopped at the document.
  let log = log_of(
    page("click")?,
    vec![crate::common::dispatch("video", Event::plain_click())?],
  )?;
  std::assert_eq!(log, "wc,dc,bc,tc,tb,bb,db,wb,");
  Ok(())
}

#[test]
fn an_event_that_does_not_bubble_reaches_only_the_capturing_window_listener() -> Result<(), Failure>
{
  // Test: a media `ended` at the video runs window-capture, document-capture, body-capture, video-capture,
  // video-bubble and nothing after: the window's bubbling listener does not run.
  // Justification: the window is subject to the same rule as every ancestor, so adding it to the path must
  // not turn a non-bubbling event into a bubbling one.
  let log = log_of(
    page("ended")?,
    vec![crate::common::dispatch("video", Event::MediaEnded)?],
  )?;
  std::assert_eq!(log, "wc,dc,bc,tc,tb,");
  Ok(())
}

#[test]
fn an_event_at_the_document_has_the_window_above_it() -> Result<(), Failure> {
  // Test: a click dispatched at the document runs window-capture, then the document's own listeners
  // (capturing first), then window-bubble.
  // Justification: the document is attached to the window, not only its elements; a path built only from
  // `parentNode` links would end at the document and skip the window for an event aimed at the document.
  let log = log_of(
    page("click")?,
    vec![crate::common::dispatch("document", Event::plain_click())?],
  )?;
  std::assert_eq!(log, "wc,dc,db,wb,");
  Ok(())
}

#[test]
fn an_event_at_the_window_runs_its_own_listeners_capturing_first() -> Result<(), Failure> {
  // Test: a click dispatched at `window` runs the capturing listener, then the bubbling one, and nothing
  // else on the page.
  // Justification: the window is a valid dispatch target (it holds the hidden listener list a kickoff checks
  // for), and at the target the capture-first rule applies to it like any node.
  let log = log_of(
    page("click")?,
    vec![crate::common::dispatch("window", Event::plain_click())?],
  )?;
  std::assert_eq!(log, "wc,wb,");
  Ok(())
}

#[test]
fn an_event_in_a_detached_tree_never_reaches_the_window() -> Result<(), Failure> {
  // Test: a click at a `div` that was never attached runs the div's own listener and no window listener.
  // Justification: the event path of a detached node ends at its detached root, which is not the document;
  // appending the window to EVERY path would run page-level handlers for elements that are not on the page.
  let mut body = page("click")?;
  body.push(crate::common::node("loose", "div")?);
  body.push(crate::common::listen(
    crate::common::name("loose")?,
    "click",
    "own,",
    false,
  )?);
  let log = log_of(
    body,
    vec![crate::common::dispatch("loose", Event::plain_click())?],
  )?;
  std::assert_eq!(log, "own,");
  Ok(())
}

#[test]
fn a_window_listener_sees_the_window_as_current_target_and_the_node_as_target()
-> Result<(), Failure> {
  // Test: in a bubbling window listener, `e.currentTarget === window` and `e.target === video`.
  // Justification: a delegating listener on the window reads `e.target` to find which element was hit; both
  // fields must name the real objects, with `currentTarget` the window and not the node the event started at.
  let listener = crate::common::listener_of(vec![
    same_as(
      "current_is_window",
      crate::common::dot(crate::common::name("e")?, "currentTarget")?,
      window()?,
    )?,
    same_as(
      "target_is_video",
      crate::common::dot(crate::common::name("e")?, "target")?,
      crate::common::name("video")?,
    )?,
  ])?;
  let body = vec![
    crate::common::node("video", "video")?,
    crate::common::attach(
      crate::common::dot(crate::common::name("document")?, "body")?,
      "video",
    )?,
    crate::common::run(crate::common::call(
      window()?,
      "addEventListener",
      vec![crate::common::text("click"), listener],
    )?),
  ];
  let session = crate::common::session(
    body,
    vec![crate::common::dispatch("video", Event::plain_click())?],
    &["current_is_window", "target_is_video"],
  )?;
  let outcome = typewright_boa::run_session::run_session(&session)?;
  for row in &outcome.values {
    std::assert_eq!(
      row.value,
      typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!(true)),
      "`{}`",
      row.path
    );
  }
  Ok(())
}
