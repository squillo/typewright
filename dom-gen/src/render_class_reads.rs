//! `render_class_reads`: the inherent methods of a class's `Ex<'s, ClassOf<Marker>>`, one per static it offers.
//!
//! Each is the `GeneratedMember` a static is, rendered as an instance member is (its doc, signature and body), so a
//! static prints exactly as a member read or call on the class's name: `AbortSignal.timeout(ms)`. They are inherent
//! and public, so no trait or prelude is needed to call one, and each is gated on the areas its types need beyond
//! its class's own.
//!
//! Revision History
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) class reads): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The inherent impl of `Ex<'s, ClassOf<marker>>` for the class `lib`, declaring `members`, each with the areas its
/// `cfg` line names; nothing when there are none.
pub fn render_class_reads(
  lib: &str,
  marker: &str,
  members: &[(
    crate::generated_member::GeneratedMember,
    std::collections::BTreeSet<std::string::String>,
  )],
) -> std::string::String {
  if members.is_empty() {
    return std::string::String::new();
  }
  let mut methods = std::string::String::new();
  for (member, areas) in members {
    methods.push_str(&std::format!(
      "{}{}pub {} {{\n{}\n}}\n",
      member.doc(),
      crate::render_cfg::render_cfg(areas),
      member.signature(),
      member.body()
    ));
  }
  std::format!(
    "\n// The statics of `{lib}`, read off its class (`Block::class_of`).\nimpl<'s> crate::rust::ex::Ex<'s, crate::rust::class_of::ClassOf<{marker}>> {{\n{methods}}}\n"
  )
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_static_is_one_public_inherent_method_of_the_class_gated_as_its_types_are() {
    // Test: no statics render nothing; a read and a gated one-argument call render one inherent impl of
    // `Ex<'s, ClassOf<Url>>`, each method public, with its doc, its `cfg` line (none for the ungated read) and the
    // primitive call it is.
    // Justification: a static is called on the class, so its method must be public, on the class's `Ex` and not the
    // instance's, and gated as its types are, or it would be unreachable, offered on every URL, or break the build
    // without its area.
    std::assert_eq!(super::render_class_reads("URL", "Url", &[]), "");
    let string = crate::mapped_type::MappedType {
      rust: std::string::String::from("crate::rust::ts_string::TsString"),
      areas: std::collections::BTreeSet::new(),
      nullable: false,
    };
    let read = crate::generated_member::GeneratedMember::Read {
      rust: std::string::String::from("ready"),
      dom: std::string::String::from("ready"),
      ty: string.clone(),
      line: 3,
    };
    let call = crate::generated_member::GeneratedMember::Call {
      rust: std::string::String::from("revoke_object_url"),
      dom: std::string::String::from("revokeObjectURL"),
      parameters: std::vec![(std::string::String::from("url"), string)],
      returns: crate::mapped_type::MappedType {
        rust: std::string::String::from("crate::rust::ts_void::TsVoid"),
        areas: std::collections::BTreeSet::new(),
        nullable: false,
      },
      line: 4,
      trailing: crate::trailing::Trailing::default(),
    };
    std::assert_eq!(
      super::render_class_reads(
        "URL",
        "Url",
        &[
          (read, std::collections::BTreeSet::new()),
          (
            call,
            std::iter::once(std::string::String::from("html")).collect()
          )
        ]
      ),
      "\n// The statics of `URL`, read off its class (`Block::class_of`).\nimpl<'s> crate::rust::ex::Ex<'s, crate::rust::class_of::ClassOf<Url>> {\n/// `self.ready` (lib.dom.d.ts line 3).\npub fn ready(&self) -> std::result::Result<crate::rust::ex::Ex<'s, crate::rust::ts_string::TsString>, crate::error::build_error::BuildError> {\nself.read_member(\"ready\")\n}\n/// `self.revokeObjectURL(url)` (lib.dom.d.ts line 4).\n#[cfg(feature = \"dom-html\")]\npub fn revoke_object_url<A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(&self, url: &crate::rust::ex::Ex<'s, A0>) -> std::result::Result<crate::rust::ex::Ex<'s, crate::rust::ts_void::TsVoid>, crate::error::build_error::BuildError> {\nself.call_method(\"revokeObjectURL\", std::vec![url.expr().clone()], url.refs())\n}\n}\n"
    );
  }
}
