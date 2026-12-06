//! `check_sink_names`: the HTML sinks of the exclusion table against the core's one table of HTML-sink names.
//!
//! The crate's `MemberName::new` refuses every name of `HTML_SINK_NAMES` (`src/domain/ts_module/html_sink_names.rs`),
//! so an untyped member access cannot parse a string as HTML, and `dom-gen/exclusions.toml` keeps the same members
//! out of the typed layer. The two name one set (the owner's ruling "One reductive landing first"): the members of the
//! entries whose reason starts `an HTML sink` are exactly the strings of that const, read from the crate's source
//! with syn, since this root does not depend on the crate. A sink only the exclusion table names is one the untyped
//! model can still write; a name only the core refuses is a sink the table does not know to exclude.
//!
//! Revision History
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 TW-7 security landing, on the owner's ruling "One reductive landing first"): NEW.
//! - 2026-11-27T23:08:51Z @AI(typewright-v1 security landing SEC-9, on the owner's ruling "Exclude in dom-gen"): the HTML-sink members are read by `html_sink_members`, which the member files read too; no behaviour change.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Nothing, if the HTML-sink entries of `table` name exactly the strings of the `HTML_SINK_NAMES` array that `source`
/// (the text of `src/domain/ts_module/html_sink_names.rs`) declares; otherwise `Exclusions`, naming a name only one
/// side holds.
pub fn check_sink_names(
  source: &str,
  table: &crate::exclusion_table::ExclusionTable,
) -> std::result::Result<(), crate::dom_gen_error::DomGenError> {
  let refused =
    |reason: std::string::String| crate::dom_gen_error::DomGenError::Exclusions { reason };
  let file = syn::parse_file(source)
    .map_err(|error| refused(std::format!("the core's sink names do not parse: {error}")))?;
  let core = file
    .items
    .iter()
    .find_map(|item| match item {
      syn::Item::Const(constant) if constant.ident == "HTML_SINK_NAMES" => {
        match constant.expr.as_ref() {
          syn::Expr::Array(array) => array
            .elems
            .iter()
            .map(crate::syn_string_literal::syn_string_literal)
            .collect::<std::option::Option<std::collections::BTreeSet<std::string::String>>>(),
          _ => std::option::Option::None,
        }
      }
      _ => std::option::Option::None,
    })
    .ok_or_else(|| {
      refused(std::string::String::from(
        "the core declares no `HTML_SINK_NAMES` array of string literals",
      ))
    })?;
  let excluded = crate::html_sink_members::html_sink_members(table);
  if let std::option::Option::Some(name) = excluded.difference(&core).next() {
    return std::result::Result::Err(refused(std::format!(
      "`{name}` is an HTML sink here, but the core's `HTML_SINK_NAMES` does not refuse it"
    )));
  }
  if let std::option::Option::Some(name) = core.difference(&excluded).next() {
    return std::result::Result::Err(refused(std::format!(
      "the core's `HTML_SINK_NAMES` refuses `{name}`, but no entry here is an HTML sink of that name"
    )));
  }
  std::result::Result::Ok(())
}

#[cfg(test)]
mod tests {
  /// A core table of three names.
  const CORE: &str =
    "pub const HTML_SINK_NAMES: [&str; 3] = [\"innerHTML\", \"parseHTMLUnsafe\", \"srcdoc\"];\n";

  /// Their three HTML-sink entries (two writes and a static) beside a script-text entry of another name.
  const TABLE: &str = "deprecated = \"old\"\n\n[[write]]\nowner = \"Element\"\nmember = \"innerHTML\"\nreason = \"an HTML sink: markup\"\n\n[[write]]\nowner = \"HTMLIFrameElement\"\nmember = \"srcdoc\"\nreason = \"an HTML sink: a document\"\n\n[[write]]\nowner = \"Node\"\nmember = \"textContent\"\nreason = \"a script-text sink\"\n\n[[static]]\nowner = \"Document\"\nmember = \"parseHTMLUnsafe\"\nreason = \"an HTML sink: markup\"\n";

  fn check(core: &str, table: &str) -> std::result::Result<(), crate::dom_gen_error::DomGenError> {
    match toml::from_str::<crate::exclusion_table::ExclusionTable>(table) {
      std::result::Result::Ok(table) => super::check_sink_names(core, &table),
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn the_html_sink_entries_and_the_core_names_agree_exactly() {
    // Test: a core array of `innerHTML`, `parseHTMLUnsafe` and `srcdoc` agrees with a table whose HTML-sink entries
    // are two writes and a static of those names, beside a script-text entry of another name.
    // Justification: the check reads all three lists and only their HTML-sink entries; one that skipped a list, or
    // read every entry, would refuse the table the repository holds.
    std::assert_eq!(check(CORE, TABLE), std::result::Result::Ok(()));
  }

  #[test]
  fn a_name_only_one_side_holds_is_refused() {
    // Test: `srcdoc` dropped from the core, `execCommand` added to it, the static entry dropped, `srcdoc`'s reason
    // retitled, the const renamed, an element that is not a string literal, a slice in place of the array, and a
    // core that does not parse each give `Exclusions`.
    // Justification: a sink only the exclusion table names is a member the untyped model can still write, and a name
    // only the core refuses is a sink the generator does not know to exclude; a core the check cannot read must
    // never pass as agreeing.
    let static_entry = "[[static]]\nowner = \"Document\"\nmember = \"parseHTMLUnsafe\"\nreason = \"an HTML sink: markup\"\n";
    for (core, table) in [
      (
        CORE.replace(", \"srcdoc\"", ""),
        std::string::String::from(TABLE),
      ),
      (
        CORE.replace("\"srcdoc\"]", "\"srcdoc\", \"execCommand\"]"),
        std::string::String::from(TABLE),
      ),
      (
        std::string::String::from(CORE),
        TABLE.replace(static_entry, ""),
      ),
      (
        std::string::String::from(CORE),
        TABLE.replace("an HTML sink: a document", "a frame's document"),
      ),
      (
        CORE.replace("HTML_SINK_NAMES", "SINK_NAMES"),
        std::string::String::from(TABLE),
      ),
      (
        CORE.replace("\"srcdoc\"", "SRCDOC"),
        std::string::String::from(TABLE),
      ),
      (
        std::string::String::from("pub const HTML_SINK_NAMES: &[&str] = &[\"innerHTML\"];\n"),
        std::string::String::from(TABLE),
      ),
      (
        std::string::String::from("pub const ("),
        std::string::String::from(TABLE),
      ),
    ] {
      std::assert!(
        std::matches!(
          check(&core, &table),
          std::result::Result::Err(crate::dom_gen_error::DomGenError::Exclusions { .. })
        ),
        "{core}\n{table}"
      );
    }
  }
}
