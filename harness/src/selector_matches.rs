//! `matches`: does a node satisfy a parsed selector?
//!
//! Right to left, the way browsers do it: the node must satisfy the LAST compound, and each earlier
//! compound must be satisfied by some ancestor, nearest first, in order. A selector never matches the
//! node through itself (`a b` needs a PROPER ancestor `a`).
//!
//! Revision History
//! - 2026-10-23T15:32:49Z @AI(PRD-875-EXT P1): NEW.
//! - 2026-10-23T16:10:15Z @AI(PRD-875-EXT P1): the tag test is one let-chain condition (clippy::collapsible_if); same behaviour.

/// Whether `node` satisfies `selector`.
pub fn matches<N: crate::node_view::NodeView>(
  selector: &crate::selector::Selector,
  node: &N,
  cx: &mut N::Cx,
) -> bool {
  let (last, earlier) = match selector.compounds.split_last() {
    std::option::Option::Some(split) => split,
    std::option::Option::None => return false,
  };
  if !compound_matches(last, node, cx) {
    return false;
  }
  let mut ancestor = node.parent(cx);
  for needed in earlier.iter().rev() {
    loop {
      match ancestor {
        std::option::Option::None => return false,
        std::option::Option::Some(candidate) => {
          let next = candidate.parent(cx);
          if compound_matches(needed, &candidate, cx) {
            ancestor = next;
            break;
          }
          ancestor = next;
        }
      }
    }
  }
  true
}

/// Whether `node` satisfies one compound: its tag (if named) and every attribute test.
fn compound_matches<N: crate::node_view::NodeView>(
  compound: &crate::selector::Compound,
  node: &N,
  cx: &mut N::Cx,
) -> bool {
  if let std::option::Option::Some(tag) = &compound.tag
    && node.tag(cx) != *tag
  {
    return false;
  }
  compound
    .attributes
    .iter()
    .all(|test| match (node.attribute(&test.name, cx), &test.value) {
      (std::option::Option::None, _) => false,
      (std::option::Option::Some(_), std::option::Option::None) => true,
      (std::option::Option::Some(actual), std::option::Option::Some(wanted)) => actual == *wanted,
    })
}

#[cfg(test)]
mod tests {
  /// A plain tree node: tag, attributes, and the chain of ancestors (nearest first).
  #[derive(Clone)]
  struct Fake {
    tag: &'static str,
    attributes: std::vec::Vec<(&'static str, &'static str)>,
    ancestors: std::vec::Vec<Fake>,
  }

  impl crate::node_view::NodeView for Fake {
    type Cx = ();
    fn tag(&self, _cx: &mut ()) -> std::string::String {
      std::string::String::from(self.tag)
    }
    fn attribute(&self, name: &str, _cx: &mut ()) -> std::option::Option<std::string::String> {
      self
        .attributes
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, value)| std::string::String::from(*value))
    }
    fn parent(&self, _cx: &mut ()) -> std::option::Option<Fake> {
      self.ancestors.split_first().map(|(nearest, rest)| Fake {
        tag: nearest.tag,
        attributes: nearest.attributes.clone(),
        ancestors: rest.to_vec(),
      })
    }
  }

  fn node(
    tag: &'static str,
    attributes: &[(&'static str, &'static str)],
    ancestors: std::vec::Vec<Fake>,
  ) -> Fake {
    Fake {
      tag,
      attributes: attributes.to_vec(),
      ancestors,
    }
  }

  fn selector(text: &str) -> crate::selector::Selector {
    crate::selector::parse(text).expect("the test selector parses")
  }

  #[test]
  fn an_attribute_test_needs_the_attribute_and_the_exact_value() {
    // Test: `[data-n="A"]` matches only a node whose data-n is exactly A; a presence test matches any value.
    // Justification: the exact-value rule is what keeps one hero from matching another's markup.
    let a = node("div", &[("data-n", "A")], std::vec![]);
    let b = node("div", &[("data-n", "AB")], std::vec![]);
    let none = node("div", &[], std::vec![]);
    std::assert!(super::matches(&selector("[data-n=\"A\"]"), &a, &mut ()));
    std::assert!(
      !super::matches(&selector("[data-n=\"A\"]"), &b, &mut ()),
      "a prefix is not equality"
    );
    std::assert!(!super::matches(&selector("[data-n=\"A\"]"), &none, &mut ()));
    std::assert!(super::matches(&selector("[data-n]"), &b, &mut ()));
    std::assert!(!super::matches(&selector("[data-n]"), &none, &mut ()));
  }

  #[test]
  fn a_descendant_needs_a_proper_ancestor_not_the_node_itself() {
    // Test: `[data-n="F"] video` matches a video under an F ancestor, not a video that is itself F, and
    // not a video under a different ancestor.
    // Justification: the descendant combinator relates two DIFFERENT nodes; matching the node twice would
    // select a video the script's markup never nested.
    let scope = node("div", &[("data-n", "F")], std::vec![]);
    let inside = node("video", &[], std::vec![scope.clone()]);
    let itself = node("video", &[("data-n", "F")], std::vec![]);
    let elsewhere = node(
      "video",
      &[],
      std::vec![node("div", &[("data-n", "G")], std::vec![])],
    );
    let s = selector("[data-n=\"F\"] video");
    std::assert!(super::matches(&s, &inside, &mut ()));
    std::assert!(!super::matches(&s, &itself, &mut ()));
    std::assert!(!super::matches(&s, &elsewhere, &mut ()));
  }

  #[test]
  fn the_ancestor_may_be_any_distance_up_and_the_order_of_compounds_matters() {
    // Test: `a b c` matches a c whose ancestors include b and, further up, a, in that order; not when the
    // order is reversed.
    // Justification: right-to-left matching with a skipping ancestor walk is the subtle part; reversing
    // the order must not match.
    let a = node("a", &[], std::vec![]);
    let b = node("b", &[], std::vec![a.clone()]);
    let skip = node("i", &[], std::vec![b.clone()]);
    let c = node("c", &[], std::vec![skip, b.clone(), a.clone()]);
    std::assert!(super::matches(&selector("a b c"), &c, &mut ()));
    std::assert!(!super::matches(&selector("b a c"), &c, &mut ()));
  }

  #[test]
  fn tag_and_attributes_in_one_compound_must_all_hold() {
    // Test: `video[muted]` needs both the tag and the attribute.
    // Justification: a compound is a conjunction; satisfying either half must not match.
    let both = node("video", &[("muted", "")], std::vec![]);
    let wrong_tag = node("audio", &[("muted", "")], std::vec![]);
    let no_attr = node("video", &[], std::vec![]);
    let s = selector("video[muted]");
    std::assert!(super::matches(&s, &both, &mut ()));
    std::assert!(!super::matches(&s, &wrong_tag, &mut ()));
    std::assert!(!super::matches(&s, &no_attr, &mut ()));
  }
}
