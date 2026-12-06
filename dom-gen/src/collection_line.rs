//! The history line for a member that first mapped through a collection.
//!
//! Revision History
//! - 2026-11-29T19:22:28Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The generated history line when an exact collection path occurs, or when the module declares one.
pub fn collection_line(text: &str, declares: bool) -> &'static str {
  if declares
    || text.contains("crate::rust::dom::core::node_list_of::NodeListOf<")
    || text.contains("crate::rust::dom::core::html_collection_of::HtmlCollectionOf<")
  {
    "//! - 2026-11-29T19:22:28Z @AI(typewright-v1 TW-7 collections, on the owner's ruling \"One tree, checked\"): its generic DOM collections, generated.\n"
  } else {
    ""
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_exact_paths_or_a_declaration_earn_collection_history() {
    // Test: both full paths trigger the history, absent or similarly named paths do not.
    // Justification: revision lines for older APIs must retain their original meaning.
    for text in [
      "crate::rust::dom::core::node_list_of::NodeListOf<T>",
      "crate::rust::dom::core::html_collection_of::HtmlCollectionOf<T>",
    ] {
      assert!(super::collection_line(text, false).contains("TW-7 collections"));
    }
    for text in [
      "",
      "other::NodeListOf<T>",
      "crate::rust::dom::core::html_collection_of::HtmlCollectionOfMore<T>",
    ] {
      assert_eq!(super::collection_line(text, false), "");
    }
    assert!(super::collection_line("", true).contains("TW-7 collections"));
  }
}
