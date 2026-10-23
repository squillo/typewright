//! `install_dom`: the minimal DOM a generated seam touches, installed into a fresh context.
//!
//! In order: the hidden registry, every interface (constructor + prototype, parents first), the methods
//! on their prototypes, then the `document`. A DOM API that is NOT here is simply absent, so a script
//! that uses it fails with a `TypeError`/`ReferenceError` the session reports: a green vector never
//! claims an API the host does not have. HTML is never parsed (SQUILLO_BOOK ch15 §527: HTML sink writes
//! are recorded, not parsed): a page is built with `createElement`/`appendChild`.
//!
//! Revision History
//! - 2026-10-23T15:38:18Z @AI(PRD-875-EXT P1): NEW.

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
    let prototype = crate::dom::install_interface::install_interface(
      name,
      parent_prototype.as_ref(),
      &registry,
      context,
    )?;
    built.push((name, prototype));
  }
  crate::dom::install_methods::install_methods(&registry, context)?;
  crate::dom::install_document::install_document(&registry, context)?;
  std::result::Result::Ok(())
}
