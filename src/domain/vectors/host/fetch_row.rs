//! `FetchRow`: one scripted answer, a method and URL in, a status and body out.
//!
//! THE URL CONTRACT, the same in every executor: `url` is the request's URL as the Fetch standard
//! records it, the WHATWG URL parse of the script's argument against the document's base URL
//! (`HostLocation::href`), serialized, which is what `new Request(input).url` returns. Every executor
//! resolves a request's URL BEFORE it asks `FetchScript::answer` (a browser does it natively; the
//! Boa host resolves with a WHATWG URL implementation, HOST-A), so a script that writes
//! `fetch('/v1/x')` on `https://a.example/app` is answered by the row for `https://a.example/v1/x`
//! in Boa, Chrome and WebKit alike. A row therefore holds an ABSOLUTE URL spelled as the URL
//! serializer writes it (a lowercase host, the root path's `/`); `new` refuses a URL with no scheme
//! (`has_scheme`, the rule `HostLocation::new` shares), and the full serialization is the vector
//! author's to write. A URL that does not parse is the script's own TypeError, as in a browser,
//! never a row and never a refusal.
//!
//! A row matches on its normalized method and that URL compared byte for byte; there is no
//! pattern, prefix or wildcard, so a vector names every request it expects (typewright-v1 plan HOST-A:
//! "method + URL → status + body"). `status` is in 200..=599, the range a `Response` can be built
//! with, and a null-body status (204, 205, 304) carries an empty body, which every executor serves
//! as no body. The fields are PRIVATE and read through `method`, `url`, `status` and `body`, so
//! `new` is the only way to build a row and nothing can change its method, URL, status or body after `new`
//! checked them. Response headers are a field added LAST-POSITION: `new` is unchanged and builds a row with
//! none, and `with_headers` takes a `ResponseHeaders`, which is already validated, so a row stays valid by
//! construction. A later field (a request body) follows the same pattern.
//!
//! Revision History
//! - 2026-10-15T02:30:00Z @AI(typewright-v1 W0-A): NEW. `method`, `url`, `status`, `body`.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): the URL contract (resolved and serialized,
//!   every executor resolves first), the validated constructor `new` (absolute URL, 200..=599, no
//!   body on a null-body status) and `#[non_exhaustive]`.
//! - 2026-10-15T08:14:00Z @AI(typewright-v1 W0-A review fix, round 2): the fields are private, read through
//!   `method()`, `url()`, `status()` and `body()` (public fields under `#[non_exhaustive]` let any
//!   crate assign `row.status = 101` after `new`); `has_scheme` moved to its own leaf, shared with
//!   `HostLocation::new`; the tests read through the accessors.
//! - 2026-10-25T00:25:00Z @AI(typewright-v1 P1): a test that pins the null-body statuses as exactly 204, 205 and 304 and their neighbours (the mutation gate found 205 and 304 untested); no existing test changed.
//! - 2026-11-15T14:50:00Z @AI(typewright-v1 D3): a private last field `headers`, `with_headers` and `headers()`. `new` is unchanged and builds a row with no headers.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The statuses whose response has no body (WHATWG Fetch "null body status") in 200..=599.
const NULL_BODY_STATUSES: [u16; 3] = [204, 205, 304];

/// One scripted fetch answer, valid by construction.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FetchRow {
  /// The method this row answers.
  method: crate::domain::vectors::host::fetch_method::FetchMethod,
  /// The absolute, serialized URL this row answers.
  url: std::string::String,
  /// The HTTP status the response carries, in 200..=599.
  status: u16,
  /// The response body, as text; empty for a null-body status.
  body: std::string::String,
  /// The response headers; none unless `with_headers` set them. Appended last (D3).
  headers: crate::domain::vectors::host::response_headers::ResponseHeaders,
}

impl FetchRow {
  /// A row answering `method` on `url` with `status` and `body`, or the first rule it breaks.
  pub fn new(
    method: crate::domain::vectors::host::fetch_method::FetchMethod,
    url: &str,
    status: u16,
    body: &str,
  ) -> std::result::Result<FetchRow, crate::error::vector_error::VectorError> {
    if !crate::domain::vectors::host::has_scheme::has_scheme(url) {
      return std::result::Result::Err(crate::error::vector_error::VectorError::RelativeFetchUrl {
        url: std::string::String::from(url),
      });
    }
    if !(200..=599).contains(&status) {
      return std::result::Result::Err(
        crate::error::vector_error::VectorError::FetchStatusOutOfRange { status },
      );
    }
    if NULL_BODY_STATUSES.contains(&status) && !body.is_empty() {
      return std::result::Result::Err(
        crate::error::vector_error::VectorError::BodyOnNullBodyStatus { status },
      );
    }
    std::result::Result::Ok(FetchRow {
      method,
      url: std::string::String::from(url),
      status,
      body: std::string::String::from(body),
      headers: crate::domain::vectors::host::response_headers::ResponseHeaders::empty(),
    })
  }

  /// This row answering with `headers`. `new` builds a row with none, so every existing row is unchanged.
  pub fn with_headers(
    mut self,
    headers: crate::domain::vectors::host::response_headers::ResponseHeaders,
  ) -> FetchRow {
    self.headers = headers;
    self
  }

  /// The response headers this row answers with.
  pub fn headers(&self) -> &crate::domain::vectors::host::response_headers::ResponseHeaders {
    &self.headers
  }

  /// The method this row answers.
  pub fn method(&self) -> crate::domain::vectors::host::fetch_method::FetchMethod {
    self.method
  }

  /// The absolute, serialized URL this row answers.
  pub fn url(&self) -> &str {
    &self.url
  }

  /// The HTTP status the response carries, in 200..=599.
  pub fn status(&self) -> u16 {
    self.status
  }

  /// The response body, as text; empty for a null-body status.
  pub fn body(&self) -> &str {
    &self.body
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_absolute_row_builds_and_a_relative_one_is_refused() {
    // Test: an absolute URL builds and reads back through every accessor; a path, a
    // protocol-relative URL and a query are refused.
    // Justification: every executor resolves before matching, so a relative row could never answer.
    let get = crate::domain::vectors::host::fetch_method::FetchMethod::Get;
    let row = super::FetchRow::new(get, "https://a.example/v1/x", 200, "{}");
    std::assert!(row.is_ok_and(|built| {
      built.method() == get
        && built.url() == "https://a.example/v1/x"
        && built.status() == 200
        && built.body() == "{}"
    }));
    for relative in ["/v1/x", "v1/x", "//a.example/v1/x", "?q=a:b", ""] {
      std::assert_eq!(
        super::FetchRow::new(get, relative, 200, ""),
        std::result::Result::Err(crate::error::vector_error::VectorError::RelativeFetchUrl {
          url: std::string::String::from(relative),
        })
      );
    }
  }

  #[test]
  fn the_status_range_and_null_body_statuses_are_enforced() {
    // Test: 200 and 599 build; 199 and 600 are refused; 204 builds empty and is refused with a body.
    // Justification: a row one executor cannot serve would make executors disagree on one vector.
    let get = crate::domain::vectors::host::fetch_method::FetchMethod::Get;
    let url = "https://a.example/";
    std::assert!(super::FetchRow::new(get, url, 200, "a").is_ok());
    std::assert!(super::FetchRow::new(get, url, 599, "a").is_ok());
    for status in [199, 600] {
      std::assert_eq!(
        super::FetchRow::new(get, url, status, ""),
        std::result::Result::Err(
          crate::error::vector_error::VectorError::FetchStatusOutOfRange { status }
        )
      );
    }
    std::assert!(super::FetchRow::new(get, url, 204, "").is_ok());
    std::assert_eq!(
      super::FetchRow::new(get, url, 204, "x"),
      std::result::Result::Err(
        crate::error::vector_error::VectorError::BodyOnNullBodyStatus { status: 204 }
      )
    );
  }

  #[test]
  fn a_new_row_has_no_headers_and_with_headers_keeps_what_it_is_given() {
    // Test: `new` builds a row whose headers are empty; `with_headers` replaces them and changes nothing else.
    // Justification: every existing row is built with `new` and must answer exactly as before; headers are
    // opt-in, and the builder must not disturb the method, URL, status or body `new` validated.
    let get = crate::domain::vectors::host::fetch_method::FetchMethod::Get;
    let plain = super::FetchRow::new(get, "https://x.test/a", 200, "ok");
    let headers =
      crate::domain::vectors::host::response_headers::ResponseHeaders::new(&[("X-Proof", "p")]);
    match (plain, headers) {
      (std::result::Result::Ok(row), std::result::Result::Ok(headers)) => {
        std::assert_eq!(
          row.headers(),
          &crate::domain::vectors::host::response_headers::ResponseHeaders::empty()
        );
        let with = row.clone().with_headers(headers.clone());
        std::assert_eq!(with.headers(), &headers);
        std::assert_eq!(
          (with.method(), with.url(), with.status(), with.body()),
          (row.method(), row.url(), row.status(), row.body())
        );
      }
      other => std::panic!("fixture: {other:?}"),
    }
  }

  #[test]
  fn exactly_204_205_and_304_are_null_body_statuses() {
    // Test: 204, 205 and 304 each build with an empty body and are refused with one (naming that status);
    // 203, 206, 303 and 305, the statuses beside them, each accept a body.
    // Justification: the Fetch standard's null body statuses are exactly these three; the test above pins only
    // 204, so a constant that named 303 for 304, or 206 for 205, built a row every executor serves differently
    // (a mutant doing each survived). The neighbours fail the other way, a status wrongly treated as bodiless.
    let get = crate::domain::vectors::host::fetch_method::FetchMethod::Get;
    let url = "https://a.example/";
    for status in [204, 205, 304] {
      std::assert!(
        super::FetchRow::new(get, url, status, "").is_ok(),
        "{status} empty"
      );
      std::assert_eq!(
        super::FetchRow::new(get, url, status, "x"),
        std::result::Result::Err(
          crate::error::vector_error::VectorError::BodyOnNullBodyStatus { status }
        ),
        "{status} with a body"
      );
    }
    for status in [203, 206, 303, 305] {
      std::assert!(
        super::FetchRow::new(get, url, status, "x").is_ok(),
        "{status} with a body"
      );
    }
  }
}
