//! Observe accessible control construction and activation in Boa.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "BOTH IN PARALLEL"): Observe accessible control construction and activation in Boa.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T18:00:35Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

// The same native-button program used by the printer test.
#[path = "../../../tests/fixtures/accessible_button.rs"]
mod button;
// The same checkbox program used by the printer test.
#[path = "../../../tests/fixtures/accessible_checkbox.rs"]
mod checkbox;

type Failure = crate::common::Failure;
type Event = typewright::domain::vectors::dom_event::DomEvent;
type Kickoff = typewright::domain::vectors::kickoff::Kickoff;

#[test]
fn native_button_has_one_text_child_and_explicit_type() -> Result<(), Failure> {
  let body = crate::common::dot(crate::common::name("document")?, "body")?;
  let node = crate::common::dot(body, "firstChild")?;
  let inspect = crate::common::set_global(
    "inspect",
    crate::common::thunk(vec![crate::common::set_global(
      "actual",
      crate::common::Expr::array(vec![
        crate::common::dot(node.clone(), "tagName")?,
        crate::common::call(
          node.clone(),
          "getAttribute",
          vec![crate::common::text("type")],
        )?,
        crate::common::dot(crate::common::dot(node.clone(), "firstChild")?, "nodeType")?,
        crate::common::dot(crate::common::dot(node.clone(), "lastChild")?, "data")?,
        crate::common::same(
          crate::common::dot(node.clone(), "firstChild")?,
          crate::common::dot(node, "lastChild")?,
        ),
      ]),
    )?]),
  )?;
  let session = crate::common::round_trip::session_of(
    vec![inspect],
    button::program()?.module(),
    vec![Kickoff::Call {
      path: crate::common::path("inspect")?,
      args: vec![],
    }],
    &[&["actual"]],
  )?;
  crate::common::round_trip::accept(vec![crate::common::round_trip::expecting(
    "native button",
    session,
    vec![crate::common::round_trip::found(
      &["actual"],
      serde_json::json!(["BUTTON", "button", 3, " Save <draft> ", true]),
    )?],
  )])
}

fn inputs(name: &str, description: &str) -> Result<Vec<crate::common::Stmt>, Failure> {
  let body = crate::common::dot(crate::common::name("document")?, "body")?;
  Ok(vec![
    crate::common::run(crate::common::call(
      body.clone(),
      "setAttribute",
      vec![crate::common::text("data-name"), crate::common::text(name)],
    )?),
    crate::common::run(crate::common::call(
      body,
      "setAttribute",
      vec![
        crate::common::text("data-description"),
        crate::common::text(description),
      ],
    )?),
  ])
}

#[test]
fn blank_dynamic_text_leaves_the_body_empty() -> Result<(), Failure> {
  let mut vectors = vec![];
  for (name, description) in [
    ("", "detail"),
    (" \t\u{a0}\n", "detail"),
    ("\u{85}", "detail"),
    ("name", " \u{feff} "),
  ] {
    let path: &[&str] = &["document", "body", "firstChild"];
    let session = crate::common::round_trip::session_of(
      inputs(name, description)?,
      checkbox::program()?.module(),
      vec![],
      &[path],
    )?;
    vectors.push(crate::common::round_trip::expecting(
      "blank text",
      session,
      vec![crate::common::round_trip::found(
        path,
        serde_json::Value::Null,
      )?],
    ));
  }
  crate::common::round_trip::accept(vectors)
}

#[test]
fn checkbox_owns_its_references_and_both_activation_paths() -> Result<(), Failure> {
  let mut page = inputs(" Mark <read> ", "A description")?;
  // Both candidate IDs are already taken when construction starts.
  for (global, id) in [("oldLabel", "tw-label"), ("oldDetail", "tw-description")] {
    page.push(crate::common::node(global, "span")?);
    page.push(crate::common::put(
      crate::common::name(global)?,
      "id",
      crate::common::text(id),
    )?);
    page.push(crate::common::on_page(global)?);
  }
  let document = crate::common::name("document")?;
  let node = crate::common::name("target")?;
  let attribute = |name| {
    crate::common::call(
      node.clone(),
      "getAttribute",
      vec![crate::common::text(name)],
    )
  };
  let linked =
    |name| crate::common::call(document.clone(), "getElementById", vec![attribute(name)?]);
  let inspect = crate::common::set_global(
    "inspect",
    crate::common::thunk(vec![
      crate::common::set_global(
        "target",
        crate::common::ask("document", "querySelector", "[role=checkbox]")?,
      )?,
      crate::common::set_global(
        "actual",
        crate::common::Expr::array(vec![
          attribute("role")?,
          attribute("tabindex")?,
          attribute("aria-labelledby")?,
          attribute("aria-describedby")?,
          crate::common::dot(linked("aria-labelledby")?, "textContent")?,
          crate::common::dot(linked("aria-describedby")?, "textContent")?,
          crate::common::same(
            crate::common::dot(node.clone(), "firstChild")?,
            linked("aria-labelledby")?,
          ),
          crate::common::same(
            crate::common::dot(node.clone(), "nextSibling")?,
            linked("aria-describedby")?,
          ),
        ]),
      )?,
    ]),
  )?;
  page.push(inspect);
  page.push(crate::common::set_global(
    "cancelled",
    crate::common::Expr::boolean(false),
  )?);
  let listener = crate::common::listener_of(vec![crate::common::set_global(
    "cancelled",
    crate::common::dot(crate::common::name("e")?, "defaultPrevented")?,
  )?])?;
  page.push(crate::common::run(crate::common::call(
    document,
    "addEventListener",
    vec![crate::common::text("keydown"), listener],
  )?));
  let space = Event::KeyDown {
    key: " ",
    repeat: false,
  };
  let click = Event::plain_click();
  let mut vectors = vec![];
  for (events, checked, cancelled) in [
    (vec![], "false", false),
    (vec![click], "true", false),
    (vec![space], "true", true),
    (vec![click, space], "false", true),
    (vec![space, click, click], "true", true),
    (
      vec![Event::KeyDown {
        key: "Enter",
        repeat: false,
      }],
      "false",
      false,
    ),
    (
      vec![Event::KeyDown {
        key: " ",
        repeat: true,
      }],
      "false",
      true,
    ),
  ] {
    let mut steps = vec![Kickoff::Call {
      path: crate::common::path("inspect")?,
      args: vec![],
    }];
    for event in events {
      steps.push(crate::common::dispatch("target", event)?);
    }
    let paths: &[&[&str]] = &[&["actual"], &["target", "ariaChecked"], &["cancelled"]];
    let session = crate::common::round_trip::session_of(
      page.clone(),
      checkbox::program()?.module(),
      steps,
      paths,
    )?;
    vectors.push(crate::common::round_trip::expecting(
      "checkbox",
      session,
      vec![
        crate::common::round_trip::found(
          paths[0],
          serde_json::json!([
            "checkbox",
            "0",
            "tw-label-",
            "tw-description-",
            " Mark <read> ",
            "A description",
            true,
            true
          ]),
        )?,
        crate::common::round_trip::found(paths[1], serde_json::json!(checked))?,
        crate::common::round_trip::found(paths[2], serde_json::json!(cancelled))?,
      ],
    ));
  }
  crate::common::round_trip::accept(vectors)
}
