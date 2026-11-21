//! The generated markers of lib.dom.d.ts (TW-7 (c)-1): each spells its type through its table, a class narrows
//! by `instanceof` of its own class, and a narrowed value reaches the members of its hand ancestors.
//!
//! The markers exist only with their area's feature on, so every test here is gated on `dom-all` and runs on the
//! `--all-features` leg of `scripts/verify.sh`. The pinned text was read against the program it should print
//! before it was pinned, not blessed from the output.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(PRD-875-EXT TW-7 (c)-1, on Scott's rulings "Whole file, by area" and "Markers first"): NEW.

// The crate's other dependencies are not exercised here; the house marker keeps
// `unused_crate_dependencies` (workspace `warn`) quiet for this test target.
extern crate hexser as _;
extern crate proptest as _;
extern crate serde_json as _;
extern crate squillo_neutrality_guard as _;
extern crate thiserror as _;
extern crate trybuild as _;
extern crate unicode_ident as _;
extern crate unicode_normalization as _;
// Present only when the optional parse-only `syntax` feature is on (an `--all-features` leg).
#[cfg(feature = "syntax")]
extern crate boa_ast as _;
#[cfg(feature = "syntax")]
extern crate boa_interner as _;
#[cfg(feature = "syntax")]
extern crate boa_parser as _;
// Present only when the optional `serde-trace` feature is on (an `--all-features` leg).
#[cfg(feature = "serde-trace")]
extern crate serde as _;
#[cfg(feature = "serde-trace")]
extern crate serde_reflection as _;
// The typed layer is used only by the gated tests.
#[cfg(not(feature = "dom-all"))]
extern crate typewright as _;

/// The narrowing program's TypeScript projection, byte for byte.
#[cfg(feature = "dom-all")]
const NARROWED_TS: &str = r#"(function () {
  document.addEventListener('click', (event: MouseEvent): void => {
    const target = event.target;
    if (!(target instanceof HTMLDivElement)) {
      return;
    }
    const id = target.getAttribute('id');
  }, true);
})();
"#;

#[cfg(feature = "dom-all")]
#[test]
fn a_generated_class_narrows_by_its_own_class_and_reads_a_hand_ancestors_member()
-> std::result::Result<(), typewright::error::build_error::BuildError> {
  // Test: a click target guarded as the generated `HtmlDivElement` prints `instanceof HTMLDivElement`, and the
  // narrowed value's `get_attribute` (a member of the hand `Element`, reached through the generated
  // `Extends<Element>`) prints `target.getAttribute('id')`.
  // Justification: this is the whole use of a (c)-1 marker: its class read is the `instanceof` operand, and its
  // `Extends` closure is what gives it every ancestor's members.
  let module = typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        typewright::rust::click::Click,
        "event",
        true,
        |h, event| {
          let raw = event.target()?;
          let target = h.constant("target", &raw)?;
          let div = h
            .guard_instance_of::<_, typewright::rust::dom::html::html_div_element::HtmlDivElement>(
              &target,
            )?;
          let name = h.string("id");
          let id = div.get_attribute(&name)?;
          h.constant("id", &id)?;
          std::result::Result::Ok(())
        },
      )
    },
  )?;
  std::assert_eq!(
    typewright::domain::compile_native::compile_native(&module).ts(),
    NARROWED_TS
  );
  std::result::Result::Ok(())
}

#[cfg(feature = "dom-all")]
#[test]
fn each_kind_of_generated_marker_spells_its_type_through_its_own_table() {
  // Test: a `LibClass` marker (`HtmlDivElement`) is `TsType::Dom(DomInterface::Lib(..))` and reads that class; a
  // hand-spelled one with no hand marker (`HtmlFormElement`) is `TsType::Dom(DomInterface::HtmlFormElement)`; a
  // class-less one (`ParentNode`) is `TsType::Lib(LibType::ParentNode)`; and the area's own marker (`Window`) is
  // declared in the area's module.
  // Justification: one spelling per type; a marker that spelt a hand name through `LibClass`, or a class-less name
  // as a class, would print a second name for one DOM type or an `instanceof` that throws.
  std::assert_eq!(
    <typewright::rust::dom::html::html_div_element::HtmlDivElement as typewright::rust::ty::Ty>::ts_type(),
    std::option::Option::Some(typewright::domain::ts_module::types::TsType::Dom(
      typewright::domain::ts_module::dom_interface::DomInterface::Lib(
        typewright::domain::ts_module::lib_class::LibClass::HtmlDivElement
      )
    ))
  );
  std::assert_eq!(
    <typewright::rust::dom::html::html_div_element::HtmlDivElement as typewright::rust::instance_class::InstanceClass>::class_read(),
    typewright::domain::ts_module::expr::Expr::dom_class(
      typewright::domain::ts_module::dom_interface::DomInterface::Lib(
        typewright::domain::ts_module::lib_class::LibClass::HtmlDivElement
      )
    )
  );
  std::assert_eq!(
    <typewright::rust::dom::html::html_form_element::HtmlFormElement as typewright::rust::ty::Ty>::ts_type(),
    std::option::Option::Some(typewright::domain::ts_module::types::TsType::Dom(
      typewright::domain::ts_module::dom_interface::DomInterface::HtmlFormElement
    ))
  );
  std::assert_eq!(
    <typewright::rust::dom::core::parent_node::ParentNode as typewright::rust::ty::Ty>::ts_type(),
    std::option::Option::Some(typewright::domain::ts_module::types::TsType::Lib(
      typewright::domain::ts_module::lib_type::LibType::ParentNode
    ))
  );
  std::assert_eq!(
    <typewright::rust::dom::window::Window as typewright::rust::ty::Ty>::ts_type(),
    std::option::Option::Some(typewright::domain::ts_module::types::TsType::Dom(
      typewright::domain::ts_module::dom_interface::DomInterface::Lib(
        typewright::domain::ts_module::lib_class::LibClass::Window
      )
    ))
  );
}
