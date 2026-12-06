//! `BoaNode`: an element of the DOM host, seen through `NodeView`.
//!
//! The selector matcher is pure; this is the one adapter that lets it read the host's elements. A read
//! failure is reported as "absent": the properties read here are the host's own data properties, so a
//! read cannot throw.
//!
//! Revision History
//! - 2026-10-23T15:36:36Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the binding toolkit is cited at its new home, `crate::bind` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// An element of the DOM host.
#[derive(Debug, Clone)]
pub struct BoaNode(pub boa_engine::JsObject);

impl crate::node_view::NodeView for BoaNode {
  type Cx = boa_engine::Context;

  fn tag(&self, cx: &mut boa_engine::Context) -> std::string::String {
    crate::bind::hidden::get_string(&self.0, "__tag", cx).unwrap_or_default()
  }

  fn attribute(
    &self,
    name: &str,
    cx: &mut boa_engine::Context,
  ) -> std::option::Option<std::string::String> {
    let attributes = crate::bind::hidden::get_object(&self.0, "__attrs", cx)?;
    attributes
      .get(boa_engine::JsString::from(name), cx)
      .ok()
      .and_then(|value| value.as_string())
      .and_then(|text| text.to_std_string().ok())
  }

  fn parent(&self, cx: &mut boa_engine::Context) -> std::option::Option<BoaNode> {
    let parent = crate::bind::hidden::get_object(&self.0, "__parent", cx)?;
    // The document is a parent but not an element: it carries no tag.
    crate::bind::hidden::get_string(&parent, "__tag", cx).map(|_| BoaNode(parent))
  }
}
