//! `matches`: does a node satisfy a parsed selector?
//!
//! Right to left, the way browsers do it: the node must satisfy the LAST compound, and each earlier
//! compound must be satisfied by some ancestor, nearest first, in order. A selector never matches the
//! node through itself (`a b` needs a PROPER ancestor `a`).
//!
//! Revision History
//! - 2026-10-23T15:32:49Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-23T16:10:15Z @AI(typewright-v1 P1): the tag test is one let-chain condition (clippy::collapsible_if); same behaviour.
//! - 2026-10-24T20:00:00Z @AI(typewright-v1 P1): class tokens in a compound (`Compound::classes`) and `matches_list` for a comma list; the existing tests are unchanged.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Whether `node` satisfies ANY selector of `list` (a comma list matches what any of its parts matches).
pub fn matches_list<N: crate::node_view::NodeView>(
  list: &crate::selector::SelectorList,
  node: &N,
  cx: &mut N::Cx,
) -> bool {
  list
    .selectors
    .iter()
    .any(|selector| matches(selector, node, cx))
}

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
  if !compound.classes.is_empty() {
    // Tokens split on ASCII whitespace (the DOM's set; `split_ascii_whitespace` is the same five characters),
    // each compared exactly: class matching is case-sensitive, as in a document with a doctype.
    let class_attribute = node.attribute("class", cx).unwrap_or_default();
    let holds = |wanted: &std::string::String| {
      class_attribute
        .split_ascii_whitespace()
        .any(|token| token == wanted.as_str())
    };
    if !compound.classes.iter().all(holds) {
      return false;
    }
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

  #[test]
  fn a_class_test_needs_the_token_not_a_substring_and_every_class_listed() {
    // Test: `.a` matches class="a", "x a y" and a tab/newline separated list, not "ab", "ba", "A" or no class;
    // `.a.b` needs BOTH tokens, in any order.
    // Justification: class matching is whole-token and exact (case-sensitive). A substring match would let
    // `.row` select `.arrow`; ignoring case would select `.Row`; and `.a.b` is a conjunction.
    let with = |class: &'static str| node("div", &[("class", class)], std::vec![]);
    let a = selector(".a");
    for yes in ["a", "x a y", "x\ta\ny", "  a  "] {
      std::assert!(super::matches(&a, &with(yes), &mut ()), "{yes:?}");
    }
    for no in ["ab", "ba", "A", "", "a-b", "xa"] {
      std::assert!(!super::matches(&a, &with(no), &mut ()), "{no:?}");
    }
    std::assert!(!super::matches(&a, &node("div", &[], std::vec![]), &mut ()));
    let both = selector(".a.b");
    std::assert!(super::matches(&both, &with("b a"), &mut ()));
    std::assert!(!super::matches(&both, &with("a"), &mut ()));
    std::assert!(!super::matches(&both, &with("a ab"), &mut ()));
  }

  #[test]
  fn an_id_test_is_exact_equality_of_the_id_attribute() {
    // Test: `#x` matches id="x" only, not "xy", "X" or no id; `div#x` needs the tag too.
    // Justification: `#x` is `[id="x"]`; whole-value, case-sensitive.
    let with = |tag: &'static str, id: &'static str| node(tag, &[("id", id)], std::vec![]);
    std::assert!(super::matches(&selector("#x"), &with("div", "x"), &mut ()));
    std::assert!(!super::matches(
      &selector("#x"),
      &with("div", "xy"),
      &mut ()
    ));
    std::assert!(!super::matches(&selector("#x"), &with("div", "X"), &mut ()));
    std::assert!(!super::matches(
      &selector("#x"),
      &node("div", &[], std::vec![]),
      &mut ()
    ));
    std::assert!(super::matches(
      &selector("div#x"),
      &with("div", "x"),
      &mut ()
    ));
    std::assert!(!super::matches(
      &selector("div#x"),
      &with("span", "x"),
      &mut ()
    ));
  }

  #[test]
  fn a_list_matches_what_any_of_its_selectors_matches() {
    // Test: `input, textarea` matches an input and a textarea and not a div; `.a, #b` matches either alone.
    // Justification: a comma is a union. Requiring all parts (an intersection) would match nothing here, and
    // the first part alone would miss the second.
    let list = |text: &str| crate::selector::parse_list(text).expect("the test list parses");
    let input = node("input", &[], std::vec![]);
    let textarea = node("textarea", &[], std::vec![]);
    let div = node("div", &[], std::vec![]);
    let l = list("input, textarea");
    std::assert!(super::matches_list(&l, &input, &mut ()));
    std::assert!(super::matches_list(&l, &textarea, &mut ()));
    std::assert!(!super::matches_list(&l, &div, &mut ()));
    let mixed = list(".a, #b");
    std::assert!(super::matches_list(
      &mixed,
      &node("p", &[("class", "a")], std::vec![]),
      &mut ()
    ));
    std::assert!(super::matches_list(
      &mixed,
      &node("p", &[("id", "b")], std::vec![]),
      &mut ()
    ));
    std::assert!(!super::matches_list(
      &mixed,
      &node("p", &[("id", "c")], std::vec![]),
      &mut ()
    ));
  }

  #[test]
  fn a_class_works_through_a_descendant_chain() {
    // Test: `.card .title` matches a `.title` that has a `.card` ancestor, not one without.
    // Justification: the class test is part of a compound like any other, so the ancestor walk applies to it.
    let card = node("div", &[("class", "card wide")], std::vec![]);
    let inside = node("span", &[("class", "title")], std::vec![card]);
    let outside = node("span", &[("class", "title")], std::vec![]);
    let s = selector(".card .title");
    std::assert!(super::matches(&s, &inside, &mut ()));
    std::assert!(!super::matches(&s, &outside, &mut ()));
  }
}
