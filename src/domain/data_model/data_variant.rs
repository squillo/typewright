//! `DataVariant`: one variant of an enum of the data model, externally tagged.
//!
//! A unit variant is the text the wire carries for it (a Rust variant's serde name, an N Lang variant's type path
//! `<$::E::v>`), spelled as that string's literal type. A newtype variant, one payload, is an object whose one key
//! is its tag, `{ Tag: T }`, which is how serde (and N Lang, n_dm D32) writes it. A struct variant, named fields,
//! is an object whose one key is its tag and whose value is an object of the fields, `{ Tag: { a: T; b: U } }`,
//! which is how serde writes `Tag { a, b }`; two fields with one name are refused (`DuplicateVariantField`). A tuple
//! variant of two or more fields is not in the model yet.
//!
//! Revision History
//! - 2026-11-19T13:51:00Z @AI(typewright-v1, the data model, on the owner's ruling "One Rust-semantic core"): NEW.
//! - 2026-11-19T15:30:47Z @AI(typewright-v1, the data model, for the Rust front end on the owner's ruling "Trace its serde impl"): `Struct`, appended last: a variant with named fields, `{ Tag: { a: T } }`, as serde writes it (the a consumer lane's struct-like variants).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
  /// A variant with named fields: its tag and its fields, in order. Appended last.
  Struct(
    crate::domain::ts_module::member_name::MemberName,
    std::vec::Vec<crate::domain::data_model::data_field::DataField>,
  ),
}

impl DataVariant {
  /// The text the wire tells this variant by: a unit variant's text, a newtype or struct variant's tag.
  pub fn wire(&self) -> &str {
    match self {
      DataVariant::Unit(text) => text,
      DataVariant::Newtype(tag, _) => tag.as_str(),
      DataVariant::Struct(tag, _) => tag.as_str(),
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
      DataVariant::Struct(tag, fields) => {
        let mut members = std::vec::Vec::with_capacity(fields.len());
        for (index, field) in fields.iter().enumerate() {
          if fields[..index]
            .iter()
            .any(|earlier| earlier.name == field.name)
          {
            return std::result::Result::Err(
              crate::error::data_model_error::DataModelError::DuplicateVariantField {
                variant: std::string::String::from(tag.as_str()),
                field: std::string::String::from(field.name.as_str()),
              },
            );
          }
          members.push(crate::domain::ts_module::type_member::TypeMember::required(
            field.name.clone(),
            field.ty.ts_type()?,
          ));
        }
        crate::domain::ts_module::types::TsType::object(std::vec![
          crate::domain::ts_module::type_member::TypeMember::required(
            tag.clone(),
            crate::domain::ts_module::types::TsType::object(members)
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

  #[test]
  fn a_struct_variant_is_its_tag_holding_an_object_of_its_fields() {
    // Test: `NotFound { id: String, at: u32 }` is `{ NotFound: { id: string; at: number } }`, told apart by
    // `NotFound`; two fields named `id` are refused at the second, naming the variant and the field.
    // Justification: serde writes a struct variant as `{ "NotFound": { "id": …, "at": … } }`, so the type must nest
    // the fields under the tag, in order; two fields with one name are a duplicate member TypeScript refuses.
    let member = |text: &str| {
      crate::domain::ts_module::member_name::MemberName::new(text).expect("a member name")
    };
    let field = |name: &str, scalar: crate::domain::data_model::scalar::Scalar| {
      crate::domain::data_model::data_field::DataField::new(
        member(name),
        crate::domain::data_model::data_type::DataType::Scalar(scalar),
      )
    };
    let variant = super::DataVariant::Struct(
      member("NotFound"),
      std::vec![
        field("id", crate::domain::data_model::scalar::Scalar::Str),
        field("at", crate::domain::data_model::scalar::Scalar::U32),
      ],
    );
    std::assert_eq!(variant.wire(), "NotFound");
    std::assert_eq!(
      variant.ts_type(),
      std::result::Result::Ok(crate::domain::ts_module::types::TsType::object(std::vec![
        crate::domain::ts_module::type_member::TypeMember::required(
          member("NotFound"),
          crate::domain::ts_module::types::TsType::object(std::vec![
            crate::domain::ts_module::type_member::TypeMember::required(
              member("id"),
              crate::domain::ts_module::types::TsType::String
            ),
            crate::domain::ts_module::type_member::TypeMember::required(
              member("at"),
              crate::domain::ts_module::types::TsType::Number
            ),
          ])
        )
      ]))
    );
    std::assert_eq!(
      super::DataVariant::Struct(
        member("NotFound"),
        std::vec![
          field("id", crate::domain::data_model::scalar::Scalar::Str),
          field("at", crate::domain::data_model::scalar::Scalar::U32),
          field("id", crate::domain::data_model::scalar::Scalar::U8),
        ],
      )
      .ts_type(),
      std::result::Result::Err(
        crate::error::data_model_error::DataModelError::DuplicateVariantField {
          variant: std::string::String::from("NotFound"),
          field: std::string::String::from("id"),
        }
      )
    );
    std::assert_eq!(
      super::DataVariant::Struct(
        member("Bad"),
        std::vec![crate::domain::data_model::data_field::DataField::new(
          member("a"),
          crate::domain::data_model::data_type::DataType::OneOf(std::vec::Vec::new()),
        )],
      )
      .ts_type(),
      std::result::Result::Err(crate::error::data_model_error::DataModelError::EmptyOneOf)
    );
  }
}
