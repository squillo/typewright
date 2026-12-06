//! `refused_tag_line`: the revision line of a generated tag map that declares a refused tag.
//!
//! The HTML and SVG tag maps declare `script`, which has no key (`REFUSED_TAGS`), so their files no longer hold its
//! `TagIn` impl (nor the HTML map its `TagKey` impl) and must say so; the MathML map and the event maps declare no
//! refused tag, and their history is unchanged.
//!
//! Revision History
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-2, on the owner's ruling "One reductive landing first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The line when `tags` (`map` is a tag map of the lookup) and the map `map` of `dom` declares or inherits a refused
/// tag, and nothing otherwise.
pub fn refused_tag_line(
  dom: &crate::declarations::Declarations,
  map: &str,
  tags: bool,
) -> &'static str {
  if tags
    && crate::map_entries::map_entries(dom, map)
      .keys()
      .any(|tag| crate::refused_tags::REFUSED_TAGS.contains(&tag.as_str()))
  {
    "//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-2, on the owner's ruling \"One reductive landing first\"): `script`, which it declares, has no key and so no impl here, so no typed member makes or finds a script element, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_tag_map_that_declares_a_refused_tag_gets_the_line_and_no_other_map_does() {
    // Test: `ATagNameMap`, which declares `script`, gets the line; `BTagNameMap`, which does not, and `AEventMap`,
    // which has a `"script"` key but is no tag map, get nothing.
    // Justification: a file's history must say when it changed and why, and only the files that changed: refusing
    // `script` took impls out of the HTML and SVG maps' files and out of no other.
    let source = "interface ATagNameMap { \"a\": A; \"script\": A; }\ninterface BTagNameMap { \"a\": A; }\ninterface AEventMap { \"script\": E; }\ninterface A {}\ninterface E {}\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert!(
      super::refused_tag_line(&dom, "ATagNameMap", true).ends_with(
        "has no key and so no impl here, so no typed member makes or finds a script element, generated.\n"
      )
    );
    std::assert_eq!(super::refused_tag_line(&dom, "BTagNameMap", true), "");
    std::assert_eq!(super::refused_tag_line(&dom, "AEventMap", false), "");
  }
}
