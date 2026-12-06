//! `read_exclusions`: `dom-gen/exclusions.toml` read, and every entry checked against the model.
//!
//! An entry must give a reason, appear once in its list, and name a declaration of its kind: a `write` names a
//! writable property or a setter the owner interface itself declares, a `call` a method it declares, and a `static` a
//! member of the owner's constructor object. An entry naming anything else is stale (its member moved, or never
//! was), and a stale entry would exclude nothing while reading as if it did.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The table `text`, checked against `dom`, or `Exclusions` naming what is wrong with it.
pub fn read_exclusions(
  text: &str,
  dom: &crate::declarations::Declarations,
) -> std::result::Result<crate::exclusion_table::ExclusionTable, crate::dom_gen_error::DomGenError>
{
  let refused =
    |reason: std::string::String| crate::dom_gen_error::DomGenError::Exclusions { reason };
  let table: crate::exclusion_table::ExclusionTable =
    toml::from_str(text).map_err(|error| refused(error.to_string()))?;
  if table.deprecated.trim().is_empty() {
    return std::result::Result::Err(refused(std::string::String::from(
      "the `deprecated` rule has no reason",
    )));
  }
  let lists: [(&str, &[crate::exclusion::Exclusion]); 3] = [
    ("write", &table.write),
    ("call", &table.call),
    ("static", &table.statics),
  ];
  for (list, entries) in lists {
    let mut seen = std::collections::BTreeSet::new();
    for entry in entries {
      let name = std::format!("{list} `{}.{}`", entry.owner, entry.member);
      if entry.reason.trim().is_empty() {
        return std::result::Result::Err(refused(std::format!("{name} has no reason")));
      }
      if !seen.insert((entry.owner.as_str(), entry.member.as_str())) {
        return std::result::Result::Err(refused(std::format!("{name} is listed twice")));
      }
      let members = if list == "static" {
        dom
          .constructors
          .get(&entry.owner)
          .map(|constructor| constructor.members.as_slice())
      } else {
        dom
          .interfaces
          .get(&entry.owner)
          .map(|interface| interface.members.as_slice())
      };
      let declared = members.unwrap_or_default().iter().any(|member| {
        member.key == crate::member_key::MemberKey::Name(entry.member.clone())
          && match list {
            "write" => std::matches!(
              member.kind,
              crate::member_kind::MemberKind::WritableProperty { .. }
                | crate::member_kind::MemberKind::Setter { .. }
            ),
            "call" => std::matches!(member.kind, crate::member_kind::MemberKind::Method { .. }),
            _ => true,
          }
      });
      if !declared {
        return std::result::Result::Err(refused(std::format!(
          "{name} names no such declaration in the file"
        )));
      }
    }
  }
  std::result::Result::Ok(table)
}

#[cfg(test)]
mod tests {
  const SOURCE: &str = "interface Element { innerHTML: string; readonly id: string; get textContent(): string; set textContent(value: string | null); insertAdjacentHTML(position: string, text: string): void; }\ninterface Document { a: string; }\ndeclare var Document: { prototype: Document; parseHTMLUnsafe(html: string): Document; };\n";

  const TABLE: &str = "deprecated = \"old\"\n\n[[write]]\nowner = \"Element\"\nmember = \"innerHTML\"\nreason = \"html\"\n\n[[write]]\nowner = \"Element\"\nmember = \"textContent\"\nreason = \"text\"\n\n[[call]]\nowner = \"Element\"\nmember = \"insertAdjacentHTML\"\nreason = \"html\"\n\n[[static]]\nowner = \"Document\"\nmember = \"parseHTMLUnsafe\"\nreason = \"html\"\n";

  fn read(
    text: &str,
  ) -> std::result::Result<crate::exclusion_table::ExclusionTable, crate::dom_gen_error::DomGenError>
  {
    match crate::parse_declarations::parse_declarations(SOURCE) {
      std::result::Result::Ok(dom) => super::read_exclusions(text, &dom),
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn a_table_whose_entries_name_their_declarations_is_read() {
    // Test: a property's write, a setter's write, a method and a constructor object's member are each read, with
    // the rule's reason.
    // Justification: these are the four shapes the sinks take in the file (`innerHTML`, the `textContent` setter,
    // `insertAdjacentHTML` and `Document.parseHTMLUnsafe`).
    let entry = |owner: &str, member: &str, reason: &str| crate::exclusion::Exclusion {
      owner: std::string::String::from(owner),
      member: std::string::String::from(member),
      reason: std::string::String::from(reason),
    };
    std::assert_eq!(
      read(TABLE),
      std::result::Result::Ok(crate::exclusion_table::ExclusionTable {
        deprecated: std::string::String::from("old"),
        write: std::vec![
          entry("Element", "innerHTML", "html"),
          entry("Element", "textContent", "text")
        ],
        call: std::vec![entry("Element", "insertAdjacentHTML", "html")],
        statics: std::vec![entry("Document", "parseHTMLUnsafe", "html")],
      })
    );
  }

  #[test]
  fn an_entry_without_a_reason_twice_or_naming_no_declaration_of_its_kind_is_refused() {
    // Test: an unknown key, a blank rule reason, a blank entry reason, a repeated entry, a write of a read-only
    // property, a write of a method, a call of a property, a call on an unknown owner, and a static the
    // constructor object does not declare are each `Exclusions`.
    // Justification: a stale or misfiled entry would exclude nothing while reading as if it did, which for a sink
    // is the hole the table exists to close.
    for text in [
      std::format!("{TABLE}other = 1\n"),
      TABLE.replace("\"old\"", "\" \""),
      TABLE.replacen("reason = \"html\"", "reason = \"\"", 1),
      std::format!(
        "{TABLE}\n[[call]]\nowner = \"Element\"\nmember = \"insertAdjacentHTML\"\nreason = \"again\"\n"
      ),
      TABLE.replacen("member = \"innerHTML\"", "member = \"id\"", 1),
      TABLE.replacen(
        "member = \"innerHTML\"",
        "member = \"insertAdjacentHTML\"",
        1,
      ),
      TABLE.replace("member = \"insertAdjacentHTML\"", "member = \"innerHTML\""),
      TABLE.replace(
        "owner = \"Element\"\nmember = \"insertAdjacentHTML\"",
        "owner = \"Elemen\"\nmember = \"insertAdjacentHTML\"",
      ),
      TABLE.replace("member = \"parseHTMLUnsafe\"", "member = \"parseHTML\""),
    ] {
      std::assert!(
        std::matches!(
          read(&text),
          std::result::Result::Err(crate::dom_gen_error::DomGenError::Exclusions { .. })
        ),
        "{text}"
      );
    }
  }
}
