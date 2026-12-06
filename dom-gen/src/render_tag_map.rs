//! `render_tag_map`: the items of a generated tag map's file.
//!
//! The map is an empty enum sealed by `KeySeal`, a `TagMap`, and one `TagIn<Map>` impl per tag it declares, gated on
//! the areas its element needs beyond the map's own. A tag no earlier tag map declares (`first`) also gets its
//! `TagKey` impl here, with the same element: TypeScript resolves a lookup keyed by a tag in the first map that has
//! it, so each tag has one `TagKey` impl, in the map that wins.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) TagKey, on the owner's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The items of the tag map `lib`, whose Rust name is `rust`, with its `impls`; the tags in `first` get their
/// `TagKey` impl too.
pub fn render_tag_map(
  lib: &str,
  rust: &str,
  impls: &[crate::key_impl::KeyImpl],
  first: &std::collections::BTreeSet<std::string::String>,
) -> std::string::String {
  let mut text = std::format!(
    "/// The DOM's `{lib}`: the element each tag name makes.\n#[derive(Debug)]\npub enum {rust} {{}}\n\nimpl crate::rust::key_seal::KeySeal for {rust} {{}}\n\nimpl crate::rust::tag_map::TagMap for {rust} {{}}\n"
  );
  for one in impls {
    let gate = crate::render_cfg::render_cfg(&one.gate);
    text.push_str(&std::format!(
      "\n/// `{:?}` makes `{}` (lib.dom.d.ts line {}).\n{gate}impl crate::rust::tag_in::TagIn<{rust}> for {} {{\n  type Element = {};\n}}\n",
      one.dom, one.lib, one.line, one.key, one.value
    ));
    if first.contains(&one.dom) {
      text.push_str(&std::format!(
        "\n/// A lookup keyed by `{:?}` finds `{}`: no earlier tag map declares it.\n{gate}impl crate::rust::tag_key::TagKey for {} {{\n  type Element = {};\n}}\n",
        one.dom, one.lib, one.key, one.value
      ));
    }
  }
  text
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_tag_map_has_a_tag_in_impl_per_tag_and_a_tag_key_impl_for_each_tag_it_is_first_for() {
    // Test: `SVGElementTagNameMap` with `a` (which an earlier map declares) and `circle` (gated on `dom-svg`, and
    // first here) renders the enum, its `KeySeal` and `TagMap` impls, a `TagIn` impl for each tag, and a `TagKey`
    // impl, gated the same way, for `circle` alone.
    // Justification: a second `TagKey` impl for `a` would overlap the HTML map's (E0119), and `querySelector('a')`
    // is an `HTMLAnchorElement` in TypeScript, never an `SVGAElement`.
    let s = std::string::String::from;
    let impls = [
      crate::key_impl::KeyImpl {
        key: s("crate::rust::dom::tags::ATag"),
        dom: s("a"),
        value: s("crate::rust::dom::svg::svga_element::SvgaElement"),
        lib: s("SVGAElement"),
        line: 5,
        gate: std::collections::BTreeSet::new(),
      },
      crate::key_impl::KeyImpl {
        key: s("crate::rust::dom::tags::CircleTag"),
        dom: s("circle"),
        value: s("crate::rust::dom::svg::svg_circle_element::SvgCircleElement"),
        lib: s("SVGCircleElement"),
        line: 9,
        gate: [s("svg")].into_iter().collect(),
      },
    ];
    let first = [s("circle")].into_iter().collect();
    std::assert_eq!(
      super::render_tag_map(
        "SVGElementTagNameMap",
        "SvgElementTagNameMap",
        &impls,
        &first
      ),
      "/// The DOM's `SVGElementTagNameMap`: the element each tag name makes.\n#[derive(Debug)]\npub enum SvgElementTagNameMap {}\n\nimpl crate::rust::key_seal::KeySeal for SvgElementTagNameMap {}\n\nimpl crate::rust::tag_map::TagMap for SvgElementTagNameMap {}\n\n/// `\"a\"` makes `SVGAElement` (lib.dom.d.ts line 5).\nimpl crate::rust::tag_in::TagIn<SvgElementTagNameMap> for crate::rust::dom::tags::ATag {\n  type Element = crate::rust::dom::svg::svga_element::SvgaElement;\n}\n\n/// `\"circle\"` makes `SVGCircleElement` (lib.dom.d.ts line 9).\n#[cfg(feature = \"dom-svg\")]\nimpl crate::rust::tag_in::TagIn<SvgElementTagNameMap> for crate::rust::dom::tags::CircleTag {\n  type Element = crate::rust::dom::svg::svg_circle_element::SvgCircleElement;\n}\n\n/// A lookup keyed by `\"circle\"` finds `SVGCircleElement`: no earlier tag map declares it.\n#[cfg(feature = \"dom-svg\")]\nimpl crate::rust::tag_key::TagKey for crate::rust::dom::tags::CircleTag {\n  type Element = crate::rust::dom::svg::svg_circle_element::SvgCircleElement;\n}\n"
    );
  }
}
