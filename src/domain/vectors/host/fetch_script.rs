//! `FetchScript`: the only answers a session's `fetch` can get, and the one rule that picks one.
//!
//! A request matching no row never reaches a network: the executor records it as
//! `Refusal::UnscriptedFetch` (or `UnknownFetchMethod`) and the vector's expected outcome must name
//! it (typewright-v1 plan HOST-A, D9). `answer` is the matching rule every executor uses: the FIRST row
//! whose method equals the request's normalized method (`FetchMethod::from_request`) and whose URL
//! equals the request's URL byte for byte. The URL `answer` is given is the RESOLVED, serialized
//! request URL (`FetchRow`'s URL contract): every executor resolves the script's argument against
//! `HostLocation::href` first, so a relative argument and its absolute row match in every executor
//! and a raw relative argument never matches anything.
//!
//! Revision History
//! - 2026-10-15T02:30:00Z @AI(typewright-v1 W0-A): NEW. `rows`, `empty`, `answer`.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): `answer` takes the resolved URL (the
//!   `FetchRow` contract); the tests build rows through `FetchRow::new` and pin the relative case.
//! - 2026-10-15T08:14:00Z @AI(typewright-v1 W0-A review fix, round 2): `answer` and the tests read a row
//!   through `FetchRow`'s accessors (its fields are private now); the rule is unchanged.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The scripted answers, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchScript {
  /// The rows, in order; the first match wins.
  pub rows: std::vec::Vec<crate::domain::vectors::host::fetch_row::FetchRow>,
}

impl FetchScript {
  /// A script with no rows: every fetch is refused.
  pub fn empty() -> FetchScript {
    FetchScript {
      rows: std::vec::Vec::new(),
    }
  }

  /// The row that answers a request for the resolved, serialized `url` with the normalized
  /// `method`, if any.
  pub fn answer(
    &self,
    method: crate::domain::vectors::host::fetch_method::FetchMethod,
    url: &str,
  ) -> std::option::Option<&crate::domain::vectors::host::fetch_row::FetchRow> {
    self
      .rows
      .iter()
      .find(|row| row.method() == method && row.url() == url)
  }
}

#[cfg(test)]
mod tests {
  fn row(
    method: crate::domain::vectors::host::fetch_method::FetchMethod,
    url: &str,
    status: u16,
  ) -> crate::domain::vectors::host::fetch_row::FetchRow {
    match crate::domain::vectors::host::fetch_row::FetchRow::new(method, url, status, "") {
      std::result::Result::Ok(built) => built,
      std::result::Result::Err(refusal) => std::panic!("test row {url:?} refused: {refusal}"),
    }
  }

  #[test]
  fn the_first_row_matching_method_and_exact_url_answers() {
    // Test: an exact match, a repeated row (the first wins), a method mismatch, a URL that differs
    // only by a trailing slash.
    // Justification: every executor answers through this rule; a looser one passes a vector that a
    // browser would send somewhere else.
    let get = crate::domain::vectors::host::fetch_method::FetchMethod::Get;
    let post = crate::domain::vectors::host::fetch_method::FetchMethod::Post;
    let script = super::FetchScript {
      rows: std::vec![
        row(post, "https://a.example/v1/x", 201),
        row(post, "https://a.example/v1/x", 500)
      ],
    };
    std::assert_eq!(
      script
        .answer(post, "https://a.example/v1/x")
        .map(|found| found.status()),
      std::option::Option::Some(201)
    );
    std::assert!(script.answer(get, "https://a.example/v1/x").is_none());
    std::assert!(script.answer(post, "https://a.example/v1/x/").is_none());
  }

  #[test]
  fn a_raw_relative_url_never_matches_its_absolute_row() {
    // Test: the row for `https://a.example/v1/x` answers that URL and does not answer `/v1/x`.
    // Justification: the contract is that executors resolve first; an executor that skipped the
    // resolution would see every relative fetch refused, a visible failure rather than a silent
    // disagreement between executors.
    let get = crate::domain::vectors::host::fetch_method::FetchMethod::Get;
    let script = super::FetchScript {
      rows: std::vec![row(get, "https://a.example/v1/x", 200)],
    };
    std::assert!(script.answer(get, "https://a.example/v1/x").is_some());
    std::assert!(script.answer(get, "/v1/x").is_none());
  }

  #[test]
  fn an_empty_script_answers_nothing() {
    // Test: `empty` answers no request.
    // Justification: a vector that declares no rows must see every fetch refused, never served.
    let get = crate::domain::vectors::host::fetch_method::FetchMethod::Get;
    std::assert!(
      super::FetchScript::empty()
        .answer(get, "https://a.example/")
        .is_none()
    );
  }
}
