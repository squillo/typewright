//! `DataVariant`: one variant of an enum of the data model, externally tagged.
//!
//! A unit variant is the text the wire carries for it (a Rust variant's serde name, an N Lang variant's type path
//! `<$::E::v>`), spelled as that string's literal type. A newtype variant, one payload, is an object whose one key
//! is its tag, `{ Tag: T }`, which is how serde (and N Lang, n_dm D32) writes it. A variant of two or more fields
//! is not in the model yet.
//!
//! Revision History
//! - 2026-11-19T13:51:00Z @AI(PRD-875-EXT, the data model, on Scott's ruling "One Rust-semantic core"): NEW.

/// A variant of an enum of the data model.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DataVariant {
  /// A variant with no payload, by the text the wire carries for it.
  Unit(std::string::String),
  /// A variant with one payload: its tag and the payload's type.
  Newtype(
    crate::domain::ts_module::member_name::MemberName,
    crate::domain::data_model::data_type::DataType,
  ),
}

impl DataVariant {
  /// The text the wire tells this variant by: a unit variant's text, a newtype variant's tag.
  pub fn wire(&self) -> &str {
    match self {
      DataVariant::Unit(text) => text,
      DataVariant::Newtype(tag, _) => tag.as_str(),
    }
  }

  /// The TypeScript type of this variant on the wire.
  pub(crate) fn ts_type(
    &self,
  ) -> std::result::Result<
    crate::domain::ts_module::types::TsType,
    crate::error::data_model_error::DataModelError,
  > {
    std::result::Result::Ok(match self {
      DataVariant::Unit(text) => {
        crate::domain::ts_module::types::TsType::StringLiteral(text.clone())
      }
      DataVariant::Newtype(tag, payload) => {
        crate::domain::ts_module::types::TsType::object(std::vec![
          crate::domain::ts_module::type_member::TypeMember::required(
            tag.clone(),
            payload.ts_type()?
          )
        ])
      }
    })
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_unit_variant_is_its_text_and_a_newtype_variant_its_tag_object() {
    // Test: the unit variant `<$::E::v>` is the literal type `'<$::E::v>'` and is told apart by that text; the
    // newtype variant `Custom(String)` is `{ Custom: string }` and is told apart by `Custom`.
    // Justification: external tagging writes a unit variant as its text and a newtype variant as a one-key object;
    // the type must be what the wire holds, and the duplicate check reads `wire`.
    let unit = super::DataVariant::Unit(std::string::String::from("<$::E::v>"));
    std::assert_eq!(unit.wire(), "<$::E::v>");
    std::assert_eq!(
      unit.ts_type(),
      std::result::Result::Ok(crate::domain::ts_module::types::TsType::StringLiteral(
        std::string::String::from("<$::E::v>")
      ))
    );
    let tag =
      crate::domain::ts_module::member_name::MemberName::new("Custom").expect("a member name");
    let newtype = super::DataVariant::Newtype(
      tag.clone(),
      crate::domain::data_model::data_type::DataType::Scalar(
        crate::domain::data_model::scalar::Scalar::Str,
      ),
    );
    std::assert_eq!(newtype.wire(), "Custom");
    std::assert_eq!(
      newtype.ts_type(),
      std::result::Result::Ok(crate::domain::ts_module::types::TsType::object(std::vec![
        crate::domain::ts_module::type_member::TypeMember::required(
          tag,
          crate::domain::ts_module::types::TsType::String
        )
      ]))
    );
  }

  #[test]
  fn a_newtype_payload_refusal_reaches_the_reader() {
    // Test: a newtype variant whose payload is an empty closed set is refused.
    // Justification: the payload maps with `?`; dropping the refusal would print a type the declaration lacks.
    std::assert_eq!(
      super::DataVariant::Newtype(
        crate::domain::ts_module::member_name::MemberName::new("Tag").expect("a member name"),
        crate::domain::data_model::data_type::DataType::OneOf(std::vec::Vec::new()),
      )
      .ts_type(),
      std::result::Result::Err(crate::error::data_model_error::DataModelError::EmptyOneOf)
    );
  }
}
