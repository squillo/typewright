//! `install_dom`: the minimal DOM a generated seam touches, installed into a fresh context.
//!
//! In order: the hidden registry, every interface (constructor + prototype, parents first), the methods
//! on their prototypes, then the `document`, then the window (the global object, made an event target).
//! A DOM API that is NOT here is simply absent, so a script
//! that uses it fails with a `TypeError`/`ReferenceError` the session reports: a green vector never
//! claims an API the host does not have. HTML is never parsed (the design book ch15 §527: HTML sink writes
//! are recorded, not parsed): a page is built with `createElement`/`appendChild`.
//!
//! Revision History
//! - 2026-10-23T15:38:18Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T15:40:00Z @AI(typewright-v1 P1): the window is installed last (`install_window`).
//! - 2026-10-24T17:10:00Z @AI(typewright-v1 P1): the element accessors (`install_accessors`) go in after the
//!   methods, before the document is built.
//! - 2026-10-24T22:00:00Z @AI(typewright-v1 P1): `install_node_accessors` (the tree accessors) runs after `install_node_list`.
//! - 2026-10-24T21:30:00Z @AI(typewright-v1 P1): `install_node_list` runs after the methods (it copies `Array.prototype` members onto `NodeList.prototype`).
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Installs the DOM into `context`.
pub fn install_dom(context: &mut boa_engine::Context) -> boa_engine::JsResult<()> {
  let registry = boa_engine::JsObject::with_null_proto();
  // Registered FIRST: building the document makes its body, which looks the prototypes up by this name.
  context.register_global_property(
    boa_engine::JsString::from(crate::dom::protos::REGISTRY),
    registry.clone(),
    boa_engine::property::Attribute::empty(),
  )?;
  let mut built: std::vec::Vec<(&str, boa_engine::JsObject)> = std::vec::Vec::new();
  for (name, parent) in crate::dom::interfaces::INTERFACES {
    let parent_prototype = parent.and_then(|wanted| {
      built
        .iter()
        .find(|(known, _)| *known == wanted)
        .map(|(_, prototype)| prototype.clone())
    });
    let prototype = crate::bind::install_interface::install_interface(
      name,
      parent_prototype.as_ref(),
      &registry,
      context,
    )?;
    built.push((name, prototype));
  }
  crate::dom::install_methods::install_methods(&registry, context)?;
  crate::dom::install_node_list::install_node_list(context)?;
  crate::dom::install_node_accessors::install_node_accessors(context)?;
  crate::dom::install_accessors::install_accessors(context)?;
  crate::dom::install_document::install_document(&registry, context)?;
  crate::dom::install_window::install_window(&registry, context)?;
  std::result::Result::Ok(())
}
