//! `element_models`: the concrete element interfaces of the vendored lib and the content model each has, from which
//! dom-gen generates each one's `ContentModel` impl (the owner's ruling "Typed content model (Recommended)").
//!
//! A value of an element marker may hold, at run time, an element of that interface or of any interface below it, so
//! a model is sound only on a marker every run-time instance of which is an element of that interface. An interface is
//! concrete when all three hold:
//! - `Element` is among its ancestors, so every value of it is an element;
//! - lib.dom.d.ts declares its global class (`declare var X: { prototype: X; … }`), so an element can have it as its
//!   interface: `HTMLTableDataCellElement`, a deprecated name with no class, has no element of its own (a `td` is an
//!   `HTMLTableCellElement`); and
//! - no interface with a global class extends it, so a value of it is never a subclass's element: `Element`,
//!   `HTMLElement`, `SVGElement`, `HTMLMediaElement` and `SVGGraphicsElement` stay out, and with them every value
//!   that may be a `script` or a `style` at run time.
//!
//! Its model is its `CONTENT_MODELS` entry. A concrete interface with no entry gets no model, and so no writer;
//! `dom-gen/tests/model.rs` fails until the table has one, so a new element is reviewed before it has a model.
//!
//! Revision History
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's ruling "Typed content model (Recommended)"): NEW; it replaces the text
//!   door's earlier `plain_text_elements`, whose rule it keeps for which markers are concrete.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The lib names of the concrete element interfaces of `dom` that `CONTENT_MODELS` names, each with its model.
pub fn element_models(
  dom: &crate::declarations::Declarations,
) -> std::collections::BTreeMap<std::string::String, crate::element_model::ElementModel> {
  let classes: std::vec::Vec<(&std::string::String, std::vec::Vec<std::string::String>)> = dom
    .interfaces
    .keys()
    .filter(|name| dom.constructors.contains_key(*name))
    .map(|name| (name, crate::ancestors::ancestors(dom, name)))
    .collect();
  classes
    .iter()
    .filter(|(name, ancestors)| {
      ancestors.iter().any(|ancestor| ancestor == "Element")
        && !classes.iter().any(|(_, below)| below.contains(name))
    })
    .filter_map(|(name, _)| {
      crate::content_models::CONTENT_MODELS
        .iter()
        .find(|(entry, _, _)| entry == name)
        .map(|(_, model, _)| ((*name).clone(), *model))
    })
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_concrete_elements_the_table_names_have_a_model_and_it_is_the_tables() {
    // Test: of `Node`, `Element`, `HTMLElement`, `HTMLDivElement`, `HTMLMediaElement`, `HTMLVideoElement`,
    // `HTMLTableCellElement`, `HTMLTableDataCellElement`, `HTMLScriptElement`, `HTMLMadeUpElement`, `Text`, `Mixin`,
    // `HTMLParagraphElement` (with a class below it here), `HTMLLongParagraphElement` and `HTMLSpanElement` (a `Node`
    // that is no `Element` here), a model is given to `HTMLDivElement` and `HTMLTableCellElement` (`TextContent`),
    // `HTMLVideoElement` (`Transparent`) and `HTMLScriptElement` (`RawText`) alone.
    // Justification: `Node` and `Text` are no element; `Element`, `HTMLElement` and `HTMLMediaElement` have a class
    // below them, so a value of one may be a `script`; `HTMLTableDataCellElement` has no class, so no element has it
    // as its interface (its own subtype edge to a class does not take the model from `HTMLTableCellElement`);
    // `HTMLMadeUpElement` and `HTMLLongParagraphElement` are concrete but the table does not name them; `Mixin` has no
    // class and no `Element`; and a name the table does give a model loses it when a class extends it
    // (`HTMLParagraphElement`) or when it is no element (`HTMLSpanElement`), as a later lib.dom.d.ts could make it.
    let source = "interface Node {}\ndeclare var Node: { prototype: Node; };\ninterface Element extends Node {}\ndeclare var Element: { prototype: Element; };\ninterface HTMLElement extends Element {}\ndeclare var HTMLElement: { prototype: HTMLElement; };\ninterface HTMLDivElement extends HTMLElement {}\ndeclare var HTMLDivElement: { prototype: HTMLDivElement; };\ninterface HTMLMediaElement extends HTMLElement {}\ndeclare var HTMLMediaElement: { prototype: HTMLMediaElement; };\ninterface HTMLVideoElement extends HTMLMediaElement {}\ndeclare var HTMLVideoElement: { prototype: HTMLVideoElement; };\ninterface HTMLTableCellElement extends HTMLElement {}\ndeclare var HTMLTableCellElement: { prototype: HTMLTableCellElement; };\ninterface HTMLTableDataCellElement extends HTMLTableCellElement {}\ninterface HTMLScriptElement extends HTMLElement {}\ndeclare var HTMLScriptElement: { prototype: HTMLScriptElement; };\ninterface HTMLMadeUpElement extends HTMLElement {}\ndeclare var HTMLMadeUpElement: { prototype: HTMLMadeUpElement; };\ninterface Text extends Node {}\ndeclare var Text: { prototype: Text; };\ninterface Mixin {}\ninterface HTMLParagraphElement extends HTMLElement {}\ndeclare var HTMLParagraphElement: { prototype: HTMLParagraphElement; };\ninterface HTMLLongParagraphElement extends HTMLParagraphElement {}\ndeclare var HTMLLongParagraphElement: { prototype: HTMLLongParagraphElement; };\ninterface HTMLSpanElement extends Node {}\ndeclare var HTMLSpanElement: { prototype: HTMLSpanElement; };\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert_eq!(
      super::element_models(&dom),
      [
        ("HTMLDivElement", crate::element_model::ElementModel::TextContent),
        ("HTMLScriptElement", crate::element_model::ElementModel::RawText),
        ("HTMLTableCellElement", crate::element_model::ElementModel::TextContent),
        ("HTMLVideoElement", crate::element_model::ElementModel::Transparent),
      ]
      .into_iter()
      .map(|(name, model)| (std::string::String::from(name), model))
      .collect::<std::collections::BTreeMap<std::string::String, crate::element_model::ElementModel>>()
    );
  }
}
