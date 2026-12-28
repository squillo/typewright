//! The generated listeners, EXECUTED: round-trip vectors for the click handler and the two media
//! listeners, run through the one Boa harness against a DOM page.
//!
//! This is the design book ch15 §527's law at work: a script is accepted only when Rust-declared vectors,
//! executed through the one harness, return what Rust expected. Each vector declares its starting page,
//! the events dispatched, and the EXACT outcome expected; `run_vector` compares the whole outcome. The
//! programs are the library's shared examples (`typewright::examples`), the same ones whose printed bytes
//! `tests/suite/typed_*.rs` pin, so the bytes and the behaviour describe one program. Page and probes are built
//! through the model, never as hand-written script.
//!
//! Revision History
//! - 2026-10-23T00:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:10:00Z @AI(typewright-v1 P1): moved into the one `suite` test binary (one Boa link instead of twelve); `mod common;` and the `extern crate` markers live in `suite/main.rs` and `common::` paths are `crate::common::`. No test and no expected value changed.
//! - 2026-11-27T23:54:24Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): docs only: the root crate's typed pins are modules of its one suite now, `tests/suite/typed_*.rs`.
//! - 2026-11-28T20:39:52Z @AI(typewright-v1 iteration landing I3, on the owner's ruling "Full combinator set"): execute the typed iteration fixture and read each result.
//! - 2026-11-28T22:17:33Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): run the typed await and promise adoption through the job queue.
//! - 2026-11-28T22:22:43Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): run the shared Unicode pattern over an array and object.
//! - 2026-12-01T01:57:49Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed text door (Recommended)"): run the typed text door's shared program on a page with a paragraph and a span, and read that markup-like text stays one text node; the fixture module and the test, appended LAST.
//! - 2026-12-01T20:47:38Z @AI(typewright-v1 tour gap G3, on the owner's rulings "Type Range now" and "Typed content model (Recommended)"): run the typed range's shared program on a page whose paragraph already holds a text node, and read that the inserted markup-like text is a text node before it; the fixture module and the test, appended LAST.
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 G3, on the owner's ruling "Typed content model (Recommended)"): Integrate content-model checks.
//! - 2026-12-03T23:20:03Z @AI(typewright-v1 02, on the owner's ruling "Check before insert (Recommended)"): Verify the detached node and its former parent after a second insert.
//! - 2026-12-05T02:29:23Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"; and "Typed content model (Recommended)"): the content-model door `insert_before`'s vector, its fixture module and test appended LAST.
//! - 2026-12-05T04:10:10Z @AI(typewright-v1 15-r3-elements, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for element insertion): two vectors for the popup's site rows, appended last: the list last in its holder (each `nextSibling` is `null`, so each insertion appends), and the list followed by a footer (each insertion lands before the previous node's next sibling).
//! - 2026-12-05T14:54:13Z @AI(typewright-v1 17-r3-tag, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for a found section parent): the site rows in a found `section`, and a `div` holder that the section variant leaves untouched, appended last.
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 20-widen, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): the toggle's vector, appended last: `change` dispatched at the built checkbox after it is checked, and the handler reports `true`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): the three-function cycle through forward handles runs to its depth and stops; appended LAST.
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): a state record is written in place by an arrow and read back; appended LAST.
//! - 2026-12-10T14:05:45Z @AI(typewright-v1 G22 for the STC content script, on the owner's ruling "Bounded recursion"): bounded self-recursion runs to its bounds, one cap hit, and `slice` keeps its edges; appended LAST.
//! - 2026-12-12T18:24:57Z @AI(typewright-v1 0.2.0 Phase B, on the owner's ruling "Contracts only (Recommended)"): the media listeners' page hook is an object, `globalThis.hook = { done: (event) => { … } }`, the shape the declared contract `MediaHook` checks; its `done` records what it was called as and the event's type, so the vector still reads `hook_what` `"done"` and `hook_type` `"ended"`. The no-hook vector also runs a bare function and an object whose `done` is not a function as the hook: the contract check throws inside the listener's `try`, and nothing is called or escapes.
//! - 2026-12-12T23:18:25Z @AI(typewright-v1 0.2.0 Phase B, on the owner's rulings "Contracts only (Recommended)" and "Non-throwing narrow (Recommended)"): the no-hook vector's four cases now pass through the non-throwing check (`hook` is `null` and the listener returns); `ended_lets_an_error_the_pages_done_throws_escape_the_listener`, appended last: an error the page's `done` throws fails the session at its kickoff, so nothing swallows it.
//! - 2026-12-14T13:10:19Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Allow it, prove at run (Recommended)"): the nested-forward vectors, appended last, with their fixture and `own_global`: forwards in an `if` and in an arrow's body run as a classic script and as a module return the same values, create no global, and leave a page script nothing to read.
//! - 2026-12-24T18:00:35Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

// The harness's dependencies are used by the library; the house marker keeps
// `unused_crate_dependencies` quiet for this test target.

use crate::common::{Expr, Failure, Stmt};

type Read = (
  &'static [&'static str],
  typewright::domain::vectors::read_value::ReadValue,
);

fn json(value: serde_json::Value) -> typewright::domain::vectors::read_value::ReadValue {
  typewright::domain::vectors::read_value::ReadValue::Json(value)
}

fn undefined() -> typewright::domain::vectors::read_value::ReadValue {
  typewright::domain::vectors::read_value::ReadValue::Undefined
}

/// `const <name> = document.createElement(<tag>);`
fn element(name: &str, tag: &str) -> std::result::Result<Stmt, Failure> {
  crate::common::bind(
    name,
    crate::common::call(
      crate::common::name("document")?,
      "createElement",
      std::vec![crate::common::text(tag)],
    )?,
  )
}

/// `<element>.setAttribute(<attribute>, <value>);`
fn attribute(element: &str, attribute: &str, value: &str) -> std::result::Result<Stmt, Failure> {
  std::result::Result::Ok(crate::common::run(crate::common::call(
    crate::common::name(element)?,
    "setAttribute",
    std::vec![crate::common::text(attribute), crate::common::text(value)],
  )?))
}

/// `<parent>.appendChild(<child>);`
fn append(parent: Expr, child: &str) -> std::result::Result<Stmt, Failure> {
  std::result::Result::Ok(crate::common::run(crate::common::call(
    parent,
    "appendChild",
    std::vec![crate::common::name(child)?],
  )?))
}

/// `<element>.<property> = <value>;`
fn assign(element: &str, property: &str, value: Expr) -> std::result::Result<Stmt, Failure> {
  std::result::Result::Ok(crate::common::run(Expr::assign(
    typewright::domain::ts_module::reference::Reference::member(
      crate::common::name(element)?,
      typewright::domain::ts_module::member_name::MemberName::new(property)?,
    ),
    value,
  )))
}

/// `<element>.<method>();`
fn invoke(element: &str, method: &str) -> std::result::Result<Stmt, Failure> {
  std::result::Result::Ok(crate::common::run(crate::common::call(
    crate::common::name(element)?,
    method,
    std::vec![],
  )?))
}

/// `globalThis.<name> = <name>;`: publishes a bound node so a kickoff can name it.
fn publish(name: &str) -> std::result::Result<Stmt, Failure> {
  crate::common::set_global(name, crate::common::name(name)?)
}

fn body() -> std::result::Result<Expr, Failure> {
  crate::common::dot(crate::common::name("document")?, "body")
}

/// `(<params>) => { <body> }`.
fn arrow(params: &[&str], statements: std::vec::Vec<Stmt>) -> std::result::Result<Expr, Failure> {
  std::result::Result::Ok(Expr::arrow(
    params
      .iter()
      .map(|param| {
        crate::common::ident(param).map(typewright::domain::ts_module::binding::Binding::untyped)
      })
      .collect::<std::result::Result<std::vec::Vec<_>, _>>()?,
    std::option::Option::None,
    statements,
  ))
}

/// A kickoff that dispatches `event` at the global `target`.
fn dispatch(
  target: &str,
  event: typewright::domain::vectors::dom_event::DomEvent,
) -> std::result::Result<typewright::domain::vectors::kickoff::Kickoff, Failure> {
  std::result::Result::Ok(typewright::domain::vectors::kickoff::Kickoff::Dispatch {
    target: crate::common::path(target)?,
    event,
  })
}

/// A kickoff that calls the global function `name` with no arguments.
fn call_global(
  name: &str,
) -> std::result::Result<typewright::domain::vectors::kickoff::Kickoff, Failure> {
  std::result::Result::Ok(typewright::domain::vectors::kickoff::Kickoff::Call {
    path: crate::common::path(name)?,
    args: std::vec![],
  })
}

/// A vector: `page` runs as the prelude, `script` is the script under test, `kickoffs` run in order, and
/// `expect` is exactly what the reads must return and the ONLY thing observed (no console line, no
/// refusal).
fn vector(
  name: &str,
  page: std::vec::Vec<Stmt>,
  script: typewright::domain::ts_module::module::TsModule,
  kickoffs: std::vec::Vec<typewright::domain::vectors::kickoff::Kickoff>,
  expect: std::vec::Vec<Read>,
) -> std::result::Result<typewright::domain::vectors::round_trip_vector::RoundTripVector, Failure> {
  let mut session = crate::common::session(std::vec![], kickoffs, &[])?;
  session.preludes = std::vec![crate::common::script(page)];
  session.artifact = typewright::domain::vectors::script_source::ScriptSource::Generated(
    typewright::domain::compile_native::compile_native(&script),
  );
  let mut paths = std::vec::Vec::new();
  let mut rows = std::vec::Vec::new();
  for (segments, value) in expect {
    let path = crate::common::path_of(segments[0], &segments[1..])?;
    paths.push(path.clone());
    rows.push(typewright::domain::vectors::read_row::ReadRow { path, value });
  }
  session.reads = paths;
  let mut expected =
    typewright::domain::vectors::session_outcome::SessionOutcome::empty(session.host.env.settled());
  expected.values = rows;
  std::result::Result::Ok(
    typewright::domain::vectors::round_trip_vector::RoundTripVector {
      name: std::string::String::from(name),
      session,
      expected,
    },
  )
}

/// Runs every vector and reports ALL failures together (a suite that stopped at the first would hide how
/// many cases a change broke).
fn accept_all(
  vectors: std::vec::Vec<typewright::domain::vectors::round_trip_vector::RoundTripVector>,
) -> std::result::Result<(), Failure> {
  let count = vectors.len();
  let failures: std::vec::Vec<std::string::String> = vectors
    .iter()
    .filter_map(|vector| {
      typewright_boa::run_vector::run_vector(vector)
        .err()
        .map(|failure| failure.to_string())
    })
    .collect();
  if failures.is_empty() {
    std::result::Result::Ok(())
  } else {
    std::result::Result::Err(Failure::from(std::format!(
      "{} of {count} vectors were not accepted:\n{}",
      failures.len(),
      failures.join("\n\n")
    )))
  }
}

fn click_handler() -> std::result::Result<typewright::domain::ts_module::module::TsModule, Failure>
{
  std::result::Result::Ok(
    typewright::examples::click_handler::click_handler(
      typewright::domain::artifact::script_kind::ScriptKind::Classic,
    )?
    .module()
    .clone(),
  )
}

fn media_listeners() -> std::result::Result<typewright::domain::ts_module::module::TsModule, Failure>
{
  std::result::Result::Ok(
    typewright::examples::media_listeners::media_listeners()?
      .module()
      .clone(),
  )
}

/// The click handler's page: a media box holding `film_tag` (a video, normally), a trigger button holding
/// a label span, and a stranger div, all under the body; then the `extra` statements (starting state); then
/// the `probe` that records `pip_cleared`.
fn click_page(
  film_tag: &str,
  extra: std::vec::Vec<Stmt>,
) -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  let mut page = std::vec![
    element("media", "div")?,
    attribute("media", "data-role", "media")?,
    element("film", film_tag)?,
    append(crate::common::name("media")?, "film")?,
    element("trigger", "button")?,
    attribute("trigger", "data-role", "trigger")?,
    element("label", "span")?,
    append(crate::common::name("trigger")?, "label")?,
    element("stranger", "div")?,
    append(body()?, "media")?,
    append(body()?, "trigger")?,
    append(body()?, "stranger")?,
    publish("media")?,
    publish("film")?,
    publish("trigger")?,
    publish("label")?,
    publish("stranger")?,
  ];
  page.extend(extra);
  page.push(crate::common::set_global(
    "probe",
    arrow(
      &[],
      std::vec![crate::common::set_global(
        "pip_cleared",
        crate::common::same(
          crate::common::dot(crate::common::name("document")?, "pictureInPictureElement")?,
          Expr::null()
        ),
      )?],
    )?,
  )?);
  std::result::Result::Ok(page)
}

/// The film starts muted at 7 seconds, paused: the state in which "unmuted" and "restarted" are visible.
fn muted_at_seven() -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  std::result::Result::Ok(std::vec![
    assign("film", "muted", Expr::boolean(true))?,
    assign("film", "currentTime", Expr::number(7.0))?,
  ])
}

fn film_reads(muted: bool, paused: bool, time: i64) -> std::vec::Vec<Read> {
  std::vec![
    (&["film", "muted"], json(serde_json::json!(muted))),
    (&["film", "paused"], json(serde_json::json!(paused))),
    (&["film", "currentTime"], json(serde_json::json!(time))),
  ]
}

#[test]
fn a_plain_click_on_the_trigger_unmutes_and_restarts_the_film_whether_or_not_the_label_was_the_target()
-> std::result::Result<(), Failure> {
  // Vectors: a plain primary click at the trigger, and at the span INSIDE the trigger (so `closest` has to
  // walk up), both start the film from 0, unmuted.
  // Justification: the happy path of the shipped click listener; the label case proves `closest` is what
  // finds the trigger, not the event target.
  let plain = typewright::domain::vectors::dom_event::DomEvent::plain_click();
  accept_all(std::vec![
    vector(
      "click on the trigger",
      click_page("video", muted_at_seven()?)?,
      click_handler()?,
      std::vec![dispatch("trigger", plain)?],
      film_reads(false, false, 0)
    )?,
    vector(
      "click on the label inside the trigger",
      click_page("video", muted_at_seven()?)?,
      click_handler()?,
      std::vec![dispatch("label", plain)?],
      film_reads(false, false, 0)
    )?,
  ])
}

#[test]
fn a_click_with_a_modifier_key_or_another_button_unmutes_but_does_not_restart()
-> std::result::Result<(), Failure> {
  // Vectors: meta, ctrl, shift and alt each, and the middle and secondary buttons: the film is unmuted but
  // stays paused at 7.
  // Justification: the listener unmutes BEFORE it checks for the modified click, then returns; a host or a
  // generator that moved the check would restart the film for "open in a new tab" clicks.
  let click = |button: u8, meta_key: bool, ctrl_key: bool, shift_key: bool, alt_key: bool| {
    typewright::domain::vectors::dom_event::DomEvent::MouseClick {
      button,
      meta_key,
      ctrl_key,
      shift_key,
      alt_key,
    }
  };
  let cases = [
    ("meta", click(0, true, false, false, false)),
    ("ctrl", click(0, false, true, false, false)),
    ("shift", click(0, false, false, true, false)),
    ("alt", click(0, false, false, false, true)),
    ("middle button", click(1, false, false, false, false)),
    ("secondary button", click(2, false, false, false, false)),
  ];
  let mut vectors = std::vec::Vec::new();
  for (label, event) in cases {
    vectors.push(vector(
      &std::format!("{label} click"),
      click_page("video", muted_at_seven()?)?,
      click_handler()?,
      std::vec![dispatch("trigger", event)?],
      film_reads(false, true, 7),
    )?);
  }
  accept_all(vectors)
}

#[test]
fn a_click_on_an_open_trigger_pauses_and_mutes_and_leaves_picture_in_picture()
-> std::result::Result<(), Failure> {
  // Vectors: with the trigger expanded and the film playing and in picture-in-picture, a click pauses it,
  // mutes it, and the picture-in-picture slot is cleared; with the film playing but NOT in
  // picture-in-picture it still pauses and mutes (and the exit is not an unhandled rejection).
  // Justification: the close branch, including the `document.exitPictureInPicture().catch(...)`.
  let plain = typewright::domain::vectors::dom_event::DomEvent::plain_click();
  let playing_in_pip = std::vec![
    attribute("trigger", "aria-expanded", "true")?,
    invoke("film", "play")?,
    invoke("film", "requestPictureInPicture")?,
  ];
  let playing = std::vec![
    attribute("trigger", "aria-expanded", "true")?,
    invoke("film", "play")?
  ];
  let mut with_pip = film_reads(true, true, 0);
  with_pip.push((&["pip_cleared"], json(serde_json::json!(true))));
  accept_all(std::vec![
    vector(
      "open trigger, film in picture-in-picture",
      click_page("video", playing_in_pip)?,
      click_handler()?,
      std::vec![dispatch("trigger", plain)?, call_global("probe")?],
      with_pip
    )?,
    vector(
      "open trigger, film not in picture-in-picture",
      click_page("video", playing)?,
      click_handler()?,
      std::vec![dispatch("trigger", plain)?],
      film_reads(true, true, 0)
    )?,
  ])
}

#[test]
fn a_click_that_is_not_on_the_trigger_or_finds_no_video_changes_nothing()
-> std::result::Result<(), Failure> {
  // Vectors: a click on the stranger, a click on the document itself (not an Element), and a click on the
  // trigger when the media box holds a `div` instead of a video: no state changes and no error.
  // Justification: each is an early-return guard (`instanceof Element`, `closest === null`,
  // `instanceof HTMLVideoElement`); a guard that fell through would act on the wrong thing.
  let plain = typewright::domain::vectors::dom_event::DomEvent::plain_click();
  let unchanged = film_reads(true, true, 7);
  let no_video = std::vec![(&["film", "muted"] as &'static [&'static str], undefined())];
  accept_all(std::vec![
    vector(
      "click on a stranger",
      click_page("video", muted_at_seven()?)?,
      click_handler()?,
      std::vec![dispatch("stranger", plain)?],
      unchanged.clone()
    )?,
    vector(
      "click on the document",
      click_page("video", muted_at_seven()?)?,
      click_handler()?,
      std::vec![dispatch("document", plain)?],
      unchanged
    )?,
    vector(
      "click on the trigger when the media is a div",
      click_page("div", std::vec![])?,
      click_handler()?,
      std::vec![dispatch("trigger", plain)?],
      no_video
    )?,
  ])
}

/// The listeners' page: an area holding a video and an inner button, another video OUTSIDE the area, a
/// link, all under the body; the `extra` statements; and a probe recording the three things a vector reads
/// off the document.
fn listener_page(
  with_link: bool,
  extra: std::vec::Vec<Stmt>,
) -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  let mut page = std::vec![
    element("area", "div")?,
    attribute("area", "data-role", "area")?,
    element("vid", "video")?,
    element("inner", "button")?,
    append(crate::common::name("vid")?, "inner")?,
    append(crate::common::name("area")?, "vid")?,
    element("outside", "video")?,
    append(body()?, "area")?,
    append(body()?, "outside")?,
    publish("area")?,
    publish("vid")?,
    publish("inner")?,
    publish("outside")?,
  ];
  if with_link {
    page.push(element("link", "a")?);
    page.push(attribute("link", "data-role", "link")?);
    page.push(append(body()?, "link")?);
    page.push(publish("link")?);
  }
  page.extend(extra);
  let active_is = |name: &str| -> std::result::Result<Stmt, Failure> {
    crate::common::set_global(
      &std::format!("focus_on_{name}"),
      crate::common::same(
        crate::common::dot(crate::common::name("document")?, "activeElement")?,
        crate::common::name(name)?,
      ),
    )
  };
  let mut probe = std::vec![crate::common::set_global(
    "fullscreen_cleared",
    crate::common::same(
      crate::common::dot(crate::common::name("document")?, "fullscreenElement")?,
      Expr::null()
    ),
  )?];
  probe.push(active_is("inner")?);
  if with_link {
    probe.push(active_is("link")?);
  }
  page.push(crate::common::set_global("probe", arrow(&[], probe)?)?);
  std::result::Result::Ok(page)
}

/// The page's hook, an object whose `done` entry the listener calls (the contract `MediaHook`): `done` records what it
/// was called as and the type of the event it was given.
fn recording_hook() -> std::result::Result<Stmt, Failure> {
  crate::common::set_global(
    "hook",
    Expr::object(std::vec![(
      "done",
      arrow(
        &["event"],
        std::vec![
          crate::common::set_global("hook_what", crate::common::text("done"))?,
          crate::common::set_global(
            "hook_type",
            crate::common::dot(crate::common::name("event")?, "type")?
          )?,
        ],
      )?
    )])?,
  )
}

#[test]
fn ended_mutes_the_video_and_calls_the_hook_with_the_event_only_for_a_video_in_the_area()
-> std::result::Result<(), Failure> {
  // Vectors: `ended` on the video in the area mutes it and calls the hook's `done` with the event; on a video outside
  // the area, and on the area div itself, nothing happens and the hook is not called.
  // Justification: the listener's two guards (`instanceof HTMLVideoElement`, `closest(AREA) !== null`) and its hook,
  // read by `Reflect.get(globalThis, KEY)` and narrowed to the declared contract before `done` is called.
  let ended = typewright::domain::vectors::dom_event::DomEvent::MediaEnded;
  let hooked = std::vec![
    (
      &["vid", "muted"] as &'static [&'static str],
      json(serde_json::json!(true))
    ),
    (&["hook_what"], json(serde_json::json!("done"))),
    (&["hook_type"], json(serde_json::json!("ended")))
  ];
  let untouched = std::vec![
    (
      &["vid", "muted"] as &'static [&'static str],
      json(serde_json::json!(false))
    ),
    (&["hook_what"], undefined())
  ];
  accept_all(std::vec![
    vector(
      "ended on the video in the area",
      listener_page(true, std::vec![recording_hook()?])?,
      media_listeners()?,
      std::vec![dispatch("vid", ended)?],
      hooked
    )?,
    vector(
      "ended on a video outside the area",
      listener_page(true, std::vec![recording_hook()?])?,
      media_listeners()?,
      std::vec![dispatch("outside", ended)?],
      untouched.clone()
    )?,
    vector(
      "ended on the area div",
      listener_page(true, std::vec![recording_hook()?])?,
      media_listeners()?,
      std::vec![dispatch("area", ended)?],
      untouched
    )?,
  ])
}

#[test]
fn ended_with_no_usable_hook_still_mutes_and_calls_nothing() -> std::result::Result<(), Failure> {
  // Vectors: no `hook` global, a `hook` that is a string, one that is a bare function, and an object whose `done` is
  // not a function: the contract check binds `hook` to `null` and the listener returns, so nothing is called, nothing
  // throws, and the video is still muted.
  // Justification: the non-throwing check and the return on `null` are the only things between a page without the
  // hook and a TypeError that escapes the listener (the harness fails a session whose listener throws).
  let ended = typewright::domain::vectors::dom_event::DomEvent::MediaEnded;
  let muted = std::vec![
    (
      &["vid", "muted"] as &'static [&'static str],
      json(serde_json::json!(true))
    ),
    (&["hook_what"], undefined())
  ];
  accept_all(std::vec![
    vector(
      "ended, no hook",
      listener_page(true, std::vec![])?,
      media_listeners()?,
      std::vec![dispatch("vid", ended)?],
      muted.clone()
    )?,
    vector(
      "ended, hook is a string",
      listener_page(
        true,
        std::vec![crate::common::set_global(
          "hook",
          crate::common::text("not a function")
        )?]
      )?,
      media_listeners()?,
      std::vec![dispatch("vid", ended)?],
      muted.clone()
    )?,
    vector(
      "ended, hook is a bare function",
      listener_page(
        true,
        std::vec![crate::common::set_global(
          "hook",
          arrow(
            &["event"],
            std::vec![crate::common::set_global(
              "hook_what",
              crate::common::text("done")
            )?],
          )?
        )?]
      )?,
      media_listeners()?,
      std::vec![dispatch("vid", ended)?],
      muted.clone()
    )?,
    vector(
      "ended, hook's done is not a function",
      listener_page(
        true,
        std::vec![crate::common::set_global(
          "hook",
          Expr::object(std::vec![("done", crate::common::text("not a function"))])?
        )?]
      )?,
      media_listeners()?,
      std::vec![dispatch("vid", ended)?],
      muted
    )?,
  ])
}

#[test]
fn ended_leaves_fullscreen_and_moves_focus_to_the_link_only_when_it_should()
-> std::result::Result<(), Failure> {
  // Vectors: a fullscreen video leaves fullscreen when it ends; focus INSIDE the video moves to the link;
  // focus elsewhere does not move; and with no link on the page, focus inside the video stays put.
  // Justification: `document.fullscreenElement === target`, `target.contains(document.activeElement)`,
  // and `link instanceof HTMLElement` are three separate branches.
  let ended = typewright::domain::vectors::dom_event::DomEvent::MediaEnded;
  let probe = |reads: std::vec::Vec<Read>| -> std::vec::Vec<Read> { reads };
  accept_all(std::vec![
    vector(
      "ended while fullscreen",
      listener_page(true, std::vec![invoke("vid", "requestFullscreen")?])?,
      media_listeners()?,
      std::vec![dispatch("vid", ended)?, call_global("probe")?],
      probe(std::vec![(
        &["fullscreen_cleared"],
        json(serde_json::json!(true))
      )]),
    )?,
    vector(
      "ended with focus inside the video",
      listener_page(true, std::vec![invoke("inner", "focus")?])?,
      media_listeners()?,
      std::vec![dispatch("vid", ended)?, call_global("probe")?],
      probe(std::vec![
        (&["focus_on_link"], json(serde_json::json!(true))),
        (&["focus_on_inner"], json(serde_json::json!(false)))
      ]),
    )?,
    vector(
      "ended with focus elsewhere",
      listener_page(true, std::vec![])?,
      media_listeners()?,
      std::vec![dispatch("vid", ended)?, call_global("probe")?],
      probe(std::vec![
        (&["focus_on_link"], json(serde_json::json!(false))),
        (&["focus_on_inner"], json(serde_json::json!(false)))
      ]),
    )?,
    vector(
      "ended with focus inside the video and no link",
      listener_page(false, std::vec![invoke("inner", "focus")?])?,
      media_listeners()?,
      std::vec![dispatch("vid", ended)?, call_global("probe")?],
      probe(std::vec![(
        &["focus_on_inner"],
        json(serde_json::json!(true))
      )]),
    )?,
  ])
}

#[test]
fn play_pauses_and_mutes_unless_the_link_says_it_is_open() -> std::result::Result<(), Failure> {
  // Vectors: with the link expanded the playing video is left alone; with the link not expanded, expanded
  // "false", or absent, it is paused and muted; a `play` on a video outside the area changes nothing.
  // Justification: `link === null || link.getAttribute("aria-expanded") !== "true"`: the null arm and the
  // value arm are separate; and the area guard keeps other videos on the page alone.
  let play = typewright::domain::vectors::dom_event::DomEvent::MediaPlay;
  let playing = || -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
    std::result::Result::Ok(std::vec![invoke("vid", "play")?])
  };
  let reads = |muted: bool, paused: bool| -> std::vec::Vec<Read> {
    std::vec![
      (&["vid", "muted"], json(serde_json::json!(muted))),
      (&["vid", "paused"], json(serde_json::json!(paused)))
    ]
  };
  let with_link = |value: &str| -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
    let mut extra = playing()?;
    extra.push(attribute("link", "aria-expanded", value)?);
    std::result::Result::Ok(extra)
  };
  accept_all(std::vec![
    vector(
      "play, link open",
      listener_page(true, with_link("true")?)?,
      media_listeners()?,
      std::vec![dispatch("vid", play)?],
      reads(false, false)
    )?,
    vector(
      "play, link closed",
      listener_page(true, with_link("false")?)?,
      media_listeners()?,
      std::vec![dispatch("vid", play)?],
      reads(true, true)
    )?,
    vector(
      "play, link has no aria-expanded",
      listener_page(true, playing()?)?,
      media_listeners()?,
      std::vec![dispatch("vid", play)?],
      reads(true, true)
    )?,
    vector(
      "play, no link on the page",
      listener_page(false, playing()?)?,
      media_listeners()?,
      std::vec![dispatch("vid", play)?],
      reads(true, true)
    )?,
    vector(
      "play on a video outside the area",
      listener_page(true, std::vec![invoke("outside", "play")?])?,
      media_listeners()?,
      std::vec![dispatch("outside", play)?],
      std::vec![
        (&["outside", "muted"], json(serde_json::json!(false))),
        (&["outside", "paused"], json(serde_json::json!(false)))
      ]
    )?,
  ])
}

#[test]
fn a_vector_whose_expectation_is_wrong_is_not_accepted() -> std::result::Result<(), Failure> {
  // Test: the same click vector with `muted` expected the wrong way round is a Mismatch carrying both
  // outcomes, and a vector the harness refuses is Refused; neither is accepted.
  // Justification: a runner that accepted a wrong expectation would make every green vector meaningless;
  // this is the control that the runner can fail.
  let plain = typewright::domain::vectors::dom_event::DomEvent::plain_click();
  let wrong = vector(
    "wrong expectation",
    click_page("video", muted_at_seven()?)?,
    click_handler()?,
    std::vec![dispatch("trigger", plain)?],
    film_reads(true, false, 0),
  )?;
  match typewright_boa::run_vector::run_vector(&wrong) {
    std::result::Result::Err(typewright_boa::vector_failure::VectorFailure::Mismatch {
      name,
      expected,
      actual,
    }) => {
      std::assert_eq!(name, "wrong expectation");
      std::assert_ne!(expected, actual);
    }
    other => std::panic!("expected a Mismatch, got {other:?}"),
  }
  let mut refused = vector(
    "refused",
    click_page("video", std::vec![])?,
    click_handler()?,
    std::vec![dispatch("ghost", plain)?],
    std::vec![],
  )?;
  refused.expected = typewright::domain::vectors::session_outcome::SessionOutcome::empty(
    refused.session.host.env.settled(),
  );
  std::assert!(std::matches!(
    typewright_boa::run_vector::run_vector(&refused),
    std::result::Result::Err(typewright_boa::vector_failure::VectorFailure::Refused { .. })
  ));
  std::result::Result::Ok(())
}

/// The gate's script: a primary click on anything that contains the film mutes it.
fn primary_click_gate()
-> std::result::Result<typewright::domain::ts_module::module::TsModule, Failure> {
  std::result::Result::Ok(
    typewright::examples::primary_click_gate::primary_click_gate(
      typewright::domain::artifact::script_kind::ScriptKind::Classic,
    )?
    .module()
    .clone(),
  )
}

#[test]
fn a_primary_click_on_anything_that_contains_the_film_mutes_it_and_nothing_else_does()
-> std::result::Result<(), Failure> {
  // Vectors: a primary click on the media box, and on the film itself, mutes it; a secondary click on the
  // media box, a primary click on a stranger, on the trigger (which does not contain the film), and on the
  // document do not; with a `div` in place of the video the guard returns and nothing throws.
  // Justification: the program is `event.button === 0 && target.contains(found)`. The secondary click on
  // the box separates `&&` from `||` (`button === 0` is false but `contains` is true); the primary click on
  // the box separates `===` from `!==`. These are the vectors the first mutation run lacked.
  let click = |button: u8| typewright::domain::vectors::dom_event::DomEvent::MouseClick {
    button,
    meta_key: false,
    ctrl_key: false,
    shift_key: false,
    alt_key: false,
  };
  let unmuted = film_reads_muted(false);
  let muted = film_reads_muted(true);
  accept_all(std::vec![
    vector(
      "primary click on the media box",
      click_page("video", std::vec![])?,
      primary_click_gate()?,
      std::vec![dispatch("media", click(0))?],
      muted.clone()
    )?,
    vector(
      "primary click on the film itself",
      click_page("video", std::vec![])?,
      primary_click_gate()?,
      std::vec![dispatch("film", click(0))?],
      muted
    )?,
    vector(
      "secondary click on the media box",
      click_page("video", std::vec![])?,
      primary_click_gate()?,
      std::vec![dispatch("media", click(2))?],
      unmuted.clone()
    )?,
    vector(
      "primary click on a stranger",
      click_page("video", std::vec![])?,
      primary_click_gate()?,
      std::vec![dispatch("stranger", click(0))?],
      unmuted.clone()
    )?,
    vector(
      "primary click on the trigger",
      click_page("video", std::vec![])?,
      primary_click_gate()?,
      std::vec![dispatch("trigger", click(0))?],
      unmuted.clone()
    )?,
    vector(
      "primary click on the document",
      click_page("video", std::vec![])?,
      primary_click_gate()?,
      std::vec![dispatch("document", click(0))?],
      unmuted
    )?,
    vector(
      "primary click on the media box when the media is a div",
      click_page("div", std::vec![])?,
      primary_click_gate()?,
      std::vec![dispatch("media", click(0))?],
      std::vec![(&["film", "muted"] as &'static [&'static str], undefined())],
    )?,
  ])
}

fn film_reads_muted(muted: bool) -> std::vec::Vec<Read> {
  std::vec![(&["film", "muted"], json(serde_json::json!(muted)))]
}

// The same program whose two projections the root suite pins.
#[path = "../../../tests/fixtures/array_iteration.rs"]
mod array_iteration;

#[test]
fn array_iteration_computes_each_result() -> std::result::Result<(), Failure> {
  // Test: observe every combinator, including the empty reduction, missing match and visit order.
  // Justification: only execution checks the callbacks ran with the intended arguments and seed.
  let program = array_iteration::program()?;
  let expect: std::vec::Vec<Read> = std::vec![
    (&["mapped"], json(serde_json::json!([true, false, true]))),
    (&["filtered"], json(serde_json::json!([2, 3]))),
    (&["first"], json(serde_json::json!(2))),
    (&["any"], json(serde_json::json!(true))),
    (&["all"], json(serde_json::json!(false))),
    (&["reduced"], json(serde_json::json!(true))),
    (&["seed"], json(serde_json::json!(true))),
    (&["visited"], json(serde_json::json!([0, 2, 1, 3]))),
    (&["missing"], undefined()),
  ];
  let mut body = program.module().body().to_vec();
  let probes = expect
    .iter()
    .map(|(path, _)| publish(path[0]))
    .collect::<std::result::Result<std::vec::Vec<_>, _>>()?;
  body.extend(probes);
  let observed = typewright::domain::ts_module::module::TsModule::iife(
    program.kind(),
    program.module().style(),
    body,
  );
  accept_all(std::vec![vector(
    "typed array iteration",
    std::vec![],
    observed,
    std::vec![],
    expect
  )?])
}

// The byte-pinned program also feeds the independent parser.
#[path = "../../../tests/fixtures/typed_async.rs"]
mod typed_async;

#[test]
fn typed_async_resolves_the_checked_value() -> std::result::Result<(), Failure> {
  // Test: observe the boolean delivered after the nested async calls and await.
  // Justification: skipping the await compares a promise object with seven and delivers false.
  let program = typed_async::program()?;
  let mut body = program.module().body().to_vec();
  let settled = crate::common::listener_of(std::vec![crate::common::set_global(
    "settled",
    crate::common::name("e")?
  )?,])?;
  body.push(crate::common::run(crate::common::call(
    crate::common::name("result")?,
    "then",
    std::vec![settled],
  )?));
  let observed = typewright::domain::ts_module::module::TsModule::iife(
    program.kind(),
    program.module().style(),
    body,
  );
  accept_all(std::vec![vector(
    "typed async fulfilment",
    std::vec![],
    observed,
    std::vec![],
    std::vec![(&["settled"], json(serde_json::json!(true)))]
  )?])
}

// The byte-pinned Unicode destructuring program.
#[path = "../../../tests/fixtures/unicode_pattern.rs"]
mod unicode_pattern;

#[test]
fn unicode_destructuring_reads_each_bound_value() -> std::result::Result<(), Failure> {
  // Test: read the value, the remaining array and the remaining object through their Unicode bindings.
  // Justification: executing the nested pattern checks that each printed name denotes the intended place.
  let program = unicode_pattern::program()?;
  let mut body = program.body().to_vec();
  body.push(publish("values")?);
  let observed =
    typewright::domain::ts_module::module::TsModule::iife(program.kind(), program.style(), body);
  accept_all(vec![vector(
    "Unicode pattern bindings",
    vec![],
    observed,
    vec![],
    vec![(
      &["values"],
      json(serde_json::json!([2, [9], {"other": 5}, 2])),
    )],
  )?])
}

// The typed text door's byte-pinned program.
#[path = "../../../tests/fixtures/plain_text.rs"]
mod plain_text;

#[test]
fn the_text_door_keeps_markup_like_text_as_text() -> std::result::Result<(), Failure> {
  // Test: on a page with a `p` and a `span`, the typed text door's program leaves the paragraph's text `<b>x</b>` as
  // one text node (its first child is a text node, type 3, holding those eight characters, with no sibling) and the
  // span's text `saved`; nothing else is observed.
  // Justification: a `textContent` write never parses its value, so markup-like text must stay text, not become a `b`
  // element; this runs the printed JavaScript, which the root crate pins byte for byte, so the bytes and the behaviour
  // describe one program.
  let page = std::vec![
    element("greeting", "p")?,
    element("state", "span")?,
    append(body()?, "greeting")?,
    append(body()?, "state")?,
    publish("greeting")?,
    publish("state")?,
  ];
  accept_all(std::vec![vector(
    "typed text door",
    page,
    plain_text::program()?.module().clone(),
    std::vec![],
    std::vec![
      (
        &["greeting", "textContent"],
        json(serde_json::json!("<b>x</b>"))
      ),
      (
        &["greeting", "firstChild", "nodeType"],
        json(serde_json::json!(3))
      ),
      (
        &["greeting", "firstChild", "data"],
        json(serde_json::json!("<b>x</b>"))
      ),
      (
        &["greeting", "firstChild", "nextSibling"],
        json(serde_json::Value::Null)
      ),
      (&["state", "textContent"], json(serde_json::json!("saved"))),
    ],
  )?])
}

// The typed range's byte-pinned program.
#[path = "../../../tests/fixtures/text_range.rs"]
mod text_range;

#[test]
fn the_typed_range_inserts_markup_like_text_as_a_text_node_at_the_start()
-> std::result::Result<(), Failure> {
  // Test: on a page with a `p` that holds the text node `tail`, the typed range's program leaves the paragraph's text
  // `<b>x</b>tail`: its first child is a text node (type 3) holding `<b>x</b>`, its second the text node `tail`, and
  // there is no third; nothing else is observed.
  // Justification: a range made by `selectNodeContents` starts at offset 0, so `insertNode` puts the node before the
  // paragraph's children, and a text node's data is never parsed, so markup-like text stays text, not a `b` element;
  // this runs the printed JavaScript, which the root crate pins byte for byte, so the bytes and the behaviour describe
  // one program.
  let page = std::vec![
    element("note", "p")?,
    crate::common::bind(
      "tail",
      crate::common::call(
        crate::common::name("document")?,
        "createTextNode",
        std::vec![crate::common::text("tail")],
      )?,
    )?,
    append(crate::common::name("note")?, "tail")?,
    append(body()?, "note")?,
    publish("note")?,
  ];
  accept_all(std::vec![vector(
    "typed range",
    page,
    text_range::program(false)?.module().clone(),
    std::vec![],
    std::vec![
      (
        &["note", "textContent"],
        json(serde_json::json!("<b>x</b>tail"))
      ),
      (
        &["note", "firstChild", "nodeType"],
        json(serde_json::json!(3))
      ),
      (
        &["note", "firstChild", "data"],
        json(serde_json::json!("<b>x</b>"))
      ),
      (
        &["note", "firstChild", "nextSibling", "data"],
        json(serde_json::json!("tail"))
      ),
      (
        &["note", "firstChild", "nextSibling", "nextSibling"],
        json(serde_json::Value::Null)
      ),
    ],
  )?])
}

#[test]
fn detaching_the_selected_element_prevents_the_next_range_insert() -> Result<(), Failure> {
  let page = vec![
    element("wrapper", "div")?,
    element("note", "p")?,
    append(crate::common::name("wrapper")?, "note")?,
    append(body()?, "wrapper")?,
    publish("wrapper")?,
    publish("note")?,
  ];
  accept_all(vec![vector(
    "typed range after removal",
    page,
    text_range::program(true)?.module().clone(),
    vec![],
    vec![
      (&["note", "parentNode"], json(serde_json::Value::Null)),
      (
        &["note", "textContent"],
        json(serde_json::json!("<b>x</b>")),
      ),
      (
        &["wrapper", "textContent"],
        json(serde_json::json!("after")),
      ),
    ],
  )?])
}

// The content-model door's byte-pinned program.
#[path = "../../../tests/fixtures/insert_before.rs"]
mod insert_before;

#[test]
fn the_insertion_door_appends_on_a_null_reference_and_lands_before_a_reference()
-> std::result::Result<(), Failure> {
  // Test: on a page with a `p` holding the text node `tail`, the program leaves the paragraph's text
  // `tail<b>mid</b>end`: `end` was appended after `tail` (no reference), and `mid`, a text node, landed before `end`;
  // there is no fourth child.
  // Justification: a null reference appends at the end and a reference that is still a child of the parent takes the
  // node in front of it; the text stays text. This runs the printed JavaScript the root crate pins byte for byte.
  let page = std::vec![
    element("note", "p")?,
    crate::common::bind(
      "tail",
      crate::common::call(
        crate::common::name("document")?,
        "createTextNode",
        std::vec![crate::common::text("tail")],
      )?,
    )?,
    append(crate::common::name("note")?, "tail")?,
    append(body()?, "note")?,
    publish("note")?,
  ];
  accept_all(std::vec![vector(
    "insert before",
    page,
    insert_before::program()?.module().clone(),
    std::vec![],
    std::vec![
      (
        &["note", "textContent"],
        json(serde_json::json!("tail<b>mid</b>end"))
      ),
      (
        &["note", "firstChild", "nextSibling", "data"],
        json(serde_json::json!("<b>mid</b>"))
      ),
      (
        &["note", "firstChild", "nextSibling", "nextSibling", "data"],
        json(serde_json::json!("end"))
      ),
      (
        &[
          "note",
          "firstChild",
          "nextSibling",
          "nextSibling",
          "nextSibling"
        ],
        json(serde_json::Value::Null)
      ),
    ],
  )?])
}

/// The site rows' page: a `div` holding `ul#stc-site-list`, and with `footer` a `p` after it.
fn site_rows_page(footer: bool) -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  let mut page = std::vec![
    element("holder", "div")?,
    element("list", "ul")?,
    attribute("list", "id", "stc-site-list")?,
    append(crate::common::name("holder")?, "list")?,
  ];
  if footer {
    page.push(element("footer", "p")?);
    page.push(assign("footer", "textContent", crate::common::text("end"))?);
    page.push(append(crate::common::name("holder")?, "footer")?);
  }
  page.push(append(body()?, "holder")?);
  page.push(publish("holder")?);
  std::result::Result::Ok(page)
}

#[test]
fn the_site_rows_append_after_a_last_list_and_put_each_checkbox_first_in_its_label()
-> std::result::Result<(), Failure> {
  // Test: with `#stc-site-list` the holder's last child, the `h2`, `p` and `ul` each land after it in that order (each
  // reference, a `nextSibling`, is `null`, so each appends), then the two labels; each label's first child is its
  // checkbox `input`, before its text.
  // Justification: a `null` reference appends, a reference that is still a child takes the node before it, and the
  // built elements reach the page whole; this runs the printed JavaScript the root crate pins byte for byte.
  accept_all(std::vec![vector(
    "site rows, list last",
    site_rows_page(false)?,
    typewright::examples::extension_popup::site_rows()?
      .module()
      .clone(),
    std::vec![],
    std::vec![
      (
        &["holder", "firstChild", "nodeName"],
        json(serde_json::json!("UL"))
      ),
      (
        &["holder", "firstChild", "nextSibling", "nodeName"],
        json(serde_json::json!("H2"))
      ),
      (
        &[
          "holder",
          "firstChild",
          "nextSibling",
          "nextSibling",
          "nodeName"
        ],
        json(serde_json::json!("P"))
      ),
      (
        &[
          "holder",
          "firstChild",
          "nextSibling",
          "nextSibling",
          "nextSibling",
          "nodeName"
        ],
        json(serde_json::json!("UL"))
      ),
      (
        &["holder", "textContent"],
        json(serde_json::json!(
          "SitesAllowed sites run the extension.AllowPause"
        ))
      ),
      (
        &["holder", "lastChild", "nodeName"],
        json(serde_json::json!("LABEL"))
      ),
      (
        &["holder", "lastChild", "firstChild", "nodeName"],
        json(serde_json::json!("INPUT"))
      ),
      (
        &["holder", "lastChild", "firstChild", "type"],
        json(serde_json::json!("checkbox"))
      ),
      (
        &["holder", "lastChild", "firstChild", "nextSibling", "data"],
        json(serde_json::json!("Pause"))
      ),
      (
        &[
          "holder",
          "lastChild",
          "previousSibling",
          "firstChild",
          "nodeName"
        ],
        json(serde_json::json!("INPUT"))
      ),
    ],
  )?])
}

#[test]
fn the_site_rows_land_before_a_footer_that_follows_the_list() -> std::result::Result<(), Failure> {
  // Test: with a footer `p` after `#stc-site-list`, the `h2`, `p` and `ul` land between the list and the footer, in
  // that order, each before the previous node's next sibling; the labels follow the footer.
  // Justification: a reference that is a child of the holder takes the new node before it, so the chain keeps its
  // order ahead of whatever followed the list.
  accept_all(std::vec![vector(
    "site rows, footer after the list",
    site_rows_page(true)?,
    typewright::examples::extension_popup::site_rows()?
      .module()
      .clone(),
    std::vec![],
    std::vec![
      (
        &["holder", "firstChild", "nextSibling", "nodeName"],
        json(serde_json::json!("H2"))
      ),
      (
        &[
          "holder",
          "firstChild",
          "nextSibling",
          "nextSibling",
          "nextSibling",
          "nodeName"
        ],
        json(serde_json::json!("UL"))
      ),
      (
        &[
          "holder",
          "firstChild",
          "nextSibling",
          "nextSibling",
          "nextSibling",
          "nextSibling",
          "textContent"
        ],
        json(serde_json::json!("end"))
      ),
      (
        &["holder", "textContent"],
        json(serde_json::json!(
          "SitesAllowed sites run the extension.endAllowPause"
        ))
      ),
    ],
  )?])
}

/// A page whose `#stc-site-list` sits in a `<tag>` holder, published as `holder`.
fn site_rows_in(tag: &str) -> std::result::Result<std::vec::Vec<Stmt>, Failure> {
  std::result::Result::Ok(std::vec![
    element("holder", tag)?,
    element("list", "ul")?,
    attribute("list", "id", "stc-site-list")?,
    append(crate::common::name("holder")?, "list")?,
    append(body()?, "holder")?,
    publish("holder")?,
  ])
}

#[test]
fn the_site_rows_go_into_a_found_section_and_skip_a_holder_of_another_tag()
-> std::result::Result<(), Failure> {
  // Test: with a `section` holder, the section variant inserts the `h2`, `p`, `ul` and both labels after the list;
  // with a `div` holder, an `HTMLElement` of another tag, it returns at the tag check and the holder keeps only the
  // list.
  // Justification: the tag check is what makes a found `HTMLElement` a flow parent; a holder of another tag must
  // degrade as a failed `instanceof` does, not be written into.
  accept_all(std::vec![
    vector(
      "site rows, section holder",
      site_rows_in("section")?,
      typewright::examples::extension_popup::site_rows_in_section()?
        .module()
        .clone(),
      std::vec![],
      std::vec![
        (
          &["holder", "firstChild", "nextSibling", "nodeName"],
          json(serde_json::json!("H2"))
        ),
        (
          &["holder", "textContent"],
          json(serde_json::json!(
            "SitesAllowed sites run the extension.AllowPause"
          ))
        ),
        (
          &["holder", "lastChild", "firstChild", "type"],
          json(serde_json::json!("checkbox"))
        ),
      ],
    )?,
    vector(
      "site rows, div holder skipped",
      site_rows_in("div")?,
      typewright::examples::extension_popup::site_rows_in_section()?
        .module()
        .clone(),
      std::vec![],
      std::vec![
        (
          &["holder", "firstChild", "nodeName"],
          json(serde_json::json!("UL"))
        ),
        (
          &["holder", "firstChild", "nextSibling"],
          json(serde_json::Value::Null)
        ),
      ],
    )?,
  ])
}

#[test]
fn the_toggle_handler_sees_its_checkbox_checked_on_change() -> std::result::Result<(), Failure> {
  // Test: on a page with `div#toggles` and a `report` that keeps its text as `checkedText`, the toggle's checkbox lands
  // in the div; a kickoff checks it, a `change` dispatched at it runs the handler, and `checkedText` is `true`.
  // Justification: `widen` prints nothing, so the listener is on the built checkbox itself, and its handler reads
  // that element's `checked`.
  let keep = Expr::value_arrow(
    std::vec![
      typewright::domain::ts_module::binding::Binding::untyped(crate::common::ident("key")?),
      typewright::domain::ts_module::binding::Binding::untyped(crate::common::ident("text")?),
    ],
    std::option::Option::None,
    Expr::assign(
      typewright::domain::ts_module::reference::Reference::member(
        crate::common::name("globalThis")?,
        typewright::domain::ts_module::member_name::MemberName::new("checkedText")?,
      ),
      crate::common::name("text")?,
    ),
  );
  let check = arrow(
    &[],
    std::vec![crate::common::run(Expr::assign(
      typewright::domain::ts_module::reference::Reference::member(
        crate::common::dot(crate::common::name("toggles")?, "firstChild")?,
        typewright::domain::ts_module::member_name::MemberName::new("checked")?,
      ),
      Expr::boolean(true),
    ))],
  )?;
  let page = std::vec![
    element("toggles", "div")?,
    attribute("toggles", "id", "toggles")?,
    append(body()?, "toggles")?,
    publish("toggles")?,
    crate::common::set_global("report", keep)?,
    crate::common::set_global("check", check)?,
  ];
  accept_all(std::vec![vector(
    "toggle change",
    page,
    typewright::examples::extension_popup::toggle_listener()?
      .module()
      .clone(),
    std::vec![
      call_global("check")?,
      typewright::domain::vectors::kickoff::Kickoff::Dispatch {
        target: crate::common::path_of("toggles", &["firstChild"])?,
        event: typewright::domain::vectors::dom_event::DomEvent::FormChange,
      },
    ],
    std::vec![
      (
        &["toggles", "firstChild", "type"],
        json(serde_json::json!("checkbox"))
      ),
      (&["checkedText"], json(serde_json::json!("true"))),
    ],
  )?])
}

// The three-function cycle built through forward handles (G20); the root crate's suite pins its bytes.
#[path = "../../../tests/fixtures/forward_cycle.rs"]
mod forward_cycle;

#[test]
fn a_three_function_cycle_runs_to_its_depth_and_stops() -> std::result::Result<(), Failure> {
  // Test: `ping(2)` runs the cycle `ping -> pong -> pang` twice, the depth one lower at each `pang`, and ends at depth
  // 0, leaving the trail of every call in order; `pang(1)` enters the cycle at its third function and ends after one
  // hop.
  // Justification: the declarations are hoisted, so `ping` finds `pong` and `pong` finds `pang` though each is
  // declared after the function that calls it; a missing hoist would be a `ReferenceError`, a lost decrement would
  // not stop, and a wrong callee would change the trail.
  let program = forward_cycle::program()?;
  let mut body = program.module().body().to_vec();
  body.push(publish("trail")?);
  body.push(publish("tail")?);
  let observed = typewright::domain::ts_module::module::TsModule::iife(
    program.kind(),
    program.module().style(),
    body,
  );
  accept_all(std::vec![vector(
    "typed forward cycle",
    std::vec![],
    observed,
    std::vec![],
    std::vec![
      (
        &["trail"],
        json(serde_json::json!("ping>pong>pang>ping>pong>pang>end"))
      ),
      (&["tail"], json(serde_json::json!("pang>end"))),
    ]
  )?])
}

// The state record of G21; the root crate's suite pins its bytes.
#[path = "../../../tests/fixtures/state_session.rs"]
mod state_session;

#[test]
fn a_state_record_is_written_in_place_by_an_arrow_and_read_back() -> std::result::Result<(), Failure>
{
  // Test: the session built from its literal is passed twice to an arrow that adds one to `count`, sets `label`, clears
  // `active`, extends `url` and pushes to `tags`; read afterwards, the record holds both calls' writes, and the fields
  // the arrow did not write (`page`, `timer`) hold what the literal gave them.
  // Justification: the arrow writes the object it was passed, not a copy, so the reads after the calls see the writes;
  // a write printed to another field, or a read of another field, would leave a value the literal gave.
  let program = state_session::program()?;
  let mut body = program.module().body().to_vec();
  for name in ["count", "label", "active", "url", "tags", "page", "timer"] {
    body.push(publish(name)?);
  }
  let observed = typewright::domain::ts_module::module::TsModule::iife(
    program.kind(),
    program.module().style(),
    body,
  );
  accept_all(std::vec![vector(
    "typed state record",
    std::vec![],
    observed,
    std::vec![],
    std::vec![
      (&["count"], json(serde_json::json!(2))),
      (&["label"], json(serde_json::json!("seen"))),
      (&["active"], json(serde_json::json!(false))),
      (&["url"], json(serde_json::json!("/home##"))),
      (&["tags"], json(serde_json::json!(["home", "seen", "seen"]))),
      (&["page"], json(serde_json::json!(null))),
      (&["timer"], json(serde_json::json!(0))),
    ]
  )?])
}

// The bounded walks and the slices of G22; the root crate's suite pins their bytes.
#[path = "../../../tests/fixtures/bounded_recursion.rs"]
mod bounded_recursion;

#[path = "../../../tests/fixtures/array_slice.rs"]
mod array_slice;

#[test]
fn bounded_self_recursion_stops_at_each_bound_and_the_queue_walk_hits_its_cap()
-> std::result::Result<(), Failure> {
  // Test: on a page `body > #top > div > div > div > div > #leaf`, the counted walk from `#leaf` with depth 5 makes 5
  // hops and stops at depth 0, and from `#top` it stops at the `null` parent of the document after 4 hops (body, html,
  // the document, null); the queue walk over an array that grows at every visit stops at its cap of 4 visits, leaving
  // five elements, and the walk over an array of two stops at its end, having visited both.
  // Justification: each recursion's bound is its parameter, so each run terminates; the walk that never runs out of
  // elements shows the cap is what stops it, and the one that runs out shows the `undefined` read is.
  let program = bounded_recursion::program()?;
  let mut body = program.module().body().to_vec();
  for name in ["deep", "shallow", "queue", "visited"] {
    body.push(publish(name)?);
  }
  let observed = typewright::domain::ts_module::module::TsModule::iife(
    program.kind(),
    program.module().style(),
    body,
  );
  let page = std::vec![
    element("top", "div")?,
    attribute("top", "id", "top")?,
    append(self::body()?, "top")?,
    element("one", "div")?,
    append(crate::common::name("top")?, "one")?,
    element("two", "div")?,
    append(crate::common::name("one")?, "two")?,
    element("three", "div")?,
    append(crate::common::name("two")?, "three")?,
    element("four", "div")?,
    append(crate::common::name("three")?, "four")?,
    element("leaf", "div")?,
    attribute("leaf", "id", "leaf")?,
    append(crate::common::name("four")?, "leaf")?,
  ];
  accept_all(std::vec![vector(
    "typed bounded recursion",
    page,
    observed,
    std::vec![],
    std::vec![
      (&["deep"], json(serde_json::json!(5))),
      (&["shallow"], json(serde_json::json!(4))),
      (
        &["queue"],
        json(serde_json::json!(["a", "a>", "a>>", "a>>>", "a>>>>"]))
      ),
      (&["visited"], json(serde_json::json!(["start", "x", "y"]))),
    ]
  )?])
}

#[test]
fn slice_keeps_its_edges_and_leaves_the_array_as_it_was() -> std::result::Result<(), Failure> {
  // Test: `slice(-2)` of `[1, 2, 3]` is `[2, 3]`; a cap of 0, negated, keeps all three (`-0` is `0`); `-5`, past the
  // length, keeps all three; `slice(1, 2)` is `[2]`; `slice(3)` is empty and so is a slice of the empty array; the
  // array itself is unchanged; and the log trimmed to its last 2 lines holds `['c', 'd']`.
  // Justification: these are the edges a capped queue meets: a cap of 0, a cap at or past the length, and an empty
  // queue; the cap of 0 differs from a loop that drops elements while the length exceeds the cap, which keeps none.
  let program = array_slice::program()?;
  let mut body = program.module().body().to_vec();
  for name in [
    "items", "lastTwo", "capZero", "capPast", "middle", "none", "noneTail", "kept",
  ] {
    body.push(publish(name)?);
  }
  let observed = typewright::domain::ts_module::module::TsModule::iife(
    program.kind(),
    program.module().style(),
    body,
  );
  accept_all(std::vec![vector(
    "typed array slice",
    std::vec![],
    observed,
    std::vec![],
    std::vec![
      (&["items"], json(serde_json::json!([1, 2, 3]))),
      (&["lastTwo"], json(serde_json::json!([2, 3]))),
      (&["capZero"], json(serde_json::json!([1, 2, 3]))),
      (&["capPast"], json(serde_json::json!([1, 2, 3]))),
      (&["middle"], json(serde_json::json!([2]))),
      (&["none"], json(serde_json::json!([]))),
      (&["noneTail"], json(serde_json::json!([]))),
      (&["kept"], json(serde_json::json!(["c", "d"]))),
    ]
  )?])
}

#[test]
fn ended_lets_an_error_the_pages_done_throws_escape_the_listener()
-> std::result::Result<(), Failure> {
  // Test: a page whose `hook.done` throws `new Error("the page's done failed")`: `ended` on the video in the area
  // fails the session at the kickoff that dispatched it, with that error's message.
  // Justification: the contract check binds `null` instead of throwing, so no `try` stands around the call, and an
  // error the page's own code throws is never swallowed: it escapes the listener, as it did before the contract
  // (the harness fails a session whose listener throws).
  let throwing_hook = crate::common::set_global(
    "hook",
    Expr::object(std::vec![(
      "done",
      arrow(
        &["event"],
        std::vec![Stmt::Throw(Expr::construct(
          crate::common::name("Error")?,
          std::vec![crate::common::text("the page's done failed")],
        ))],
      )?
    )])?,
  )?;
  let built = vector(
    "ended, the page's done throws",
    listener_page(true, std::vec![throwing_hook])?,
    media_listeners()?,
    std::vec![dispatch(
      "vid",
      typewright::domain::vectors::dom_event::DomEvent::MediaEnded
    )?],
    std::vec![],
  )?;
  match typewright_boa::run_session::run_session(&built.session) {
    std::result::Result::Err(typewright_boa::harness_error::HarnessError::ScriptFailed {
      stage,
      message,
    }) => {
      std::assert_eq!(stage, "kickoff 0");
      std::assert!(message.contains("the page's done failed"), "{message}");
    }
    other => std::panic!("expected the page's error to escape at kickoff 0, got {other:?}"),
  }
  std::result::Result::Ok(())
}

// Forward functions in an `if` and in an arrow's body (the owner's ruling "Allow it, prove at run (Recommended)"); the
// root crate's suite pins their bytes.
#[path = "../../../tests/fixtures/nested_forward.rs"]
mod nested_forward;

/// `Object.prototype.hasOwnProperty.call(globalThis, '<name>')`: whether the global object has its own property `name`.
fn own_global(name: &str) -> std::result::Result<Expr, Failure> {
  crate::common::call(
    crate::common::dot(
      crate::common::dot(crate::common::name("Object")?, "prototype")?,
      "hasOwnProperty",
    )?,
    "call",
    std::vec![
      crate::common::name("globalThis")?,
      crate::common::text(name)
    ],
  )
}

#[test]
fn a_forward_in_an_if_or_an_arrow_runs_the_same_as_a_classic_script_and_as_a_module()
-> std::result::Result<(), Failure> {
  // Test: the same typed program, run as a classic script (sloppy mode) and as a module (strict mode), gives the same
  // values: `pong(2)`, called in the `if`'s block where `ping` and `pong` are declared, is "pong>ping>pong>end", and
  // `count(3)`, whose body declares and calls `down`, is 3. After the run, a page script (the prelude's `probe`, called
  // by the kickoff) finds no own property `ping`, `pong` or `down` on `globalThis`, reads `typeof` of each name as
  // "undefined", and the reads of the three global paths are `undefined`.
  // Justification: in sloppy mode a function declared in a block also gets a `var` binding in the enclosing function
  // (Annex B.3.3), which strict mode does not; that binding is in the script's own function, so neither mode may
  // create a global or let the page see the name, and the values the program computes must not depend on the mode.
  let mut vectors = std::vec::Vec::new();
  for (label, kind) in [
    (
      "classic",
      typewright::domain::artifact::script_kind::ScriptKind::Classic,
    ),
    (
      "module",
      typewright::domain::artifact::script_kind::ScriptKind::Module,
    ),
  ] {
    let program = nested_forward::program(kind)?;
    let mut body = std::vec::Vec::new();
    for stmt in program.module().body() {
      match stmt {
        Stmt::If {
          test,
          consequent,
          alternate,
        } => {
          let mut consequent = consequent.clone();
          consequent.push(publish("inner")?);
          body.push(Stmt::If {
            test: test.clone(),
            consequent,
            alternate: alternate.clone(),
          });
        }
        other => body.push(other.clone()),
      }
    }
    body.push(publish("steps")?);
    let observed = typewright::domain::ts_module::module::TsModule::iife(
      program.kind(),
      program.module().style(),
      body,
    );
    let space = || crate::common::text(" ");
    let seen = typewright::examples::l0::plus(
      typewright::examples::l0::plus(
        typewright::examples::l0::plus(
          typewright::examples::l0::plus(Expr::type_of(crate::common::name("ping")?), space()),
          Expr::type_of(crate::common::name("pong")?),
        ),
        space(),
      ),
      Expr::type_of(crate::common::name("down")?),
    );
    let page = std::vec![crate::common::set_global(
      "probe",
      arrow(
        &[],
        std::vec![
          crate::common::set_global("seen", seen)?,
          crate::common::set_global("pingOwn", own_global("ping")?)?,
          crate::common::set_global("pongOwn", own_global("pong")?)?,
          crate::common::set_global("downOwn", own_global("down")?)?,
        ],
      )?,
    )?];
    vectors.push(vector(
      &std::format!("nested forwards, {label}"),
      page,
      observed,
      std::vec![call_global("probe")?],
      std::vec![
        (&["inner"], json(serde_json::json!("pong>ping>pong>end"))),
        (&["steps"], json(serde_json::json!(3))),
        (
          &["seen"],
          json(serde_json::json!("undefined undefined undefined"))
        ),
        (&["pingOwn"], json(serde_json::json!(false))),
        (&["pongOwn"], json(serde_json::json!(false))),
        (&["downOwn"], json(serde_json::json!(false))),
        (&["ping"], undefined()),
        (&["pong"], undefined()),
        (&["down"], undefined()),
      ],
    )?);
  }
  accept_all(vectors)
}
