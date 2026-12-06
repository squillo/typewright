//! `Cookie`: one name and value in the document's cookie jar, replayable by construction.
//!
//! Only the name and value: a script reading `document.cookie` sees nothing else, and the host
//! ignores attributes a script writes (`path`, `expires`, `SameSite`), except deletion
//! (`Max-Age` <= 0, a past `Expires`) and `Path` scoping, which HOST-A rules (routed),
//! round-tripping the value (typewright-v1 plan HOST-A, "cookie attributes ignored, values
//! round-tripped").
//!
//! A browser executor (Chrome, WebKit) seeds a cookie with the attribute-less assignment
//! `document.cookie = "name=value"`, while the Boa host answers from the cookie as written, so
//! `new` refuses each name and value that assignment would split, trim or drop under these rules,
//! with `VectorError::UnreplayableCookie`:
//! - an empty name: RFC 6265 §5.2 step 5 ignores the cookie, while draft-ietf-httpbis-rfc6265bis-22
//!   §5.6 step 3 keeps a nameless one, so engines disagree;
//! - a name holding `=` or `;`, or a value holding `;`: RFC 6265 §5.2 steps 1 and 3 split the
//!   string at its first `;` and its first `=` (a value MAY hold `=`: `a=b==` keeps `b==`);
//! - a control character (Unicode `Cc`: U+0000-U+001F and U+007F-U+009F) in either: draft-22
//!   §5.6 step 1 ignores a string carrying an ASCII control (%x00-08 / %x0A-1F / %x7F), so also
//!   refusing tab and the C1 range U+0080-U+009F is only stricter;
//! - a leading or trailing space in either: RFC 6265 §5.2 step 4 removes leading and trailing WSP
//!   (space and tab, and a tab is already refused);
//! - a name and value of more than 4096 bytes together: draft-22 §5.6 step 5 ignores the cookie;
//! - a name starting `__Secure-` or `__Host-` in any ASCII case: draft-22 §5.7 steps 20 and 21 keep
//!   such a cookie only when it is set `Secure`, an attribute a cookie here never carries (§5.4:
//!   the prefixes match case-insensitively).
//!
//! The fields are private, read through `name()` and `value()`, so `new` is the only way to build a
//! cookie, a seed's or one an executor reports, and nothing can change one after `new` checked it
//! (the `FetchRow` and `HostLocation` rule). A cookie a RUN leaves that `new` refuses (a nameless
//! cookie a script wrote as a bare value; a prefixed name it set with `Secure`) is never a jar
//! entry: HOST-A reports it as a typed refusal in the outcome (plan D9), never a silent drop.
//!
//! Revision History
//! - 2026-10-15T02:30:00Z @AI(typewright-v1 W0-A): NEW. `name`, `value`.
//! - 2026-10-15T08:45:00Z @AI(typewright-v1 W0-A review fix, round 3): the fields are private behind
//!   `name()` and `value()`, and the validated `new` refuses an unreplayable cookie with the
//!   LAST-POSITION `VectorError::UnreplayableCookie`, so `CookieJar`'s claim that every executor
//!   sees the same value holds by construction (the rules and their RFC 6265 and draft-22 steps
//!   are listed above).
//! - 2026-10-15T09:50:00Z @AI(typewright-v1 W0-A review fix, round 3 minor sweep): docs only. "ignores
//!   attributes" now excepts deletion (`Max-Age` <= 0, a past `Expires`) and `Path` scoping, which
//!   HOST-A rules (routed with the census's two writes: the realizer's `concierge_seed.rs:312`
//!   delete and `wizard_resume.rs:287-290` `Path=/enterprise` write). The control-character rule
//!   names the Unicode `Cc` range: draft-22 §5.6 step 1's set is ASCII, so refusing tab and the
//!   C1 range as well is only stricter. No code or test changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The most bytes a cookie's name and value may hold together: a longer cookie is ignored
/// (draft-ietf-httpbis-rfc6265bis-22 §5.6 step 5).
const MAX_NAME_AND_VALUE_BYTES: usize = 4096;

/// The name prefixes a browser keeps only on a cookie set `Secure` (draft-22 §5.7 steps 20 and
/// 21), matched in any ASCII case (§5.4).
const SECURE_ONLY_PREFIXES: [&str; 2] = ["__Secure-", "__Host-"];

/// One cookie as a script sees it, replayable through `document.cookie` by construction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cookie {
  /// The cookie's name.
  name: std::string::String,
  /// The cookie's value, exactly as written.
  value: std::string::String,
}

impl Cookie {
  /// The cookie `name=value`, or `VectorError::UnreplayableCookie` when an attribute-less
  /// `document.cookie` assignment would split, trim or drop it.
  pub fn new(
    name: &str,
    value: &str,
  ) -> std::result::Result<Cookie, crate::error::vector_error::VectorError> {
    let splits = name.is_empty() || name.contains(['=', ';']) || value.contains(';');
    let trimmed_or_ignored = [name, value].into_iter().any(|text| {
      text.chars().any(char::is_control) || text.starts_with(' ') || text.ends_with(' ')
    });
    let dropped = name.len() + value.len() > MAX_NAME_AND_VALUE_BYTES
      || SECURE_ONLY_PREFIXES.iter().any(|prefix| {
        name
          .get(..prefix.len())
          .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
      });
    if splits || trimmed_or_ignored || dropped {
      return std::result::Result::Err(
        crate::error::vector_error::VectorError::UnreplayableCookie {
          name: std::string::String::from(name),
        },
      );
    }
    std::result::Result::Ok(Cookie {
      name: std::string::String::from(name),
      value: std::string::String::from(value),
    })
  }

  /// The cookie's name.
  pub fn name(&self) -> &str {
    &self.name
  }

  /// The cookie's value, exactly as written.
  pub fn value(&self) -> &str {
    &self.value
  }
}

#[cfg(test)]
mod tests {
  /// The refusal `new` gives a cookie named `name`.
  fn refused(
    name: &str,
  ) -> std::result::Result<super::Cookie, crate::error::vector_error::VectorError> {
    std::result::Result::Err(
      crate::error::vector_error::VectorError::UnreplayableCookie {
        name: std::string::String::from(name),
      },
    )
  }

  #[test]
  fn a_replayable_cookie_builds_and_reads_back() {
    // Test: ordinary names and values build and read back unchanged, among them a value holding
    // `=`, an empty value, an inner space, a near-miss of a prefix, and exactly 4096 bytes.
    // Justification: each survives `document.cookie = "name=value"` unchanged under the rules the
    // module cites, so refusing one would refuse a valid vector.
    // A one-byte name and a 4095-byte value: 4096 bytes together, the most a cookie may hold.
    let full = "v".repeat(4095);
    for (name, value) in [
      ("a", "1"),
      ("token", "b=="),
      ("empty", ""),
      ("pair", "x y"),
      ("__Securex", "1"),
      ("n", full.as_str()),
    ] {
      let built = super::Cookie::new(name, value);
      std::assert!(
        built.is_ok_and(|cookie| cookie.name() == name && cookie.value() == value),
        "{name:?}={value:?} builds"
      );
    }
  }

  #[test]
  fn an_unreplayable_cookie_is_refused_with_its_name() {
    // Test: an empty name; `=` or `;` in a name; `;` in a value; a leading or trailing space; a
    // tab, a DEL or a line feed; one byte over 4096; a `__Secure-` or `__Host-` name in any case.
    // Justification: a browser seeding each through `document.cookie` stores another cookie or
    // none, while the Boa host would answer the seed as written.
    // A one-byte name and a 4096-byte value: one byte over the limit.
    let over = "v".repeat(4096);
    for (name, value) in [
      ("", "v"),
      ("a=b", "1"),
      ("a;b", "1"),
      ("a", "x; y"),
      ("a", " v"),
      ("a", "v "),
      (" a", "1"),
      ("a", "x\ty"),
      ("a", "x\u{7f}"),
      ("a\n", "1"),
      ("n", over.as_str()),
      ("__Secure-a", "1"),
      ("__host-a", "1"),
    ] {
      std::assert_eq!(
        super::Cookie::new(name, value),
        refused(name),
        "{name:?}={value:?} is refused"
      );
    }
  }
}
