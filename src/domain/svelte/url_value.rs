//! `UrlValue`: a URL that a link, a source or a form may carry.
//!
//! An ALLOW-LIST, stricter than the floor asks: a URL with no scheme (relative, or starting with `/`, `#` or
//! `?`) is accepted, and so are `http`, `https`, `mailto` and `tel`. Every other scheme is refused, which
//! covers `javascript:`, `data:` and `vbscript:` without naming them. The scheme is read as a browser reads
//! it: leading spaces and controls are skipped, and tabs and line breaks are dropped anywhere, so
//! `" java\tscript:"` is still `javascript`. Any control character makes the URL refused outright.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-11 L12): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The schemes a URL may name.
const ALLOWED: [&str; 4] = ["http", "https", "mailto", "tel"];

/// A checked URL.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct UrlValue {
  /// The URL as given.
  text: std::string::String,
}

impl UrlValue {
  /// `url` as a checked URL, or why it is refused.
  ///
  /// ```
  /// std::assert!(typewright::domain::svelte::url_value::UrlValue::new("/docs#top").is_ok());
  /// std::assert!(typewright::domain::svelte::url_value::UrlValue::new("javascript:alert(1)").is_err());
  /// ```
  pub fn new(
    url: &str,
  ) -> std::result::Result<UrlValue, crate::domain::svelte::svelte_error::SvelteError> {
    if url.chars().any(char::is_control) {
      return std::result::Result::Err(
        crate::domain::svelte::svelte_error::SvelteError::ControlInUrl {
          url: std::string::String::from(url),
        },
      );
    }
    match scheme_of(url) {
      std::option::Option::Some(scheme) if !ALLOWED.contains(&scheme.as_str()) => {
        std::result::Result::Err(
          crate::domain::svelte::svelte_error::SvelteError::RefusedUrlScheme {
            url: std::string::String::from(url),
            scheme,
          },
        )
      }
      _ => std::result::Result::Ok(UrlValue {
        text: std::string::String::from(url),
      }),
    }
  }

  /// The URL.
  pub fn as_str(&self) -> &str {
    &self.text
  }
}

/// The scheme of `url`, lowercase, when it has one: the text before the first `:` that comes before any
/// `/`, `?` or `#`, after leading spaces are skipped.
fn scheme_of(url: &str) -> std::option::Option<std::string::String> {
  let trimmed = url.trim_start_matches(' ');
  let end = trimmed.find([':', '/', '?', '#'])?;
  match trimmed[end..].starts_with(':') {
    true => std::option::Option::Some(trimmed[..end].to_ascii_lowercase()),
    false => std::option::Option::None,
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn scheme_less_and_allowed_urls_are_accepted() {
    // Test: relative paths, a fragment, a query, and http, https, mailto and tel in any case are accepted
    // and kept byte for byte; a colon after a slash is not a scheme.
    // Justification: these are what a page links to; the value printed is the caller's.
    for url in [
      "",
      "/a",
      "a/b",
      "#top",
      "?q=1",
      "https://x.test/a",
      "HTTP://x.test",
      "mailto:a@x.test",
      "tel:+1",
      "/a:b",
      "a/b:c",
    ] {
      std::assert_eq!(
        super::UrlValue::new(url).map(|value| std::string::String::from(value.as_str())),
        std::result::Result::Ok(std::string::String::from(url)),
        "{url:?}"
      );
    }
  }

  #[test]
  fn script_data_and_unknown_schemes_are_refused_however_they_are_spelled() {
    // Test: javascript, data, vbscript, file and an unknown scheme are `RefusedUrlScheme` naming the
    // lowercase scheme, in any case and after leading spaces; a URL holding a tab, a line break or a NUL is
    // `ControlInUrl`.
    // Justification: security's cell: an href of `javascript:alert(1)` refuses. A browser strips tabs and
    // line breaks before reading the scheme, so a URL holding one is refused outright.
    for (url, scheme) in [
      ("javascript:alert(1)", "javascript"),
      ("JaVaScRiPt:alert(1)", "javascript"),
      ("  javascript:alert(1)", "javascript"),
      ("data:text/html,x", "data"),
      ("vbscript:x", "vbscript"),
      ("file:///etc/passwd", "file"),
      ("x-custom:1", "x-custom"),
    ] {
      std::assert_eq!(
        super::UrlValue::new(url),
        std::result::Result::Err(
          crate::domain::svelte::svelte_error::SvelteError::RefusedUrlScheme {
            url: std::string::String::from(url),
            scheme: std::string::String::from(scheme),
          }
        ),
        "{url:?}"
      );
    }
    for url in [
      "java\tscript:alert(1)",
      "java\nscript:alert(1)",
      "\u{0}javascript:x",
      "a\rb",
    ] {
      std::assert_eq!(
        super::UrlValue::new(url),
        std::result::Result::Err(
          crate::domain::svelte::svelte_error::SvelteError::ControlInUrl {
            url: std::string::String::from(url),
          }
        ),
        "{url:?}"
      );
    }
  }
}
