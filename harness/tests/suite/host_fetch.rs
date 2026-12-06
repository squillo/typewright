//! `fetch` through the Boa host: answered from the session's scripted rows, never from a network.
//!
//! The rule is the core's (`FetchScript::answer`): the FIRST row whose normalized method and RESOLVED URL both
//! equal the request's. A request no row answers is a recorded `Refusal` and the script's promise rejects with
//! `TypeError: Failed to fetch`, what a browser reports for a network error, so the seam's own `.catch` runs.
//! EVERY request with a known method is recorded in the effect log (method, resolved URL, body), answered or
//! not, so a vector can assert what the seam SENT. The shipped seams use `status`, `ok`, `json()`, `url`,
//! `headers.get` and the init keys `method`, `body`, `headers`, `credentials`, `keepalive`; those are what is
//! bound. Every script is a `TsModule` the generator printed (built from the model by the helpers in `common`);
//! nothing here is hand-written JavaScript.
//!
//! Revision History
//! - 2026-10-24T23:40:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): the fragment case (`Response.url` drops it, the request keeps it).
//! - 2026-10-25T02:40:00Z @AI(typewright-v1 P1): each method named in its own unscripted refusal (the fetch gate found `FR15` survived: every unscripted test used a GET).
//! - 2026-11-15T16:00:00Z @AI(typewright-v1 D3): `a_scripted_response_carries_its_headers_and_another_carries_its_own`, the acceptance vector.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

type Failure = crate::common::Failure;
type Expr = crate::common::Expr;
type Stmt = crate::common::Stmt;
type Method = typewright::domain::vectors::host::fetch_method::FetchMethod;
type Effect = typewright::domain::vectors::host::host_effect::HostEffect;
type Refusal = typewright::domain::vectors::refusal::Refusal;

const ORIGIN: &str = "https://example.test";

fn row(
  method: Method,
  path: &str,
  status: u16,
  body: &str,
) -> Result<typewright::domain::vectors::host::fetch_row::FetchRow, Failure> {
  Ok(typewright::domain::vectors::host::fetch_row::FetchRow::new(
    method,
    &format!("{ORIGIN}{path}"),
    status,
    body,
  )?)
}

/// `fetch(url, init)` (no init when `None`).
fn fetch_call(url: &str, init: Option<Expr>) -> Result<Expr, Failure> {
  let mut arguments = vec![crate::common::text(url)];
  arguments.extend(init);
  Ok(Expr::call(crate::common::name("fetch")?, arguments))
}

/// `{ method: <m>, body: <b> }` with whichever of the two is given.
fn init(method: Option<&str>, body: Option<Expr>) -> Result<Expr, Failure> {
  let mut entries = Vec::new();
  if let Some(method) = method {
    entries.push(("method", crate::common::text(method)));
  }
  if let Some(body) = body {
    entries.push(("body", body));
  }
  Ok(Expr::object(entries)?)
}

/// `promise.then(e => { body })`.
fn then(promise: Expr, body: Vec<Stmt>) -> Result<Expr, Failure> {
  crate::common::call(promise, "then", vec![crate::common::listener_of(body)?])
}

/// `promise.catch(e => { body })`.
fn catching(promise: Expr, body: Vec<Stmt>) -> Result<Expr, Failure> {
  crate::common::call(promise, "catch", vec![crate::common::listener_of(body)?])
}

/// `globalThis.<name> = e.<member>`.
fn keep_member(name: &str, member: &str) -> Result<Stmt, Failure> {
  crate::common::keep(name, crate::common::dot(crate::common::name("e")?, member)?)
}

/// `return e.<method>();`
fn return_call(method: &str) -> Result<Stmt, Failure> {
  Ok(Stmt::Return(Some(crate::common::call(
    crate::common::name("e")?,
    method,
    vec![],
  )?)))
}

/// Runs `statement` with `rows`, reading `reads`; the location is the origin's root.
fn run(
  statement: Vec<Stmt>,
  rows: Vec<typewright::domain::vectors::host::fetch_row::FetchRow>,
  reads: &[&str],
) -> Result<typewright::domain::vectors::session_outcome::SessionOutcome, Failure> {
  let mut session = crate::common::session(statement, vec![], reads)?;
  session.host.fetch.rows = rows;
  Ok(typewright_boa::run_session::run_session(&session)?)
}

fn json_of(
  outcome: &typewright::domain::vectors::session_outcome::SessionOutcome,
) -> Vec<serde_json::Value> {
  outcome
    .values
    .iter()
    .map(|row| match &row.value {
      typewright::domain::vectors::read_value::ReadValue::Json(value) => value.clone(),
      typewright::domain::vectors::read_value::ReadValue::Undefined => serde_json::Value::Null,
    })
    .collect()
}

#[test]
fn a_scripted_get_is_served_with_status_ok_and_the_resolved_url() -> Result<(), Failure> {
  // Test: `fetch('/v1/x')` on `https://example.test/` gets the row for `https://example.test/v1/x`: status 200,
  // `ok` true, `url` the absolute URL.
  // Justification: the shipped seams write relative URLs; the row is absolute (the core's URL contract), so a
  // host that matched the argument as written would answer none of them.
  let chain = then(
    fetch_call("/v1/x", None)?,
    vec![
      keep_member("status", "status")?,
      keep_member("ok", "ok")?,
      keep_member("url", "url")?,
    ],
  )?;
  let outcome = run(
    vec![crate::common::run(chain)],
    vec![row(Method::Get, "/v1/x", 200, "hello")?],
    &["status", "ok", "url"],
  )?;
  std::assert_eq!(
    json_of(&outcome),
    vec![
      serde_json::json!(200),
      serde_json::json!(true),
      serde_json::json!("https://example.test/v1/x")
    ]
  );
  std::assert!(outcome.refusals.is_empty());
  Ok(())
}

#[test]
fn a_relative_url_is_resolved_against_the_documents_path_not_its_origin() -> Result<(), Failure> {
  // Test: on `https://example.test/app/page`, `fetch('data')` is the request for `https://example.test/app/data`
  // and `fetch('/data')` for `https://example.test/data`; each is answered by its own row.
  // Justification: WHATWG resolution drops the last path segment for a relative reference; a host that joined
  // the argument onto the whole location would ask for `/app/page/data`.
  let first = then(fetch_call("data", None)?, vec![keep_member("a", "url")?])?;
  let second = then(fetch_call("/data", None)?, vec![keep_member("b", "url")?])?;
  let mut session = crate::common::session(
    vec![crate::common::run(first), crate::common::run(second)],
    vec![],
    &["a", "b"],
  )?;
  session.host.env.location = typewright::domain::vectors::host::host_location::HostLocation::new(
    &format!("{ORIGIN}/app/page"),
  )?;
  session.host.fetch.rows = vec![
    row(Method::Get, "/app/data", 200, "")?,
    row(Method::Get, "/data", 200, "")?,
  ];
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(
    json_of(&outcome),
    vec![
      serde_json::json!("https://example.test/app/data"),
      serde_json::json!("https://example.test/data")
    ]
  );
  Ok(())
}

#[test]
fn json_and_text_read_the_scripted_body() -> Result<(), Failure> {
  // Test: `json()` of `{"answer":42,"list":[1,2]}` gives an object with `answer` 42 and a two-element `list`;
  // `text()` of another row gives the raw string.
  // Justification: 18 `json()` calls in the shipped seams read exactly this; a body handed back as text, or a
  // parse that dropped the nested array, would break every one of them.
  let parsed = then(
    then(fetch_call("/j", None)?, vec![return_call("json")?])?,
    vec![
      crate::common::keep(
        "answer",
        crate::common::dot(crate::common::name("e")?, "answer")?,
      )?,
      crate::common::keep(
        "n",
        crate::common::dot(
          crate::common::dot(crate::common::name("e")?, "list")?,
          "length",
        )?,
      )?,
    ],
  )?;
  let raw = then(
    then(fetch_call("/t", None)?, vec![return_call("text")?])?,
    vec![crate::common::keep("raw", crate::common::name("e")?)?],
  )?;
  let outcome = run(
    vec![crate::common::run(parsed), crate::common::run(raw)],
    vec![
      row(Method::Get, "/j", 200, "{\"answer\":42,\"list\":[1,2]}")?,
      row(Method::Get, "/t", 200, "plain \"text\"")?,
    ],
    &["answer", "n", "raw"],
  )?;
  std::assert_eq!(
    json_of(&outcome),
    vec![
      serde_json::json!(42),
      serde_json::json!(2),
      serde_json::json!("plain \"text\"")
    ]
  );
  Ok(())
}

#[test]
fn a_404_is_a_response_not_a_failure_and_a_204_is_ok_with_an_empty_body() -> Result<(), Failure> {
  // Test: a 404 row gives `ok` false, `status` 404 and its body; a 204 row gives `ok` true and `text()` of `''`.
  // Justification: `fetch` rejects only for a network failure, never for an HTTP error status, and `ok` is
  // "status in 200..=299"; the shipped seams branch on `.ok` for every call.
  let missing = then(
    then(
      fetch_call("/nope", None)?,
      vec![
        keep_member("s404", "status")?,
        keep_member("ok404", "ok")?,
        return_call("text")?,
      ],
    )?,
    vec![crate::common::keep("body404", crate::common::name("e")?)?],
  )?;
  let empty = then(
    then(
      fetch_call("/none", None)?,
      vec![
        keep_member("s204", "status")?,
        keep_member("ok204", "ok")?,
        return_call("text")?,
      ],
    )?,
    vec![crate::common::keep("body204", crate::common::name("e")?)?],
  )?;
  let outcome = run(
    vec![crate::common::run(missing), crate::common::run(empty)],
    vec![
      row(Method::Get, "/nope", 404, "not here")?,
      row(Method::Get, "/none", 204, "")?,
    ],
    &["s404", "ok404", "body404", "s204", "ok204", "body204"],
  )?;
  std::assert_eq!(
    json_of(&outcome),
    vec![
      serde_json::json!(404),
      serde_json::json!(false),
      serde_json::json!("not here"),
      serde_json::json!(204),
      serde_json::json!(true),
      serde_json::json!("")
    ]
  );
  std::assert!(outcome.refusals.is_empty());
  Ok(())
}

#[test]
fn a_post_is_recorded_with_its_method_url_and_body_and_served() -> Result<(), Failure> {
  // Test: `fetch('/v1/x', { method: 'post', body: '{"a":1}' })` is answered by the POST row and records
  // exactly one `FetchRequest` of `Post`, the resolved URL and the body text.
  // Justification: this is the property the request effect exists for: the seam's lower-case `post` is
  // normalized, the URL is the resolved one, and the BODY (a token, a name, a payload) is visible to the
  // vector, which could not otherwise tell a seam that posts the wrong thing from one that posts the right one.
  let chain = then(
    fetch_call(
      "/v1/x",
      Some(init(Some("post"), Some(crate::common::text("{\"a\":1}")))?),
    )?,
    vec![keep_member("status", "status")?],
  )?;
  let outcome = run(
    vec![crate::common::run(chain)],
    vec![row(Method::Post, "/v1/x", 201, "")?],
    &["status"],
  )?;
  std::assert_eq!(json_of(&outcome), vec![serde_json::json!(201)]);
  std::assert_eq!(
    outcome.effects.effects,
    vec![Effect::fetch_request(
      Method::Post,
      "https://example.test/v1/x",
      Some("{\"a\":1}")
    )]
  );
  Ok(())
}

#[test]
fn an_empty_body_and_no_body_are_two_different_requests() -> Result<(), Failure> {
  // Test: a POST with body `''` records `Some("")`, a POST with no body records `None`.
  // Justification: they are different requests on the wire (a `Content-Length: 0` body versus none), and the
  // log must not collapse them.
  let with_empty = then(
    fetch_call(
      "/a",
      Some(init(Some("POST"), Some(crate::common::text("")))?),
    )?,
    vec![],
  )?;
  let without = then(fetch_call("/b", Some(init(Some("POST"), None)?))?, vec![])?;
  let outcome = run(
    vec![crate::common::run(with_empty), crate::common::run(without)],
    vec![
      row(Method::Post, "/a", 200, "")?,
      row(Method::Post, "/b", 200, "")?,
    ],
    &[],
  )?;
  std::assert_eq!(
    outcome.effects.effects,
    vec![
      Effect::fetch_request(Method::Post, "https://example.test/a", Some("")),
      Effect::fetch_request(Method::Post, "https://example.test/b", None),
    ]
  );
  Ok(())
}

#[test]
fn an_unscripted_request_is_recorded_refused_and_rejects_with_failed_to_fetch()
-> Result<(), Failure> {
  // Test: a GET for a URL that only has a POST row records the request, adds `UnscriptedFetch { Get, url }` to
  // the refusals, and the script's `.catch` sees `TypeError: Failed to fetch`; the run continues.
  // Justification: an unmatched request never reaches a network (core `Refusal` doc); the refusal is what a
  // vector must name, and the rejection is how the seam's own error path gets exercised.
  let chain = catching(
    fetch_call("/v1/x", None)?,
    vec![
      keep_member("name", "name")?,
      keep_member("message", "message")?,
    ],
  )?;
  let outcome = run(
    vec![crate::common::run(chain)],
    vec![row(Method::Post, "/v1/x", 200, "")?],
    &["name", "message"],
  )?;
  std::assert_eq!(
    json_of(&outcome),
    vec![
      serde_json::json!("TypeError"),
      serde_json::json!("Failed to fetch")
    ]
  );
  std::assert_eq!(
    outcome.refusals,
    vec![Refusal::UnscriptedFetch {
      method: Method::Get,
      url: "https://example.test/v1/x".to_string()
    }]
  );
  std::assert_eq!(
    outcome.effects.effects,
    vec![Effect::fetch_request(
      Method::Get,
      "https://example.test/v1/x",
      None
    )]
  );
  Ok(())
}

#[test]
fn every_method_is_named_in_its_own_unscripted_refusal() -> Result<(), Failure> {
  // Test: an unscripted POST, DELETE and (lower-case) `put` are each refused as `UnscriptedFetch` carrying THEIR
  // OWN normalized method, in the order asked, and each request is recorded with that method.
  // Justification: the refusal is what a vector asserts about a request the script was never meant to make; a
  // host that wrote the same method into every refusal (the GET the first test uses) would tell the vector the
  // wrong thing about every non-GET request, and the other test cannot see that.
  let calls = vec![
    crate::common::run(catching(
      fetch_call("/a", Some(init(Some("POST"), None)?))?,
      vec![],
    )?),
    crate::common::run(catching(
      fetch_call("/b", Some(init(Some("DELETE"), None)?))?,
      vec![],
    )?),
    crate::common::run(catching(
      fetch_call("/c", Some(init(Some("put"), None)?))?,
      vec![],
    )?),
  ];
  let outcome = run(calls, vec![], &[])?;
  std::assert_eq!(
    outcome.refusals,
    vec![
      Refusal::UnscriptedFetch {
        method: Method::Post,
        url: "https://example.test/a".to_string()
      },
      Refusal::UnscriptedFetch {
        method: Method::Delete,
        url: "https://example.test/b".to_string()
      },
      Refusal::UnscriptedFetch {
        method: Method::Put,
        url: "https://example.test/c".to_string()
      },
    ]
  );
  std::assert_eq!(
    outcome.effects.effects,
    vec![
      Effect::fetch_request(Method::Post, "https://example.test/a", None),
      Effect::fetch_request(Method::Delete, "https://example.test/b", None),
      Effect::fetch_request(Method::Put, "https://example.test/c", None),
    ]
  );
  Ok(())
}

#[test]
fn a_method_outside_the_closed_set_is_refused_and_not_recorded_as_a_request() -> Result<(), Failure>
{
  // Test: `PROPFIND` and lower-case `patch` (which the Fetch standard does NOT normalize) each add
  // `UnknownFetchMethod` with the method as written and the resolved URL, record NO request effect (the log's
  // method is a closed set), and reject; upper-case `PATCH` is accepted and answered.
  // Justification: `patch` sends the literal bytes `patch`, which no scripted `PATCH` row may answer; and a
  // method the core cannot name must be a refusal and not a guess.
  let propfind = catching(
    fetch_call("/p", Some(init(Some("PROPFIND"), None)?))?,
    vec![keep_member("a", "message")?],
  )?;
  let lower = catching(
    fetch_call("/p", Some(init(Some("patch"), None)?))?,
    vec![keep_member("b", "message")?],
  )?;
  let upper = then(
    fetch_call("/p", Some(init(Some("PATCH"), None)?))?,
    vec![keep_member("c", "status")?],
  )?;
  let outcome = run(
    vec![
      crate::common::run(propfind),
      crate::common::run(lower),
      crate::common::run(upper),
    ],
    vec![row(Method::Patch, "/p", 200, "")?],
    &["a", "b", "c"],
  )?;
  std::assert_eq!(
    json_of(&outcome),
    vec![
      serde_json::json!("Failed to fetch"),
      serde_json::json!("Failed to fetch"),
      serde_json::json!(200)
    ]
  );
  std::assert_eq!(
    outcome.refusals,
    vec![
      Refusal::UnknownFetchMethod {
        method: "PROPFIND".to_string(),
        url: "https://example.test/p".to_string()
      },
      Refusal::UnknownFetchMethod {
        method: "patch".to_string(),
        url: "https://example.test/p".to_string()
      },
    ]
  );
  std::assert_eq!(
    outcome.effects.effects,
    vec![Effect::fetch_request(
      Method::Patch,
      "https://example.test/p",
      None
    )]
  );
  Ok(())
}

#[test]
fn the_first_matching_row_wins() -> Result<(), Failure> {
  // Test: two GET rows for one URL: the script gets the FIRST one's status and body.
  // Justification: the core's rule is "the first row that matches"; a host that took the last, or merged them,
  // would answer differently from every other executor.
  let chain = then(
    then(
      fetch_call("/dup", None)?,
      vec![keep_member("status", "status")?, return_call("text")?],
    )?,
    vec![crate::common::keep("body", crate::common::name("e")?)?],
  )?;
  let outcome = run(
    vec![crate::common::run(chain)],
    vec![
      row(Method::Get, "/dup", 200, "first")?,
      row(Method::Get, "/dup", 500, "second")?,
    ],
    &["status", "body"],
  )?;
  std::assert_eq!(
    json_of(&outcome),
    vec![serde_json::json!(200), serde_json::json!("first")]
  );
  Ok(())
}

#[test]
fn a_get_or_head_with_a_body_is_a_type_error_and_makes_no_request() -> Result<(), Failure> {
  // Test: `fetch('/x', { body: 'b' })` (GET) and `{ method: 'HEAD', body: 'b' }` each reject with a `TypeError`
  // that says a GET/HEAD request cannot have a body; no request is recorded and nothing is refused.
  // Justification: a browser throws here before any request exists. Recording one would show the vector a
  // request the page can never make.
  let get = catching(
    fetch_call("/x", Some(init(None, Some(crate::common::text("b")))?))?,
    vec![keep_member("a", "message")?],
  )?;
  let head = catching(
    fetch_call(
      "/x",
      Some(init(Some("HEAD"), Some(crate::common::text("b")))?),
    )?,
    vec![keep_member("b", "name")?],
  )?;
  let outcome = run(
    vec![crate::common::run(get), crate::common::run(head)],
    vec![],
    &["a", "b"],
  )?;
  let values = json_of(&outcome);
  std::assert!(
    values[0]
      .as_str()
      .is_some_and(|m| m.contains("cannot have body")),
    "{values:?}"
  );
  std::assert_eq!(values[1], serde_json::json!("TypeError"));
  std::assert!(outcome.effects.effects.is_empty());
  std::assert!(outcome.refusals.is_empty());
  Ok(())
}

#[test]
fn a_body_that_is_not_a_string_is_refused_as_an_unimplemented_host_api() -> Result<(), Failure> {
  // Test: a POST whose body is an object rejects with `Failed to fetch`, adds
  // `UnimplementedHostApi { "fetch with a body that is not a string" }`, and records no request.
  // Justification: a browser would serialize a FormData, a Blob or a URLSearchParams body, which this host
  // does not model; guessing (`[object Object]`) would send a request no seam wrote.
  let chain = catching(
    fetch_call("/x", Some(init(Some("POST"), Some(Expr::object(vec![])?))?))?,
    vec![keep_member("message", "message")?],
  )?;
  let outcome = run(
    vec![crate::common::run(chain)],
    vec![row(Method::Post, "/x", 200, "")?],
    &["message"],
  )?;
  std::assert_eq!(
    json_of(&outcome),
    vec![serde_json::json!("Failed to fetch")]
  );
  std::assert_eq!(
    outcome.refusals,
    vec![Refusal::UnimplementedHostApi {
      api: "fetch with a body that is not a string".to_string()
    }]
  );
  std::assert!(outcome.effects.effects.is_empty());
  Ok(())
}

#[test]
fn a_body_can_be_read_once_and_body_used_says_so() -> Result<(), Failure> {
  // Test: after `text()`, `bodyUsed` is true and a second `json()` rejects with a `TypeError` whose message says
  // the body stream was already read; `bodyUsed` was false before.
  // Justification: a response body is a one-shot stream; a host that let it be read twice would pass a seam
  // that calls `json()` after `text()` and fails in every browser.
  let chain = catching(
    then(
      then(
        fetch_call("/x", None)?,
        vec![
          crate::common::keep("r", crate::common::name("e")?)?,
          crate::common::keep(
            "before",
            crate::common::dot(crate::common::name("e")?, "bodyUsed")?,
          )?,
          return_call("text")?,
        ],
      )?,
      vec![Stmt::Return(Some(crate::common::call(
        crate::common::name("r")?,
        "json",
        vec![],
      )?))],
    )?,
    vec![
      keep_member("message", "message")?,
      crate::common::keep(
        "after",
        crate::common::dot(crate::common::name("r")?, "bodyUsed")?,
      )?,
    ],
  )?;
  let outcome = run(
    vec![crate::common::run(chain)],
    vec![row(Method::Get, "/x", 200, "{}")?],
    &["before", "after", "message"],
  )?;
  let values = json_of(&outcome);
  std::assert_eq!(values[0], serde_json::json!(false));
  std::assert_eq!(values[1], serde_json::json!(true));
  std::assert!(
    values[2]
      .as_str()
      .is_some_and(|m| m.contains("already read")),
    "{values:?}"
  );
  Ok(())
}

#[test]
fn invalid_json_rejects_with_a_syntax_error() -> Result<(), Failure> {
  // Test: `json()` of the body `not json` rejects with a `SyntaxError`.
  // Justification: the shipped seams `.catch` a failed `json()` to show a retry; the error must be the engine's
  // own parse error, as in a browser, not a quiet `null`.
  let chain = catching(
    then(fetch_call("/bad", None)?, vec![return_call("json")?])?,
    vec![keep_member("name", "name")?],
  )?;
  let outcome = run(
    vec![crate::common::run(chain)],
    vec![row(Method::Get, "/bad", 200, "not json")?],
    &["name"],
  )?;
  std::assert_eq!(json_of(&outcome), vec![serde_json::json!("SyntaxError")]);
  Ok(())
}

#[test]
fn a_response_has_empty_headers_of_its_own_type_and_the_same_object_each_time()
-> Result<(), Failure> {
  // Test: `r.headers.get('content-type')` is null, `r.headers.has('x')` false, `r.headers === r.headers`, and the
  // response and headers are instances of `Response` and `Headers`; `statusText` is `''`, `redirected` false and
  // `type` `'basic'`.
  // Justification: this row is scripted with no headers, so an empty `Headers` is the TRUE answer (not a
  // lie), and the identity and `instanceof` checks are how a seam tells what it holds. (A row that carries
  // headers is built with `FetchRow::with_headers`; the test below this file's end reads them.)
  let headers = |member: &str| crate::common::dot(crate::common::name("e")?, member);
  let chain = then(
    fetch_call("/x", None)?,
    vec![
      crate::common::keep(
        "type_header",
        crate::common::same(
          crate::common::call(
            headers("headers")?,
            "get",
            vec![crate::common::text("content-type")],
          )?,
          Expr::null(),
        ),
      )?,
      crate::common::keep(
        "has",
        crate::common::call(headers("headers")?, "has", vec![crate::common::text("x")])?,
      )?,
      crate::common::keep(
        "same_headers",
        crate::common::same(headers("headers")?, headers("headers")?),
      )?,
      crate::common::keep(
        "is_response",
        crate::common::instance_of(crate::common::name("e")?, "Response")?,
      )?,
      crate::common::keep(
        "is_headers",
        crate::common::instance_of(headers("headers")?, "Headers")?,
      )?,
      keep_member("status_text", "statusText")?,
      keep_member("redirected", "redirected")?,
      keep_member("kind", "type")?,
    ],
  )?;
  let outcome = run(
    vec![crate::common::run(chain)],
    vec![row(Method::Get, "/x", 200, "")?],
    &[
      "type_header",
      "has",
      "same_headers",
      "is_response",
      "is_headers",
      "status_text",
      "redirected",
      "kind",
    ],
  )?;
  std::assert_eq!(
    json_of(&outcome),
    vec![
      serde_json::json!(true),
      serde_json::json!(false),
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!(""),
      serde_json::json!(false),
      serde_json::json!("basic")
    ]
  );
  Ok(())
}

#[test]
fn a_missing_argument_and_an_unparseable_url_reject_and_record_nothing() -> Result<(), Failure> {
  // Test: `fetch()` rejects with a `TypeError` saying one argument is required; `fetch('http://')` rejects with a
  // `TypeError` saying the URL could not be parsed; neither records a request or a refusal.
  // Justification: `fetch` never throws synchronously (a failure is a rejection), and a URL that does not parse
  // is the script's own error, not a host refusal (the core's `FetchRow` URL contract).
  let none = catching(
    Expr::call(crate::common::name("fetch")?, vec![]),
    vec![keep_member("a", "message")?],
  )?;
  let bad = catching(
    fetch_call("http://", None)?,
    vec![keep_member("b", "message")?],
  )?;
  let outcome = run(
    vec![crate::common::run(none), crate::common::run(bad)],
    vec![],
    &["a", "b"],
  )?;
  let values = json_of(&outcome);
  std::assert!(
    values[0]
      .as_str()
      .is_some_and(|m| m.contains("1 argument required")),
    "{values:?}"
  );
  std::assert!(
    values[1]
      .as_str()
      .is_some_and(|m| m.contains("Failed to parse URL")),
    "{values:?}"
  );
  std::assert!(outcome.effects.effects.is_empty() && outcome.refusals.is_empty());
  Ok(())
}

#[test]
fn requests_interleave_with_other_effects_in_the_order_they_happened() -> Result<(), Failure> {
  // Test: `fetch('/a')`, `location.assign('/next')`, `fetch('/b')` record request a, the navigation, request b.
  // Justification: the effect log is one ordered record of what the script did to the outside; a fetch log kept
  // apart would lose the order a vector may assert (for instance "saved, THEN navigated").
  let body = vec![
    crate::common::run(then(fetch_call("/a", None)?, vec![])?),
    crate::common::call_method("location", "assign", vec![crate::common::text("/next")])?,
    crate::common::run(then(fetch_call("/b", None)?, vec![])?),
  ];
  let outcome = run(
    body,
    vec![
      row(Method::Get, "/a", 200, "")?,
      row(Method::Get, "/b", 200, "")?,
    ],
    &[],
  )?;
  std::assert_eq!(
    outcome.effects.effects,
    vec![
      Effect::fetch_request(Method::Get, "https://example.test/a", None),
      Effect::navigation(
        typewright::domain::vectors::host::navigation_api::NavigationApi::Assign,
        "https://example.test/next"
      ),
      Effect::fetch_request(Method::Get, "https://example.test/b", None),
    ]
  );
  Ok(())
}

#[test]
fn an_unscripted_fetch_without_a_catch_fails_the_session_visibly() -> Result<(), Failure> {
  // Test: `fetch('/nowhere')` with no row and no `.catch` ends the session in `ScriptFailed` naming an unhandled
  // promise rejection.
  // Justification: a seam with no error path would be silently fine here and broken in a browser on a network
  // failure; the harness already fails a session that leaves a rejection unhandled, and fetch must not be the
  // exception.
  let session = crate::common::session(
    vec![crate::common::run(fetch_call("/nowhere", None)?)],
    vec![],
    &[],
  )?;
  match typewright_boa::run_session::run_session(&session) {
    Err(typewright_boa::harness_error::HarnessError::ScriptFailed { message, .. }) => {
      std::assert!(message.contains("unhandled promise rejection"), "{message}");
    }
    other => std::panic!("expected an unhandled rejection, got {other:?}"),
  }
  Ok(())
}

#[test]
fn the_request_keeps_its_fragment_and_the_response_url_does_not() -> Result<(), Failure> {
  // Test: `fetch('/x#frag')` records the request for `https://example.test/x#frag` (and is matched on it), while
  // the response's `url` is `https://example.test/x`.
  // Justification: `Request.url` keeps the fragment (the key a `FetchRow` matches on) and the Fetch standard
  // serializes `Response.url` with the fragment excluded; a host that gave both the fragment would let a seam
  // compare `response.url` against the URL it asked for and pass where a browser fails.
  let chain = then(
    fetch_call("/x#frag", None)?,
    vec![keep_member("url", "url")?],
  )?;
  let outcome = run(
    vec![crate::common::run(chain)],
    vec![row(Method::Get, "/x#frag", 200, "")?],
    &["url"],
  )?;
  std::assert_eq!(
    json_of(&outcome),
    vec![serde_json::json!("https://example.test/x")]
  );
  std::assert_eq!(
    outcome.effects.effects,
    vec![Effect::fetch_request(
      Method::Get,
      "https://example.test/x#frag",
      None
    )]
  );
  std::assert!(outcome.refusals.is_empty());
  Ok(())
}

#[test]
fn a_scripted_response_carries_its_headers_and_another_carries_its_own() -> Result<(), Failure> {
  // Test: three scripted responses. The first carries `X-Proof` and `Content-Length`: `get` finds each in
  // another case, `has` is true, and `headers` is the same object on each read. The second carries none:
  // `get` is `null` and `has` is false. The third carries a different `X-Proof`, and reads its own.
  // Justification: D3's acceptance vector. A seam reads a proof header and a length with
  // `r.headers.get(name) || ''`; that needs `null` when absent, the value when present, a match without
  // case, and no header leaking from one response into the next.
  let headers_of = |pairs: &[(&str, &str)]| {
    typewright::domain::vectors::host::response_headers::ResponseHeaders::new(pairs)
  };
  let header = |method: &str, name: &str| -> Result<Expr, Failure> {
    crate::common::call(
      crate::common::dot(crate::common::name("e")?, "headers")?,
      method,
      vec![crate::common::text(name)],
    )
  };
  let headers = || crate::common::dot(crate::common::name("e")?, "headers");
  let reading = |path: &str, tag: &str, extra: Vec<Stmt>| -> Result<Stmt, Failure> {
    let mut body = vec![
      crate::common::keep(&format!("{tag}_proof"), header("get", "x-PROOF")?)?,
      crate::common::keep(&format!("{tag}_length"), header("get", "Content-Length")?)?,
      crate::common::keep(&format!("{tag}_has"), header("has", "X-Proof")?)?,
    ];
    body.extend(extra);
    Ok(crate::common::run(then(fetch_call(path, None)?, body)?))
  };
  let same = crate::common::keep("same_object", crate::common::same(headers()?, headers()?))?;
  let outcome = run(
    vec![
      reading("/with", "with", vec![same])?,
      reading("/without", "without", vec![])?,
      reading("/other", "other", vec![])?,
    ],
    vec![
      row(Method::Get, "/with", 200, "a")?
        .with_headers(headers_of(&[("X-Proof", "abc"), ("content-length", "1")])?),
      row(Method::Get, "/without", 200, "b")?,
      row(Method::Get, "/other", 200, "c")?.with_headers(headers_of(&[("x-proof", "zzz")])?),
    ],
    &[
      "with_proof",
      "with_length",
      "with_has",
      "same_object",
      "without_proof",
      "without_length",
      "without_has",
      "other_proof",
      "other_length",
      "other_has",
    ],
  )?;
  std::assert_eq!(
    json_of(&outcome),
    vec![
      serde_json::json!("abc"),
      serde_json::json!("1"),
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::Value::Null,
      serde_json::Value::Null,
      serde_json::json!(false),
      serde_json::json!("zzz"),
      serde_json::Value::Null,
      serde_json::json!(true),
    ]
  );
  std::assert!(outcome.refusals.is_empty());
  Ok(())
}
