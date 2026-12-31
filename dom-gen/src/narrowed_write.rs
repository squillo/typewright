//! `narrowed_write`: the type a listed property's write takes in place of a union no rule maps.
//!
//! `HTMLElement`'s `hidden` is `boolean | "until-found"`: shown or hidden, or hidden until a find in the page or a
//! fragment link reveals it. No rule maps the union, so no element could be hidden or shown. Its write takes the
//! `boolean` arm only, as `narrowed_member` and `narrowed_signature` narrow what the script gives (the owner's ruling
//! "Generated, with duration (Recommended)"), which is sound for a write: every boolean is a value lib's `hidden` takes.
//! Its read is not narrowed, so it stays ungenerated: a read narrowed to `boolean` would promise less than the element
//! may hold.
//!
//! Revision History
//! - 2026-12-30T16:02:33Z @AI(typewright-v1 0.2.0 Phase D step (b), .hidden, on the owner's ruling "Generated, with duration (Recommended)"): NEW.

/// `ty`, the type the property `owner.name` is written with, narrowed to one arm of its union where the property is
/// listed; any other write's type unchanged.
pub fn narrowed_write(
  owner: &str,
  name: &str,
  ty: &crate::lib_type::LibType,
) -> crate::lib_type::LibType {
  let boolean = crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Boolean);
  match ty {
    crate::lib_type::LibType::Union(arms)
      if owner == "HTMLElement" && name == "hidden" && arms.contains(&boolean) =>
    {
      boolean
    }
    _ => ty.clone(),
  }
}

#[cfg(test)]
mod tests {
  fn written(source: &str, owner: &str) -> crate::lib_type::LibType {
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    match &dom.interfaces[owner].members[0].kind {
      crate::member_kind::MemberKind::WritableProperty { ty, .. } => ty.clone(),
      other => std::panic!("{other:?}"),
    }
  }

  #[test]
  fn hiddens_write_keeps_its_boolean_arm_and_nothing_else_is_narrowed() {
    // Test: `HTMLElement.hidden`, `boolean | "until-found"`, is written as `boolean`; the same property on another
    // owner, another property of `HTMLElement` of that type, and a `hidden` of a union with no boolean arm are each
    // written as they are declared.
    // Justification: the narrowing is sound only for the write the owner's ruling covers; narrowing another would
    // generate a setter nobody ruled, and leaving `hidden` unnarrowed would leave it ungenerated.
    let source = |owner: &str, member: &str, ty: &str| {
      std::format!("interface {owner} {{ {member}: {ty}; }}\n")
    };
    let union = "boolean | \"until-found\"";
    let hidden = written(&source("HTMLElement", "hidden", union), "HTMLElement");
    std::assert_eq!(
      crate::render_type::render_type(&super::narrowed_write("HTMLElement", "hidden", &hidden)),
      "boolean"
    );
    for (owner, member, ty) in [
      ("SVGElement", "hidden", union),
      ("HTMLElement", "inert", union),
      ("HTMLElement", "hidden", "number | \"until-found\""),
    ] {
      let declared = written(&source(owner, member, ty), owner);
      std::assert_eq!(
        super::narrowed_write(owner, member, &declared),
        declared,
        "{owner}.{member}: {ty}"
      );
    }
  }
}
