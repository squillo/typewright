//! `render_constants`: the inherent impl that holds a marker's constants (TW-7 (c) constants).
//!
//! The impl is on the marker at its path, generated or hand: an inherent impl may sit in any module of the crate, so
//! a hand marker's constants go in its generated members file, beside its members.
//!
//! Revision History
//! - 2026-11-24T16:05:04Z @AI(typewright-v1 TW-7 (c) constants, on the owner's ruling "Read by name"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `impl <path> { … }` holding `constants`, each as its `item`, in order.
pub fn render_constants(
  path: &str,
  constants: &[crate::generated_constant::GeneratedConstant],
) -> std::string::String {
  let items: std::string::String = constants
    .iter()
    .map(crate::generated_constant::GeneratedConstant::item)
    .collect();
  std::format!("\nimpl {path} {{\n{items}}}\n")
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_impl_is_on_the_marker_and_holds_each_constant_in_order() {
    // Test: two constants of `crate::rust::dom::core::node::Node` render as one inherent impl on that path holding
    // `ELEMENT_NODE` and then `TEXT_NODE`, each as its own item.
    // Justification: the impl's path is where the consts live, so a wrong path names another type, and the order is
    // the file's, which the doc lines follow.
    let constant =
      |name: &str, value: &str, line: u32| crate::generated_constant::GeneratedConstant {
        rust: std::string::String::from(name),
        dom: std::string::String::from(name),
        value: std::string::String::from(value),
        line,
      };
    let element = constant("ELEMENT_NODE", "1", 26211);
    let text = constant("TEXT_NODE", "3", 26214);
    std::assert_eq!(
      super::render_constants(
        "crate::rust::dom::core::node::Node",
        &[element.clone(), text.clone()]
      ),
      std::format!(
        "\nimpl crate::rust::dom::core::node::Node {{\n{}{}}}\n",
        element.item(),
        text.item()
      )
    );
  }
}
