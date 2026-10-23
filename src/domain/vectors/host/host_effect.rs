//! `HostEffect`: something a script did that the host recorded instead of performing.
//!
//! Today one kind: an HTML sink write, kept verbatim and never parsed (PRD-875 plan D9, D10). HOST-B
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
    }
  }
}
