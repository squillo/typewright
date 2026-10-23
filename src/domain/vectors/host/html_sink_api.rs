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
}
