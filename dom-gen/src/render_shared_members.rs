//! `render_shared_members`: the inherent methods that settle a member name two of a type's owners both offer.
//!
//! With the prelude in scope, two traits offering one name on one type make a call ambiguous. An inherent method
//! wins over both, so `marker`'s own `impl Ex<'s, Marker>` declares that member once, as the member the type has
//! (its own declaration, or the one its owners agree on).
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): carry the checked DOM collection facts through render shared members.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The inherent impl for `Ex<'s, marker>` declaring `members`, each with the owners that offer it and the areas its
/// `cfg` line names; nothing when there are none.
pub fn render_shared_members(
  marker: &str,
  members: &[(
    crate::generated_member::GeneratedMember,
    std::vec::Vec<std::string::String>,
    std::collections::BTreeSet<std::string::String>,
  )],
  bounded: &str,
) -> std::string::String {
  if members.is_empty() {
    return std::string::String::new();
  }
  let mut methods = std::string::String::new();
  for (member, owners, areas) in members {
    let owners: std::vec::Vec<std::string::String> = owners
      .iter()
      .map(|owner| std::format!("`{owner}`"))
      .collect();
    methods.push_str(&std::format!(
      "{}///\n/// Offered by {}; this settles which one a method call means.\n{}pub {} {{\n{}\n}}\n",
      member.doc(),
      owners.join(" and "),
      crate::render_cfg::render_cfg(areas),
      member.signature(),
      member.body()
    ));
  }
  std::format!("\nimpl<'s{bounded}> crate::rust::ex::Ex<'s, {marker}> {{\n{methods}}}\n")
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_shared_member_is_one_public_inherent_method_naming_its_owners() {
    // Test: no member renders nothing; one gated member renders a public inherent method of `Ex<'s, Marker>` with
    // its doc, the owners that offer it and its `cfg` line.
    // Justification: the method must be public to be called and gated as its types are, or it shadows nothing and
    // breaks the build without its area.
    std::assert_eq!(super::render_shared_members("Text", &[], ""), "");
    let read = crate::generated_member::GeneratedMember::Read {
      rust: std::string::String::from("a"),
      dom: std::string::String::from("a"),
      ty: crate::mapped_type::MappedType {
        rust: std::string::String::from("T"),
        areas: std::collections::BTreeSet::new(),
        nullable: false,
      },
      line: 3,
    };
    std::assert_eq!(
      super::render_shared_members(
        "Text",
        &[(
          read,
          std::vec![
            std::string::String::from("Text"),
            std::string::String::from("Slottable")
          ],
          std::iter::once(std::string::String::from("html")).collect()
        )],
        ""
      ),
      "\nimpl<'s> crate::rust::ex::Ex<'s, Text> {\n/// `self.a` (lib.dom.d.ts line 3).\n///\n/// Offered by `Text` and `Slottable`; this settles which one a method call means.\n#[cfg(feature = \"dom-html\")]\npub fn a(&self) -> std::result::Result<crate::rust::ex::Ex<'s, T>, crate::error::build_error::BuildError> {\nself.read_member(\"a\")\n}\n}\n"
    );
  }
}
