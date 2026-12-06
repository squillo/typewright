//! `fold_member_name`: a DOM member name in Rust's snake case (plan §3).
//!
//! Acronyms fold (`innerHTML` is `inner_html`), a digit run starts a word with its letters (`texImage2D` is
//! `tex_image_2d`), and a Rust keyword gets a trailing `_` (`type` is `type_`).
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The Rust method name for the DOM member name `name`.
pub fn fold_member_name(name: &str) -> std::string::String {
  let folded = crate::split_words::split_words(name, true)
    .iter()
    .map(|word| word.to_ascii_lowercase())
    .collect::<std::vec::Vec<_>>()
    .join("_");
  if crate::rust_keywords::RUST_KEYWORDS.contains(&folded.as_str()) {
    folded + "_"
  } else {
    folded
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn todays_members_and_the_plans_examples_fold_as_the_rule_says() {
    // Test: the hand members' DOM names fold to their Rust names, `texImage2D` to `tex_image_2d`, `innerHTML` to
    // `inner_html`, and `type` and `continue` to `type_` and `continue_`.
    // Justification: a hand method whose name is not the fold of the member it calls is refused by the check; the
    // keyword suffix is how a member named like a keyword gets a Rust name at all.
    for (dom, rust) in [
      ("getAttribute", "get_attribute"),
      ("pictureInPictureElement", "picture_in_picture_element"),
      ("currentTime", "current_time"),
      ("metaKey", "meta_key"),
      ("texImage2D", "tex_image_2d"),
      ("innerHTML", "inner_html"),
      ("type", "type_"),
      ("continue", "continue_"),
      ("play", "play"),
    ] {
      std::assert_eq!(super::fold_member_name(dom), rust, "{dom}");
    }
  }
}
