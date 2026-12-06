//! `render_globals`: the `Block` methods of the globals one interface's file holds.
//!
//! They are one inherent impl of `Block`, for every return type and place, each method rendered by its
//! `GlobalMember` and gated on the areas its types need beyond its home's own. The impl sits in the home's file, beside
//! the member the global also is (the owner's ruling "Beside its member"), so it is compiled exactly when that file is.
//!
//! Revision History
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) gated globals): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The impl of `Block` declaring `members`, each with the areas its `cfg` line names, for the globals the interface
/// `lib` declares; nothing when there are none.
pub fn render_globals(
  lib: &str,
  members: &[(
    crate::global_member::GlobalMember,
    std::collections::BTreeSet<std::string::String>,
  )],
) -> std::string::String {
  if members.is_empty() {
    return std::string::String::new();
  }
  let methods: std::string::String = members
    .iter()
    .map(|(member, areas)| member.render(areas))
    .collect();
  std::format!(
    "\n// The globals of lib.dom.d.ts that `{lib}` declares, as `Block` methods.\nimpl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place> crate::rust::block::Block<'s, 'b, R, At> {{\n{methods}}}\n"
  )
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_globals_are_one_impl_of_block_for_every_return_type_and_place() {
    // Test: no globals render nothing; two render one impl of `Block<'s, 'b, R, At>`, generic over `R` and `At`,
    // holding each global's method in order, the second gated on its area.
    // Justification: a global is read in any block, of any return type, so an impl fixed to one `R` or one place
    // would refuse it in an arrow or a listener; the place is left to each method's own bound.
    std::assert_eq!(super::render_globals("Window", &[]), "");
    let number = crate::mapped_type::MappedType {
      rust: std::string::String::from("crate::rust::ts_number::TsNumber"),
      areas: std::collections::BTreeSet::new(),
      nullable: false,
    };
    let wide = crate::global_member::GlobalMember::Read {
      rust: std::string::String::from("inner_width"),
      dom: std::string::String::from("innerWidth"),
      ty: number.clone(),
      line: 2,
      everywhere: false,
    };
    let ratio = crate::global_member::GlobalMember::Read {
      rust: std::string::String::from("dpr"),
      dom: std::string::String::from("devicePixelRatio"),
      ty: number,
      line: 3,
      everywhere: false,
    };
    let gated: std::collections::BTreeSet<std::string::String> =
      std::iter::once(std::string::String::from("css")).collect();
    std::assert_eq!(
      super::render_globals(
        "Window",
        &[
          (wide.clone(), std::collections::BTreeSet::new()),
          (ratio.clone(), gated.clone())
        ]
      ),
      std::format!(
        "\n// The globals of lib.dom.d.ts that `Window` declares, as `Block` methods.\nimpl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place> crate::rust::block::Block<'s, 'b, R, At> {{\n{}{}}}\n",
        wide.render(&std::collections::BTreeSet::new()),
        ratio.render(&gated)
      )
    );
  }
}
