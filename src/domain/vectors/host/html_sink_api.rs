//! `HtmlSinkApi`: the DOM APIs of plan D10 that parse a string as HTML, one closed set with one home.
//!
//! typewright-v1 plan D10 names four: `innerHTML`, `outerHTML`, `insertAdjacentHTML` and `document.write`. This set
//! holds the first three. `document.write` was deleted unused (the owner's ruling "One reductive landing first"): it
//! writes into the parser's input stream, so two constants that each pass `TrustedHtml::constant`, written one
//! after the other, can start a script element that neither holds alone. Its names, `write` and `writeln`, stay
//! refused by `MemberName::new`. A host RECORDS a write through any API of the set (`HostEffect::HtmlSinkWrite`)
//! and never parses it, because what the parsed HTML does is not something Boa can certify (plan §10). M1B's
//! typed sinks (`TrustedHtml`, `LegacyHtmlSink`) name this same set rather than a second one.
//! The code sinks D10 also closes (`eval`, `Function`, string timers) are not HTML sinks and are not
//! here. A new sink is a LAST-POSITION variant (the design book ch15 §172). The member names a script reaches them
//! by are in `domain::ts_module::html_sink_names::HTML_SINK_NAMES`, with those of the HTML parsers that have no
//! typed sink, and `MemberName` refuses every one.
//!
//! Revision History
//! - 2026-10-15T02:30:00Z @AI(typewright-v1 W0-A): NEW. Four sinks; `js_name`.
//! - 2026-10-24T20:50:00Z @AI(typewright-v1 P1): `from_js_name`, so a recorded effect is read back through the set.
//! - 2026-10-24T19:40:00Z @AI(typewright-v1 P1): `ALL` and `member_names` (the names a script reaches an API
//!   by, which `MemberName` refuses so the typed sink node is the only way to write one; `document.write`
//!   is `write` and `writeln`, refused for every receiver because an alias hides the receiver).
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 TW-7 security landing, on the owner's ruling "One reductive landing first"): `member_names` deleted with its doc-test and its test: the names `MemberName` refuses are one table, `html_sink_names::HTML_SINK_NAMES`, which holds these APIs' names and the other HTML parsers'.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-5, on the owner's ruling "One reductive landing first"): `DocumentWrite` deleted with its arms. It had no user (the P12 census counted 0 `document.write` seams), and two constants that each pass `TrustedHtml::constant` can start a script element across two writes. `ALL` holds three APIs; `write` and `writeln` stay refused by `MemberName::new` through `html_sink_names::HTML_SINK_NAMES`. Pinned test edited with the owner's permission: `each_sink_names_its_dom_api` loses `document.write`'s row.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A DOM API that parses its string argument as HTML.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HtmlSinkApi {
  /// `element.innerHTML = …`.
  InnerHtml,
  /// `element.outerHTML = …`.
  OuterHtml,
  /// `element.insertAdjacentHTML(position, …)`.
  InsertAdjacentHtml,
}

impl HtmlSinkApi {
  /// Every API, in declaration order.
  pub const ALL: [HtmlSinkApi; 3] = [
    HtmlSinkApi::InnerHtml,
    HtmlSinkApi::OuterHtml,
    HtmlSinkApi::InsertAdjacentHtml,
  ];

  /// The API whose script spelling is `name`, if it is one of the closed set, so an executor that keeps an
  /// effect in its own heap reads it back through the set and not through its own string match.
  ///
  /// ```
  /// let found = typewright::domain::vectors::host::html_sink_api::HtmlSinkApi::from_js_name("outerHTML");
  /// std::assert_eq!(
  ///   found,
  ///   std::option::Option::Some(
  ///     typewright::domain::vectors::host::html_sink_api::HtmlSinkApi::OuterHtml
  ///   )
  /// );
  /// ```
  pub fn from_js_name(name: &str) -> std::option::Option<HtmlSinkApi> {
    HtmlSinkApi::ALL
      .into_iter()
      .find(|api| api.js_name() == name)
  }

  /// The API's name as a script spells it.
  pub const fn js_name(self) -> &'static str {
    match self {
      HtmlSinkApi::InnerHtml => "innerHTML",
      HtmlSinkApi::OuterHtml => "outerHTML",
      HtmlSinkApi::InsertAdjacentHtml => "insertAdjacentHTML",
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_sink_names_its_dom_api() {
    // Test: the three spellings, all distinct.
    // Justification: a host intercepts each sink by this name; a wrong name leaves a write unrecorded.
    let names = [
      super::HtmlSinkApi::js_name(super::HtmlSinkApi::InnerHtml),
      super::HtmlSinkApi::js_name(super::HtmlSinkApi::OuterHtml),
      super::HtmlSinkApi::js_name(super::HtmlSinkApi::InsertAdjacentHtml),
    ];
    std::assert_eq!(names, ["innerHTML", "outerHTML", "insertAdjacentHTML"]);
  }

  #[test]
  fn every_api_is_found_again_by_its_own_spelling_and_nothing_else_is() {
    // Test: each API round-trips through `js_name` and `from_js_name`; a wrong case, a padded name, the
    // empty string and the bare `write` are not found.
    // Justification: a recorded effect is read back by this name, so a lookup that was lenient would turn
    // a corrupted row into a real effect, and one that missed would drop a real write from the log.
    for api in super::HtmlSinkApi::ALL {
      std::assert_eq!(
        super::HtmlSinkApi::from_js_name(api.js_name()),
        std::option::Option::Some(api)
      );
    }
    for refused in [
      "",
      "innerhtml",
      " innerHTML",
      "innerHTML ",
      "write",
      "document.writeln",
    ] {
      std::assert_eq!(
        super::HtmlSinkApi::from_js_name(refused),
        std::option::Option::None,
        "{refused:?}"
      );
    }
  }
}
