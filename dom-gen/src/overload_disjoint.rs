//! Proof that a generated operand cannot select a competing parameter.
//!
//! Revision History
//! - 2026-11-29T20:11:12Z @AI(typewright-v1 TW-7 overloads, on the owner's ruling "Supplied JS arguments (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Distinct primitive domains are disjoint. For two classes, every declared subtype of the admitted
/// Web Audio class must lack the competing class's required discriminator. Unknown heritage or
/// any structural match with an admitted subclass gives no proof.
pub fn overload_disjoint(
  dom: &crate::declarations::Declarations,
  admitted: &crate::lib_type::LibType,
  other: &crate::lib_type::LibType,
) -> bool {
  let primitive = |ty: &crate::lib_type::LibType| {
    matches!(
      ty,
      crate::lib_type::LibType::Keyword(
        crate::keyword::Keyword::String
          | crate::keyword::Keyword::Number
          | crate::keyword::Keyword::Boolean
      )
    )
  };
  if primitive(admitted) && primitive(other) {
    return admitted != other;
  }
  let (
    crate::lib_type::LibType::Reference {
      name: base,
      arguments: a,
    },
    crate::lib_type::LibType::Reference {
      name: competing,
      arguments: b,
    },
  ) = (admitted, other)
  else {
    return false;
  };
  if !a.is_empty()
    || !b.is_empty()
    || !dom.constructors.contains_key(base)
    || !dom.constructors.contains_key(competing)
  {
    return false;
  }
  // Neither discriminator belongs to Object.prototype. A distinct nominal name alone proves
  // nothing about a TypeScript structural type.
  let witness = match (base.as_str(), competing.as_str()) {
    ("AudioNode", "AudioParam") => "automationRate",
    ("AudioParam", "AudioNode") => "numberOfInputs",
    _ => return false,
  };
  let required =
    crate::find_member::find_member(dom, competing, witness).is_some_and(|(_, members)| {
      members.iter().any(|m| {
        matches!(
          m.kind,
          crate::member_kind::MemberKind::ReadonlyProperty {
            optional: false,
            ..
          } | crate::member_kind::MemberKind::WritableProperty {
            optional: false,
            ..
          }
        )
      })
    });
  required
    && dom.interfaces.contains_key(base)
    && dom.interfaces.keys().all(|name| {
      let ancestors = crate::ancestors::ancestors(dom, name);
      (name != base && !ancestors.contains(base))
        || (ancestors
          .iter()
          .all(|parent| dom.interfaces.contains_key(parent))
          && crate::find_member::find_member(dom, name, witness).is_none())
    })
}
