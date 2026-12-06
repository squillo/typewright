//! `LocationPart`: the readable parts of `location`, and how each is spelled from a parsed URL.
//!
//! Pure: a part is a function of the URL, spelled as the WHATWG URL standard's `Location` interface spells
//! it (`protocol` keeps its colon, `search` and `hash` keep their `?` and `#` and are the empty string when
//! the query or fragment is empty, `port` is empty for a scheme's default port, `host` carries the port
//! only when it is not the default, `origin` is `null` for an opaque origin). The parsing itself is the
//! `url` crate's.
//!
//! Revision History
//! - 2026-10-24T03:30:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// One readable part of `location`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocationPart {
  Href,
  Origin,
  Protocol,
  Host,
  Hostname,
  Port,
  Pathname,
  Search,
  Hash,
}

impl LocationPart {
  /// Every part, in the order they are installed.
  pub const ALL: [LocationPart; 9] = [
    LocationPart::Href,
    LocationPart::Origin,
    LocationPart::Protocol,
    LocationPart::Host,
    LocationPart::Hostname,
    LocationPart::Port,
    LocationPart::Pathname,
    LocationPart::Search,
    LocationPart::Hash,
  ];

  /// The property's name as a script spells it.
  pub const fn name(self) -> &'static str {
    match self {
      LocationPart::Href => "href",
      LocationPart::Origin => "origin",
      LocationPart::Protocol => "protocol",
      LocationPart::Host => "host",
      LocationPart::Hostname => "hostname",
      LocationPart::Port => "port",
      LocationPart::Pathname => "pathname",
      LocationPart::Search => "search",
      LocationPart::Hash => "hash",
    }
  }

  /// This part of `url`, spelled as `location` spells it.
  pub fn value(self, url: &url::Url) -> std::string::String {
    match self {
      LocationPart::Href => std::string::String::from(url.as_str()),
      LocationPart::Origin => url.origin().ascii_serialization(),
      LocationPart::Protocol => std::format!("{}:", url.scheme()),
      LocationPart::Host => match (url.host_str(), url.port()) {
        (std::option::Option::Some(host), std::option::Option::Some(port)) => {
          std::format!("{host}:{port}")
        }
        (std::option::Option::Some(host), std::option::Option::None) => {
          std::string::String::from(host)
        }
        (std::option::Option::None, _) => std::string::String::new(),
      },
      LocationPart::Hostname => std::string::String::from(url.host_str().unwrap_or("")),
      LocationPart::Port => url.port().map(|port| port.to_string()).unwrap_or_default(),
      LocationPart::Pathname => std::string::String::from(url.path()),
      LocationPart::Search => match url.query() {
        std::option::Option::Some(query) if !query.is_empty() => std::format!("?{query}"),
        _ => std::string::String::new(),
      },
      LocationPart::Hash => match url.fragment() {
        std::option::Option::Some(fragment) if !fragment.is_empty() => std::format!("#{fragment}"),
        _ => std::string::String::new(),
      },
    }
  }
}

#[cfg(test)]
mod tests {
  /// Every part of `text`, in `ALL` order.
  fn parts(text: &str) -> std::vec::Vec<std::string::String> {
    let url = url::Url::parse(text).expect("the fixture URL parses");
    super::LocationPart::ALL
      .into_iter()
      .map(|part| part.value(&url))
      .collect()
  }

  #[test]
  fn a_full_url_is_spelled_part_by_part() {
    // Test: `https://a.example:8443/p/q?x=1#top` has the parts the Location interface gives it.
    // Justification: these are the spellings a script compares against (the census reads `pathname` 12
    // times, `origin` 4, `search` 3): the colon on `protocol`, the `?` and `#` on `search` and `hash`, the
    // port inside `host`.
    std::assert_eq!(
      parts("https://a.example:8443/p/q?x=1#top"),
      [
        "https://a.example:8443/p/q?x=1#top",
        "https://a.example:8443",
        "https:",
        "a.example:8443",
        "a.example",
        "8443",
        "/p/q",
        "?x=1",
        "#top",
      ]
    );
  }

  #[test]
  fn defaults_and_empties_are_spelled_as_the_standard_spells_them() {
    // Test: the default port is empty and absent from `host`; an empty query or fragment is the empty
    // string, not `?` or `#`; a bare origin has the path `/`.
    // Justification: a browser's `location.search` is `''` for `https://a.example/?`, and `port` is `''`
    // for `:443` on https; a host that returned `?` or `443` would fail every comparison a seam makes.
    std::assert_eq!(
      parts("https://a.example:443/?#"),
      [
        "https://a.example/?#",
        "https://a.example",
        "https:",
        "a.example",
        "a.example",
        "",
        "/",
        "",
        "",
      ]
    );
  }

  #[test]
  fn an_opaque_origin_is_null() {
    // Test: `data:text/plain,hi` has the origin `null`, an empty host and hostname, and its own pathname.
    // Justification: `origin` is `'null'` for an opaque origin; and a URL with no host has no `host` part.
    let url = url::Url::parse("data:text/plain,hi").expect("the fixture URL parses");
    std::assert_eq!(super::LocationPart::Origin.value(&url), "null");
    std::assert_eq!(super::LocationPart::Host.value(&url), "");
    std::assert_eq!(super::LocationPart::Hostname.value(&url), "");
    std::assert_eq!(super::LocationPart::Pathname.value(&url), "text/plain,hi");
  }

  #[test]
  fn the_names_are_distinct_and_cover_every_part() {
    // Test: nine parts, nine different names.
    // Justification: each is installed as a property by this name; a duplicate would shadow another part.
    let mut names: std::vec::Vec<&str> = super::LocationPart::ALL
      .into_iter()
      .map(super::LocationPart::name)
      .collect();
    names.sort_unstable();
    names.dedup();
    std::assert_eq!(names.len(), 9);
  }
}
