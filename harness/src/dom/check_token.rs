//! `check_token`: a token a `classList` method accepts, or the error the DOM raises for it.
//!
//! The DOM refuses an empty token with a `SyntaxError` and one that holds ASCII whitespace with an
//! `InvalidCharacterError`. Boa has no `DOMException`, so the empty token is a genuine `SyntaxError` (the
//! same name) and the whitespace token is a `TypeError`; both messages name the method, and a refusal is
//! never turned into a silent accept (that would add a token `contains` could never find again).
//!
//! Revision History
//! - 2026-10-24T16:50:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `Ok` when `token` may be used by `classList.method`.
pub fn check_token(method: &str, token: &str) -> boa_engine::JsResult<()> {
  if token.is_empty() {
    return std::result::Result::Err(boa_engine::JsError::from(
      boa_engine::JsNativeError::syntax().with_message(std::format!(
        "classList.{method}: the token must not be empty"
      )),
    ));
  }
  if token
    .chars()
    .any(|character| character.is_ascii_whitespace())
  {
    return std::result::Result::Err(boa_engine::JsError::from(
      boa_engine::JsNativeError::typ().with_message(std::format!(
        "classList.{method}: the token {token:?} contains whitespace"
      )),
    ));
  }
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  #[test]
  fn accepts_a_plain_token_and_refuses_empty_and_whitespace() {
    // Test: `a` and `a\u{b}b` (vertical tab is not a separator) pass; '' and tokens holding a space, a tab,
    // a line feed, a form feed or a carriage return are refused.
    // Justification: the refusal set must equal the parser's separator set, or a token could be accepted
    // and then split into two by the next parse.
    std::assert!(super::check_token("add", "a").is_ok());
    std::assert!(super::check_token("add", "a\x0Bb").is_ok());
    for bad in ["", "a b", "a\tb", "a\nb", "a\x0Cb", "a\rb", " "] {
      std::assert!(super::check_token("add", bad).is_err(), "{bad:?}");
    }
  }
}
