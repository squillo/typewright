//! `normalized_lib`: `lib.rs` as the instrument sees it: without its documentation and without the declarations of
//! modules that are not part of the instrument.
//!
//! Every phase edits `lib.rs`: its `//!` documentation and Revision History, and one `pub mod` line per new
//! module. None of that changes a verdict. Left in, it would discard every cached kill each time a module was
//! added. Everything else in the file (an attribute, a `cfg`, a re-export, a declaration of an included module) is
//! kept exactly, so a change that can matter still changes the identity.
//!
//! Revision History
//! - 2026-10-27T23:55:00Z @AI(typewright-v1 P14 phase 3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `text` without its `//!` lines and without `pub mod NAME;` for each NAME in `excluded`.
pub fn normalized_lib(text: &str, excluded: &[&str]) -> std::string::String {
  text
    .lines()
    .filter(|line| !line.trim_start().starts_with("//!"))
    .filter(|line| {
      !excluded
        .iter()
        .any(|name| line.trim() == std::format!("pub mod {name};"))
    })
    .collect::<std::vec::Vec<&str>>()
    .join("\n")
}

#[cfg(test)]
mod tests {
  #[test]
  fn documentation_lines_and_excluded_module_declarations_go_and_everything_else_stays() {
    // Test: `//!` lines (indented or not), and `pub mod hit_rate;` (named in the excluded list) are removed; a
    // `pub mod key;` line, an attribute, a `///` comment and code are kept, in order.
    // Justification: only lines that cannot change a verdict may drop out of the identity.
    let text = "//! docs\n//! - revision\n#![forbid(unsafe_code)]\npub mod key;\n  pub mod hit_rate;\n  //! indented docs\n/// item docs\npub mod tree_hash;\n";
    std::assert_eq!(
      super::normalized_lib(text, &["hit_rate"]),
      "#![forbid(unsafe_code)]\npub mod key;\n/// item docs\npub mod tree_hash;"
    );
  }

  #[test]
  fn a_declaration_that_only_looks_like_an_excluded_one_is_kept() {
    // Test: `pub mod hit_rate_extra;`, `pub(crate) mod hit_rate;` and `mod hit_rate;` are kept when only
    // `hit_rate` is excluded.
    // Justification: an exact match, so a neighbouring name or a different visibility is never dropped by
    // accident.
    let text =
      "pub mod hit_rate_extra;\npub(crate) mod hit_rate;\nmod hit_rate;\npub mod hit_rate;";
    std::assert_eq!(
      super::normalized_lib(text, &["hit_rate"]),
      "pub mod hit_rate_extra;\npub(crate) mod hit_rate;\nmod hit_rate;"
    );
  }
}
