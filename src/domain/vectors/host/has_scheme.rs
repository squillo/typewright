//! `has_scheme`: whether a URL a vector declares is absolute, the one test for every host URL.
//!
//! Two host values must hold an ABSOLUTE URL so every executor reads them the same way: a fetch
//! row's URL (`FetchRow::new`, matched after the executor resolves the request) and the document's
//! location (`HostLocation::new`, the base every request resolves against). Both refuse a URL with no
//! scheme through this one function, so the two rules can never drift apart.
//!
//! Revision History
//! - 2026-10-15T08:14:00Z @AI(typewright-v1 W0-A review fix, round 2): NEW. Moved out of `fetch_row.rs`
//!   (where it was private) so `HostLocation::new` uses the same rule.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Whether `url` starts with a URL scheme and its colon (WHATWG URL: an ASCII letter, then ASCII
/// letters, digits, `+`, `-` or `.`), which every absolute URL does and no relative one does.
pub fn has_scheme(url: &str) -> bool {
  match url.split_once(':') {
    std::option::Option::Some((scheme, _)) => {
      let mut chars = scheme.chars();
      chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && chars.all(|ch| ch.is_ascii_alphanumeric() || ch == '+' || ch == '-' || ch == '.')
    }
    std::option::Option::None => false,
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn absolute_urls_have_a_scheme_and_relative_ones_do_not() {
    // Test: http(s), about, data and a scheme with `+`, `-`, `.` pass; a path, a relative path, a
    // protocol-relative URL, a query carrying a colon, a scheme starting with a digit and the empty
    // string fail.
    // Justification: a relative value would be resolved differently, or not at all, by different
    // executors.
    for absolute in [
      "https://a.example/",
      "http://a.example/v1/x",
      "about:blank",
      "data:text/plain,a",
      "web+app.v-2:x",
    ] {
      std::assert!(super::has_scheme(absolute), "{absolute:?} is absolute");
    }
    for relative in ["/v1/x", "v1/x", "//a.example/v1/x", "?q=a:b", "1a:b", ""] {
      std::assert!(!super::has_scheme(relative), "{relative:?} is relative");
    }
  }
}
