//! `fetch_response`: what a `fetch(input, init)` answers with, or why it fails.
//!
//! In order: the argument must be present; its URL is resolved against the document (`resolve_fetch_url`); the
//! method is normalized (`FetchMethod::from_request`): one outside the closed set is a REFUSAL
//! (`UnknownFetchMethod`) and the fetch fails, with no request recorded since the log's method is a closed set;
//! the body must be a string (any other value is a refusal, `UnimplementedHostApi`, and the fetch fails); a `GET`
//! or `HEAD` with a body is a `TypeError` as in a browser (no request is made). Then the request is RECORDED
//! (`record_fetch_request`), and matched by the core's rule (`fetch_answer`): no row is a refusal
//! (`UnscriptedFetch`) and the fetch fails; a row becomes a `Response`.
//!
//! A failed fetch is a `TypeError` with the message `Failed to fetch`, what a browser reports for a network error,
//! so a seam's own `.catch` runs. The caller turns this function's result into a promise.
//!
//! The request (its recorded URL, and the row it matches) keeps the URL's fragment; the RESPONSE's `url` does
//! not, as the Fetch standard serializes it with the fragment excluded.
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): `Response.url` drops the fragment.
//! - 2026-11-15T15:20:00Z @AI(typewright-v1 D3): the response is built from the matched row, headers included.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The response for a `fetch` called with `arguments`, or the failure to reject with.
pub fn fetch_response(
  arguments: &[boa_engine::JsValue],
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<boa_engine::JsObject> {
  let failed = || crate::host::type_error::type_error("Failed to fetch");
  let input = arguments.first().ok_or_else(|| {
    crate::host::type_error::type_error(
      "Failed to execute 'fetch' on 'Window': 1 argument required, but only 0 present.",
    )
  })?;
  let resolved = crate::host::resolve_fetch_url::resolve_fetch_url(input, context)?;
  let url = std::string::String::from(resolved.as_str());
  let mut shown = resolved;
  shown.set_fragment(std::option::Option::None);
  let (method_text, body_value) =
    crate::host::read_fetch_init::read_fetch_init(arguments, context)?;
  let method_text = method_text.unwrap_or_else(|| std::string::String::from("GET"));
  let method = match typewright::domain::vectors::host::fetch_method::FetchMethod::from_request(
    &method_text,
  ) {
    std::option::Option::Some(method) => method,
    std::option::Option::None => {
      crate::host::record_refusal::record_refusal(
        &["unknown_fetch_method", &method_text, &url],
        context,
      )?;
      return std::result::Result::Err(failed());
    }
  };
  let body = match body_value {
    std::option::Option::None => std::option::Option::None,
    std::option::Option::Some(value) => match value.as_string() {
      std::option::Option::Some(text) => std::option::Option::Some(text.to_std_string_escaped()),
      std::option::Option::None => {
        crate::host::record_refusal::record_refusal(
          &[
            "unimplemented_host_api",
            "fetch with a body that is not a string",
          ],
          context,
        )?;
        return std::result::Result::Err(failed());
      }
    },
  };
  if body.is_some()
    && std::matches!(
      method,
      typewright::domain::vectors::host::fetch_method::FetchMethod::Get
        | typewright::domain::vectors::host::fetch_method::FetchMethod::Head
    )
  {
    return std::result::Result::Err(crate::host::type_error::type_error(
      "Failed to execute 'fetch' on 'Window': Request with GET/HEAD method cannot have body.",
    ));
  }
  crate::host::record_fetch_request::record_fetch_request(method, &url, body.as_deref(), context)?;
  match crate::host::fetch_answer::fetch_answer(method, &url, context)? {
    std::option::Option::Some(row) => crate::host::make_response::make_response_of(
      row.status(),
      row.body(),
      row.headers(),
      shown.as_str(),
      context,
    ),
    std::option::Option::None => {
      crate::host::record_refusal::record_refusal(
        &["unscripted_fetch", method.as_str(), &url],
        context,
      )?;
      std::result::Result::Err(failed())
    }
  }
}
