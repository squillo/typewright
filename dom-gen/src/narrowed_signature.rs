//! `narrowed_signature`: a lib.dom signature with each listed parameter narrowed to one arm of its union.
//!
//! A parameter whose union no rule maps leaves its member ungenerated. A listed parameter keeps one arm, which is
//! sound for a parameter: every argument the narrowed member takes, lib's member takes. One is listed (the owner's
//! ruling "Generated, with duration (Recommended)"): `Animatable.animate`'s `keyframes`, `Keyframe[] |
//! PropertyIndexedKeyframes | null`, keeps its `Keyframe[]` arm, the array of typed keyframes the owner ruled. A
//! return or a property is never narrowed: a narrowed read would promise less than lib's value may hold.
//!
//! Revision History
//! - 2026-12-28T17:35:44Z @AI(typewright-v1 0.2.0 overlay animate, on the owner's ruling "Generated, with duration (Recommended)"): NEW.

/// `signature`, of the member `name` of `owner`, with each listed parameter narrowed to its listed arm.
pub fn narrowed_signature(
  owner: &str,
  name: &str,
  signature: &crate::signature::Signature,
) -> crate::signature::Signature {
  let mut narrowed = signature.clone();
  if owner == "Animatable"
    && name == "animate"
    && let std::option::Option::Some(keyframes) = narrowed.parameters.first_mut()
    && let crate::lib_type::LibType::Union(arms) = &keyframes.ty
    && let std::option::Option::Some(array) = arms
      .iter()
      .find(|arm| std::matches!(arm, crate::lib_type::LibType::Array(_)))
  {
    keyframes.ty = array.clone();
  }
  narrowed
}

#[cfg(test)]
mod tests {
  fn signature(source: &str, owner: &str) -> crate::signature::Signature {
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    match &dom.interfaces[owner].members[0].kind {
      crate::member_kind::MemberKind::Method { signature, .. } => signature.clone(),
      other => std::panic!("{other:?}"),
    }
  }

  #[test]
  fn animates_keyframes_keep_their_array_arm_and_nothing_else_is_narrowed() {
    // Test: `Animatable.animate`'s first parameter keeps `Keyframe[]` of `Keyframe[] | PropertyIndexedKeyframes |
    // null` and its `options` is untouched; the same signature on another owner, or another member of
    // `Animatable`, is unchanged.
    // Justification: the narrowing is sound only for the parameter the owner ruled; narrowing another member's
    // parameter would generate a member nobody ruled, and dropping the array arm would leave `animate` ungenerated.
    let source = |owner: &str, member: &str| {
      std::format!(
        "interface {owner} {{ {member}(keyframes: Keyframe[] | PropertyIndexedKeyframes | null, options?: number): Animation; }}\n"
      )
    };
    let animate = signature(&source("Animatable", "animate"), "Animatable");
    let narrowed = super::narrowed_signature("Animatable", "animate", &animate);
    std::assert_eq!(
      crate::render_type::render_type(&narrowed.parameters[0].ty),
      "Keyframe[]"
    );
    std::assert_eq!(narrowed.parameters[1], animate.parameters[1]);
    std::assert_eq!(narrowed.returns, animate.returns);
    let other = signature(&source("KeyframeEffect", "animate"), "KeyframeEffect");
    std::assert_eq!(
      super::narrowed_signature("KeyframeEffect", "animate", &other),
      other
    );
    let renamed = signature(&source("Animatable", "setKeyframes"), "Animatable");
    std::assert_eq!(
      super::narrowed_signature("Animatable", "setKeyframes", &renamed),
      renamed
    );
  }
}
