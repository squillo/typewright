//! `HTML_SINK_NAMES`: every member name through which a script parses a string as HTML, one table with one home.
//!
//! `MemberName::new` refuses each of them, read, written or called, with `IdentError::HtmlSinkName`, so no member
//! access of an HTML parser can be built from a name. The DOM APIs of the closed set
//! `domain::vectors::host::html_sink_api::HtmlSinkApi` are written through the typed sink node (`HtmlSinkWrite`,
//! which takes a `TrustedHtml`); the others have no node: `document.write` and `writeln` (two writes feed one
//! parser stream, so no check of one string at a time keeps them safe), `setHTMLUnsafe` (an element's or a shadow
//! root's), `Document.parseHTMLUnsafe`, `Range.createContextualFragment`, `DOMParser.parseFromString`, an iframe's
//! `srcdoc` (the frame's whole document) and `document.execCommand` (its `insertHTML` command parses its value).
//! `write` and `writeln` are refused for every receiver: an alias hides the receiver (`const d = document;
//! d.write(x)`), so a stream's `write` is refused too, which is the cost of closing that door.
//!
//! dom-gen keeps the same members out of the typed layer: the entries of `dom-gen/exclusions.toml` whose reason
//! starts `an HTML sink`. It does not depend on the crate, so it reads this const from this file with syn, and its
//! agreement test (`dom-gen/tests/agreement.rs`) fails unless those entries name exactly these strings (the owner's
//! ruling "One reductive landing first"). So the array stays string literals, and a new HTML parser is a name
//! appended last here and an entry there, together.
//!
//! Revision History
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 TW-7 security landing, on the owner's ruling "One reductive landing first"): NEW. The five names `HtmlSinkApi::member_names` gave (`write` and `writeln` among them, kept though `document.write`'s sink write is deleted) and the six other HTML parsers dom-gen excludes, in the order `dom-gen/exclusions.toml` first names each.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Every member name through which a script parses a string as HTML, in the order `dom-gen/exclusions.toml` first
/// names each.
pub const HTML_SINK_NAMES: [&str; 11] = [
  "innerHTML",
  "outerHTML",
  "insertAdjacentHTML",
  "setHTMLUnsafe",
  "parseHTMLUnsafe",
  "createContextualFragment",
  "parseFromString",
  "srcdoc",
  "write",
  "writeln",
  "execCommand",
];

#[cfg(test)]
mod tests {
  #[test]
  fn each_d10_sink_is_reached_by_a_name_of_the_table() {
    // Test: for every `HtmlSinkApi`, its script spelling (the property or method a script names) is in the table.
    // Justification: the typed sink node is the one door to a sink only while its untyped door is closed; an API
    // appended to `HtmlSinkApi` whose name the table missed would be writable through a plain member access.
    for api in crate::domain::vectors::host::html_sink_api::HtmlSinkApi::ALL {
      std::assert!(
        super::HTML_SINK_NAMES.contains(&api.js_name()),
        "{api:?} is reached by {:?}",
        api.js_name()
      );
    }
  }

  #[test]
  fn every_name_is_distinct_and_shaped_as_a_member_name() {
    // Test: no name is listed twice, and each passes `MemberName`'s shape check.
    // Justification: `MemberName::new` compares exactly, so a name no member could have (a typo with a `-` or a
    // space) would refuse nothing while reading as if it did, and a repeated name hides a missing one from the count.
    let distinct: std::collections::BTreeSet<&str> = super::HTML_SINK_NAMES.into_iter().collect();
    std::assert_eq!(distinct.len(), super::HTML_SINK_NAMES.len());
    for name in super::HTML_SINK_NAMES {
      std::assert!(
        crate::domain::ts_module::member_name::MemberName::shaped(name).is_ok(),
        "{name:?}"
      );
    }
  }
}
