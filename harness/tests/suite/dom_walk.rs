//! A page's buttons walked with `Block::walk` (tour gap G9, on the owner's rulings "Typed list recursion (Recommended)" and
//! "Arm ends the step (Recommended)").
//!
//! The typed program of `tests/suite/typed_walk.rs` in the root crate, built here through the typed layer (the suite's
//! `dom-ui-events` dev-dependency) and pinned to the same JavaScript, runs in Boa against the DOM host: it walks
//! `document.getElementsByName('choice')`, skips a button that has `disabled` (`continue;`), gives every other one a
//! click listener that sets its `ariaPressed` to `'true'`, and ends the walk (`break;`) after the first one that has
//! `data-last`. Each button is then clicked, so the pressed ones are exactly those that got a listener. The list is the
//! host's live `NodeList` (`harness/src/dom/get_elements_by_name.rs`), iterated by `for…of` through
//! `NodeList.prototype[Symbol.iterator]`. Expected values are declared from the program's rule, never copied from a
//! run.
//!
//! Revision History
//! - 2026-12-01T18:44:44Z @AI(typewright-v1 tour gap G9, on the owner's rulings "Typed list recursion (Recommended)" and "Arm ends the step (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T18:00:35Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

type Failure = crate::common::Failure;
type Stmt = crate::common::Stmt;

/// The JavaScript of the typed program, the bytes `tests/suite/typed_walk.rs` pins in the root crate.
const PRINTED: &str = "(function () {\n  const buttons = document.getElementsByName('choice');\n  for (const button of buttons) {\n    if (button.hasAttribute('disabled')) {\n      continue;\n    }\n    button.addEventListener('click', (event) => {\n      button.ariaPressed = 'true';\n    }, false);\n    if (button.hasAttribute('data-last')) {\n      break;\n    }\n  }\n})();\n";

/// The typed program of `tests/suite/typed_walk.rs`, built through the same typed-layer calls.
fn walk_buttons()
-> Result<typewright::rust::program::Program, typewright::error::build_error::BuildError> {
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let choice = b.string("choice");
      let found = typewright::rust::dom::core::document::DocumentMembers::get_elements_by_name(
        &*document, &choice,
      )?;
      let buttons = b.constant("buttons", &found)?;
      b.walk(&buttons, "button", |b, button| {
        let disabled = b.string("disabled");
        let skipped = typewright::rust::dom::core::element::ElementMembers::has_attribute(
          &**button, &disabled,
        )?;
        b.when(&skipped, |b| Ok(b.again()))?;
        b.listen(
          &**button,
          typewright::rust::click::Click,
          "event",
          false,
          |listener, _event| {
            let on = listener.string("true");
            typewright::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_pressed(
              &**button, listener, &on,
            )
          },
        )?;
        let marker = b.string("data-last");
        let last =
          typewright::rust::dom::core::element::ElementMembers::has_attribute(&**button, &marker)?;
        b.when(&last, |b| Ok(b.stop()))?;
        Ok(b.again())
      })
    },
  )
}

/// A page of `button` elements appended to the body in order, each published as its global and carrying its
/// attributes.
fn buttons_page(buttons: &[(&str, &[(&str, &str)])]) -> Result<Vec<Stmt>, Failure> {
  let mut page = Vec::new();
  for (global, attributes) in buttons {
    page.extend(crate::common::element(global, "button", attributes)?);
    page.push(crate::common::on_page(global)?);
  }
  Ok(page)
}

/// A vector of the typed program on `buttons_page(buttons)`: every button is clicked, in page order, and each one's
/// `ariaPressed` is read, expected as `pressed` in the same order.
fn walk_vector(
  name: &str,
  module: &typewright::domain::ts_module::module::TsModule,
  buttons: &[(&str, &[(&str, &str)])],
  pressed: &[serde_json::Value],
) -> Result<typewright::domain::vectors::round_trip_vector::RoundTripVector, Failure> {
  let paths: Vec<[&str; 2]> = buttons
    .iter()
    .map(|(global, _)| [*global, "ariaPressed"])
    .collect();
  let reads: Vec<&[&str]> = paths.iter().map(|path| path.as_slice()).collect();
  let kickoffs = buttons
    .iter()
    .map(|(global, _)| crate::common::round_trip::click_at(global))
    .collect::<Result<Vec<_>, Failure>>()?;
  let session =
    crate::common::round_trip::session_of(buttons_page(buttons)?, module, kickoffs, &reads)?;
  let rows = reads
    .iter()
    .zip(pressed)
    .map(|(path, value)| crate::common::round_trip::found(path, value.clone()))
    .collect::<Result<Vec<_>, Failure>>()?;
  Ok(crate::common::round_trip::expecting(name, session, rows))
}

#[test]
fn the_typed_walk_presses_the_buttons_it_reached_and_skipped_none_it_should_not()
-> Result<(), Failure> {
  // Test: the typed program prints the JavaScript the root crate pins. On a page of `plain`, `off` (`disabled`),
  // `last` (`data-last`) and `after`, all named `choice`, and `other`, named `other`, clicking each presses `plain`
  // and `last` only: `off` was skipped, the walk ended at `last` before `after`, and `other` is not in the list. On a
  // page whose first `choice` button has `data-last`, only it is pressed. On a page with no `choice` button, nothing
  // is pressed.
  // Justification: a skipped item must get no listener (`continue;`), the item that ends the walk must keep the
  // statements before its `break;`, no item after it may be visited, and the list must be the document's buttons of
  // that name in tree order; a press is the observable trace of a listener, so each button's `ariaPressed` says
  // whether the walk reached it.
  let module = walk_buttons()?;
  std::assert_eq!(
    typewright::domain::compile_native::compile_native(module.module()).js(),
    PRINTED
  );
  let pressed = || serde_json::json!("true");
  let choice: &[(&str, &str)] = &[("name", "choice")];
  let off: &[(&str, &str)] = &[("name", "choice"), ("disabled", "")];
  let last: &[(&str, &str)] = &[("name", "choice"), ("data-last", "")];
  let other: &[(&str, &str)] = &[("name", "other")];
  crate::common::round_trip::accept(vec![
    walk_vector(
      "typed walk: the disabled button is skipped and the walk ends at the marked one",
      module.module(),
      &[
        ("plain", choice),
        ("off", off),
        ("last", last),
        ("after", choice),
        ("other", other),
      ],
      &[
        pressed(),
        serde_json::Value::Null,
        pressed(),
        serde_json::Value::Null,
        serde_json::Value::Null,
      ],
    )?,
    walk_vector(
      "typed walk: a marked first button ends the walk after its own listener",
      module.module(),
      &[("first", last), ("second", choice)],
      &[pressed(), serde_json::Value::Null],
    )?,
    walk_vector(
      "typed walk: a page with no button of the name is left alone",
      module.module(),
      &[("other", other)],
      &[serde_json::Value::Null],
    )?,
  ])
}
