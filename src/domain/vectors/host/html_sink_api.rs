//! `HtmlSinkApi`: the DOM APIs that parse a string as HTML, one closed set with one home.
//!
//! PRD-875 plan D10 names them: `innerHTML`, `outerHTML`, `insertAdjacentHTML` and
//! `document.write`. A host RECORDS a write through any of them (`HostEffect::HtmlSinkWrite`) and
//! never parses it, because what the parsed HTML does is not something Boa can certify (plan §10).
//! M1B's typed sinks (`TrustedHtml`, `LegacyHtmlSink`) name this same set rather than a second one.
//! The code sinks D10 also closes (`eval`, `Function`, string timers) are not HTML sinks and are not
//! here. A new sink is a LAST-POSITION variant (SQUILLO_BOOK ch15 §172).
//!
//! Revision History
//! - 2026-10-15T02:30:00Z @AI(PRD-875 W0-A): NEW. Four sinks; `js_name`.
//! - 2026-10-24T20:50:00Z @AI(PRD-875-EXT P1): `from_js_name`, so a recorded effect is read back through the set.
//! - 2026-10-24T19:40:00Z @AI(PRD-875-EXT P1): `ALL` and `member_names` (the names a script reaches an API
//!   by, which `MemberName` refuses so the typed sink node is the only way to write one; `document.write`
//!   is `write` and `writeln`, refused for every receiver because an alias hides the receiver).

/// A DOM API that parses its string argument as HTML.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HtmlSinkApi {
  /// `element.innerHTML = …`.
  InnerHtml,
  /// `element.outerHTML = …`.
  OuterHtml,
  /// `element.insertAdjacentHTML(position, …)`.
  InsertAdjacentHtml,
  /// `document.write(…)`.
  DocumentWrite,
}

impl HtmlSinkApi {
  /// Every API, in declaration order.
  pub const ALL: [HtmlSinkApi; 4] = [
    HtmlSinkApi::InnerHtml,
    HtmlSinkApi::OuterHtml,
    HtmlSinkApi::InsertAdjacentHtml,
    HtmlSinkApi::DocumentWrite,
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

  /// The member names through which a script reaches this API, which `MemberName` refuses so the typed sink
  /// node is the only way to use one. `document.write` is reached as `write` or `writeln`; those are generic
  /// method names, so refusing them means a receiver other than the document cannot be written through
  /// either (a stream's `write`), which is the cost of closing the door for aliases too
  /// (`const d = document; d.write(x)`). The shipped seams call neither anywhere.
  ///
  /// ```
  /// let api = typewright::domain::vectors::host::html_sink_api::HtmlSinkApi::DocumentWrite;
  /// std::assert_eq!(api.member_names(), ["write", "writeln"]);
  /// ```
  pub const fn member_names(self) -> &'static [&'static str] {
    match self {
      HtmlSinkApi::InnerHtml => &["innerHTML"],
      HtmlSinkApi::OuterHtml => &["outerHTML"],
      HtmlSinkApi::InsertAdjacentHtml => &["insertAdjacentHTML"],
      HtmlSinkApi::DocumentWrite => &["write", "writeln"],
    }
  }

  /// The API's name as a script spells it.
  pub const fn js_name(self) -> &'static str {
    match self {
      HtmlSinkApi::InnerHtml => "innerHTML",
      HtmlSinkApi::OuterHtml => "outerHTML",
      HtmlSinkApi::InsertAdjacentHtml => "insertAdjacentHTML",
      HtmlSinkApi::DocumentWrite => "document.write",
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_sink_names_its_dom_api() {
    // Test: the four spellings, all distinct.
    // Justification: a host intercepts each sink by this name; a wrong name leaves a write unrecorded.
    let names = [
      super::HtmlSinkApi::js_name(super::HtmlSinkApi::InnerHtml),
      super::HtmlSinkApi::js_name(super::HtmlSinkApi::OuterHtml),
      super::HtmlSinkApi::js_name(super::HtmlSinkApi::InsertAdjacentHtml),
      super::HtmlSinkApi::js_name(super::HtmlSinkApi::DocumentWrite),
    ];
    std::assert_eq!(
      names,
      [
        "innerHTML",
        "outerHTML",
        "insertAdjacentHTML",
        "document.write"
      ]
    );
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

  #[test]
  fn each_api_lists_the_member_names_a_script_reaches_it_by() {
    // Test: `ALL` lists the four APIs in order; the first three answer their own name and
    // `document.write` answers `write` and `writeln`.
    // Justification: `MemberName` refuses exactly these names, so this list IS the refusal list. `write` and
    // `writeln` are generic method names, and a name check cannot tell `document.write` from `d.write`, so
    // both are refused: the shape of the receiver cannot be trusted (an alias hides it), the name can.
    std::assert_eq!(super::HtmlSinkApi::ALL.len(), 4);
    let names: std::vec::Vec<&[&str]> = super::HtmlSinkApi::ALL
      .iter()
      .map(|api| api.member_names())
      .collect();
    std::assert_eq!(
      names,
      std::vec![
        &["innerHTML"][..],
        &["outerHTML"][..],
        &["insertAdjacentHTML"][..],
        &["write", "writeln"][..],
      ]
    );
  }
}
