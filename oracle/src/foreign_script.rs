//! `foreign_scripts`: the script elements html5ever finds OUTSIDE the HTML namespace in a piece of markup.
//!
//! The typed HTML sink refuses markup that holds a `<script` start (plan D10, the owner's ruling D1): inside
//! foreign content a script element runs and entities decode, so the encoder's escapes do not hold, and the
//! generator cannot see the receiver, so it refuses every script start. That refusal is a deliberate
//! over-approximation made by one byte search in the generator. This is the INDEPENDENT check of it: the
//! markup is parsed as a browser parses a fragment (html5ever, the HTML5 parsing algorithm), and every element
//! named `script` whose namespace is not HTML is reported.
//!
//! The parse context matters and is a parameter: the same bytes parse differently as the children of a
//! `div`, of an `svg` element and of a `math` element. The generator's check reads the markup alone, so what
//! it claims is receiver-independent: nothing it accepts has a foreign script in ANY of the contexts in `ALL`.
//! (Before ruling D1 it refused only a script after a foreign-content tag, was sound for `Html` only, and the
//! `Svg` context existed to pin that limit.) A `<script>` inside an HTML integration point (`foreignObject`,
//! `desc`, `title` of an svg) is an HTML element again, and is correctly NOT reported.
//!
//! Revision History
//! - 2026-10-24T22:10:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-25T01:30:00Z @AI(typewright-v1 P1): the owner's ruling D1: the generator now refuses every `<script`
//!   start, so the claim is receiver-independent. LAST-POSITION `ParseContext::MathMl` and the `ALL` list the
//!   corpus check iterates; the doc was rewritten to match. No test's expectation changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The element a fragment is parsed as the children of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseContext {
  /// The children of an HTML `div`: the realistic target of an `innerHTML` write.
  Html,
  /// The children of an SVG `svg` element: a target whose context is foreign before any markup is read.
  Svg,
  /// The children of a MathML `math` element: the other foreign-content target.
  MathMl,
}

impl ParseContext {
  /// Every context, in declaration order: the receivers an accepted constant must be safe for.
  pub const ALL: [ParseContext; 3] = [ParseContext::Html, ParseContext::Svg, ParseContext::MathMl];
}

/// The namespace URL of every `script` element in `markup` that is not an HTML element, in tree order.
pub fn foreign_scripts(markup: &str, context: ParseContext) -> std::vec::Vec<std::string::String> {
  let name = match context {
    ParseContext::Html => html5ever::QualName::new(
      std::option::Option::None,
      html5ever::ns!(html),
      html5ever::local_name!("div"),
    ),
    ParseContext::Svg => html5ever::QualName::new(
      std::option::Option::None,
      html5ever::ns!(svg),
      html5ever::local_name!("svg"),
    ),
    ParseContext::MathMl => html5ever::QualName::new(
      std::option::Option::None,
      html5ever::ns!(mathml),
      html5ever::local_name!("math"),
    ),
  };
  let parser = html5ever::parse_fragment(
    markup5ever_rcdom::RcDom::default(),
    html5ever::ParseOpts::default(),
    name,
    std::vec::Vec::new(),
    false,
  );
  let dom = html5ever::tendril::TendrilSink::one(parser, markup);
  let mut found = std::vec::Vec::new();
  collect(&dom.document, &mut found);
  found
}

/// Appends the namespace of every non-HTML `script` element at or below `node`.
fn collect(node: &markup5ever_rcdom::Handle, found: &mut std::vec::Vec<std::string::String>) {
  if let markup5ever_rcdom::NodeData::Element {
    name,
    template_contents,
    ..
  } = &node.data
  {
    if name.local == html5ever::local_name!("script") && name.ns != html5ever::ns!(html) {
      found.push(name.ns.to_string());
    }
    if let std::option::Option::Some(contents) = template_contents.borrow().as_ref() {
      collect(contents, found);
    }
  }
  for child in node.children.borrow().iter() {
    collect(child, found);
  }
}

#[cfg(test)]
mod tests {
  const SVG: &str = "http://www.w3.org/2000/svg";
  const MATHML: &str = "http://www.w3.org/1998/Math/MathML";

  #[test]
  fn a_script_inside_svg_or_math_is_reported_with_its_namespace() {
    // Test: `<svg><script>`, a script nested under `<g>`, `<math><script>` and an upper-case spelling are
    // each reported once, with the SVG or MathML namespace.
    // Justification: these are the positive controls: a detector that reported nothing would make every
    // "no foreign script found" below meaningless. The expectations are what the HTML5 algorithm defines
    // (a `script` start tag in foreign content makes a foreign element), written down before running.
    let cases = [
      ("<svg><script>", SVG),
      ("<svg><g><script>", SVG),
      ("<SVG><SCRIPT>", SVG),
      ("<math><script>", MATHML),
    ];
    for (markup, namespace) in cases {
      std::assert_eq!(
        super::foreign_scripts(markup, super::ParseContext::Html),
        std::vec![namespace.to_string()],
        "{markup:?}"
      );
    }
  }

  #[test]
  fn an_html_script_and_svg_without_a_script_are_not_reported() {
    // Test: a bare `<script>`, `<svg><circle/></svg>`, text, and a script inside an svg HTML integration
    // point (`foreignObject`, `desc`, `title`) report nothing.
    // Justification: the negative controls: the detector must not cry wolf on an HTML script (which an
    // `innerHTML` write never runs) or on the integration points, where the parser leaves foreign content
    // and a `script` is an HTML element again.
    for markup in [
      "<script>x</script>",
      "<svg><circle/></svg>",
      "plain text",
      "<svg><foreignObject><script>x</script></foreignObject></svg>",
      "<svg><desc><script>x</script></desc></svg>",
      "<svg><title><script>x</script></title></svg>",
      "<svg></svg><script>x</script>",
    ] {
      std::assert_eq!(
        super::foreign_scripts(markup, super::ParseContext::Html),
        std::vec::Vec::<std::string::String>::new(),
        "{markup:?}"
      );
    }
  }

  #[test]
  fn a_script_in_a_template_is_found() {
    // Test: `<template><svg><script></template>` reports the svg script that sits in the template's content.
    // Justification: a template's children live in a separate document fragment, not under the element; a
    // walk that only followed `children` would miss a script hidden there.
    std::assert_eq!(
      super::foreign_scripts(
        "<template><svg><script></template>",
        super::ParseContext::Html
      ),
      std::vec![SVG.to_string()]
    );
  }

  #[test]
  fn the_target_context_changes_the_answer() {
    // Test: the same bare `<script>` is reported when parsed as the children of an `svg` element and not
    // when parsed as the children of a `div`.
    // Justification: this is WHY the generator refuses every script start (the owner's ruling D1). Its check
    // reads the markup alone, and `svgElement.innerHTML = '<script>'` parses a markup with no `<svg` in a
    // foreign context; a rule that waited for a foreign tag in the markup would have accepted it.
    std::assert_eq!(
      super::foreign_scripts("<script>", super::ParseContext::Html),
      std::vec::Vec::<std::string::String>::new()
    );
    std::assert_eq!(
      super::foreign_scripts("<script>", super::ParseContext::Svg),
      std::vec![SVG.to_string()]
    );
  }

  #[test]
  fn a_bare_script_is_foreign_as_the_children_of_a_math_element_too() {
    // Test: the bare `<script>` is reported with the MathML namespace when parsed as the children of a `math`
    // element, and `ALL` holds the three contexts in order.
    // Justification: the other foreign-content receiver. The expectation is what the HTML5 algorithm defines
    // (in foreign content "any other start tag" inserts an element in the current node's namespace), written
    // down before running; `ALL` is what the corpus check iterates, so a context missing from it would be a
    // receiver nobody checked.
    std::assert_eq!(
      super::foreign_scripts("<script>", super::ParseContext::MathMl),
      std::vec![MATHML.to_string()]
    );
    std::assert_eq!(
      super::ParseContext::ALL,
      [
        super::ParseContext::Html,
        super::ParseContext::Svg,
        super::ParseContext::MathMl
      ]
    );
  }
}
