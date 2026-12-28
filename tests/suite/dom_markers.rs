//! The generated markers of lib.dom.d.ts (TW-7 (c)-1): each spells its type through its table, a class narrows
//! by `instanceof` of its own class, and a narrowed value reaches the members of its hand ancestors.
//!
//! The markers exist only with their area's feature on, so this module is gated on `dom-all` and runs on the
//! `--all-features` leg of `scripts/verify.sh`. The pinned text was read against the program it should print
//! before it was pinned, not blessed from the output.
//!
//! Revision History
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): NEW.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): moved from `tests/dom_markers.rs` into the one suite (`tests/suite/main.rs`) as a module; the dependency markers are in `main.rs` once; no test body or expected value changes otherwise. The per-item feature gates are gone: `main.rs` gates the module.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): check canonical spellings and promise resolution.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): in `type_only_cell_elements_follow_the_checked_model_bound`, an element collection of either cell is spelled (`is_some`, where it was `None`): `DomGeneric` admits a type-only element.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// The narrowing program's TypeScript projection, byte for byte.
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
    typewright::domain::compile_native::compile_native(module.module()).ts(),
    NARROWED_TS
  );
  std::result::Result::Ok(())
}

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

#[test]
fn collection_elements_select_one_tree_and_resolve_to_themselves() {
  // Test: spell a class and a type-only node list and require identity promise resolution for both collection heads.
  // Justification: an accepted marker always has a spelling and its resolved value retains its exact element.
  type Children = typewright::rust::dom::core::node_list_of::NodeListOf<Child>;
  type Child = typewright::rust::dom::core::child_node::ChildNode;
  type Div = typewright::rust::dom::html::html_div_element::HtmlDivElement;
  type Divs = typewright::rust::dom::core::node_list_of::NodeListOf<Div>;
  type Elements = typewright::rust::dom::core::html_collection_of::HtmlCollectionOf<Div>;
  type Ty = typewright::domain::ts_module::types::TsType;
  fn settled<T: typewright::rust::awaited::Awaited<Value = T>>() {}
  settled::<Children>();
  settled::<Elements>();
  settled::<typewright::rust::ts_record::TsRecord<Children>>();
  settled::<typewright::rust::ts_record::TsRecord<Elements>>();
  assert!(
    matches!(<Children as typewright::rust::ty::Ty>::ts_type(),Some(Ty::DomOf(of)) if of.arguments() == [<Child as typewright::rust::ty::Ty>::ts_type().unwrap()])
  );
  assert!(
    matches!(<Divs as typewright::rust::ty::Ty>::ts_type(),Some(Ty::NodeListOf(node)) if node.interface().text() == "HTMLDivElement")
  );
  assert!(
    matches!(<Elements as typewright::rust::ty::Ty>::ts_type(),Some(Ty::DomOf(of)) if of.name().text()=="HTMLCollectionOf" && of.arguments()==[<Div as typewright::rust::ty::Ty>::ts_type().unwrap()])
  );
}

#[test]
fn type_only_cell_elements_follow_the_checked_model_bound() {
  // Test: the deprecated type-only cell interfaces spell in node lists and in element collections.
  // Justification: both markers extend Element in Rust, while their model spelling belongs to LibType; lib.dom's
  // `HTMLCollectionOf<T extends Element>` admits them, so every marker is spelled (the owner's ruling "Spell all
  // (Recommended)").
  type DataCell =
    typewright::rust::dom::html::html_table_data_cell_element::HtmlTableDataCellElement;
  type HeaderCell =
    typewright::rust::dom::html::html_table_header_cell_element::HtmlTableHeaderCellElement;
  type Nodes<T> = typewright::rust::dom::core::node_list_of::NodeListOf<T>;
  type Elements<T> = typewright::rust::dom::core::html_collection_of::HtmlCollectionOf<T>;
  assert!(<Nodes<DataCell> as typewright::rust::ty::Ty>::ts_type().is_some());
  assert!(<Nodes<HeaderCell> as typewright::rust::ty::Ty>::ts_type().is_some());
  assert!(<Elements<DataCell> as typewright::rust::ty::Ty>::ts_type().is_some());
  assert!(<Elements<HeaderCell> as typewright::rust::ty::Ty>::ts_type().is_some());
}
