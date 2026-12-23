//! `StateShape`: a state record's fields, in declaration order: each one's name, marker and TypeScript spelling.
//!
//! The record is spelled as the object type of its fields, `{ url: string; label: string | null; ... }` (the owner's
//! keyed-record ruling "Object type", from one value type to one per field). A field of a decoded record, `Data<R>`
//! or `Data<R> | null`, is spelled by its interface's name, which the script declares itself; so the shape keeps
//! the declarations such a name needs, which the door that annotates the record registers (`Block::state`, an arrow's
//! parameter, a record, map or set), and a record that holds one has no plain spelling (`State::ts_type`), so an
//! unannotated `const` of it is left to TypeScript's inference. Every marker is spelled, so no field is refused for
//! its type.
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `field` reads the marker's `Ty::spelling`, in every build, so no field is refused as `Unannotatable`; `spelling`, appended last, once for each build: the record's spelling, with the declarations it names when `serde-trace` is on; the doc says so.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `plain_type` removed: `State`'s `ts_type` is made from its `spelling`, as every marker's is.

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
  /// object literal would take as its prototype; the refusal of the marker's spelling (a decoded record's trace).
  /// Every marker is spelled (the owner's ruling "Spell all (Recommended)"), so no field is refused for its type.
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
    let spelled = <F as crate::rust::ty::Ty>::spelling()?;
    #[cfg(feature = "serde-trace")]
    self.needs.extend(spelled.needs().iter().cloned());
    self
      .members
      .push(crate::domain::ts_module::type_member::TypeMember::required(
        member,
        spelled.into_type(),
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

  /// The script-local declarations the fields' spelling names.
  #[cfg(feature = "serde-trace")]
  pub(crate) fn needs(&self) -> std::vec::Vec<crate::rust::serde_trace::local_data::LocalData> {
    self.needs.clone()
  }

  /// The object type of the fields, with the script-local declarations it names: `State`'s `Ty::spelling`.
  #[cfg(feature = "serde-trace")]
  pub(crate) fn spelling(&self) -> crate::rust::spelling::Spelling {
    crate::rust::spelling::Spelling::local(self.ts_type(), self.needs())
  }

  /// The object type of the fields, which name no declaration of the script's own without `serde-trace`.
  #[cfg(not(feature = "serde-trace"))]
  pub(crate) fn spelling(&self) -> crate::rust::spelling::Spelling {
    crate::rust::spelling::Spelling::plain(self.ts_type())
  }
}
