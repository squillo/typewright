//! `HostLocation`: the document's URL, as a session seeds it and as a run leaves it.
//!
//! Only `href` is data. `pathname`, `search` and `hash` are what a WHATWG URL parse of `href`
//! returns, so they are the executor's to derive (HOST-A), never a second copy here that could
//! disagree with `href`.
//!
//! `href` is the base every scripted fetch resolves against (`FetchRow`'s URL contract), so it must
//! be ABSOLUTE: `new` refuses a URL with no scheme through `has_scheme`, the rule `FetchRow::new`
//! uses, with `VectorError::RelativeLocation`. The field is private and read through `href()`, so
//! `new` is the only way to build a location, a seed's or the one an executor reports, and nothing
//! can change it afterwards.
//!
//! `href` is spelled as the WHATWG URL serializer writes it (a lowercase host, the root path's
//! `/`), the rule `FetchRow` states for its URL, and writing it that way is the vector author's
//! job. A browser's `location.href` is always that serialization, so every executor reads and
//! reports the location as the WHATWG serialization of its own parse: the Boa host answers
//! `location.href` with, and reports, the serialized parse of the URL the run left, never the
//! seed's bytes. Otherwise a seed written `https://A.example` would be reported as
//! `https://a.example/` by Chrome and as written by Boa, one vector with two outcomes. `new` checks
//! only the scheme because serializing needs a URL implementation, which the core does not carry:
//! its dependencies are `serde_json`, `thiserror` and `hexser`, the wasm32-clean closure.
//!
//! Revision History
//! - 2026-10-15T02:30:00Z @AI(typewright-v1 W0-A): NEW. `href`.
//! - 2026-10-15T08:14:00Z @AI(typewright-v1 W0-A review fix, round 2): the validated constructor `new`
//!   (an absolute URL, `has_scheme`; `VectorError::RelativeLocation`) and the accessor `href()`; the
//!   field is private, so the base of the fetch URL contract is validated like a fetch row's URL.
//! - 2026-10-15T08:45:00Z @AI(typewright-v1 W0-A review fix, round 3): `href` is the WHATWG
//!   serialization: the vector author writes it so, and every executor reads and reports that
//!   serialization of its own parse (the Boa host too, never the seed's bytes); why `new` checks
//!   only the scheme. Docs only.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The document's URL, absolute by construction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostLocation {
  /// The full URL a script reads as `location.href`.
  href: std::string::String,
}

impl HostLocation {
  /// The location `href`, or `VectorError::RelativeLocation` when it has no scheme.
  pub fn new(
    href: &str,
  ) -> std::result::Result<HostLocation, crate::error::vector_error::VectorError> {
    if !crate::domain::vectors::host::has_scheme::has_scheme(href) {
      return std::result::Result::Err(crate::error::vector_error::VectorError::RelativeLocation {
        href: std::string::String::from(href),
      });
    }
    std::result::Result::Ok(HostLocation {
      href: std::string::String::from(href),
    })
  }

  /// The full URL a script reads as `location.href`.
  pub fn href(&self) -> &str {
    &self.href
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_absolute_location_builds_and_a_relative_one_is_refused() {
    // Test: an absolute URL builds and reads back; a path, a protocol-relative URL and the empty
    // string are refused with the href they were given.
    // Justification: every fetch resolves against this URL, so a relative base would leave each
    // executor to guess one.
    let built = super::HostLocation::new("https://a.example/app");
    std::assert!(built.is_ok_and(|location| location.href() == "https://a.example/app"));
    for relative in ["/app", "//a.example/app", ""] {
      std::assert_eq!(
        super::HostLocation::new(relative),
        std::result::Result::Err(crate::error::vector_error::VectorError::RelativeLocation {
          href: std::string::String::from(relative),
        })
      );
    }
  }
}
