//! `resolve_fetch_url`: the URL a `fetch` argument names, resolved against the document's location and serialized.
//!
//! This is `FetchRow`'s URL contract: the argument is converted to a string and parsed against the document's base
//! URL with the WHATWG URL algorithm (the `url` crate), so `fetch('/v1/x')` on `https://a.example/app` is the
//! request for `https://a.example/v1/x`, and `fetch('data')` on `https://a.example/app/page` is
//! `https://a.example/app/data`. The base is the one stored at install time (a navigation is recorded, never
//! performed, so the document stays where the session started). A string that does not parse is the script's own
//! `TypeError`, as in a browser, never a refusal. The URL is returned PARSED (`url::Url`), fragment kept: the
//! request's URL keeps it (`new Request(input).url`, the key a `FetchRow` matches on) and the caller derives the
//! response's, which does not.
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T23:58:00Z @AI(typewright-v1 P1): returns the parsed `url::Url` (was its serialization) so the
//!   caller can drop the fragment for `Response.url`; unit tests.
//! - 2026-11-20T14:06:29Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): the test world is cited at its new home, `crate::test_world` (it was in `crate::dom`); no behaviour changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The resolved URL for `input`.
pub fn resolve_fetch_url(
  input: &boa_engine::JsValue,
  context: &mut boa_engine::Context,
) -> boa_engine::JsResult<url::Url> {
  let text = input.to_string(context)?.to_std_string_escaped();
  let base = crate::host::registry::object(context)?
    .get(boa_engine::JsString::from("fetch_base"), context)?
    .to_string(context)?
    .to_std_string_escaped();
  let base = url::Url::parse(&base).map_err(|error| {
    crate::host::type_error::type_error(&std::format!(
      "the document's location is not a URL: {error}"
    ))
  })?;
  base.join(&text).map_err(|_| {
    crate::host::type_error::type_error(&std::format!(
      "Failed to execute 'fetch' on 'Window': Failed to parse URL from {text}"
    ))
  })
}

#[cfg(test)]
mod tests {
  fn string(text: &str) -> boa_engine::JsValue {
    boa_engine::JsValue::from(boa_engine::JsString::from(text))
  }

  fn resolve(
    world: &mut crate::test_world::World,
    input: &boa_engine::JsValue,
  ) -> boa_engine::JsResult<std::string::String> {
    super::resolve_fetch_url(input, &mut world.context)
      .map(|resolved| std::string::String::from(resolved.as_str()))
  }

  #[test]
  fn an_argument_is_resolved_against_the_documents_url_by_the_whatwg_rules()
  -> boa_engine::JsResult<()> {
    // Test: against `https://a.example/app/page?q=1#h`: `/v1/x` is root-relative, `data` drops the last path
    // segment, `?z=2` keeps the path, `../up` climbs, `//cdn.example/x` keeps the scheme, an absolute URL is
    // kept, an upper-case host is lower-cased and an empty path becomes `/`.
    // Justification: this is the `FetchRow` URL contract (what `new Request(input).url` returns), the key the
    // core matches on; a join that treated the document as a directory would ask for `/app/page/data`.
    let mut world = crate::test_world::world_at("https://a.example/app/page?q=1#h");
    for (input, expected) in [
      ("/v1/x", "https://a.example/v1/x"),
      ("data", "https://a.example/app/data"),
      ("?z=2", "https://a.example/app/page?z=2"),
      ("../up", "https://a.example/up"),
      ("//cdn.example/x", "https://cdn.example/x"),
      ("https://other.example/p", "https://other.example/p"),
      ("https://EXAMPLE.test/A", "https://example.test/A"),
      ("https://example.test", "https://example.test/"),
    ] {
      std::assert_eq!(resolve(&mut world, &string(input))?, expected, "{input}");
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn the_fragment_is_kept_so_the_request_can_name_it() -> boa_engine::JsResult<()> {
    // Test: `/x#frag` resolves with the fragment `frag`.
    // Justification: `Request.url` keeps the fragment and the caller derives `Response.url` (which does not)
    // from this value; stripping here would make the request's recorded URL lose what the script wrote.
    let mut world = crate::test_world::world();
    let resolved = super::resolve_fetch_url(&string("/x#frag"), &mut world.context)?;
    std::assert_eq!(resolved.fragment(), std::option::Option::Some("frag"));
    std::result::Result::Ok(())
  }

  #[test]
  fn a_value_that_is_not_a_string_is_converted_to_one_first() -> boa_engine::JsResult<()> {
    // Test: the number `5` resolves as `5`, and `undefined` as `undefined`.
    // Justification: `fetch(5)` converts its argument with ToString before parsing, as the standard does; a
    // host that refused non-strings would reject a call a browser makes (to a URL that then fails to match).
    let mut world = crate::test_world::world_at("https://a.example/app/page");
    std::assert_eq!(
      resolve(&mut world, &boa_engine::JsValue::from(5))?,
      "https://a.example/app/5"
    );
    std::assert_eq!(
      resolve(&mut world, &boa_engine::JsValue::undefined())?,
      "https://a.example/app/undefined"
    );
    std::result::Result::Ok(())
  }

  #[test]
  fn a_string_that_does_not_parse_is_the_scripts_own_type_error() {
    // Test: `http://` and a host with a space each throw a `TypeError` that says the URL could not be parsed
    // and quotes the argument.
    // Justification: a URL that does not parse is the script's mistake, reported as a browser reports it,
    // never a host refusal and never a row.
    let mut world = crate::test_world::world();
    for input in ["http://", "http://exa mple.test/"] {
      let (kind, message) = crate::test_world::refusal(
        super::resolve_fetch_url(&string(input), &mut world.context)
          .map(|resolved| string(resolved.as_str())),
        &mut world.context,
      );
      std::assert_eq!(kind, "TypeError", "{input}");
      std::assert!(
        message.contains("Failed to parse URL from") && message.contains(input),
        "{input}: {message}"
      );
    }
  }

  #[test]
  fn a_document_location_that_is_not_a_url_is_a_defect_named_as_one() -> boa_engine::JsResult<()> {
    // Test: with the stored base replaced by `not a url`, resolution throws a `TypeError` that blames the
    // document's location.
    // Justification: the base comes from the session's validated `HostLocation`; if the registry ever holds
    // something else the failure must say the DOCUMENT is wrong, not that the script's URL is.
    let mut world = crate::test_world::world();
    crate::host::registry::object(&mut world.context)?.create_data_property_or_throw(
      boa_engine::JsString::from("fetch_base"),
      string("not a url"),
      &mut world.context,
    )?;
    let (kind, message) = crate::test_world::refusal(
      super::resolve_fetch_url(&string("/x"), &mut world.context)
        .map(|resolved| string(resolved.as_str())),
      &mut world.context,
    );
    std::assert_eq!(kind, "TypeError");
    std::assert!(
      message.contains("document's location is not a URL"),
      "{message}"
    );
    std::result::Result::Ok(())
  }
}
