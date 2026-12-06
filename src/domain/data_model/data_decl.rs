//! `DataDecl`: one named declaration of the data model, and its one TypeScript declaration.
//!
//! `module_item` is the one place a declaration becomes TypeScript, and the one place it is checked: a record is
//! `export interface N { … }` (two fields with one name are refused by the one interface check,
//! `InterfaceDecl::new`); an enum is `export type N = …;`, a union of its variants in their order, refused when it
//! has no variant or two written alike; an alias is `export type N = T;`. Every member of a record is required: an
//! optional field is an `Option`, which the wire writes as `null`, so its type is `T | null`.
//!
//! Revision History
//! - 2026-11-19T13:51:00Z @AI(typewright-v1, the data model, on the owner's ruling "One Rust-semantic core"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A named declaration of the data model.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DataDecl {
  /// The declared name.
  pub name: crate::domain::ts_module::type_name::TypeName,
  /// What the declaration is.
  pub shape: crate::domain::data_model::data_shape::DataShape,
}

impl DataDecl {
  /// The declaration `name` of shape `shape`.
  pub fn new(
    name: crate::domain::ts_module::type_name::TypeName,
    shape: crate::domain::data_model::data_shape::DataShape,
  ) -> DataDecl {
    DataDecl { name, shape }
  }

  /// The TypeScript declaration of this declaration, exported; refused as the module's documentation says.
  pub fn module_item(
    &self,
  ) -> std::result::Result<
    crate::domain::ts_module::module_item::ModuleItem,
    crate::error::data_model_error::DataModelError,
  > {
    std::result::Result::Ok(match &self.shape {
      crate::domain::data_model::data_shape::DataShape::Record(fields) => {
        let mut members = std::vec::Vec::with_capacity(fields.len());
        for field in fields {
          members.push(crate::domain::ts_module::type_member::TypeMember::required(
            field.name.clone(),
            field.ty.ts_type()?,
          ));
        }
        crate::domain::ts_module::module_item::ModuleItem::ExportInterface(
          crate::domain::ts_module::interface_decl::InterfaceDecl::new(self.name.clone(), members)?,
        )
      }
      crate::domain::data_model::data_shape::DataShape::Enum(variants) => {
        let mut members = std::vec::Vec::with_capacity(variants.len());
        for (index, variant) in variants.iter().enumerate() {
          if variants[..index]
            .iter()
            .any(|earlier| earlier.wire() == variant.wire())
          {
            return std::result::Result::Err(
              crate::error::data_model_error::DataModelError::DuplicateVariant {
                name: std::string::String::from(self.name.ident().as_str()),
                wire: std::string::String::from(variant.wire()),
              },
            );
          }
          members.push(variant.ts_type()?);
        }
        let union = crate::domain::data_model::union_of::union_of(members).ok_or_else(|| {
          crate::error::data_model_error::DataModelError::EmptyEnum {
            name: std::string::String::from(self.name.ident().as_str()),
          }
        })?;
        crate::domain::ts_module::module_item::ModuleItem::ExportTypeAlias(
          crate::domain::ts_module::type_alias_decl::TypeAliasDecl::new(self.name.clone(), union),
        )
      }
      crate::domain::data_model::data_shape::DataShape::Alias(aliased) => {
        crate::domain::ts_module::module_item::ModuleItem::ExportTypeAlias(
          crate::domain::ts_module::type_alias_decl::TypeAliasDecl::new(
            self.name.clone(),
            aliased.ts_type()?,
          ),
        )
      }
    })
  }
}

#[cfg(test)]
mod tests {
  type DataType = crate::domain::data_model::data_type::DataType;
  type DataShape = crate::domain::data_model::data_shape::DataShape;
  type Refusal = crate::error::data_model_error::DataModelError;

  fn name(text: &str) -> crate::domain::ts_module::type_name::TypeName {
    crate::domain::ts_module::type_name::TypeName::new(
      crate::domain::js_literal::js_ident::JsIdent::new(text).expect("an identifier"),
    )
    .expect("a type name")
  }

  fn member(text: &str) -> crate::domain::ts_module::member_name::MemberName {
    crate::domain::ts_module::member_name::MemberName::new(text).expect("a member name")
  }

  fn text() -> DataType {
    DataType::Scalar(crate::domain::data_model::scalar::Scalar::Str)
  }

  fn unit(text: &str) -> crate::domain::data_model::data_variant::DataVariant {
    crate::domain::data_model::data_variant::DataVariant::Unit(std::string::String::from(text))
  }

  #[test]
  fn a_record_is_an_interface_of_required_members_in_order() {
    // Test: a record of `id: string` then `note: Option<string>` is `interface Run { id: string; note: string |
    // null }`, both members required, in the declared order.
    // Justification: an optional field is written `null` on the wire, not left out, so `note?:` would describe a
    // value the wire never holds; the order is the declaration's (a reader compares it with the source).
    let record = super::DataDecl::new(
      name("Run"),
      DataShape::Record(std::vec![
        crate::domain::data_model::data_field::DataField::new(member("id"), text()),
        crate::domain::data_model::data_field::DataField::new(
          member("note"),
          DataType::option(text())
        ),
      ]),
    );
    let expected = crate::domain::ts_module::interface_decl::InterfaceDecl::new(
      name("Run"),
      std::vec![
        crate::domain::ts_module::type_member::TypeMember::required(
          member("id"),
          crate::domain::ts_module::types::TsType::String
        ),
        crate::domain::ts_module::type_member::TypeMember::required(
          member("note"),
          crate::domain::ts_module::types::TsType::String.or_null()
        ),
      ],
    )
    .expect("distinct members");
    std::assert_eq!(
      record.module_item(),
      std::result::Result::Ok(
        crate::domain::ts_module::module_item::ModuleItem::ExportInterface(expected)
      )
    );
  }

  #[test]
  fn a_record_refuses_two_fields_with_one_name_through_the_interface_check() {
    // Test: a record with two fields named `id` is refused as `Print(DuplicateTypeMember { name: "id" })`.
    // Justification: the interface check is the one duplicate check; the data model carries its verdict through
    // rather than keeping a second one.
    let record = super::DataDecl::new(
      name("Run"),
      DataShape::Record(std::vec![
        crate::domain::data_model::data_field::DataField::new(member("id"), text()),
        crate::domain::data_model::data_field::DataField::new(member("id"), text()),
      ]),
    );
    std::assert_eq!(
      record.module_item(),
      std::result::Result::Err(Refusal::Print(
        crate::error::print_error::PrintError::DuplicateTypeMember {
          name: std::string::String::from("id")
        }
      ))
    );
  }

  #[test]
  fn an_enum_is_a_union_of_its_variants_in_order() {
    // Test: an enum of `Busy`, then `Custom(string)`, then `Idle` is `type State = 'Busy' | { Custom: string } |
    // 'Idle'`.
    // Justification: external tagging; the union keeps the declared order, because a reader compares it with the
    // source and the digest reads it in order.
    let decl = super::DataDecl::new(
      name("State"),
      DataShape::Enum(std::vec![
        unit("Busy"),
        crate::domain::data_model::data_variant::DataVariant::Newtype(member("Custom"), text()),
        unit("Idle"),
      ]),
    );
    let literal = |text: &str| {
      crate::domain::ts_module::types::TsType::StringLiteral(std::string::String::from(text))
    };
    let custom = crate::domain::ts_module::types::TsType::object(std::vec![
      crate::domain::ts_module::type_member::TypeMember::required(
        member("Custom"),
        crate::domain::ts_module::types::TsType::String
      )
    ]);
    std::assert_eq!(
      decl.module_item(),
      std::result::Result::Ok(
        crate::domain::ts_module::module_item::ModuleItem::ExportTypeAlias(
          crate::domain::ts_module::type_alias_decl::TypeAliasDecl::new(
            name("State"),
            crate::domain::ts_module::types::TsType::union(
              literal("Busy"),
              crate::domain::ts_module::types::TsType::union(custom, literal("Idle"))
            )
          )
        )
      )
    );
  }

  #[test]
  fn an_enum_refuses_no_variant_and_two_written_alike() {
    // Test: an enum with no variant is `EmptyEnum`; one with a unit variant `X` and a newtype variant tagged `X`
    // is `DuplicateVariant { wire: "X" }`, at the second.
    // Justification: neither has a TypeScript spelling a reader could use: a union of nothing does not exist, and
    // two variants written alike cannot be told apart on the wire.
    std::assert_eq!(
      super::DataDecl::new(name("Never"), DataShape::Enum(std::vec::Vec::new())).module_item(),
      std::result::Result::Err(Refusal::EmptyEnum {
        name: std::string::String::from("Never")
      })
    );
    std::assert_eq!(
      super::DataDecl::new(
        name("Twice"),
        DataShape::Enum(std::vec![
          unit("X"),
          unit("Y"),
          crate::domain::data_model::data_variant::DataVariant::Newtype(member("X"), text()),
        ])
      )
      .module_item(),
      std::result::Result::Err(Refusal::DuplicateVariant {
        name: std::string::String::from("Twice"),
        wire: std::string::String::from("X")
      })
    );
  }

  #[test]
  fn an_alias_is_a_type_alias_of_its_type() {
    // Test: an alias of a map of strings is `type Tags = Record<string, string>`.
    // Justification: N Lang's named map and Rust's `type` alias lower here; the alias is the mapped type.
    std::assert_eq!(
      super::DataDecl::new(name("Tags"), DataShape::Alias(DataType::map(text()))).module_item(),
      std::result::Result::Ok(
        crate::domain::ts_module::module_item::ModuleItem::ExportTypeAlias(
          crate::domain::ts_module::type_alias_decl::TypeAliasDecl::new(
            name("Tags"),
            crate::domain::ts_module::types::TsType::record(
              crate::domain::ts_module::types::TsType::String
            )
          )
        )
      )
    );
  }

  #[test]
  fn a_refusal_inside_any_shape_reaches_the_reader() {
    // Test: an empty closed set as a record's field, an enum's payload or an alias is refused.
    // Justification: each shape maps its types with `?`; one that dropped the refusal would print a declaration the
    // source does not have.
    let empty = || DataType::OneOf(std::vec::Vec::new());
    for shape in [
      DataShape::Record(std::vec![
        crate::domain::data_model::data_field::DataField::new(member("a"), empty())
      ]),
      DataShape::Enum(std::vec![
        crate::domain::data_model::data_variant::DataVariant::Newtype(member("A"), empty())
      ]),
      DataShape::Alias(empty()),
    ] {
      std::assert_eq!(
        super::DataDecl::new(name("Bad"), shape.clone()).module_item(),
        std::result::Result::Err(Refusal::EmptyOneOf),
        "{shape:?}"
      );
    }
  }
}
