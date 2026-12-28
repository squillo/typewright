//! Walking a page's list of buttons with `Block::walk` (tour gap G9, on the owner's rulings "Typed list recursion
//! (Recommended)" and "Arm ends the step (Recommended)").
//!
//! A typed program visits each button `document.getElementsByName('choice')` gives, a `NodeListOf<HTMLElement>`, as
//! one step of a recursion over the list: a disabled button ends its visit early (`when`, `again()`, so `continue;`),
//! every other one gets a click listener that presses it, and the visit of a button that carries `data-last` ends the
//! walk after its listener is added (`when`, `stop()`, so `break;`). The program is byte-pinned in both projections
//! and in its audit projection, and written to the corpus with its typed-layer label. The harness runs the same
//! program (`harness/tests/suite/dom_walk.rs`, which pins the same JavaScript) and checks which buttons it pressed.
//!
//! ```text
//! (function () {
//!   const buttons = document.getElementsByName('choice');
//!   for (const button of buttons) {
//!     if (button.hasAttribute('disabled')) {
//!       continue;
//!     }
//!     button.addEventListener('click', (event: PointerEvent): void => {
//!       button.ariaPressed = 'true';
//!     }, false);
//!     if (button.hasAttribute('data-last')) {
//!       break;
//!     }
//!   }
//! })();
//! ```
//!
//! A second program walks the `HTMLCollectionOf<Element>` of `getElementsByClassName`, the other generic DOM
//! collection. The module is built only with `dom-ui-events` (`tests/suite/main.rs` gates it): `click` is a key of
//! `HTMLElementEventMap` there, delivering a `PointerEvent`.
//!
//! Revision History
//! - 2026-12-01T18:31:15Z @AI(typewright-v1 tour gap G9, on the owner's rulings "Typed list recursion (Recommended)" and "Arm ends the step (Recommended)"): NEW.
//! - 2026-12-03T20:52:41Z @AI(typewright-v1 G9, on the owner's ruling "Later lane (Recommended)"): Pin the item types of the three concrete DOM lists.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T04:15:44Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): `visit`, generic over the list it walks, asks that the list's item be `Declarable`, since it declares each item with `constant`, which asks that now; every list it is given has one. No expected value changes.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The TypeScript of the program: the listener's parameter and return are annotated.
const TYPESCRIPT: &str = "(function () {\n  const buttons = document.getElementsByName('choice');\n  for (const button of buttons) {\n    if (button.hasAttribute('disabled')) {\n      continue;\n    }\n    button.addEventListener('click', (event: PointerEvent): void => {\n      button.ariaPressed = 'true';\n    }, false);\n    if (button.hasAttribute('data-last')) {\n      break;\n    }\n  }\n})();\n";

/// The JavaScript of the program: the same, without the listener's annotations.
const JAVASCRIPT: &str = "(function () {\n  const buttons = document.getElementsByName('choice');\n  for (const button of buttons) {\n    if (button.hasAttribute('disabled')) {\n      continue;\n    }\n    button.addEventListener('click', (event) => {\n      button.ariaPressed = 'true';\n    }, false);\n    if (button.hasAttribute('data-last')) {\n      break;\n    }\n  }\n})();\n";

/// The audit projection: the TypeScript with `buttons` annotated with the type the typed layer derived for it; the
/// item, bound by a `const` TypeScript does not let one annotate, is typed by the list's iterator.
const AUDITED: &str = "(function () {\n  const buttons: NodeListOf< HTMLElement> = document.getElementsByName('choice');\n  for (const button of buttons) {\n    if (button.hasAttribute('disabled')) {\n      continue;\n    }\n    button.addEventListener('click', (event: PointerEvent): void => {\n      button.ariaPressed = 'true';\n    }, false);\n    if (button.hasAttribute('data-last')) {\n      break;\n    }\n  }\n})();\n";

/// The program: walk the buttons named `choice`; skip a disabled one, give every other a click listener that sets
/// its `ariaPressed` to `'true'`, and end the walk at the first one that carries `data-last`.
fn walk_buttons() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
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
        b.when(&skipped, |b| std::result::Result::Ok(b.again()))?;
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
        b.when(&last, |b| std::result::Result::Ok(b.stop()))?;
        std::result::Result::Ok(b.again())
      })
    },
  )
}

#[test]
fn a_walk_over_the_named_buttons_is_pinned_and_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the program prints `for (const button of buttons)` over `document.getElementsByName('choice')`, with the
  // disabled button's arm ending in `continue;`, the click listener, and the marker's arm ending in `break;`, in both
  // projections; the audit projection types `buttons` as `NodeListOf<HTMLElement>`; and the pair the corpus holds,
  // with its typed-layer label, is the pair compiled.
  // Justification: the tour programs walk their lists through this replacement, so the loop must print the
  // `for…of` the rulings name, each arm must end in the tail it returned and the body in nothing, since it ends in
  // `again()`; the oracle and the pinned TypeScript compiler check the written pair independently.
  let module = walk_buttons()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), TYPESCRIPT);
  std::assert_eq!(artifact.js(), JAVASCRIPT);
  std::assert_eq!(artifact.audit_ts(), AUDITED);
  let (typescript, javascript) = crate::corpus_typed::emit_typed("typed_walk", module.module())?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(&javascript)?, artifact.js());
  std::assert_eq!(
    std::fs::read_to_string(typescript.with_extension("audit.ts"))?,
    artifact.audit_ts()
  );
  std::assert_eq!(
    std::fs::read_to_string(typescript.with_extension("layer"))?,
    "typed\n"
  );
  std::result::Result::Ok(())
}

#[test]
fn a_walk_over_an_html_collection_visits_its_elements()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: a walk over `document.getElementsByClassName('tab')` prints `for (const tab of tabs)`, its item is an
  // `Element` (it writes `ariaSelected`, a member of `ARIAMixin`), the arm of `when` ends in `break;` and the body in
  // nothing; the audit projection types `tabs` as `HTMLCollectionOf<Element>`.
  // Justification: `HTMLCollectionOf<T>` is the other generic DOM collection `Iterable` offers, and its item is its
  // parameter, `Element` here, as lib.dom.d.ts's iterator yields it.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      let class = b.string("tab");
      let found =
        typewright::rust::dom::core::document::DocumentMembers::get_elements_by_class_name(
          &*document, &class,
        )?;
      let tabs = b.constant("tabs", &found)?;
      b.walk(&tabs, "tab", |b, tab| {
        let off = b.string("false");
        typewright::rust::dom::core::aria_mixin::AriaMixinMembers::set_aria_selected(
          &**tab, b, &off,
        )?;
        let current = b.string("aria-current");
        let found =
          typewright::rust::dom::core::element::ElementMembers::has_attribute(&**tab, &current)?;
        b.when(&found, |b| std::result::Result::Ok(b.stop()))?;
        std::result::Result::Ok(b.again())
      })
    },
  )?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  let printed = "(function () {\n  const tabs = document.getElementsByClassName('tab');\n  for (const tab of tabs) {\n    tab.ariaSelected = 'false';\n    if (tab.hasAttribute('aria-current')) {\n      break;\n    }\n  }\n})();\n";
  std::assert_eq!(artifact.ts(), printed);
  std::assert_eq!(artifact.js(), printed);
  std::assert_eq!(
    artifact.audit_ts(),
    "(function () {\n  const tabs: HTMLCollectionOf< Element> = document.getElementsByClassName('tab');\n  for (const tab of tabs) {\n    tab.ariaSelected = 'false';\n    if (tab.hasAttribute('aria-current')) {\n      break;\n    }\n  }\n})();\n"
  );
  std::result::Result::Ok(())
}

#[cfg(feature = "dom-files-storage")]
#[test]
fn concrete_dom_iterators_supply_nodes_strings_and_files() -> Result<(), Box<dyn std::error::Error>>
{
  fn visit<'s, L: typewright::rust::iterable::Iterable>(
    b: &mut typewright::rust::block::Block<
      's,
      '_,
      typewright::rust::ts_void::TsVoid,
      typewright::rust::in_page::InPage,
    >,
    name: &str,
  ) -> Result<(), typewright::error::build_error::BuildError>
  where
    L::Item: typewright::rust::declarable::Declarable,
  {
    let visitor = b.void_arrow1::<L, _>("list", |body, list| {
      body.walk(list, "item", |walk, item| {
        walk.constant("seen", item)?;
        Ok(walk.again())
      })
    })?;
    b.constant(name, &visitor)?;
    Ok(())
  }
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      visit::<typewright::rust::dom::core::node_list::NodeList>(b, "visitNodes")?;
      visit::<typewright::rust::dom::core::dom_token_list::DomTokenList>(b, "visitTokens")?;
      visit::<typewright::rust::dom::files_storage::file_list::FileList>(b, "visitFiles")
    },
  )?;
  let (ts, _) = crate::corpus_typed::emit_typed("typed_concrete_walk", module.module())?;
  let ts = std::fs::read_to_string(ts)?;
  for spelling in ["NodeList", "DOMTokenList", "FileList"] {
    assert!(ts.contains(&format!("(list: {spelling}): void =>")), "{ts}");
  }
  Ok(())
}
