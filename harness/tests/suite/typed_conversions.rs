//! `String()`, `Number()`, `Date.now()` and `includes` run in Boa: the typed program of
//! `tests/suite/typed_conversions.rs` in the root crate (tour gap G8, on the owner's ruling "Build all three
//! (Recommended)").
//!
//! The program is built here through the typed layer (the suite's `dom-core` dev-dependency) and pinned to the same
//! JavaScript. It tests the cookie for `; consent=yes`, saves `Date.now()` as the `saved_at` cookie, and, on the first
//! `button`, writes the consent as `ariaPressed`, `'Page ' + String(Number(data-page))` as `ariaLabel`, and whether
//! that number is one of 1, 2 and 3 as `ariaExpanded`. Each vector seeds the jar and the page, then reads the three
//! properties and the jar the run leaves. Expected values are declared from lib's rules, never copied from a run:
//! `Number('next')` is `NaN` and `String(NaN)` is `'NaN'`, `Number('')` is `0`, `Number(' 3 ')` is `3`, `includes`
//! compares by SameValueZero, and the stamp is the harness's own clock start (`clock_stamp(0)`).
//!
//! Revision History
//! - 2026-12-01T18:23:24Z @AI(typewright-v1 tour gap G8, on the owner's ruling "Build all three (Recommended)"): NEW.
//! - 2026-12-03T20:33:56Z @AI(typewright-v1 G8, on the owner's ruling "Refuse an all-null array (Recommended)"): Check the numeric guard and array construction contract.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-24T18:00:35Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

type Failure = crate::common::Failure;
type Module = typewright::domain::ts_module::module::TsModule;
type Vector = typewright::domain::vectors::round_trip_vector::RoundTripVector;

/// The JavaScript of the typed program, the bytes `tests/suite/typed_conversions.rs` pins in the root crate.
const PRINTED: &str = "(function () {\n  const consented = ('; ' + document.cookie).includes('; consent=yes');\n  document.cookie = 'saved_at=' + String(Date.now());\n  const more = document.querySelector('button');\n  if (more === null) {\n    return;\n  }\n  more.ariaPressed = String(consented);\n  const raw = more.getAttribute('data-page');\n  if (raw === null) {\n    return;\n  }\n  const page = Number(raw);\n  more.ariaLabel = 'Page ' + String(page);\n  const listed = [1, 2, 3].includes(page);\n  more.ariaExpanded = String(listed);\n})();\n";

/// The typed program of `tests/suite/typed_conversions.rs`, built through the same typed-layer calls.
fn conversions() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let cookie = typewright::rust::dom::core::document::DocumentMembers::cookie(&*document)?;
      let wanted = b.string("; consent=yes");
      let held = b.string("; ").concat(&cookie).includes(&wanted);
      let consented = b.constant("consented", &held)?;
      let now = b.date_now()?;
      let stamp = b.string_of(&now)?;
      let saved = b.string("saved_at=").concat(&stamp);
      typewright::rust::dom::core::document::DocumentMembers::set_cookie(&*document, b, &saved)?;
      let selector = b.string("button");
      let found = document.query_selector(&selector)?;
      let more = b.constant("more", &found)?;
      let more = b.guard_not_null(&more)?;
      let pressed = b.string_of(&consented)?;
      typewright::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_pressed(
        &*more, b, &pressed,
      )?;
      let attribute = b.string("data-page");
      let read = more.get_attribute(&attribute)?;
      let raw = b.constant("raw", &read)?;
      let raw = b.guard_not_null(&raw)?;
      let page = b.constant("page", &b.number_of(&raw))?;
      let shown = b.string_of(&page)?;
      let label = b.string("Page ").concat(&shown);
      typewright::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_label(&*more, b, &label)?;
      let pages = b.array(&b.number(1.0), &[&b.number(2.0), &b.number(3.0)])?;
      let listed = b.constant("listed", &pages.includes(&page))?;
      let expanded = b.string_of(&listed)?;
      typewright::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_expanded(
        &*more, b, &expanded,
      )
    },
  )
}

/// A vector of the program on a page whose one `tag` element, published as `target` and appended to the body,
/// carries `attributes`, with the jar seeded with `seed`: the reads are `target.ariaPressed`, `target.ariaLabel`
/// and `target.ariaExpanded`, expected as `state` in that order, and the jar the run leaves is expected as `jar`
/// (distinct names in ascending order, the settled form).
fn conversion_vector(
  name: &str,
  module: &Module,
  seed: &[(&str, &str)],
  target: (&str, &[(&str, &str)]),
  state: [serde_json::Value; 3],
  jar: &[(&str, &str)],
) -> std::result::Result<Vector, Failure> {
  let (tag, attributes) = target;
  let paths: [&[&str]; 3] = [
    &["target", "ariaPressed"],
    &["target", "ariaLabel"],
    &["target", "ariaExpanded"],
  ];
  let mut page = crate::common::element("target", tag, attributes)?;
  page.push(crate::common::on_page("target")?);
  let mut session =
    crate::common::round_trip::session_of(page, module, std::vec::Vec::new(), &paths)?;
  session.host.env.cookies = crate::common::round_trip::cookie_jar(seed)?;
  let rows = paths
    .iter()
    .zip(state)
    .map(|(path, value)| crate::common::round_trip::found(path, value))
    .collect::<std::result::Result<std::vec::Vec<_>, Failure>>()?;
  let mut vector = crate::common::round_trip::expecting(name, session, rows);
  vector.expected.host.cookies = crate::common::round_trip::cookie_jar(jar)?;
  std::result::Result::Ok(vector)
}

#[test]
fn the_typed_conversions_program_leaves_the_text_numbers_and_tests_lib_gives()
-> std::result::Result<(), Failure> {
  // Test: the typed program prints the JavaScript the root crate pins. Run with the clock at its start: on a jar
  // holding `consent=yes` and `theme=dark` and a `button` with `data-page="2"`, it leaves `ariaPressed` `'true'`,
  // `ariaLabel` `'Page 2'` and `ariaExpanded` `'true'`; on `noconsent=yes` and `data-page="next"`, `'false'`,
  // `'Page NaN'` and `'false'`; on an empty jar and `data-page=""`, `'false'`, `'Page 0'` and `'false'`; on
  // `data-page=" 3 "`, `'Page 3'` and `'true'`; on a `button` without `data-page`, `ariaPressed` only, the label and
  // the expanded state `null`; on a page whose only element is a `div`, all three `null`. Every run adds
  // `saved_at=<clock start>` to the jar and keeps the cookies it was seeded with.
  // Justification: these are the replacements for the tour's `includes`, `String(Date.now())` and
  // `Number(getAttribute(...))` lines, so each must give what lib says in a real engine: a lookalike cookie is not
  // consent, text that is not a number is `NaN` (and prints `'NaN'`), empty text is `0` and spaces are trimmed, a
  // number found in the array is `true`, and the narrowing returns before a missing button or attribute is used.
  let module = conversions()?;
  std::assert_eq!(
    typewright::domain::compile_native::compile_native(module.module()).js(),
    PRINTED
  );
  let stamp = crate::common::round_trip::clock_stamp(0);
  let yes = || serde_json::json!("true");
  let no = || serde_json::json!("false");
  let absent = || serde_json::Value::Null;
  crate::common::round_trip::accept(vec![
    conversion_vector(
      "typed conversions: a consent cookie and page 2, one of the first three",
      module.module(),
      &[("consent", "yes"), ("theme", "dark")],
      ("button", &[("data-page", "2")]),
      [yes(), serde_json::json!("Page 2"), yes()],
      &[
        ("consent", "yes"),
        ("saved_at", stamp.as_str()),
        ("theme", "dark"),
      ],
    )?,
    conversion_vector(
      "typed conversions: a lookalike cookie is not consent and a page that is not a number is NaN",
      module.module(),
      &[("noconsent", "yes")],
      ("button", &[("data-page", "next")]),
      [no(), serde_json::json!("Page NaN"), no()],
      &[("noconsent", "yes"), ("saved_at", stamp.as_str())],
    )?,
    conversion_vector(
      "typed conversions: an empty page is 0, not one of the first three",
      module.module(),
      &[],
      ("button", &[("data-page", "")]),
      [no(), serde_json::json!("Page 0"), no()],
      &[("saved_at", stamp.as_str())],
    )?,
    conversion_vector(
      "typed conversions: spaces around a page are trimmed",
      module.module(),
      &[],
      ("button", &[("data-page", " 3 ")]),
      [no(), serde_json::json!("Page 3"), yes()],
      &[("saved_at", stamp.as_str())],
    )?,
    conversion_vector(
      "typed conversions: a button without a page gets its pressed state only",
      module.module(),
      &[("consent", "yes")],
      ("button", &[]),
      [yes(), absent(), absent()],
      &[("consent", "yes"), ("saved_at", stamp.as_str())],
    )?,
    conversion_vector(
      "typed conversions: a page without a button gets the cookie only",
      module.module(),
      &[],
      ("div", &[("data-page", "2")]),
      [absent(), absent(), absent()],
      &[("saved_at", stamp.as_str())],
    )?,
  ])
}
