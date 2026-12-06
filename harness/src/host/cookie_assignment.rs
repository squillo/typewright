//! `cookie_assignment`: what a `document.cookie = '...'` assignment asks for.
//!
//! The core's jar models a cookie's NAME and VALUE only, so that is all this reads. The text is split at
//! the first `;` into the cookie pair and its attributes; the pair is `name=value` with both trimmed. The
//! name and value are checked by the model's own `Cookie::new`, the rule for "a cookie a browser would
//! actually store": a pair it refuses (an empty name, a control character, a `__Secure-` prefix without
//! the `Secure` flag, over 4096 bytes) is IGNORED, as a browser ignores it.
//!
//! Attributes: `Max-Age` with a value of zero or less DELETES the cookie. `Expires` is REFUSED with a
//! message, because ignoring it would set a cookie that a browser would delete (the classic
//! `Expires=Thu, 01 Jan 1970` idiom): a silent divergence. Every other attribute (`Path`, `Domain`,
//! `Secure`, `HttpOnly`, `SameSite`, `Partitioned`) is accepted and has no effect, since the jar does not
//! model what they decide.
//!
//! Revision History
//! - 2026-10-24T03:15:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// What an assignment does to the jar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CookieAssignment {
  /// Store `value` under `name` (replacing a cookie of that name).
  Set(std::string::String, std::string::String),
  /// Remove the cookie called `name`.
  Delete(std::string::String),
  /// A browser would not store it: nothing happens.
  Ignore,
}

/// Reads `text`, or says why this host cannot honour it.
pub fn cookie_assignment(text: &str) -> std::result::Result<CookieAssignment, &'static str> {
  let (pair, attributes) = text.split_once(';').unwrap_or((text, ""));
  let (name, value) = match pair.split_once('=') {
    std::option::Option::Some((name, value)) => (name.trim(), value.trim()),
    std::option::Option::None => return std::result::Result::Ok(CookieAssignment::Ignore),
  };
  let mut delete = false;
  for attribute in attributes.split(';') {
    let (key, given) = match attribute.split_once('=') {
      std::option::Option::Some((key, given)) => (key.trim(), given.trim()),
      std::option::Option::None => (attribute.trim(), ""),
    };
    if key.eq_ignore_ascii_case("expires") {
      return std::result::Result::Err(
        "the cookie attribute `Expires` is not bound by this host (use `Max-Age`)",
      );
    }
    if key.eq_ignore_ascii_case("max-age") && given.parse::<i64>().is_ok_and(|seconds| seconds <= 0)
    {
      delete = true;
    }
  }
  if typewright::domain::vectors::host::cookie::Cookie::new(name, value).is_err() {
    return std::result::Result::Ok(CookieAssignment::Ignore);
  }
  std::result::Result::Ok(if delete {
    CookieAssignment::Delete(std::string::String::from(name))
  } else {
    CookieAssignment::Set(
      std::string::String::from(name),
      std::string::String::from(value),
    )
  })
}

#[cfg(test)]
mod tests {
  fn set(name: &str, value: &str) -> super::CookieAssignment {
    super::CookieAssignment::Set(
      std::string::String::from(name),
      std::string::String::from(value),
    )
  }

  #[test]
  fn a_plain_pair_is_set_with_its_whitespace_trimmed() {
    // Test: `a=1`, ` a = 1 ` and `a=1; Path=/; Secure; SameSite=Lax` all set `a` to `1`; the value keeps
    // an inner `=`.
    // Justification: only name and value are modelled, so every other attribute must leave the result
    // alone, and the pair splits at the FIRST `=` (a base64 value ends in `=`).
    for text in ["a=1", " a = 1 ", "a=1; Path=/; Secure; SameSite=Lax"] {
      std::assert_eq!(
        super::cookie_assignment(text),
        std::result::Result::Ok(set("a", "1")),
        "{text:?}"
      );
    }
    std::assert_eq!(
      super::cookie_assignment("t=YWJj=="),
      std::result::Result::Ok(set("t", "YWJj=="))
    );
  }

  #[test]
  fn max_age_of_zero_or_less_deletes_and_a_positive_one_sets() {
    // Test: `Max-Age=0` and `max-age=-5` delete; `Max-Age=60` sets; an unparsable `Max-Age` is ignored.
    // Justification: the deletion idiom must work in any case; a lifetime the jar cannot represent must not
    // delete; and an attribute that does not parse is dropped, as a browser drops it.
    std::assert_eq!(
      super::cookie_assignment("a=1; Max-Age=0"),
      std::result::Result::Ok(super::CookieAssignment::Delete(std::string::String::from(
        "a"
      )))
    );
    std::assert_eq!(
      super::cookie_assignment("a=1; max-age=-5"),
      std::result::Result::Ok(super::CookieAssignment::Delete(std::string::String::from(
        "a"
      )))
    );
    std::assert_eq!(
      super::cookie_assignment("a=1; Max-Age=60"),
      std::result::Result::Ok(set("a", "1"))
    );
    std::assert_eq!(
      super::cookie_assignment("a=1; Max-Age=soon"),
      std::result::Result::Ok(set("a", "1"))
    );
  }

  #[test]
  fn expires_is_refused_not_silently_set() {
    // Test: any `Expires` attribute, in any case, is refused with a message.
    // Justification: ignoring it would store a cookie a browser deletes (`Expires` in the past), a silent
    // divergence a vector could never see.
    for text in [
      "a=1; Expires=Thu, 01 Jan 1970 00:00:00 GMT",
      "a=1; EXPIRES=x",
    ] {
      std::assert!(super::cookie_assignment(text).is_err(), "{text:?}");
    }
  }

  #[test]
  fn a_pair_a_browser_would_not_store_is_ignored() {
    // Test: no `=`, an empty name, a `;` in the value cannot occur (it ends the pair), a control character,
    // and a `__Secure-` name each do nothing.
    // Justification: the model's `Cookie::new` is the one rule for "stored by a browser"; this host defers
    // to it instead of keeping a second, drifting copy.
    for text in ["novalue", "=x", "a=b\u{7}c", "__Secure-a=1", " =1"] {
      std::assert_eq!(
        super::cookie_assignment(text),
        std::result::Result::Ok(super::CookieAssignment::Ignore),
        "{text:?}"
      );
    }
  }
}
