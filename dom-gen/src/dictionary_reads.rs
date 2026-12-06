//! `dictionary_reads`: the generated members of a dictionary, which are reads only.
//!
//! A dictionary is a value that the script built or that a member returned, so its members are read, never
//! assigned (the owner's ruling "Read trait"). A required member reads as its type. An optional member may be absent, so
//! it reads as `OrUndefined` of its type; a nullable one is skipped, since `OrUndefined` holds a non-null type only.
//! A member whose type does not map is skipped (the owner's ruling "Skip unmapped"), as is a deprecated one. Only its own
//! members are read here; an ancestor's reach it through `Extends`, as for every other owner.
//!
//! Revision History
//! - 2026-11-23T00:41:38Z @AI(typewright-v1 TW-7 (c) dictionaries, on the owner's rulings "Read trait" and "Skip unmapped"): NEW.
//! - 2026-11-26T14:54:44Z @AI(typewright-v1 TW-7 arrays, on the owner's ruling "Swap to Missing[]"): the test uses `Missing[]` where it used `string[]` as a type that does not map, since arrays map now; no expected value changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The reads of the dictionary `owner` of `dom`, in the file's order, given the file's `lines` and `places` (as
/// `map_type` takes them).
pub fn dictionary_reads(
  dom: &crate::declarations::Declarations,
  lines: &[&str],
  places: &std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  >,
  owner: &str,
) -> std::vec::Vec<crate::generated_member::GeneratedMember> {
  let std::option::Option::Some(interface) = dom.interfaces.get(owner) else {
    return std::vec::Vec::new();
  };
  interface
    .members
    .iter()
    .filter(|member| !crate::is_deprecated::is_deprecated(lines, member.line))
    .filter_map(|member| {
      let (
        crate::member_key::MemberKey::Name(name),
        crate::member_kind::MemberKind::WritableProperty { ty, optional },
      ) = (&member.key, &member.kind)
      else {
        return std::option::Option::None;
      };
      let mapped = crate::map_type::map_type(dom, places, ty)
        .filter(|mapped| !(*optional && mapped.nullable))?;
      std::option::Option::Some(crate::generated_member::GeneratedMember::Read {
        rust: crate::fold_member_name::fold_member_name(name),
        dom: name.clone(),
        ty: if *optional {
          crate::mapped_type::MappedType {
            rust: std::format!("crate::rust::or_undefined::OrUndefined<{}>", mapped.rust),
            areas: mapped.areas,
            nullable: false,
          }
        } else {
          mapped
        },
        line: member.line,
      })
    })
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_dictionary_offers_reads_only_and_an_optional_member_reads_as_or_undefined() {
    // Test: of the dictionary `Init`, `name` (required) reads as `TsString` and `size` (optional) as
    // `OrUndefined<TsNumber>`; `node` (optional, `Node | null`), `list` (`Missing[]`) and the deprecated `old` are not
    // read; a name the file does not declare has no reads.
    // Justification: an optional member may be absent, so reading it as its own type would claim a value that may not
    // be there; a nullable one would need `OrUndefined` of a nullable, which no marker spells.
    let source = "interface Init {\n    name: string;\n    size?: number;\n    node?: Node | null;\n    list?: Missing[];\n    /** @deprecated */\n    old?: string;\n}\ntype Gap = string;\ninterface Node { a: string; }\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let lines: std::vec::Vec<&str> = source.lines().collect();
    let places = std::iter::once((
      std::string::String::from("Node"),
      (
        std::string::String::from("N"),
        std::option::Option::Some(std::string::String::from("core")),
      ),
    ))
    .collect();
    let reads: std::vec::Vec<(std::string::String, std::string::String, u32)> =
      super::dictionary_reads(&dom, &lines, &places, "Init")
        .iter()
        .map(|member| match member {
          crate::generated_member::GeneratedMember::Read { rust, ty, line, .. } => {
            (rust.clone(), ty.rust.clone(), *line)
          }
          other => std::panic!("{other:?}"),
        })
        .collect();
    let s = std::string::String::from;
    std::assert_eq!(
      reads,
      [
        (s("name"), s("crate::rust::ts_string::TsString"), 2),
        (
          s("size"),
          s("crate::rust::or_undefined::OrUndefined<crate::rust::ts_number::TsNumber>"),
          3
        ),
      ]
    );
    std::assert!(super::dictionary_reads(&dom, &lines, &places, "Missing").is_empty());
  }
}
