//! `ResponseHeaders`: the headers a scripted fetch response carries. Validated, normalised, in order.
//!
//! Each name is a `HeaderName`. Each value is normalised as WHATWG Fetch does (leading and trailing tab,
//! space, LF and CR removed) and then refused if it still holds a NUL, a LF or a CR. Two rules are stricter
//! than a browser's `Headers`, both the owner's rulings of 2026-11-01:
//!
//! - DH-1: `Set-Cookie` and `Set-Cookie2` are REFUSED. A browser hides them from a script, so a row that set
//!   one would read back here and read `null` there.
//! - DH-2: a name given twice, compared without case, is REFUSED. There is then no combining rule to keep
//!   the same across executors; a row that wants `a, b` writes it.
//!
//! `get` and `has` take a `HeaderName`, so they cannot be asked a name that is not one and cannot fail.
//!
//! NOT CHECKED: that a value's code points fit a byte (WebIDL `ByteString`). A browser's `Headers` throws
//! on a code point above U+00FF; this type accepts one. No executor that builds a real `Response` exists
//! yet; the one that does must refuse it, and this note is where that is owed.
//!
//! Revision History
//! - 2026-11-15T14:50:00Z @AI(typewright-v1 D3): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The names a browser never shows a script on a response (WHATWG Fetch "forbidden response-header name").
const FORBIDDEN: [&str; 2] = ["set-cookie", "set-cookie2"];

/// The characters WHATWG Fetch removes from the ends of a header value.
const HTTP_WHITESPACE: [char; 4] = ['\t', ' ', '\n', '\r'];

/// Validated response headers, in the order given.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ResponseHeaders {
  /// `(lowercase name, normalised value)`, in the order given.
  pairs: std::vec::Vec<(std::string::String, std::string::String)>,
}

impl ResponseHeaders {
  /// No headers.
  pub fn empty() -> ResponseHeaders {
    ResponseHeaders::default()
  }

  /// The headers `pairs` names, or the first rule one breaks.
  ///
  /// ```
  /// let headers = typewright::domain::vectors::host::response_headers::ResponseHeaders::new(&[
  ///   ("Content-Length", " 42 "),
  /// ])?;
  /// let name = typewright::domain::vectors::host::header_name::HeaderName::new("content-length")?;
  /// std::assert_eq!(headers.get(&name), std::option::Option::Some("42"));
  /// # std::result::Result::<(), typewright::error::vector_error::VectorError>::Ok(())
  /// ```
  pub fn new(
    pairs: &[(&str, &str)],
  ) -> std::result::Result<ResponseHeaders, crate::error::vector_error::VectorError> {
    pairs
      .iter()
      .try_fold(ResponseHeaders::empty(), |built, (name, value)| {
        let name = crate::domain::vectors::host::header_name::HeaderName::new(name)?;
        let given = || std::string::String::from(name.as_str());
        if FORBIDDEN.contains(&name.as_str()) {
          return std::result::Result::Err(
            crate::error::vector_error::VectorError::ForbiddenResponseHeader { name: given() },
          );
        }
        if built.has(&name) {
          return std::result::Result::Err(
            crate::error::vector_error::VectorError::DuplicateResponseHeader { name: given() },
          );
        }
        let value = value.trim_matches(HTTP_WHITESPACE);
        if value.contains(['\u{0}', '\n', '\r']) {
          return std::result::Result::Err(
            crate::error::vector_error::VectorError::InvalidHeaderValue { name: given() },
          );
        }
        let mut pairs = built.pairs;
        pairs.push((given(), std::string::String::from(value)));
        std::result::Result::Ok(ResponseHeaders { pairs })
      })
  }

  /// The value of `name`, if it is set.
  pub fn get(
    &self,
    name: &crate::domain::vectors::host::header_name::HeaderName,
  ) -> std::option::Option<&str> {
    self
      .pairs
      .iter()
      .find(|(held, _)| held == name.as_str())
      .map(|(_, value)| value.as_str())
  }

  /// Whether `name` is set.
  pub fn has(&self, name: &crate::domain::vectors::host::header_name::HeaderName) -> bool {
    self.get(name).is_some()
  }

  /// Every `(lowercase name, value)`, in the order given: the one read an executor needs to build a response.
  pub fn pairs(&self) -> &[(std::string::String, std::string::String)] {
    &self.pairs
  }
}

#[cfg(test)]
mod tests {
  fn name(text: &str) -> crate::domain::vectors::host::header_name::HeaderName {
    match crate::domain::vectors::host::header_name::HeaderName::new(text) {
      std::result::Result::Ok(name) => name,
      std::result::Result::Err(refusal) => std::panic!("fixture name {text:?}: {refusal}"),
    }
  }

  fn built(pairs: &[(&str, &str)]) -> super::ResponseHeaders {
    match super::ResponseHeaders::new(pairs) {
      std::result::Result::Ok(headers) => headers,
      std::result::Result::Err(refusal) => std::panic!("fixture headers: {refusal}"),
    }
  }

  #[test]
  fn headers_keep_their_order_lowercase_their_names_and_trim_their_values() {
    // Test: two headers come back as lowercase names with values trimmed of tab, space, LF and CR at the
    // ends only, in the order given; inner spaces stay.
    // Justification: an executor builds the response from `pairs`, so its order and bytes are the contract;
    // Fetch normalises the ends of a value and nothing inside it.
    let headers = built(&[("X-Proof", " \ta b\r\n"), ("Content-Length", "42")]);
    std::assert_eq!(
      headers.pairs(),
      [
        ("x-proof".to_string(), "a b".to_string()),
        ("content-length".to_string(), "42".to_string()),
      ]
    );
  }

  #[test]
  fn a_lookup_ignores_case_and_an_unset_or_empty_set_has_nothing() {
    // Test: `get` and `has` find a header whatever case the row or the lookup used; an unset name, and any
    // name on `empty()`, is `None` and `false`; an empty value is present.
    // Justification: the seam reads `get(name) || ''`, so absent must be `None` and never an empty string,
    // and present-but-empty must be told apart from absent by `has`.
    let headers = built(&[("X-Proof", "abc"), ("x-empty", "")]);
    std::assert_eq!(
      headers.get(&name("x-proof")),
      std::option::Option::Some("abc")
    );
    std::assert_eq!(
      headers.get(&name("X-PROOF")),
      std::option::Option::Some("abc")
    );
    std::assert!(headers.has(&name("X-Empty")));
    std::assert_eq!(headers.get(&name("x-empty")), std::option::Option::Some(""));
    std::assert_eq!(headers.get(&name("x-other")), std::option::Option::None);
    std::assert!(!headers.has(&name("x-other")));
    std::assert!(!super::ResponseHeaders::empty().has(&name("x-proof")));
    std::assert_eq!(super::ResponseHeaders::empty().pairs(), []);
  }

  #[test]
  fn the_four_refusals_each_name_their_header() {
    // Test: a non-token name, `Set-Cookie` and `Set-Cookie2` in any case, the same name twice in different
    // case, and a value holding a NUL or an inner line break are each their own refusal, naming the header.
    // Justification: DH-1 and DH-2 are stricter than a browser on purpose; each refusal must say which
    // header, lowercased, so the author can find the pair.
    type Refusal = crate::error::vector_error::VectorError;
    let refused = |pairs: &[(&str, &str)]| super::ResponseHeaders::new(pairs);
    std::assert_eq!(
      refused(&[("a b", "1")]),
      std::result::Result::Err(Refusal::InvalidHeaderName {
        name: "a b".to_string()
      })
    );
    for forbidden in ["Set-Cookie", "set-cookie2", "SET-COOKIE"] {
      std::assert_eq!(
        refused(&[(forbidden, "a=b")]),
        std::result::Result::Err(Refusal::ForbiddenResponseHeader {
          name: forbidden.to_ascii_lowercase(),
        })
      );
    }
    std::assert_eq!(
      refused(&[("X-A", "1"), ("x-b", "2"), ("x-a", "3")]),
      std::result::Result::Err(Refusal::DuplicateResponseHeader {
        name: "x-a".to_string()
      })
    );
    for value in ["a\u{0}b", "a\nb", "a\rb"] {
      std::assert_eq!(
        refused(&[("X-A", value)]),
        std::result::Result::Err(Refusal::InvalidHeaderValue {
          name: "x-a".to_string()
        }),
        "{value:?}"
      );
    }
    std::assert!(refused(&[("X-A", "\n ok \r")]).is_ok());
  }
}
