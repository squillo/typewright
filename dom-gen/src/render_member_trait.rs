//! `render_member_trait`: one owner's member trait and its blanket impl.
//!
//! The trait is `<Owner>Members<'s>`, sealed by `MemberSeal`, and implemented for every `Ex<'s, I>` whose `I`
//! extends the owner, so a member reaches every subtype through the same `Extends` closure a narrowing uses. Each
//! member carries the `cfg` line its types need beyond its owner's own features.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): carry the checked DOM collection facts through render member trait.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The trait `name` for the lib interface `lib` (marker at `owner`), offering `members`, each with the areas its
/// `cfg` line names.
pub fn render_member_trait(
  lib: &str,
  name: &str,
  owner: &str,
  members: &[(
    crate::generated_member::GeneratedMember,
    std::collections::BTreeSet<std::string::String>,
  )],
  parameter: Option<(&str, &str)>,
) -> std::string::String {
  let (argument, bounded) = parameter
    .map(|(name, bound)| (std::format!(", {name}"), std::format!(", {name}: {bound}")))
    .unwrap_or_default();
  let mut declarations = std::string::String::new();
  let mut definitions = std::string::String::new();
  for (member, areas) in members {
    let cfg = crate::render_cfg::render_cfg(areas);
    declarations.push_str(&std::format!(
      "{}{cfg}{};\n",
      member.doc(),
      member.signature()
    ));
    definitions.push_str(&std::format!(
      "{cfg}{} {{\n{}\n}}\n",
      member.signature(),
      member.body()
    ));
  }
  std::format!(
    "\n/// The generated members of `{lib}`, for every value whose type extends it. Call one by its full path\n/// (`{name}::member(&value)`), or bring the trait into scope with the prelude.\npub trait {name}<'s{bounded}>: crate::rust::member_seal::MemberSeal {{\n{declarations}}}\n\nimpl<'s{bounded}, I: crate::rust::extends::Extends<{owner}>> {name}<'s{argument}> for crate::rust::ex::Ex<'s, I> {{\n{definitions}}}\n"
  )
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_member_is_declared_with_its_doc_and_defined_in_the_blanket_impl_under_one_cfg() {
    // Test: a trait of one ungated read and one gated read is declared with each doc and signature, and defined
    // for every `Ex` whose type extends the owner, each body under the same `cfg` as its declaration.
    // Justification: a declaration and a definition under different `cfg` lines fail to compile in one feature set.
    let read = |rust: &str, line: u32| crate::generated_member::GeneratedMember::Read {
      rust: std::string::String::from(rust),
      dom: std::string::String::from(rust),
      ty: crate::mapped_type::MappedType {
        rust: std::string::String::from("T"),
        areas: std::collections::BTreeSet::new(),
        nullable: false,
      },
      line,
    };
    let media = std::iter::once(std::string::String::from("media")).collect();
    std::assert_eq!(
      super::render_member_trait(
        "Node",
        "NodeMembers",
        "Node",
        &[
          (read("a", 1), std::collections::BTreeSet::new()),
          (read("b", 2), media)
        ],
        None
      ),
      "\n/// The generated members of `Node`, for every value whose type extends it. Call one by its full path\n/// (`NodeMembers::member(&value)`), or bring the trait into scope with the prelude.\npub trait NodeMembers<'s>: crate::rust::member_seal::MemberSeal {\n/// `self.a` (lib.dom.d.ts line 1).\nfn a(&self) -> std::result::Result<crate::rust::ex::Ex<'s, T>, crate::error::build_error::BuildError>;\n/// `self.b` (lib.dom.d.ts line 2).\n#[cfg(feature = \"dom-media\")]\nfn b(&self) -> std::result::Result<crate::rust::ex::Ex<'s, T>, crate::error::build_error::BuildError>;\n}\n\nimpl<'s, I: crate::rust::extends::Extends<Node>> NodeMembers<'s> for crate::rust::ex::Ex<'s, I> {\nfn a(&self) -> std::result::Result<crate::rust::ex::Ex<'s, T>, crate::error::build_error::BuildError> {\nself.read_member(\"a\")\n}\n#[cfg(feature = \"dom-media\")]\nfn b(&self) -> std::result::Result<crate::rust::ex::Ex<'s, T>, crate::error::build_error::BuildError> {\nself.read_member(\"b\")\n}\n}\n"
    );
  }
}
