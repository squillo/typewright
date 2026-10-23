//! `FetchMethod`: the HTTP methods a scripted fetch row can answer, and the one normalization rule.
//!
//! Closed over the seven methods a generated script sends (no `Other`; a new method is a
//! LAST-POSITION variant, SQUILLO_BOOK ch15 §172). A request whose method is outside the set is
//! refused as `Refusal::UnknownFetchMethod`, never matched loosely.
//!
//! `from_request` is the Fetch standard's method normalization (WHATWG Fetch, "normalize a
//! method"): a byte-case-insensitive match for `DELETE`, `GET`, `HEAD`, `OPTIONS`, `POST` or `PUT` is
//! uppercased; every other method is kept exactly as written, so `PATCH` matches only when the
//! script wrote it in capitals, as in a browser. Every executor normalizes through this function.
//!
//! Revision History
//! - 2026-10-15T02:30:00Z @AI(PRD-875 W0-A): NEW. Seven methods; `as_str`, `from_request`.
//! - 2026-10-15T05:00:00Z @AI(PRD-875 W0-A review fix): the any-case test now covers mixed case.

/// An HTTP method a fetch row answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FetchMethod {
  /// `GET`.
  Get,
  /// `POST`.
  Post,
  /// `PUT`.
  Put,
  /// `PATCH` (never case-normalized by the Fetch standard).
  Patch,
  /// `DELETE`.
  Delete,
  /// `HEAD`.
  Head,
  /// `OPTIONS`.
  Options,
}

impl FetchMethod {
  /// The method's canonical spelling on the wire.
  pub const fn as_str(self) -> &'static str {
    match self {
      FetchMethod::Get => "GET",
      FetchMethod::Post => "POST",
      FetchMethod::Put => "PUT",
      FetchMethod::Patch => "PATCH",
      FetchMethod::Delete => "DELETE",
      FetchMethod::Head => "HEAD",
      FetchMethod::Options => "OPTIONS",
    }
  }

  /// Every method, in declaration order.
  pub const fn all() -> [FetchMethod; 7] {
    [
      FetchMethod::Get,
      FetchMethod::Post,
      FetchMethod::Put,
      FetchMethod::Patch,
      FetchMethod::Delete,
      FetchMethod::Head,
      FetchMethod::Options,
    ]
  }

  /// The method a request written as `method` sends, after the Fetch standard's normalization, or
  /// `None` when it is outside the closed set.
  pub fn from_request(method: &str) -> std::option::Option<FetchMethod> {
    FetchMethod::all()
      .into_iter()
      .find(|candidate| FetchMethod::matches(*candidate, method))
  }

  /// Whether a request written as `method` sends `self`.
  fn matches(self, method: &str) -> bool {
    match self {
      FetchMethod::Patch => method == FetchMethod::as_str(self),
      FetchMethod::Get
      | FetchMethod::Post
      | FetchMethod::Put
      | FetchMethod::Delete
      | FetchMethod::Head
      | FetchMethod::Options => method.eq_ignore_ascii_case(FetchMethod::as_str(self)),
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_six_normalized_methods_match_in_any_ascii_case() {
    // Test: each of the six is found from lower, upper and mixed case.
    // Justification: a browser uppercases these six, so a request written with `post` sends POST.
    for method in super::FetchMethod::all() {
      if method == super::FetchMethod::Patch {
        continue;
      }
      let canonical = super::FetchMethod::as_str(method);
      std::assert_eq!(
        super::FetchMethod::from_request(canonical),
        std::option::Option::Some(method)
      );
      let lower = canonical.to_ascii_lowercase();
      std::assert_eq!(
        super::FetchMethod::from_request(&lower),
        std::option::Option::Some(method)
      );
      // Mixed case: every even-indexed letter lowered (`gEt`, `pOsT`, `oPtIoNs`).
      let mixed: std::string::String = canonical
        .chars()
        .enumerate()
        .map(|(index, ch)| {
          if index % 2 == 0 {
            ch.to_ascii_lowercase()
          } else {
            ch
          }
        })
        .collect();
      std::assert_ne!(mixed, canonical);
      std::assert_ne!(mixed, lower);
      std::assert_eq!(
        super::FetchMethod::from_request(&mixed),
        std::option::Option::Some(method)
      );
    }
    std::assert_eq!(
      super::FetchMethod::from_request("pOsT"),
      std::option::Option::Some(super::FetchMethod::Post)
    );
  }

  #[test]
  fn patch_matches_only_in_capitals_and_unknown_methods_are_none() {
    // Test: `PATCH` exact, `patch` unknown, a WebDAV method unknown, the empty method unknown.
    // Justification: the Fetch standard does not normalize PATCH; a loose match would accept a
    // request a browser sends differently.
    std::assert_eq!(
      super::FetchMethod::from_request("PATCH"),
      std::option::Option::Some(super::FetchMethod::Patch)
    );
    std::assert_eq!(
      super::FetchMethod::from_request("patch"),
      std::option::Option::None
    );
    std::assert_eq!(
      super::FetchMethod::from_request("PROPFIND"),
      std::option::Option::None
    );
    std::assert_eq!(
      super::FetchMethod::from_request(""),
      std::option::Option::None
    );
  }
}
