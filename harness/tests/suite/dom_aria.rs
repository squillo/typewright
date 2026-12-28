//! ARIA state through the DOM host: the `string | null` properties of lib.dom's `ARIAMixin`, reflected as their
//! content attributes (tour gap G4, on the owner's ruling "Generated ARIA properties (Recommended)").
//!
//! The rule is ARIA's: `ariaPressed` reflects `aria-pressed`, `ariaColIndexText` reflects `aria-colindextext`, `role`
//! reflects `role`; the getter gives the attribute's value or `null` when it is absent, a string sets the attribute
//! and `null` (or `undefined`) removes it. The attribute is the one source of truth, so `getAttribute`,
//! `setAttribute`, `hasAttribute` and the selector engine see what the property wrote, and the property sees what
//! they wrote. The element-reference properties (`ariaActiveDescendantElement` and the seven `aria*Elements`) are not
//! strings and are not bound. `className` and `id` still read `""` when absent (`dom_attributes.rs`).
//!
//! The last test runs the typed program of `tests/suite/typed_aria.rs` in the root crate, built here through the
//! typed layer (the suite's `dom-core` dev-dependency) and pinned to the same JavaScript, and checks the attributes it
//! leaves. Every other script is a `TsModule` the generator printed from the model; nothing here is hand-written
//! JavaScript. Expected values are declared from the rule, never copied from a run.
//!
//! Revision History
//! - 2026-12-01T01:50:51Z @AI(typewright-v1 G4 ARIA state, on the owner's ruling "Generated ARIA properties (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T04:06:38Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): the typed program removes `aria-pressed` with `inner.null()`, a bare `null` (`TsNull`), as `tests/suite/typed_aria.rs` now does; it prints the same JavaScript, and no expected value changes.
//! - 2026-12-24T18:00:35Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

type Failure = crate::common::Failure;
type Expr = crate::common::Expr;
type Stmt = crate::common::Stmt;

/// Every `string | null` property of `ARIAMixin` in lib.dom.d.ts 6.0.3, with the attribute ARIA's rule names for it,
/// declared here apart from the host's list so a wrong row there fails a test.
const ARIA: [(&str, &str); 44] = [
  ("ariaAtomic", "aria-atomic"),
  ("ariaAutoComplete", "aria-autocomplete"),
  ("ariaBrailleLabel", "aria-braillelabel"),
  ("ariaBrailleRoleDescription", "aria-brailleroledescription"),
  ("ariaBusy", "aria-busy"),
  ("ariaChecked", "aria-checked"),
  ("ariaColCount", "aria-colcount"),
  ("ariaColIndex", "aria-colindex"),
  ("ariaColIndexText", "aria-colindextext"),
  ("ariaColSpan", "aria-colspan"),
  ("ariaCurrent", "aria-current"),
  ("ariaDescription", "aria-description"),
  ("ariaDisabled", "aria-disabled"),
  ("ariaExpanded", "aria-expanded"),
  ("ariaHasPopup", "aria-haspopup"),
  ("ariaHidden", "aria-hidden"),
  ("ariaInvalid", "aria-invalid"),
  ("ariaKeyShortcuts", "aria-keyshortcuts"),
  ("ariaLabel", "aria-label"),
  ("ariaLevel", "aria-level"),
  ("ariaLive", "aria-live"),
  ("ariaModal", "aria-modal"),
  ("ariaMultiLine", "aria-multiline"),
  ("ariaMultiSelectable", "aria-multiselectable"),
  ("ariaOrientation", "aria-orientation"),
  ("ariaPlaceholder", "aria-placeholder"),
  ("ariaPosInSet", "aria-posinset"),
  ("ariaPressed", "aria-pressed"),
  ("ariaReadOnly", "aria-readonly"),
  ("ariaRelevant", "aria-relevant"),
  ("ariaRequired", "aria-required"),
  ("ariaRoleDescription", "aria-roledescription"),
  ("ariaRowCount", "aria-rowcount"),
  ("ariaRowIndex", "aria-rowindex"),
  ("ariaRowIndexText", "aria-rowindextext"),
  ("ariaRowSpan", "aria-rowspan"),
  ("ariaSelected", "aria-selected"),
  ("ariaSetSize", "aria-setsize"),
  ("ariaSort", "aria-sort"),
  ("ariaValueMax", "aria-valuemax"),
  ("ariaValueMin", "aria-valuemin"),
  ("ariaValueNow", "aria-valuenow"),
  ("ariaValueText", "aria-valuetext"),
  ("role", "role"),
];

/// The JavaScript of the typed program, the bytes `tests/suite/typed_aria.rs` pins in the root crate.
const PRINTED: &str = "(function () {\n  const toggle = document.querySelector('button');\n  if (toggle === null) {\n    return;\n  }\n  toggle.ariaPressed = 'true';\n  toggle.ariaExpanded = 'false';\n  const pressed = toggle.ariaPressed;\n  if (pressed === 'true') {\n    toggle.ariaPressed = null;\n  }\n})();\n";

fn el() -> Result<Expr, Failure> {
  crate::common::name("el")
}

/// `el.<property>`.
fn prop(property: &str) -> Result<Expr, Failure> {
  crate::common::dot(el()?, property)
}

/// `el.<method>(name)`.
fn ask(method: &str, name: &str) -> Result<Expr, Failure> {
  crate::common::call(el()?, method, vec![crate::common::text(name)])
}

/// `el.<property> = value;`
fn put(property: &str, value: Expr) -> Result<Stmt, Failure> {
  crate::common::put(el()?, property, value)
}

/// `publish('<name>', value);`
fn keep(name: &str, value: Expr) -> Result<Stmt, Failure> {
  crate::common::set_global(name, value)
}

/// `el = document.createElement('div')`, published and appended to the body.
fn page() -> Result<Vec<Stmt>, Failure> {
  Ok(vec![
    crate::common::node("el", "div")?,
    crate::common::on_page("el")?,
  ])
}

/// `Object.getOwnPropertyDescriptor(Element.prototype, property)`.
fn element_descriptor(property: &str) -> Result<Expr, Failure> {
  crate::common::call(
    crate::common::name("Object")?,
    "getOwnPropertyDescriptor",
    vec![
      crate::common::dot(crate::common::name("Element")?, "prototype")?,
      crate::common::text(property),
    ],
  )
}

#[test]
fn every_aria_string_property_reflects_its_attribute_both_ways_and_null_removes_it()
-> Result<(), Failure> {
  // Test: for each of the 44 properties, on a fresh element: the property reads `null`; after `el.<p> = 'p<i>'`,
  // `getAttribute('<attr>')` is `'p<i>'`; after `setAttribute('<attr>', 's<i>')` the property reads `'s<i>'`; after
  // `el.<p> = null`, `hasAttribute('<attr>')` is false and the property reads `null`.
  // Justification: each property is a view of exactly the attribute ARIA's rule names, read and written through
  // the one attribute table; a property missing from the host's list, a misnamed attribute, a getter that reads
  // `""` or `undefined` for an absent attribute, or a null that is stored as text would each break one row.
  let mut body = page()?;
  let mut reads = vec![];
  let mut expected = vec![];
  for (index, (property, attribute)) in ARIA.iter().enumerate() {
    let written = std::format!("p{index}");
    let set = std::format!("s{index}");
    body.push(keep(&std::format!("before{index}"), prop(property)?)?);
    body.push(put(property, crate::common::text(&written))?);
    body.push(keep(
      &std::format!("attribute{index}"),
      ask("getAttribute", attribute)?,
    )?);
    body.push(crate::common::run(crate::common::call(
      el()?,
      "setAttribute",
      vec![crate::common::text(attribute), crate::common::text(&set)],
    )?));
    body.push(keep(&std::format!("property{index}"), prop(property)?)?);
    body.push(put(property, Expr::null())?);
    body.push(keep(
      &std::format!("present{index}"),
      ask("hasAttribute", attribute)?,
    )?);
    body.push(keep(&std::format!("after{index}"), prop(property)?)?);
    for name in ["before", "attribute", "property", "present", "after"] {
      reads.push(std::format!("{name}{index}"));
    }
    expected.extend([
      serde_json::Value::Null,
      serde_json::json!(written),
      serde_json::json!(set),
      serde_json::json!(false),
      serde_json::Value::Null,
    ]);
  }
  let names: Vec<&str> = reads.iter().map(std::string::String::as_str).collect();
  std::assert_eq!(crate::common::values(body, &names)?, expected);
  Ok(())
}

#[test]
fn undefined_removes_an_aria_attribute_and_other_values_are_stored_as_text() -> Result<(), Failure>
{
  // Test: `el.ariaPressed = null` on an element without the attribute throws nothing and leaves none;
  // `el.ariaLevel = 3` stores `'3'`; `el.ariaLabel = ''` stores the empty string, which is present and reads `''`;
  // `el.ariaPressed = 'true'` and then `el.ariaPressed = undefined` leaves no attribute.
  // Justification: a nullable reflected `DOMString` converts `undefined` to `null` (WebIDL), and anything else to a
  // string; an empty attribute is still an attribute, so only a missing one reads `null`.
  let mut body = page()?;
  body.push(put("ariaPressed", Expr::null())?);
  body.push(keep("absent", ask("hasAttribute", "aria-pressed")?)?);
  body.push(put("ariaLevel", Expr::number(3.0))?);
  body.push(keep("level", ask("getAttribute", "aria-level")?)?);
  body.push(put("ariaLabel", crate::common::text(""))?);
  body.push(keep("empty_present", ask("hasAttribute", "aria-label")?)?);
  body.push(keep("empty", prop("ariaLabel")?)?);
  body.push(put("ariaPressed", crate::common::text("true"))?);
  body.push(put("ariaPressed", Expr::undefined())?);
  body.push(keep(
    "undefined_present",
    ask("hasAttribute", "aria-pressed")?,
  )?);
  std::assert_eq!(
    crate::common::values(
      body,
      &[
        "absent",
        "level",
        "empty_present",
        "empty",
        "undefined_present"
      ]
    )?,
    vec![
      serde_json::json!(false),
      serde_json::json!("3"),
      serde_json::json!(true),
      serde_json::json!(""),
      serde_json::json!(false)
    ]
  );
  Ok(())
}

#[test]
fn an_aria_write_is_seen_by_the_selector_engine() -> Result<(), Failure> {
  // Test: after `el.ariaPressed = 'true'` on an attached element, `document.querySelector('[aria-pressed="true"]')`
  // is that element; after `el.ariaPressed = null` it is `null`.
  // Justification: the selector engine reads the attribute table, so a property that kept its own copy, or a
  // removal that left the attribute, would leave the page's styling and scripts reading a stale state.
  let selector = "[aria-pressed=\"true\"]";
  let found = || {
    crate::common::call(
      crate::common::name("document")?,
      "querySelector",
      vec![crate::common::text(selector)],
    )
  };
  let mut body = page()?;
  body.push(put("ariaPressed", crate::common::text("true"))?);
  body.push(keep("matched", crate::common::same(found()?, el()?))?);
  body.push(put("ariaPressed", Expr::null())?);
  body.push(keep("cleared", found()?)?);
  std::assert_eq!(
    crate::common::values(body, &["matched", "cleared"])?,
    vec![serde_json::json!(true), serde_json::Value::Null]
  );
  Ok(())
}

#[test]
fn the_aria_accessors_are_prototype_accessors_that_refuse_a_receiver_that_is_not_an_element()
-> Result<(), Failure> {
  // Test: on `Element.prototype`, `ariaPressed` and `role` are enumerable, configurable accessors with a getter and
  // a setter, and calling either getter on a plain object throws a `TypeError` that says it is not an element.
  // Justification: they are shared by every element through the prototype, as in a browser, so the element carries
  // no copy; a plain object must be refused, not given an attribute value.
  let mut body = vec![];
  let mut reads = vec![];
  for (prefix, property) in [("p", "ariaPressed"), ("r", "role")] {
    for field in ["enumerable", "configurable"] {
      body.push(keep(
        &std::format!("{prefix}_{field}"),
        crate::common::dot(element_descriptor(property)?, field)?,
      )?);
      reads.push(std::format!("{prefix}_{field}"));
    }
    for field in ["get", "set"] {
      body.push(keep(
        &std::format!("{prefix}_{field}"),
        Expr::type_of(crate::common::dot(element_descriptor(property)?, field)?),
      )?);
      reads.push(std::format!("{prefix}_{field}"));
    }
  }
  let names: Vec<&str> = reads.iter().map(std::string::String::as_str).collect();
  let accessor = [
    serde_json::json!(true),
    serde_json::json!(true),
    serde_json::json!("function"),
    serde_json::json!("function"),
  ];
  std::assert_eq!(
    crate::common::values(body, &names)?,
    [accessor.clone(), accessor].concat()
  );
  for property in ["ariaPressed", "role"] {
    let getter = crate::common::dot(element_descriptor(property)?, "get")?;
    let (name, message) = crate::common::refusal(
      page()?,
      vec![crate::common::run(crate::common::call(
        getter,
        "call",
        vec![Expr::object(vec![])?],
      )?)],
    )?;
    std::assert_eq!(name, "TypeError", "{property}");
    std::assert!(
      message.contains("not an element"),
      "{property}: {message:?}"
    );
  }
  Ok(())
}

/// The typed program of `tests/suite/typed_aria.rs`, built through the same typed-layer calls.
fn aria_state()
-> Result<typewright::rust::program::Program, typewright::error::build_error::BuildError> {
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let selector = b.string("button");
      let found = document.query_selector(&selector)?;
      let toggle = b.constant("toggle", &found)?;
      let toggle = b.guard_not_null(&toggle)?;
      let on = b.string("true");
      typewright::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_pressed(
        &*toggle, b, &on,
      )?;
      let off = b.string("false");
      typewright::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_expanded(
        &*toggle, b, &off,
      )?;
      let read = typewright::rust::dom::core::aria_mixin::AriaMixinMembers::aria_pressed(&*toggle)?;
      let pressed = b.constant("pressed", &read)?;
      b.if_(&pressed.strict_eq_value(&on), |inner| {
        let cleared = inner.null();
        typewright::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_pressed(
          &*toggle, inner, &cleared,
        )
      })
    },
  )
}

/// A page with one `tag` element published as `toggle`, carrying `attributes` and appended to the body, and a `probe`
/// that publishes `pressed_text` (`getAttribute('aria-pressed')`), `pressed_present` (`hasAttribute('aria-pressed')`)
/// and `expanded_text` (`getAttribute('aria-expanded')`).
fn toggle_page(tag: &str, attributes: &[(&str, &str)]) -> Result<Vec<Stmt>, Failure> {
  let toggle = || crate::common::name("toggle");
  let read = |method: &str, attribute: &str| {
    crate::common::call(toggle()?, method, vec![crate::common::text(attribute)])
  };
  let mut page = crate::common::element("toggle", tag, attributes)?;
  page.push(crate::common::on_page("toggle")?);
  let probe = vec![
    keep("pressed_text", read("getAttribute", "aria-pressed")?)?,
    keep("pressed_present", read("hasAttribute", "aria-pressed")?)?,
    keep("expanded_text", read("getAttribute", "aria-expanded")?)?,
  ];
  page.push(crate::common::set_global(
    "probe",
    crate::common::thunk(probe),
  )?);
  Ok(page)
}

/// A vector of the typed program on `toggle_page(tag, attributes)`: the probe runs after it, and the reads are
/// `toggle.ariaPressed`, `toggle.ariaExpanded` and the probe's three globals, expected as `state` in that order.
fn toggle_vector(
  name: &str,
  module: &typewright::domain::ts_module::module::TsModule,
  tag: &str,
  attributes: &[(&str, &str)],
  state: [serde_json::Value; 5],
) -> Result<typewright::domain::vectors::round_trip_vector::RoundTripVector, Failure> {
  let paths: [&[&str]; 5] = [
    &["toggle", "ariaPressed"],
    &["toggle", "ariaExpanded"],
    &["pressed_text"],
    &["pressed_present"],
    &["expanded_text"],
  ];
  let session = crate::common::round_trip::session_of(
    toggle_page(tag, attributes)?,
    module,
    vec![crate::common::example_pages::probe_kickoff()?],
    &paths,
  )?;
  let rows = paths
    .iter()
    .zip(state)
    .map(|(path, value)| crate::common::round_trip::found(path, value))
    .collect::<Result<Vec<_>, Failure>>()?;
  Ok(crate::common::round_trip::expecting(name, session, rows))
}

#[test]
fn the_typed_aria_program_leaves_the_attributes_it_wrote_and_a_page_without_a_button_alone()
-> Result<(), Failure> {
  // Test: the typed program prints the JavaScript the root crate pins. Run on a `button` that ships
  // `aria-pressed="false"` and `aria-expanded="true"`, it leaves `ariaExpanded` and `getAttribute('aria-expanded')`
  // `'false'`, and no `aria-pressed` (`hasAttribute` false, `getAttribute` and `ariaPressed` `null`), because its read
  // of `ariaPressed` gave the `'true'` it wrote. Run on a page whose only element is a `div` shipping
  // `aria-pressed="false"`, it finds no button and leaves the `div` as it was: `ariaPressed` reads the shipped
  // `'false'`, and `ariaExpanded` and `getAttribute('aria-expanded')` read `null`.
  // Justification: this is the replacement for the tour programs' `setAttribute` writes, so each typed write must
  // land in the attribute a page and its assistive technology read, the typed read must see it, and the typed
  // `null` must remove it; the shipped values make every write observable, since a lost write would leave one.
  let module = aria_state()?;
  std::assert_eq!(
    typewright::domain::compile_native::compile_native(module.module()).js(),
    PRINTED
  );
  let pressed_false = [("aria-pressed", "false")];
  let shipped = [("aria-pressed", "false"), ("aria-expanded", "true")];
  crate::common::round_trip::accept(vec![
    toggle_vector(
      "typed aria: the button's pressed state is written, read back and removed; expanded is false",
      module.module(),
      "button",
      &shipped,
      [
        serde_json::Value::Null,
        serde_json::json!("false"),
        serde_json::Value::Null,
        serde_json::json!(false),
        serde_json::json!("false"),
      ],
    )?,
    toggle_vector(
      "typed aria: a page without a button is left as it shipped",
      module.module(),
      "div",
      &pressed_false,
      [
        serde_json::json!("false"),
        serde_json::Value::Null,
        serde_json::json!("false"),
        serde_json::json!(true),
        serde_json::Value::Null,
      ],
    )?,
  ])
}
