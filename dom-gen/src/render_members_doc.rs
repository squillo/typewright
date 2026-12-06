//! `render_members_doc`: the documentation of the file holding a hand marker's generated members.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.
//! - 2026-11-22T00:32:26Z @AI(typewright-v1 TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism): it takes the `later` revision lines.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The documentation of the file of the generated members of the hand marker at `path`, for the lib name `lib`
/// declared at `line` of lib.dom.d.ts, ending with its revision history (then the `later` lines) and a blank line.
pub fn render_members_doc(lib: &str, path: &str, line: u32, later: &str) -> std::string::String {
  std::format!(
    "//! The generated members of the DOM's `{lib}` (lib.dom.d.ts line {line}), for the hand marker `{path}`.\n//!\n//! The marker and its hand members stay hand-written; this file adds the members dom-gen generates, which every\n//! subtype reaches through `Extends`. Do not edit: change dom-gen or `dom-gen/exclusions.toml`, then run\n//! `cargo run --locked` in `dom-gen/`.\n//!\n//! Revision History\n//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings \"Traits + prelude\", \"Exclude them too\" and \"Generated pub use file\"): NEW, generated.\n{later}\n"
  )
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_doc_names_the_lib_type_its_line_and_the_hand_marker() {
    // Test: the header names the lib type, its line and the hand marker's path, and ends in a blank line.
    // Justification: the file is generated beside a hand marker, so its header must say which, and where to change it.
    let doc = super::render_members_doc("Element", "crate::rust::element::Element", 13500, "");
    std::assert!(doc.starts_with("//! The generated members of the DOM's `Element` (lib.dom.d.ts line 13500), for the hand marker `crate::rust::element::Element`.\n"));
    std::assert!(doc.ends_with("NEW, generated.\n\n"));
  }
}
