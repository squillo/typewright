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
//! BOTH PATHS RUN (the owner's ruling "Per-script, closure-held"): every vector runs on a document with no Trusted
//! Types and again on one that enforces them, and the two runs must end the same way. An enforcing document's sinks
//! refuse a string (pinned in `trusted_markup` and the sink natives), so an equal record from the second run shows
//! that the printed prelude made the `typewright` policy and the sink got a `TrustedHTML` minted from the typed value.
//!
//! Revision History
//! - 2026-10-24T21:30:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:10:00Z @AI(typewright-v1 P1): moved into the one `suite` test binary (one Boa link instead of twelve); `mod common;` and the `extern crate` markers live in `suite/main.rs` and `common::` paths are `crate::common::`. No test and no expected value changed.
//! - 2026-11-18T21:07:58Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's ruling "Per-script, closure-held"): both paths run. `effects_of`, `failure_message` and the children read run each body under `TrustedTypesHost::ALL` (`both_paths`, `session_under`) and require the two answers to be equal; no test and no expected value changed.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-5, on the owner's ruling "One reductive landing first"): `document_write_is_absent_and_fails_visibly` deleted with `HtmlSinkWrite::DocumentWrite`, the node it built; no other test and no expected value changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
type TrustedTypes = typewright::domain::vectors::host::trusted_types_host::TrustedTypesHost;
type Session = typewright::domain::vectors::script_session::ScriptSession;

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

/// The session that loads `body` and reads `reads`, on an empty document at the default location whose Trusted Types
/// are `trusted_types`.
fn session_under(
  body: Vec<Stmt>,
  reads: &[&str],
  trusted_types: TrustedTypes,
) -> Result<Session, Failure> {
  let location = typewright::domain::vectors::host::host_location::HostLocation::new(
    typewright_boa::kit::session_builder::DEFAULT_LOCATION,
  )?;
  typewright_boa::kit::session_builder::SessionBuilder::classic(body)
    .host(
      typewright::domain::vectors::host::host_fixture::HostFixture::empty(location)
        .with_trusted_types(trusted_types),
    )
    .reads(reads)
    .build()
}

/// `run` of `body` under each Trusted Types host, absent first. The two answers must be equal, and that answer is
/// returned.
fn both_paths<T: PartialEq + std::fmt::Debug>(
  body: Vec<Stmt>,
  run: impl Fn(Vec<Stmt>, TrustedTypes) -> Result<T, Failure>,
) -> Result<T, Failure> {
  let [absent, enforcing] = TrustedTypes::ALL;
  let without = run(body.clone(), absent)?;
  let with = run(body, enforcing)?;
  std::assert_eq!(
    without,
    with,
    "the run ends differently when the document enforces Trusted Types"
  );
  Ok(without)
}

/// Runs `body` under both hosts and returns the effects it recorded, in order.
fn effects_of(body: Vec<Stmt>) -> Result<Vec<Effect>, Failure> {
  both_paths(body, |body, trusted_types| {
    Ok(
      typewright_boa::run_session::run_session(&session_under(body, &[], trusted_types)?)?
        .effects
        .effects,
    )
  })
}

/// The failure message a script's run ends in, under both hosts.
fn failure_message(body: Vec<Stmt>) -> Result<String, Failure> {
  both_paths(
    body,
    |body, trusted_types| match typewright_boa::kit::refusal_of::refusal_of(&session_under(
      body,
      &[],
      trusted_types,
    )?)? {
      typewright_boa::harness_error::HarnessError::ScriptFailed { stage, message } => {
        std::assert_eq!(stage, "artifact");
        Ok(message)
      }
      other => Err(Failure::from(std::format!(
        "expected ScriptFailed, got {other:?}"
      ))),
    },
  )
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
    both_paths(body, |body, trusted_types| {
      typewright_boa::kit::read_values::read_values(&session_under(body, &["same"], trusted_types)?)
    })?,
    vec![serde_json::json!(true)]
  );
  Ok(())
}
