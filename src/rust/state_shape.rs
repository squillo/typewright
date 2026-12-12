//! `StateShape`: a state record's fields, in declaration order: each one's name, marker and TypeScript spelling.
//!
//! The record is spelled as the object type of its fields, `{ url: string; label: string | null; ... }` (the owner's
//! keyed-record ruling "Object type", from one value type to one per field). A field of a decoded record, `Data<R>`
//! or `Data<R> | null`, is spelled by its interface's name, which the script declares itself; so the shape keeps
//! the declarations such a name needs, which the door that annotates the record registers (`Block::state`, an arrow's
//! parameter), and a record that holds one has no spelling where nothing would register them (`State::ts_type`).
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.

/// A state record's fields, in declaration order.
pub struct StateShape {
  fields: std::vec::Vec<(std::string::String, std::any::TypeId)>,
  members: std::vec::Vec<crate::domain::ts_module::type_member::TypeMember>,
  #[cfg(feature = "serde-trace")]
  needs: std::vec::Vec<crate::rust::serde_trace::local_data::LocalData>,
}

impl StateShape {
  /// The shape `S` declares.
  ///
  /// # Errors
  ///
  /// Whatever `S::shape` refuses.
  pub(crate) fn of<S: crate::rust::state_decl::StateDecl>()
  -> std::result::Result<StateShape, crate::error::build_error::BuildError> {
    let mut shape = StateShape {
      fields: std::vec::Vec::new(),
      members: std::vec::Vec::new(),
      #[cfg(feature = "serde-trace")]
      needs: std::vec::Vec::new(),
    };
    S::shape(&mut shape)?;
    std::result::Result::Ok(shape)
  }

  /// Adds the field `name` of marker `F`.
  ///
  /// # Errors
  ///
  /// `DuplicateKey` for a name already added; the member-name check's refusal; `Print` for `__proto__`, which an
  /// object literal would take as its prototype; `Unannotatable` for a marker with no spelling, naming the field.
  pub fn field<F: crate::rust::ty::Ty>(
    &mut self,
    name: &str,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    if self.fields.iter().any(|(held, _)| held == name) {
      return std::result::Result::Err(crate::error::build_error::BuildError::DuplicateKey {
        key: std::string::String::from(name),
      });
    }
    let member = crate::domain::ts_module::member_name::MemberName::new(name)?;
    if name == "__proto__" {
      return std::result::Result::Err(crate::error::build_error::BuildError::Print(
        crate::error::print_error::PrintError::ProtoKey {
          entry: self.fields.len(),
        },
      ));
    }
    #[cfg(feature = "serde-trace")]
    let spelled = F::local_spelling()?;
    #[cfg(not(feature = "serde-trace"))]
    let spelled = F::ts_type().map(|ty| (ty, ()));
    let std::option::Option::Some((ty, _needs)) = spelled else {
      return std::result::Result::Err(crate::error::build_error::BuildError::Unannotatable {
        ident: std::string::String::from(name),
      });
    };
    #[cfg(feature = "serde-trace")]
    self.needs.extend(_needs);
    self
      .members
      .push(crate::domain::ts_module::type_member::TypeMember::required(
        member, ty,
      ));
    self
      .fields
      .push((std::string::String::from(name), std::any::TypeId::of::<F>()));
    std::result::Result::Ok(())
  }

  /// Whether the record has the field `name` of marker `F`.
  pub(crate) fn has<F: crate::rust::ty::Ty>(&self, name: &str) -> bool {
    self
      .fields
      .iter()
      .any(|(held, marker)| held == name && *marker == std::any::TypeId::of::<F>())
  }

  /// The fields' names and markers, in order.
  pub(crate) fn fields(&self) -> &[(std::string::String, std::any::TypeId)] {
    &self.fields
  }

  /// The object type of the fields.
  pub(crate) fn ts_type(&self) -> crate::domain::ts_module::types::TsType {
    crate::domain::ts_module::types::TsType::object(self.members.clone())
  }

  /// The object type of the fields, when it names no script-local declaration.
  pub(crate) fn plain_type(&self) -> std::option::Option<crate::domain::ts_module::types::TsType> {
    #[cfg(feature = "serde-trace")]
    if !self.needs.is_empty() {
      return std::option::Option::None;
    }
    std::option::Option::Some(self.ts_type())
  }

  /// The script-local declarations the fields' spelling names.
  #[cfg(feature = "serde-trace")]
  pub(crate) fn needs(&self) -> std::vec::Vec<crate::rust::serde_trace::local_data::LocalData> {
    self.needs.clone()
  }
}
