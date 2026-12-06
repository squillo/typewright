//! Why a vector's data could not be built: the vector-data area's closed refusal set.
//!
//! A vector is data every executor (Boa, Chrome over CDP, WebKit) must be able to realize the same
//! way; a value one executor could serve and another could not is refused when it is built, not
//! discovered as a disagreement later. Chartered with the scripted-fetch row's three rules
//! (`FetchRow::new`), the document location's one (`HostLocation::new`) and the cookie's one
//! (`Cookie::new`). No `Other` arm: a new refusal is a LAST-POSITION variant (the design book ch15
//! §172).
//!
//! Revision History
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): NEW. Relative fetch URL, status out of
//!   range, body on a null-body status.
//! - 2026-10-15T08:14:00Z @AI(typewright-v1 W0-A review fix, round 2): LAST-POSITION `RelativeLocation`
//!   (`HostLocation::new`: the base every fetch URL resolves against must be absolute).
//! - 2026-10-15T08:45:00Z @AI(typewright-v1 W0-A review fix, round 3): LAST-POSITION
//!   `UnreplayableCookie` (`Cookie::new`: a cookie a `document.cookie` assignment would split, trim
//!   or drop).
//! - 2026-11-15T14:50:00Z @AI(typewright-v1 D3): `InvalidHeaderName`, `InvalidHeaderValue`, `ForbiddenResponseHeader` and `DuplicateResponseHeader`, appended last, all construction refusals of `HeaderName` and `ResponseHeaders`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Why a vector value was refused.
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
pub enum VectorError {
  /// A fetch row's URL has no scheme. A request URL is matched after the executor resolves it
  /// against the document (`HostLocation::href`), so a relative row could never match.
  #[error(
    "fetch row URL {url:?} is relative: write the absolute URL the request resolves to, as \
     `new Request(url).url` spells it"
  )]
  RelativeFetchUrl {
    /// The URL as given.
    url: std::string::String,
  },
  /// A fetch row's status is outside 200..=599, the range a `Response` can be constructed with.
  #[error("fetch row status {status} is outside 200..=599, which no fetch response can carry")]
  FetchStatusOutOfRange {
    /// The status as given.
    status: u16,
  },
  /// A fetch row with a null-body status (204, 205, 304) carried a body.
  #[error("fetch row status {status} is a null-body status: its body must be empty")]
  BodyOnNullBodyStatus {
    /// The status as given.
    status: u16,
  },
  /// A document location has no scheme. It is the base every fetch resolves against, so a
  /// relative one would leave each executor to choose its own base.
  #[error("document location {href:?} is relative: write the absolute URL the document has")]
  RelativeLocation {
    /// The location as given.
    href: std::string::String,
  },
  /// A cookie an attribute-less `document.cookie` assignment would split, trim or drop
  /// (`Cookie::new` lists the rules), so a browser replaying the seed and the Boa host answering
  /// from it would hold different jars.
  #[error(
    "cookie {name:?} cannot be seeded through `document.cookie` unchanged: the name must be \
     non-empty with no `=` or `;`, the value must have no `;`, neither may hold a control \
     character or start or end with a space, both together fit in 4096 bytes, and the name may \
     not start with `__Secure-` or `__Host-`"
  )]
  UnreplayableCookie {
    /// The cookie's name as given.
    name: std::string::String,
  },
  /// A response header name is not an HTTP token (RFC 9110 field-name): it is empty or holds a character
  /// outside the token set. Returned by `HeaderName::new`. Appended last (D3), as the three below.
  #[error(
    "header name {name:?} is not an HTTP token: a name is one or more of letters, digits and !#$%&'*+-.^_`|~"
  )]
  InvalidHeaderName {
    /// The name as given.
    name: std::string::String,
  },
  /// A response header value holds a NUL, a line feed or a carriage return after its ends were trimmed.
  #[error(
    "the value of header {name:?} holds a NUL or a line break, which no header value can carry"
  )]
  InvalidHeaderValue {
    /// The header whose value was refused, lowercased.
    name: std::string::String,
  },
  /// A response names `Set-Cookie` or `Set-Cookie2`. A browser drops both from a response a script can read,
  /// so a row that sets one would pass here and read `null` in a browser (the owner's ruling DH-1, 2026-11-01).
  #[error(
    "header {name:?} is a forbidden response-header name: a browser hides it from scripts, so a row cannot set it"
  )]
  ForbiddenResponseHeader {
    /// The header as given, lowercased.
    name: std::string::String,
  },
  /// A response names the same header twice, compared without case (the owner's ruling DH-2, 2026-11-01): write
  /// the combined value yourself.
  #[error(
    "header {name:?} is named twice: a row names each header once; write the combined value yourself"
  )]
  DuplicateResponseHeader {
    /// The repeated header, lowercased.
    name: std::string::String,
  },
}

#[cfg(test)]
mod tests {
  #[test]
  fn every_message_names_what_was_refused() {
    // Test: each variant's Display carries the refused value.
    // Justification: a vector author must see which row to fix.
    let relative = super::VectorError::RelativeFetchUrl {
      url: std::string::String::from("/v1/x"),
    };
    std::assert!(relative.to_string().contains("\"/v1/x\""));
    let range = super::VectorError::FetchStatusOutOfRange { status: 101 };
    std::assert!(range.to_string().contains("101"));
    let null_body = super::VectorError::BodyOnNullBodyStatus { status: 204 };
    std::assert!(null_body.to_string().contains("204"));
    let location = super::VectorError::RelativeLocation {
      href: std::string::String::from("/app"),
    };
    std::assert!(location.to_string().contains("\"/app\""));
    let cookie = super::VectorError::UnreplayableCookie {
      name: std::string::String::from("a=b"),
    };
    std::assert!(cookie.to_string().contains("\"a=b\""));
  }
}
