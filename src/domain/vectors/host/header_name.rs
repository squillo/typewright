//! `HeaderName`: a response header's name, validated and lowercased.
//!
//! A header name is an HTTP token (RFC 9110 field-name; WHATWG Fetch "header name"): one or more of the
//! ASCII letters, the digits and ``!#$%&'*+-.^_`|~``. Names compare without case, so the value holds the
//! lowercase spelling and two names are equal exactly when a browser would treat them as one header.
//! Construction and lookup share this one rule, as `JsIdent` does for identifiers: a name that cannot be
//! built cannot be looked up either.
//!
//! Revision History
//! - 2026-11-15T14:50:00Z @AI(typewright-v1 D3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A validated header name, lowercase.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct HeaderName {
  /// The name, lowercase.
  text: std::string::String,
}

impl HeaderName {
  /// `name` as a header name, or `VectorError::InvalidHeaderName` when it is empty or not a token.
  ///
  /// ```
  /// let name = typewright::domain::vectors::host::header_name::HeaderName::new("Content-Length")?;
  /// std::assert_eq!(name.as_str(), "content-length");
  /// std::assert!(typewright::domain::vectors::host::header_name::HeaderName::new("a b").is_err());
  /// # std::result::Result::<(), typewright::error::vector_error::VectorError>::Ok(())
  /// ```
  pub fn new(
    name: &str,
  ) -> std::result::Result<HeaderName, crate::error::vector_error::VectorError> {
    match !name.is_empty() && name.chars().all(is_token_char) {
      true => std::result::Result::Ok(HeaderName {
        text: name.to_ascii_lowercase(),
      }),
      false => {
        std::result::Result::Err(crate::error::vector_error::VectorError::InvalidHeaderName {
          name: std::string::String::from(name),
        })
      }
    }
  }

  /// The name, lowercase.
  pub fn as_str(&self) -> &str {
    &self.text
  }
}

/// Whether `ch` is an HTTP token character (RFC 9110 `tchar`).
fn is_token_char(ch: char) -> bool {
  ch.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(ch)
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_token_is_lowercased_and_two_spellings_are_one_name() {
    // Test: `Content-Length`, `content-length` and `CONTENT-LENGTH` build equal names spelled lowercase; every
    // punctuation token character is accepted.
    // Justification: a browser matches header names without case, so a row and a lookup must agree whatever
    // case each used.
    let lower = super::HeaderName::new("content-length");
    std::assert_eq!(lower, super::HeaderName::new("Content-Length"));
    std::assert_eq!(lower, super::HeaderName::new("CONTENT-LENGTH"));
    std::assert_eq!(
      lower.map(|name| name.as_str().to_string()),
      std::result::Result::Ok("content-length".to_string())
    );
    std::assert!(super::HeaderName::new("!#$%&'*+-.^_`|~09aZ").is_ok());
  }

  #[test]
  fn a_name_that_is_not_a_token_is_refused_with_the_name() {
    // Test: the empty name, and a name holding a space, a colon, a slash, a line feed, a NUL or a non-ASCII
    // letter, is `InvalidHeaderName` carrying the text as given.
    // Justification: these are the characters that end a name or split a header on the wire; the refusal
    // names the candidate so the author can find the row.
    for name in [
      "",
      "a b",
      "a:b",
      "a/b",
      "a\nb",
      "a\u{0}",
      "caf\u{e9}",
      "(a)",
      "a,b",
      "a=b",
      "\"a\"",
    ] {
      std::assert_eq!(
        super::HeaderName::new(name),
        std::result::Result::Err(crate::error::vector_error::VectorError::InvalidHeaderName {
          name: std::string::String::from(name),
        }),
        "{name:?}"
      );
    }
  }
}
