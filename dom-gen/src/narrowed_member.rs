//! `narrowed_member`: the type a listed dictionary member's setter takes in place of a union no rule maps.
//!
//! `EffectTiming`'s `duration` is `number | CSSNumericValue | string`: milliseconds, a CSS time, or `'auto'`. No
//! rule maps the union, so no options dictionary could carry a duration. Its setter takes a number of milliseconds
//! only (the owner's ruling "Generated, with duration (Recommended)"), which is sound for a setter: every number is a
//! duration lib's member takes. Only a setter is narrowed, never a read.
//!
//! Revision History
//! - 2026-12-28T17:35:44Z @AI(typewright-v1 0.2.0 overlay animate, on the owner's ruling "Generated, with duration (Recommended)"): NEW.

/// The type the setter of the dictionary member `key`, of lib type `ty`, takes in its place, if it is listed.
pub fn narrowed_member(
  key: &str,
  ty: &crate::lib_type::LibType,
) -> std::option::Option<crate::lib_type::LibType> {
  let number = crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Number);
  let duration = crate::lib_type::LibType::Union(std::vec![
    number.clone(),
    crate::lib_type::LibType::Reference {
      name: std::string::String::from("CSSNumericValue"),
      arguments: std::vec::Vec::new(),
    },
    crate::lib_type::LibType::Keyword(crate::keyword::Keyword::String),
  ]);
  (key == "duration"
    && crate::normalize_type::normalize_type(ty)
      == crate::normalize_type::normalize_type(&duration))
  .then_some(number)
}

#[cfg(test)]
mod tests {
  fn ty(source: &str) -> crate::lib_type::LibType {
    match crate::parse_declarations::parse_declarations(&std::format!("type X = {source};\n")) {
      std::result::Result::Ok(dom) => dom.type_aliases["X"].ty.clone(),
      std::result::Result::Err(error) => std::panic!("{source}: {error}"),
    }
  }

  #[test]
  fn an_effect_timing_duration_is_set_as_a_number_and_nothing_else_is_narrowed() {
    // Test: `duration` of `number | CSSNumericValue | string`, in either order, is set as a `number`; `duration` of
    // `number | string` (`OptionalEffectTiming`'s) and another key of the same union are not narrowed.
    // Justification: the narrowing is sound for the setter the owner ruled; narrowing another member would generate a
    // setter nobody ruled, and an options dictionary without it could not carry a duration.
    let number = std::option::Option::Some(crate::lib_type::LibType::Keyword(
      crate::keyword::Keyword::Number,
    ));
    std::assert_eq!(
      super::narrowed_member("duration", &ty("number | CSSNumericValue | string")),
      number
    );
    std::assert_eq!(
      super::narrowed_member("duration", &ty("string | CSSNumericValue | number")),
      number
    );
    std::assert_eq!(
      super::narrowed_member("duration", &ty("number | string")),
      std::option::Option::None
    );
    std::assert_eq!(
      super::narrowed_member("delay", &ty("number | CSSNumericValue | string")),
      std::option::Option::None
    );
  }
}
