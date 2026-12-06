//! `html_sink_members`: the member names of the exclusion table's HTML sinks, the names no generated member may have.
//!
//! The entries of `dom-gen/exclusions.toml` whose reason starts `an HTML sink` name exactly the core's
//! `HTML_SINK_NAMES` (`check_sink_names`, which dom-gen's agreement test runs on the repository's two files), and
//! `MemberName::new` refuses each of those names, read, written or called. So a generated member of one, of any owner
//! or dictionary, would compile and then always fail with `HtmlSinkName`: `member_files` leaves every such member out
//! (the owner's ruling "Exclude in dom-gen", SEC-9), and `check_sink_names` reads the same entries.
//!
//! Revision History
//! - 2026-11-27T23:08:51Z @AI(typewright-v1 security landing SEC-9, on the owner's ruling "Exclude in dom-gen"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The members of `table`'s entries whose reason starts `an HTML sink`, in every list.
pub fn html_sink_members(
  table: &crate::exclusion_table::ExclusionTable,
) -> std::collections::BTreeSet<std::string::String> {
  table
    .write
    .iter()
    .chain(&table.call)
    .chain(&table.statics)
    .filter(|entry| entry.reason.starts_with("an HTML sink"))
    .map(|entry| entry.member.clone())
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_members_of_every_html_sink_entry_and_of_no_other_are_named() {
    // Test: a table whose HTML sinks are two writes of `innerHTML` (two owners), a call of `insertAdjacentHTML` and a
    // static `parseHTMLUnsafe`, beside a script-text write of `textContent`, names exactly the three sink members.
    // Justification: the agreement check and the member files both read this; a reader that skipped a list would let
    // that list's sink be generated, and one that read every entry would leave out a member that is no sink.
    let table: crate::exclusion_table::ExclusionTable = match toml::from_str(
      "deprecated = \"old\"\n\n[[write]]\nowner = \"Element\"\nmember = \"innerHTML\"\nreason = \"an HTML sink: markup\"\n\n[[write]]\nowner = \"ShadowRoot\"\nmember = \"innerHTML\"\nreason = \"an HTML sink: markup\"\n\n[[write]]\nowner = \"Node\"\nmember = \"textContent\"\nreason = \"a script-text sink\"\n\n[[call]]\nowner = \"Element\"\nmember = \"insertAdjacentHTML\"\nreason = \"an HTML sink: markup\"\n\n[[static]]\nowner = \"Document\"\nmember = \"parseHTMLUnsafe\"\nreason = \"an HTML sink: markup\"\n",
    ) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert_eq!(
      super::html_sink_members(&table),
      ["innerHTML", "insertAdjacentHTML", "parseHTMLUnsafe"]
        .into_iter()
        .map(std::string::String::from)
        .collect::<std::collections::BTreeSet<std::string::String>>()
    );
  }
}
