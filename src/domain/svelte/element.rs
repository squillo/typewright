//! `Element`: a tag, its attributes and its children, valid by construction.
//!
//! The fields are private and `new` is the only way to build one: a void element has no children, and no
//! attribute name is printed twice (a browser keeps the FIRST of two, so a second `onclick` or `href` would
//! be silently dropped, and which one wins must never depend on order). The tree is one the HTML parser reads
//! back as it is: `textarea` and `title`, whose content a browser reads as text, hold no element; and no element
//! stands where the parser would close or move it, by Svelte's own rule (`placement_refusal`). Because a tree is
//! built from its leaves up, `new` checks the element it builds as the parent of its children and as the
//! ancestor of everything below them, so every pair is checked once, when the upper one is built.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-11 L12): NEW.
//! - 2026-11-18T18:05:00Z @AI(typewright-v1 TW-11, the Svelte content model, on the owner's ruling "Refuse both, Svelte's
//!   rules"): `new` refuses an element inside `textarea` or `title` (`ElementInTextOnlyElement`) and an element
//!   where the parser would repair the nesting (`InvalidPlacement`).
//! - 2026-11-19T23:40:58Z @AI(typewright-v1, Svelte blocks for a consumer's Layout-by-route): `textarea` and `title` refuse
//!   an `{#if}` block (`BlockInTextOnlyElement`); the placement walk reads through a block's branches as if the block
//!   were not there, since the server render prints the branch's markup in place.
//! - 2026-11-20T02:45:46Z @AI(typewright-v1, Svelte component and render tags for a consumer's Layout-by-route): `textarea` and `title`
//!   refuse a component tag and a render tag (`TagInTextOnlyElement`); the placement walk does not read through either.
//!   One test: `a_text_only_element_refuses_a_component_or_render_tag_that_any_other_element_holds`.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `Element` gains the vocabulary parameter `V` (default `Page`); the model types it carries are at `V`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One element.
#[derive(Debug, Clone, PartialEq)]
pub struct Element<
  V: crate::domain::ts_module::vocabulary::Vocabulary = crate::domain::ts_module::page::Page,
> {
  /// The tag.
  tag: crate::domain::svelte::tag_name::TagName,
  /// The attributes, in order.
  attributes: std::vec::Vec<crate::domain::svelte::attribute::Attribute<V>>,
  /// The children, in order.
  children: std::vec::Vec<crate::domain::svelte::node::Node<V>>,
}

impl Element {
  /// An element, or the first rule it breaks.
  ///
  /// ```
  /// let p = typewright::domain::svelte::tag_name::TagName::new("p")?;
  /// let div = typewright::domain::svelte::element::Element::new(
  ///   typewright::domain::svelte::tag_name::TagName::new("div")?,
  ///   std::vec![],
  ///   std::vec![],
  /// )?;
  /// std::assert!(typewright::domain::svelte::element::Element::new(
  ///   p,
  ///   std::vec![],
  ///   std::vec![typewright::domain::svelte::node::Node::Element(div)],
  /// )
  /// .is_err());
  /// # std::result::Result::<(), typewright::domain::svelte::svelte_error::SvelteError>::Ok(())
  /// ```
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
    if std::matches!(tag.as_str(), "textarea" | "title") {
      let refusal = children.iter().find_map(|node| match node {
        crate::domain::svelte::node::Node::Element(child) => std::option::Option::Some(
          crate::domain::svelte::svelte_error::SvelteError::ElementInTextOnlyElement {
            tag: std::string::String::from(tag.as_str()),
            child: std::string::String::from(child.tag.as_str()),
          },
        ),
        crate::domain::svelte::node::Node::If(_) => std::option::Option::Some(
          crate::domain::svelte::svelte_error::SvelteError::BlockInTextOnlyElement {
            tag: std::string::String::from(tag.as_str()),
          },
        ),
        crate::domain::svelte::node::Node::Component(_)
        | crate::domain::svelte::node::Node::Render(_) => std::option::Option::Some(
          crate::domain::svelte::svelte_error::SvelteError::TagInTextOnlyElement {
            tag: std::string::String::from(tag.as_str()),
          },
        ),
        _ => std::option::Option::None,
      });
      if let std::option::Option::Some(refusal) = refusal {
        return std::result::Result::Err(refusal);
      }
    }
    if let std::option::Option::Some(refusal) =
      misplaced(tag.as_str(), &children, &mut std::vec::Vec::new())
    {
      return std::result::Result::Err(refusal);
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

/// The first element in `children`, or below them, that may not stand inside `container`; `path` holds the
/// elements from `container`'s child down to the parent of `children`. A block adds nothing to `path`: its
/// branches' nodes are read as children of the block's parent.
fn misplaced<'a>(
  container: &str,
  children: &'a [crate::domain::svelte::node::Node],
  path: &mut std::vec::Vec<&'a str>,
) -> std::option::Option<crate::domain::svelte::svelte_error::SvelteError> {
  for node in children {
    match node {
      crate::domain::svelte::node::Node::Element(element) => {
        let tag = element.tag.as_str();
        let mut ancestors: std::vec::Vec<&str> = path.iter().rev().copied().collect();
        ancestors.push(container);
        if let std::option::Option::Some(refusal) =
          crate::domain::svelte::placement_refusal::placement_refusal(tag, &ancestors)
        {
          return std::option::Option::Some(refusal);
        }
        path.push(tag);
        let below = misplaced(container, &element.children, path);
        path.pop();
        if below.is_some() {
          return below;
        }
      }
      crate::domain::svelte::node::Node::If(block) => {
        let branches = std::iter::once(&block.first)
          .chain(&block.else_ifs)
          .map(|branch| branch.nodes.as_slice())
          .chain(block.otherwise.as_deref());
        for nodes in branches {
          let below = misplaced(container, nodes, path);
          if below.is_some() {
            return below;
          }
        }
      }
      crate::domain::svelte::node::Node::Text(_)
      | crate::domain::svelte::node::Node::Expression(_)
      | crate::domain::svelte::node::Node::Component(_)
      | crate::domain::svelte::node::Node::Render(_) => {}
    }
  }
  std::option::Option::None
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

  fn built(
    name: &str,
    children: std::vec::Vec<crate::domain::svelte::node::Node>,
  ) -> crate::domain::svelte::node::Node {
    match super::Element::new(tag(name), std::vec![], children) {
      std::result::Result::Ok(element) => crate::domain::svelte::node::Node::Element(element),
      std::result::Result::Err(refusal) => std::panic!("fixture element {name:?}: {refusal}"),
    }
  }

  fn text(value: &str) -> crate::domain::svelte::node::Node {
    crate::domain::svelte::node::Node::Text(std::string::String::from(value))
  }

  #[test]
  fn a_text_only_element_holds_text_and_expressions_but_no_element() {
    // Test: `textarea` and `title` holding a `b` are `ElementInTextOnlyElement` naming both tags; holding text
    // and an expression they build; a `div` holding a `b` builds.
    // Justification: a browser reads the content of either as text, so a child element would be printed as the
    // characters of its tags and the tree would not be the model's.
    for name in ["textarea", "title"] {
      std::assert_eq!(
        super::Element::new(
          tag(name),
          std::vec![],
          std::vec![text("a"), built("b", std::vec![])]
        ),
        std::result::Result::Err(
          crate::domain::svelte::svelte_error::SvelteError::ElementInTextOnlyElement {
            tag: std::string::String::from(name),
            child: std::string::String::from("b"),
          }
        )
      );
      let expression = crate::domain::svelte::node::Node::Expression(
        crate::domain::ts_module::expr::Expr::number(1.0),
      );
      std::assert!(
        super::Element::new(tag(name), std::vec![], std::vec![text("a"), expression]).is_ok()
      );
    }
    std::assert!(
      super::Element::new(tag("div"), std::vec![], std::vec![built("b", std::vec![])]).is_ok()
    );
  }

  #[test]
  fn an_element_refuses_a_misplaced_child_or_descendant_built_below_it() {
    // Test: a `p` holding a `div`, and a `p` holding a `span` that holds a `div` (the `span` built first, which
    // its own rule allows), are `InvalidPlacement` naming the `div` and the `p`; the first misplaced element is
    // found after an admitted sibling; a `dt` holding a `dl` that holds a `dd` builds (the `dl` resets the rule);
    // a `p` holding a `span` holding an `em` builds; and a `dt` holding a `dl` and then a `span` holding a `dd` is
    // refused, the `dl` standing beside the `dd`'s path and not on it.
    // Justification: the browser closes the `p` before the `div` however deep it is, so the printed tree would
    // not be the model's; and because a tree is built from its leaves up, only the `p`'s own construction can
    // see the `div` below its `span`.
    let refused = std::result::Result::Err(
      crate::domain::svelte::svelte_error::SvelteError::InvalidPlacement {
        child: std::string::String::from("div"),
        container: std::string::String::from("p"),
      },
    );
    std::assert_eq!(
      super::Element::new(tag("p"), std::vec![], std::vec![built("div", std::vec![])]),
      refused
    );
    let span_holding_div = built("span", std::vec![built("div", std::vec![])]);
    std::assert_eq!(
      super::Element::new(
        tag("p"),
        std::vec![],
        std::vec![built("em", std::vec![]), span_holding_div]
      ),
      refused
    );
    let dl = built("dl", std::vec![built("dd", std::vec![])]);
    std::assert!(super::Element::new(tag("dt"), std::vec![], std::vec![dl]).is_ok());
    let span = built("span", std::vec![built("em", std::vec![])]);
    std::assert!(super::Element::new(tag("p"), std::vec![], std::vec![span]).is_ok());
    let reset_sibling = built("dl", std::vec![built("span", std::vec![])]);
    let span_holding_dd = built("span", std::vec![built("dd", std::vec![])]);
    std::assert_eq!(
      super::Element::new(
        tag("dt"),
        std::vec![],
        std::vec![reset_sibling, span_holding_dd]
      ),
      std::result::Result::Err(
        crate::domain::svelte::svelte_error::SvelteError::InvalidPlacement {
          child: std::string::String::from("dd"),
          container: std::string::String::from("dt"),
        }
      ),
      "a `dl` in one sibling's subtree does not reset the rule for the next sibling's"
    );
  }

  /// `{#if a}first{:else if b}second{:else}otherwise{/if}`, the `{:else}` only when `otherwise` is given.
  fn block(
    first: std::vec::Vec<crate::domain::svelte::node::Node>,
    second: std::vec::Vec<crate::domain::svelte::node::Node>,
    otherwise: std::option::Option<std::vec::Vec<crate::domain::svelte::node::Node>>,
  ) -> crate::domain::svelte::node::Node {
    let branch = |nodes| crate::domain::svelte::if_branch::IfBranch {
      condition: crate::domain::ts_module::expr::Expr::boolean(true),
      nodes,
    };
    crate::domain::svelte::node::Node::If(crate::domain::svelte::if_block::IfBlock {
      first: branch(first),
      else_ifs: std::vec![branch(second)],
      otherwise,
    })
  }

  #[test]
  fn a_text_only_element_refuses_a_block() {
    // Test: `textarea` and `title` holding text then an `{#if}` block, even one holding only text, are
    // `BlockInTextOnlyElement` naming the tag; a `div` holding the same block builds.
    // Justification: Svelte reads a `textarea`'s content as text with `{expr}` tags and refuses a block there
    // (`block_invalid_placement`); a browser reads either element's content as text, so the block's markers would be
    // characters and the tree would not be the model's.
    for name in ["textarea", "title"] {
      std::assert_eq!(
        super::Element::new(
          tag(name),
          std::vec![],
          std::vec![
            text("a"),
            block(std::vec![text("b")], std::vec![], std::option::Option::None)
          ]
        ),
        std::result::Result::Err(
          crate::domain::svelte::svelte_error::SvelteError::BlockInTextOnlyElement {
            tag: std::string::String::from(name),
          }
        )
      );
    }
    std::assert!(
      super::Element::new(
        tag("div"),
        std::vec![],
        std::vec![block(
          std::vec![text("b")],
          std::vec![],
          std::option::Option::None
        )]
      )
      .is_ok()
    );
  }

  #[test]
  fn a_block_is_transparent_to_the_placement_rules() {
    // Test: a `p` holding a block with a `div` in its first branch, in its `{:else if}` branch, in its `{:else}`, in a
    // block nested in a branch, and in a branch inside a `span` the `p` holds, is each `InvalidPlacement` naming the
    // `div` and the `p`; a `p` holding a block of `span`s builds; a `dt` holding a block whose branch holds a `dl`
    // that holds a `dd` builds, the `dl` resetting the rule as it does outside a block.
    // Justification: Svelte's server render prints a branch's markup where the block stands, so the browser closes
    // the `p` before the `div` whichever branch is shown; a walk that stopped at a block would let that tree through.
    let refused = std::result::Result::Err(
      crate::domain::svelte::svelte_error::SvelteError::InvalidPlacement {
        child: std::string::String::from("div"),
        container: std::string::String::from("p"),
      },
    );
    let div = || built("div", std::vec![]);
    let span = || built("span", std::vec![]);
    let holders = [
      block(std::vec![div()], std::vec![], std::option::Option::None),
      block(
        std::vec![span()],
        std::vec![div()],
        std::option::Option::None,
      ),
      block(
        std::vec![span()],
        std::vec![span()],
        std::option::Option::Some(std::vec![div()]),
      ),
      block(
        std::vec![block(
          std::vec![],
          std::vec![div()],
          std::option::Option::None
        )],
        std::vec![],
        std::option::Option::None,
      ),
      built(
        "span",
        std::vec![block(
          std::vec![div()],
          std::vec![],
          std::option::Option::None
        )],
      ),
    ];
    for holder in holders {
      std::assert_eq!(
        super::Element::new(tag("p"), std::vec![], std::vec![holder.clone()]),
        refused,
        "{holder:?}"
      );
    }
    std::assert!(
      super::Element::new(
        tag("p"),
        std::vec![],
        std::vec![block(
          std::vec![span()],
          std::vec![span()],
          std::option::Option::Some(std::vec![span()])
        )]
      )
      .is_ok()
    );
    let dl = built("dl", std::vec![built("dd", std::vec![])]);
    std::assert!(
      super::Element::new(
        tag("dt"),
        std::vec![],
        std::vec![block(std::vec![dl], std::vec![], std::option::Option::None)]
      )
      .is_ok()
    );
  }

  /// `<Header />`.
  fn component() -> crate::domain::svelte::node::Node {
    crate::domain::svelte::node::Node::Component(
      crate::domain::svelte::component_tag::ComponentTag::new(
        crate::domain::js_literal::js_ident::JsIdent::new("Header").expect("a name"),
      )
      .expect("a capitalised name"),
    )
  }

  /// `{@render children()}`.
  fn render() -> crate::domain::svelte::node::Node {
    crate::domain::svelte::node::Node::Render(
      crate::domain::svelte::render_tag::RenderTag::new(
        crate::domain::ts_module::expr::Expr::call(
          crate::domain::ts_module::expr::Expr::ident(
            crate::domain::js_literal::js_ident::JsIdent::new("children").expect("a name"),
          ),
          std::vec![],
        ),
      )
      .expect("a call"),
    )
  }

  #[test]
  fn a_text_only_element_refuses_a_component_or_render_tag_that_any_other_element_holds() {
    // Test: `textarea` and `title` holding text then a component tag, or text then a render tag, are each
    // `TagInTextOnlyElement` naming the tag; a `div` and a `p` holding text, both tags and a `span` build.
    // Justification: Svelte refuses either tag in an element whose content is text (`tag_invalid_placement`), and a
    // browser would read the printed `<Header />` or `{@render children()}` there as characters; outside those
    // elements a tag is not an element, so no placement rule reads it, and what the component renders is not known.
    for name in ["textarea", "title"] {
      for node in [component(), render()] {
        std::assert_eq!(
          super::Element::new(tag(name), std::vec![], std::vec![text("a"), node.clone()]),
          std::result::Result::Err(
            crate::domain::svelte::svelte_error::SvelteError::TagInTextOnlyElement {
              tag: std::string::String::from(name),
            }
          ),
          "{node:?}"
        );
      }
    }
    for name in ["div", "p"] {
      std::assert!(
        super::Element::new(
          tag(name),
          std::vec![],
          std::vec![text("a"), component(), render(), built("span", std::vec![])]
        )
        .is_ok(),
        "{name}"
      );
    }
  }
}
