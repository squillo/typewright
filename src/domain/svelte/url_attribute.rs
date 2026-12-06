//! `UrlAttribute`: the closed set of attributes that carry a single URL.
//!
//! Each holds one URL, so its value is a checked `UrlValue`, and `AttributeName` refuses each name, so none can be
//! written as a plain text or computed attribute instead. The first four are the floor's set; the other seven
//! joined on the owner's ruling "Type single, refuse lists" (2026-11-18). An attribute whose value is a LIST of URLs
//! (`ping`, `srcset`, `archive`) is not here: no URL-list type exists yet, so `AttributeName` refuses those names
//! outright.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-11 L12): NEW.
//! - 2026-11-18T16:46:00Z @AI(typewright-v1 TW-11, Svelte URL attributes, on the owner's ruling "Type single, refuse
//!   lists"): `Data`, `Poster`, `Cite`, `Background`, `Longdesc`, `Manifest` and `Codebase` appended, last; `all`
//!   holds eleven; the unit test pins the eleven names, on the owner's word "Yes, pin the 11".
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A URL-bearing attribute. Its value is always a checked `UrlValue`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UrlAttribute {
  /// `href`.
  Href,
  /// `src`.
  Src,
  /// `action`.
  Action,
  /// `formaction`.
  Formaction,
  /// `data` (the resource an `object` embeds).
  Data,
  /// `poster` (a `video`'s placeholder image).
  Poster,
  /// `cite` (the source a quotation, `ins` or `del` names).
  Cite,
  /// `background` (an obsolete body or table image).
  Background,
  /// `longdesc` (an obsolete link to an image's long description).
  Longdesc,
  /// `manifest` (an obsolete application cache manifest).
  Manifest,
  /// `codebase` (an obsolete base URL for an `object` or `applet`).
  Codebase,
}

impl UrlAttribute {
  /// The attribute's name.
  pub const fn as_str(self) -> &'static str {
    match self {
      UrlAttribute::Href => "href",
      UrlAttribute::Src => "src",
      UrlAttribute::Action => "action",
      UrlAttribute::Formaction => "formaction",
      UrlAttribute::Data => "data",
      UrlAttribute::Poster => "poster",
      UrlAttribute::Cite => "cite",
      UrlAttribute::Background => "background",
      UrlAttribute::Longdesc => "longdesc",
      UrlAttribute::Manifest => "manifest",
      UrlAttribute::Codebase => "codebase",
    }
  }

  /// Every URL-bearing attribute, in declaration order.
  pub const fn all() -> [UrlAttribute; 11] {
    [
      UrlAttribute::Href,
      UrlAttribute::Src,
      UrlAttribute::Action,
      UrlAttribute::Formaction,
      UrlAttribute::Data,
      UrlAttribute::Poster,
      UrlAttribute::Cite,
      UrlAttribute::Background,
      UrlAttribute::Longdesc,
      UrlAttribute::Manifest,
      UrlAttribute::Codebase,
    ]
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_eleven_names_are_distinct_and_spelled_as_html_spells_them() {
    // Test: the names are href, src, action, formaction, data, poster, cite, background, longdesc, manifest and
    // codebase, in order, and no two are the same.
    // Justification: `AttributeName` reserves exactly these, so the two lists must be one; a name listed twice
    // would leave the one it displaced writable as plain text.
    let names = super::UrlAttribute::all().map(super::UrlAttribute::as_str);
    std::assert_eq!(
      names,
      [
        "href",
        "src",
        "action",
        "formaction",
        "data",
        "poster",
        "cite",
        "background",
        "longdesc",
        "manifest",
        "codebase"
      ]
    );
    let distinct: std::collections::HashSet<super::UrlAttribute> =
      super::UrlAttribute::all().into_iter().collect();
    std::assert_eq!(distinct.len(), names.len());
  }
}
