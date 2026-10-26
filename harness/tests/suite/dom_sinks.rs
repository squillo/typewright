//! The HTML sinks through the Boa host: a typed write is RECORDED verbatim, never parsed, and the recorded
//! effect equals the `TrustedHtml` the program was built from.
//!
//! Every write is made with the model's typed sink node (`Stmt::HtmlSink`), the only way the model can
//! express one: the vector asserts that what the host recorded is exactly the typed value, which is how we
//! KNOW the string that reached the sink is the string that was built. Reads of a sink cannot be written in
//! the model at all (`MemberName` refuses the names), so the host's refusal of a read and its handling of
//! values the typed node cannot produce are pinned in the natives' own unit tests. Nothing here is
//! hand-written JavaScript.
//!
//! Revision History
//! - 2026-10-24T21:30:00Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-10-24T23:10:00Z @AI(PRD-875-EXT P1): moved into the one `suite` test binary (one Boa link instead of twelve); `mod common;` and the `extern crate` markers live in `suite/main.rs` and `common::` paths are `crate::common::`. No test and no expected value changed.

// The harness's dependencies are used by the library; the house marker keeps
// `unused_crate_dependencies` quiet for this test target.

type Failure = crate::common::Failure;
type Expr = crate::common::Expr;
type Stmt = crate::common::Stmt;
type Sink = typewright::domain::ts_module::html_sink::HtmlSinkWrite;
type Html = typewright::domain::ts_module::html_sink::TrustedHtml;
type Api = typewright::domain::vectors::host::html_sink_api::HtmlSinkApi;
type Position = typewright::domain::vectors::host::adjacent_position::AdjacentPosition;
type Effect = typewright::domain::vectors::host::host_effect::HostEffect;

fn el() -> Result<Expr, Failure> {
  crate::common::name("el")
}

fn constant(markup: &str) -> Result<Html, Failure> {
  Ok(Html::constant(markup)?)
}

/// `el = document.createElement('div')`, attached under the body when `attached`.
fn page(attached: bool) -> Result<Vec<Stmt>, Failure> {
  let mut body = vec![crate::common::node("el", "div")?];
  if attached {
    body.push(crate::common::attach(
      crate::common::dot(crate::common::name("document")?, "body")?,
      "el",
    )?);
  }
  Ok(body)
}

fn inner(markup: Html) -> Result<Stmt, Failure> {
  Ok(Stmt::HtmlSink(Sink::InnerHtml {
    target: el()?,
    html: markup,
  }))
}

/// Runs `body` and returns the effects it recorded, in order.
fn effects_of(body: Vec<Stmt>) -> Result<Vec<Effect>, Failure> {
  let session = crate::common::session(body, vec![], &[])?;
  Ok(
    typewright_boa::run_session::run_session(&session)?
      .effects
      .effects,
  )
}

/// The failure message a script's run ends in.
fn failure_message(body: Vec<Stmt>) -> Result<String, Failure> {
  match crate::common::failure_of(body)? {
    typewright_boa::harness_error::HarnessError::ScriptFailed { stage, message } => {
      std::assert_eq!(stage, "artifact");
      Ok(message)
    }
    other => Err(Failure::from(std::format!(
      "expected ScriptFailed, got {other:?}"
    ))),
  }
}

#[test]
fn an_inner_html_write_is_recorded_and_equals_the_typed_value() -> Result<(), Failure> {
  // Test: a typed `innerHTML` write leaves exactly one effect, an `InnerHtml` write of the very string the
  // `TrustedHtml` holds, with no position.
  // Justification: this is the property the typed sink exists to give: what the host saw is what was built.
  let html = constant("<b>x</b>")?;
  let mut body = page(false)?;
  body.push(inner(html.clone())?);
  std::assert_eq!(
    effects_of(body)?,
    vec![Effect::html_sink_write(Api::InnerHtml, html.as_str())]
  );
  Ok(())
}

#[test]
fn markup_arrives_exactly_as_built_through_the_encoder() -> Result<(), Failure> {
  // Test: markup holding `</script>`, `<!--`, a quote, a backslash and a newline is recorded as the original
  // string, not its escaped form.
  // Justification: the encoder escapes the hazards so the printed script is safe; the host must receive the
  // markup the escape stands for. A log holding `</script` would mean the program wrote something
  // other than what was built.
  let html = constant("a</script>b<!--c'd\\e\nf")?;
  let mut body = page(false)?;
  body.push(inner(html.clone())?);
  std::assert_eq!(
    effects_of(body)?,
    vec![Effect::html_sink_write(Api::InnerHtml, html.as_str())]
  );
  Ok(())
}

#[test]
fn escaped_text_is_recorded_as_its_entities() -> Result<(), Failure> {
  // Test: `TrustedHtml::text("<svg><script>")` is recorded as `&lt;svg&gt;&lt;script&gt;`.
  // Justification: the text builder's whole point is that nothing it was given can form a tag; the log
  // must show the entities, not the characters.
  let html = Html::text("<svg><script>");
  let mut body = page(false)?;
  body.push(inner(html)?);
  std::assert_eq!(
    effects_of(body)?,
    vec![Effect::html_sink_write(
      Api::InnerHtml,
      "&lt;svg&gt;&lt;script&gt;"
    )]
  );
  Ok(())
}

#[test]
fn writes_keep_their_order_and_interleave_with_navigations() -> Result<(), Failure> {
  // Test: a write, a `location.assign`, then a second write are recorded in that order.
  // Justification: the effects log is one ordered record of everything the script did to the outside; a
  // sink log kept apart from the navigations would lose the order a vector may need to assert.
  let mut body = page(false)?;
  body.push(inner(constant("first")?)?);
  body.push(crate::common::call_method(
    "location",
    "assign",
    vec![crate::common::text("/next")],
  )?);
  body.push(inner(constant("second")?)?);
  std::assert_eq!(
    effects_of(body)?,
    vec![
      Effect::html_sink_write(Api::InnerHtml, "first"),
      Effect::navigation(
        typewright::domain::vectors::host::navigation_api::NavigationApi::Assign,
        "https://example.test/next"
      ),
      Effect::html_sink_write(Api::InnerHtml, "second"),
    ]
  );
  Ok(())
}

#[test]
fn insert_adjacent_html_records_each_of_the_four_positions() -> Result<(), Failure> {
  // Test: a typed `insertAdjacentHTML` at each position records the `InsertAdjacentHtml` API, that
  // position and the markup, on an element attached under the body.
  // Justification: the position decides where the markup lands, so it is part of the effect; two writes
  // that differ only in position must not record as one.
  for position in Position::ALL {
    let mut body = page(true)?;
    body.push(Stmt::HtmlSink(Sink::InsertAdjacentHtml {
      target: el()?,
      position,
      html: constant("<i>y</i>")?,
    }));
    std::assert_eq!(
      effects_of(body)?,
      vec![Effect::html_sink_write_with_position(
        Api::InsertAdjacentHtml,
        Some(position),
        "<i>y</i>"
      )],
      "{position:?}"
    );
  }
  Ok(())
}

#[test]
fn beforebegin_and_afterend_are_refused_on_an_element_with_no_parent_element() -> Result<(), Failure>
{
  // Test: `beforebegin` and `afterend` on a detached element fail the run with a message naming
  // `NoModificationAllowedError` and the position; `afterbegin` and `beforeend` on the same element are
  // fine and record.
  // Justification: a browser throws here; a host that recorded the write would pass a call the page cannot
  // make. The two inside positions need no parent, so they must keep working on a detached element.
  for position in [Position::BeforeBegin, Position::AfterEnd] {
    let mut body = page(false)?;
    body.push(Stmt::HtmlSink(Sink::InsertAdjacentHtml {
      target: el()?,
      position,
      html: constant("x")?,
    }));
    let message = failure_message(body)?;
    std::assert!(
      message.contains("NoModificationAllowedError") && message.contains(position.js_name()),
      "{position:?}: {message}"
    );
  }
  for position in [Position::AfterBegin, Position::BeforeEnd] {
    let mut body = page(false)?;
    body.push(Stmt::HtmlSink(Sink::InsertAdjacentHtml {
      target: el()?,
      position,
      html: constant("x")?,
    }));
    std::assert_eq!(
      effects_of(body)?,
      vec![Effect::html_sink_write_with_position(
        Api::InsertAdjacentHtml,
        Some(position),
        "x"
      )]
    );
  }
  Ok(())
}

#[test]
fn outer_html_is_refused_by_name() -> Result<(), Failure> {
  // Test: a typed `outerHTML` write fails the run with a message naming `outerHTML` and "not implemented".
  // Justification: no shipped seam uses it, so it is not bound (scoped by census); an absent property would
  // let the assignment create a plain data property and pass, the silent green a refusal prevents.
  let mut body = page(false)?;
  body.push(Stmt::HtmlSink(Sink::OuterHtml {
    target: el()?,
    html: constant("x")?,
  }));
  let message = failure_message(body)?;
  std::assert!(
    message.contains("outerHTML") && message.contains("not implemented"),
    "{message}"
  );
  Ok(())
}

#[test]
fn document_write_is_absent_and_fails_visibly() -> Result<(), Failure> {
  // Test: a typed `document.write` fails the run with a `TypeError` (the method does not exist).
  // Justification: no shipped seam calls it, so it is not bound; calling an unbound method must be an
  // error, not a quiet no-op.
  let body = vec![Stmt::HtmlSink(Sink::DocumentWrite {
    html: constant("x")?,
  })];
  std::assert!(failure_message(body)?.contains("TypeError"));
  Ok(())
}

#[test]
fn a_sink_write_leaves_the_elements_children_alone() -> Result<(), Failure> {
  // Test: after an `innerHTML` write on a parent that holds a child, `parent.querySelector('video')` is
  // still that child.
  // Justification: the write is RECORDED and never parsed (plan D9), so the tree must not change; a host
  // that cleared the children, or built new ones, would be claiming a DOM effect Boa cannot certify.
  let mut body = page(true)?;
  body.push(crate::common::node("kid", "video")?);
  body.push(crate::common::attach(el()?, "kid")?);
  body.push(inner(constant("<p>x</p>")?)?);
  body.push(crate::common::set_global(
    "same",
    crate::common::same(
      crate::common::call(el()?, "querySelector", vec![crate::common::text("video")])?,
      crate::common::name("kid")?,
    ),
  )?);
  std::assert_eq!(
    crate::common::values(body, &["same"])?,
    vec![serde_json::json!(true)]
  );
  Ok(())
}
