//! `HostEffect`: something a script did that the host recorded instead of performing.
//!
//! Two kinds: an HTML sink write, kept verbatim and never parsed (PRD-875 plan D9, D10), and a navigation
//! the script requested (recorded, never performed). HOST-B
//! appends what the census needs (the written element's identity, other recorded effects) as
//! LAST-POSITION fields and variants (SQUILLO_BOOK ch15 §172). Closed, no `Other`.
//!
//! Build a sink write through `html_sink_write`: the variant is `#[non_exhaustive]`, so HOST-B's
//! element-target field changes that one function, never every executor and vector that records or
//! expects a write. A match outside this crate names the fields it reads and ends its pattern with
//! `..`.
//!
//! Revision History
//! - 2026-10-15T02:30:00Z @AI(PRD-875 W0-A): NEW. `HtmlSinkWrite`.
//! - 2026-10-15T05:00:00Z @AI(PRD-875 W0-A review fix): `html_sink_write` and a `#[non_exhaustive]`
//!   variant, so the announced widening has one construction site.
//! - 2026-10-24T02:30:00Z @AI(PRD-875-EXT P1): `Navigation` (LAST-POSITION), built through `navigation`.
//!   The existing test's exhaustive match gained the new arm (it asserts a sink write, so the arm panics);
//!   no expected value changed.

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
}

impl HostEffect {
  /// A write of `html` through `api`, kept verbatim.
  pub fn html_sink_write(
    api: crate::domain::vectors::host::html_sink_api::HtmlSinkApi,
    html: &str,
  ) -> HostEffect {
    HostEffect::HtmlSinkWrite {
      api,
      html: std::string::String::from(html),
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
      super::HostEffect::HtmlSinkWrite { api, html } => {
        std::assert_eq!(
          api,
          crate::domain::vectors::host::html_sink_api::HtmlSinkApi::InnerHtml
        );
        std::assert_eq!(html, written);
      }
      super::HostEffect::Navigation { .. } => std::panic!("a sink write is not a navigation"),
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
      super::HostEffect::HtmlSinkWrite { .. } => std::panic!("a navigation is not a sink write"),
    }
    std::assert_ne!(
      effect,
      super::HostEffect::html_sink_write(
        crate::domain::vectors::host::html_sink_api::HtmlSinkApi::InnerHtml,
        url
      )
    );
  }
}
