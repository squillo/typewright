//! `Element`: a tag, its attributes and its children, valid by construction.
//!
//! The fields are private and `new` is the only way to build one: a void element has no children, and no
//! attribute name is printed twice (a browser keeps the FIRST of two, so a second `onclick` or `href` would
//! be silently dropped, and which one wins must never depend on order).
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(PRD-875-EXT TW-11 L12): NEW.

/// One element.
#[derive(Debug, Clone, PartialEq)]
pub struct Element {
  /// The tag.
  tag: crate::domain::svelte::tag_name::TagName,
  /// The attributes, in order.
  attributes: std::vec::Vec<crate::domain::svelte::attribute::Attribute>,
  /// The children, in order.
  children: std::vec::Vec<crate::domain::svelte::node::Node>,
}

impl Element {
  /// An element, or the first rule it breaks.
  pub fn new(
    tag: crate::domain::svelte::tag_name::TagName,
    attributes: std::vec::Vec<crate::domain::svelte::attribute::Attribute>,
    children: std::vec::Vec<crate::domain::svelte::node::Node>,
  ) -> std::result::Result<Element, crate::domain::svelte::svelte_error::SvelteError> {
    if tag.is_void() && !children.is_empty() {
      return std::result::Result::Err(
        crate::domain::svelte::svelte_error::SvelteError::ChildrenOfVoidElement {
          tag: std::string::String::from(tag.as_str()),
        },
      );
    }
    let names: std::vec::Vec<std::string::String> = attributes
      .iter()
      .map(crate::domain::svelte::attribute::Attribute::printed_name)
      .collect();
    let repeated = names
      .iter()
      .enumerate()
      .find(|(index, name)| names[..*index].contains(name));
    if let std::option::Option::Some((_, name)) = repeated {
      return std::result::Result::Err(
        crate::domain::svelte::svelte_error::SvelteError::DuplicateAttribute {
          tag: std::string::String::from(tag.as_str()),
          name: name.clone(),
        },
      );
    }
    std::result::Result::Ok(Element {
      tag,
      attributes,
      children,
    })
  }

  /// The tag.
  pub fn tag(&self) -> &crate::domain::svelte::tag_name::TagName {
    &self.tag
  }

  /// The attributes, in order.
  pub fn attributes(&self) -> &[crate::domain::svelte::attribute::Attribute] {
    &self.attributes
  }

  /// The children, in order.
  pub fn children(&self) -> &[crate::domain::svelte::node::Node] {
    &self.children
  }
}

#[cfg(test)]
mod tests {
  fn tag(name: &str) -> crate::domain::svelte::tag_name::TagName {
    match crate::domain::svelte::tag_name::TagName::new(name) {
      std::result::Result::Ok(tag) => tag,
      std::result::Result::Err(refusal) => std::panic!("fixture tag {name:?}: {refusal}"),
    }
  }

  fn text_attribute(name: &str) -> crate::domain::svelte::attribute::Attribute {
    match crate::domain::svelte::attribute_name::AttributeName::new(name) {
      std::result::Result::Ok(name) => crate::domain::svelte::attribute::Attribute::Text {
        name,
        value: std::string::String::new(),
      },
      std::result::Result::Err(refusal) => std::panic!("fixture attribute {name:?}: {refusal}"),
    }
  }

  #[test]
  fn a_void_element_takes_no_children_and_an_ordinary_one_does() {
    // Test: `br` with a child is `ChildrenOfVoidElement`; `br` alone and `p` with a child build.
    // Justification: a void element has no closing tag, so a child would be printed as its sibling.
    let child = || {
      std::vec![crate::domain::svelte::node::Node::Text(
        std::string::String::from("x")
      )]
    };
    std::assert_eq!(
      super::Element::new(tag("br"), std::vec![], child()),
      std::result::Result::Err(
        crate::domain::svelte::svelte_error::SvelteError::ChildrenOfVoidElement {
          tag: std::string::String::from("br"),
        }
      )
    );
    std::assert!(super::Element::new(tag("br"), std::vec![], std::vec![]).is_ok());
    std::assert!(super::Element::new(tag("p"), std::vec![], child()).is_ok());
  }

  #[test]
  fn an_attribute_named_twice_is_refused_by_name() {
    // Test: two `class` attributes are `DuplicateAttribute` naming the tag and the attribute; two
    // different names build.
    // Justification: a browser keeps the first and drops the second in silence.
    std::assert_eq!(
      super::Element::new(
        tag("p"),
        std::vec![
          text_attribute("class"),
          text_attribute("id"),
          text_attribute("class")
        ],
        std::vec![]
      ),
      std::result::Result::Err(
        crate::domain::svelte::svelte_error::SvelteError::DuplicateAttribute {
          tag: std::string::String::from("p"),
          name: std::string::String::from("class"),
        }
      )
    );
    std::assert!(
      super::Element::new(
        tag("p"),
        std::vec![text_attribute("class"), text_attribute("id")],
        std::vec![]
      )
      .is_ok()
    );
  }
}
