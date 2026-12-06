//! `HostEffect`: something a script did that the host recorded instead of performing.
//!
//! Two kinds: an HTML sink write, kept verbatim and never parsed (typewright-v1 plan D9, D10), and a navigation
//! the script requested (recorded, never performed). HOST-B
//! appends what the census needs (the written element's identity, other recorded effects) as
//! LAST-POSITION fields and variants (the design book ch15 §172). Closed, no `Other`.
//!
//! Build a sink write through `html_sink_write`: the variant is `#[non_exhaustive]`, so HOST-B's
//! element-target field changes that one function, never every executor and vector that records or
//! expects a write. A match outside this crate names the fields it reads and ends its pattern with
//! `..`.
//!
//! Revision History
//! - 2026-10-15T02:30:00Z @AI(typewright-v1 W0-A): NEW. `HtmlSinkWrite`.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): `html_sink_write` and a `#[non_exhaustive]`
//!   variant, so the announced widening has one construction site.
//! - 2026-10-24T23:10:00Z @AI(typewright-v1 P1): LAST-POSITION variant `FetchRequest` (method, resolved URL, body), built through `fetch_request`: every `fetch` is recorded, answered or refused (the owner's card). The four in-crate exhaustive matches in the tests gained its arm; no expected value changed.
//! - 2026-10-24T20:45:00Z @AI(typewright-v1 P1): LAST-POSITION field `position` on `HtmlSinkWrite` (what
//!   `insertAdjacentHTML` was told), with `html_sink_write_with_position` beside the frozen constructor. The one
//!   in-crate pattern in the first test gained `..`; no expected value changed.
//! - 2026-10-24T02:30:00Z @AI(typewright-v1 P1): `Navigation` (LAST-POSITION), built through `navigation`.
//!   The existing test's exhaustive match gained the new arm (it asserts a sink write, so the arm panics);
//!   no expected value changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One recorded host effect.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HostEffect {
  /// A string handed to an HTML-parsing DOM API.
  #[non_exhaustive]
  HtmlSinkWrite {
    /// Which API received it.
    api: crate::domain::vectors::host::html_sink_api::HtmlSinkApi,
    /// The string, exactly as the script passed it.
    html: std::string::String,
    /// Where `insertAdjacentHTML` was told to insert; `None` for every other API.
    position:
      std::option::Option<crate::domain::vectors::host::adjacent_position::AdjacentPosition>,
  },
  /// A navigation the script requested: recorded, never performed, so the document stays where it is.
  #[non_exhaustive]
  Navigation {
    /// How the script asked.
    api: crate::domain::vectors::host::navigation_api::NavigationApi,
    /// The absolute URL the request resolves to against the document's location, serialized as the
    /// WHATWG URL standard does.
    url: std::string::String,
  },
  /// A `fetch` the script made: recorded for EVERY request (answered by a scripted row or refused), in order
  /// with the other effects, so a vector can assert what the script SENT and not only what it got back.
  #[non_exhaustive]
  FetchRequest {
    /// The request's method, normalized by `FetchMethod::from_request`.
    method: crate::domain::vectors::host::fetch_method::FetchMethod,
    /// The request's URL, resolved against the document's location and serialized (`FetchRow`'s URL
    /// contract), the one spelling `FetchScript::answer` compares.
    url: std::string::String,
    /// The request body when the script sent one (a string), `None` when it sent none. An empty string is a
    /// body (`Some("")`), and is not the same request as no body.
    body: std::option::Option<std::string::String>,
  },
}

impl HostEffect {
  /// A write of `html` through `api`, kept verbatim.
  pub fn html_sink_write(
    api: crate::domain::vectors::host::html_sink_api::HtmlSinkApi,
    html: &str,
  ) -> HostEffect {
    HostEffect::html_sink_write_with_position(api, std::option::Option::None, html)
  }

  /// A write of `html` through `api`, with the `position` an `insertAdjacentHTML` was given. The frozen
  /// `html_sink_write` is this with no position (ch15 §172: a shipped signature is extended beside, not
  /// grown).
  pub fn html_sink_write_with_position(
    api: crate::domain::vectors::host::html_sink_api::HtmlSinkApi,
    position: std::option::Option<
      crate::domain::vectors::host::adjacent_position::AdjacentPosition,
    >,
    html: &str,
  ) -> HostEffect {
    HostEffect::HtmlSinkWrite {
      api,
      html: std::string::String::from(html),
      position,
    }
  }

  /// A fetch of `method` and `url` (already resolved and serialized), with `body` if the script sent one.
  pub fn fetch_request(
    method: crate::domain::vectors::host::fetch_method::FetchMethod,
    url: &str,
    body: std::option::Option<&str>,
  ) -> HostEffect {
    HostEffect::FetchRequest {
      method,
      url: std::string::String::from(url),
      body: body.map(std::string::String::from),
    }
  }

  /// A navigation to `url` (already absolute and serialized) requested through `api`.
  pub fn navigation(
    api: crate::domain::vectors::host::navigation_api::NavigationApi,
    url: &str,
  ) -> HostEffect {
    HostEffect::Navigation {
      api,
      url: std::string::String::from(url),
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_sink_write_keeps_the_html_verbatim() {
    // Test: the constructor records the API and the exact string, markup and hazards included.
    // Justification: the effect log is compared byte for byte; a host must never normalize a write.
    let written = "<b>x</b><!--";
    let effect = super::HostEffect::html_sink_write(
      crate::domain::vectors::host::html_sink_api::HtmlSinkApi::InnerHtml,
      written,
    );
    match effect {
      super::HostEffect::HtmlSinkWrite { api, html, .. } => {
        std::assert_eq!(
          api,
          crate::domain::vectors::host::html_sink_api::HtmlSinkApi::InnerHtml
        );
        std::assert_eq!(html, written);
      }
      super::HostEffect::Navigation { .. } | super::HostEffect::FetchRequest { .. } => {
        std::panic!("a sink write is not another kind of effect")
      }
    }
  }

  #[test]
  fn a_navigation_keeps_its_api_and_its_url_and_is_not_a_sink_write() {
    // Test: the constructor records the API and the exact URL, and the result is not equal to a sink
    // write that carries the same text.
    // Justification: effects are compared with `==`; a navigation to `https://a.example/` and a write of
    // that string through `innerHTML` are different effects and must never compare equal.
    let url = "https://a.example/next?x=1#top";
    let effect = super::HostEffect::navigation(
      crate::domain::vectors::host::navigation_api::NavigationApi::Replace,
      url,
    );
    match &effect {
      super::HostEffect::Navigation { api, url: recorded } => {
        std::assert_eq!(
          *api,
          crate::domain::vectors::host::navigation_api::NavigationApi::Replace
        );
        std::assert_eq!(recorded, url);
      }
      super::HostEffect::HtmlSinkWrite { .. } | super::HostEffect::FetchRequest { .. } => {
        std::panic!("a navigation is not another kind of effect")
      }
    }
    std::assert_ne!(
      effect,
      super::HostEffect::html_sink_write(
        crate::domain::vectors::host::html_sink_api::HtmlSinkApi::InnerHtml,
        url
      )
    );
  }

  #[test]
  fn the_frozen_constructor_records_no_position_and_the_new_one_records_it() {
    // Test: `html_sink_write` yields `position: None`; `html_sink_write_with_position` keeps the position
    // it was given; and the same API and markup at two positions are two different effects.
    // Justification: a write at `beforebegin` and one at `afterbegin` change the page in different places,
    // so a log that compared equal would hide a wrong position. The frozen constructor must keep meaning
    // "no position" for every existing caller.
    let api = crate::domain::vectors::host::html_sink_api::HtmlSinkApi::InsertAdjacentHtml;
    let before = crate::domain::vectors::host::adjacent_position::AdjacentPosition::BeforeBegin;
    let after = crate::domain::vectors::host::adjacent_position::AdjacentPosition::AfterBegin;
    match super::HostEffect::html_sink_write(api, "x") {
      super::HostEffect::HtmlSinkWrite { position, .. } => {
        std::assert_eq!(position, std::option::Option::None)
      }
      super::HostEffect::Navigation { .. } | super::HostEffect::FetchRequest { .. } => {
        std::panic!("a sink write is not another kind of effect")
      }
    }
    let at_before =
      super::HostEffect::html_sink_write_with_position(api, std::option::Option::Some(before), "x");
    let at_after =
      super::HostEffect::html_sink_write_with_position(api, std::option::Option::Some(after), "x");
    match &at_before {
      super::HostEffect::HtmlSinkWrite { position, .. } => {
        std::assert_eq!(*position, std::option::Option::Some(before))
      }
      super::HostEffect::Navigation { .. } | super::HostEffect::FetchRequest { .. } => {
        std::panic!("a sink write is not another kind of effect")
      }
    }
    std::assert_ne!(at_before, at_after);
    std::assert_ne!(at_before, super::HostEffect::html_sink_write(api, "x"));
  }

  #[test]
  fn a_fetch_request_keeps_method_url_and_body_and_an_empty_body_is_not_no_body() {
    // Test: the constructor records the method, the exact URL and the body; `Some("")` and `None` are two
    // different requests; a different method or URL is a different request; and no fetch request equals a
    // navigation to the same URL.
    // Justification: effects are compared with `==` and a vector asserts the log; a POST with an empty body and
    // a POST with none are different requests on the wire, and a fetch of a URL is not a navigation to it.
    let method = crate::domain::vectors::host::fetch_method::FetchMethod::Post;
    let url = "https://a.example/v1/x";
    let sent =
      super::HostEffect::fetch_request(method, url, std::option::Option::Some("{\"a\":1}"));
    match &sent {
      super::HostEffect::FetchRequest {
        method: recorded_method,
        url: recorded_url,
        body,
        ..
      } => {
        std::assert_eq!(*recorded_method, method);
        std::assert_eq!(recorded_url, url);
        std::assert_eq!(body.as_deref(), std::option::Option::Some("{\"a\":1}"));
      }
      other => std::panic!("expected a fetch request, got {other:?}"),
    }
    let empty = super::HostEffect::fetch_request(method, url, std::option::Option::Some(""));
    let none = super::HostEffect::fetch_request(method, url, std::option::Option::None);
    std::assert_ne!(empty, none);
    std::assert_ne!(sent, empty);
    std::assert_ne!(
      sent,
      super::HostEffect::fetch_request(
        crate::domain::vectors::host::fetch_method::FetchMethod::Put,
        url,
        std::option::Option::Some("{\"a\":1}")
      )
    );
    std::assert_ne!(
      sent,
      super::HostEffect::fetch_request(
        method,
        "https://a.example/v1/y",
        std::option::Option::Some("{\"a\":1}")
      )
    );
    std::assert_ne!(
      none,
      super::HostEffect::navigation(
        crate::domain::vectors::host::navigation_api::NavigationApi::Assign,
        url
      )
    );
  }
}
