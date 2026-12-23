//! `Block::annotation`: the one door every annotation the typed layer writes passes.
//!
//! Every marker is spelled (the owner's ruling "Spell all (Recommended)"), so no door refuses a type for having no
//! spelling. What a door still does with a spelling is here, once: it registers every declaration of the script's own
//! the spelling names (a decoded record's interface, behind `serde-trace`), so the annotation never names an
//! undeclared type, and it holds the name of every class the spelling queries (`typeof AbortSignal`), as a read of
//! that class does (`Scope::ambient`, the owner's ruling "Reserve read class names"), so no declaration of the
//! script's own can stand for the name the annotation queries.
//!
//! Revision History
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): NEW. `annotation` and `hold_classes`, which every annotating door calls in place of its own `Unannotatable` check.
//! - 2026-12-23T02:52:29Z @AI(typewright-v1 0.2.0 Phase C C merged onto TsRs NoBindings, on the owner's rulings "Spell all (Recommended)" and "Everywhere, bytes kept (Recommended)"): `hold_classes` holds no class for `TsType::Import`, which names a type another module exports and reads no DOM class.

impl<'s, 'b, R: crate::rust::ty::Ty, At: crate::rust::place::Place>
  crate::rust::block::Block<'s, 'b, R, At>
{
  /// The annotation `spelling` gives, once every declaration it names is registered and every class it queries is
  /// held.
  ///
  /// # Errors
  ///
  /// `Data` when a declaration it names conflicts with one the script already holds under that name; `Redeclared`
  /// when one of the script's own declarations holds the name of a class it queries.
  pub(crate) fn annotation(
    &mut self,
    spelling: crate::rust::spelling::Spelling,
  ) -> std::result::Result<
    crate::domain::ts_module::types::TsType,
    crate::error::build_error::BuildError,
  > {
    #[cfg(feature = "serde-trace")]
    for (root, decls) in spelling.needs() {
      self.scope.data.add(decls.clone(), root, false)?;
    }
    self.hold_classes(spelling.ty())?;
    std::result::Result::Ok(spelling.into_type())
  }

  /// Holds the name of every class `ty` queries (`typeof C`), as a read of the class does.
  ///
  /// # Errors
  ///
  /// `Redeclared` when one of the script's own declarations holds such a name.
  pub(crate) fn hold_classes(
    &mut self,
    ty: &crate::domain::ts_module::types::TsType,
  ) -> std::result::Result<(), crate::error::build_error::BuildError> {
    match ty {
      crate::domain::ts_module::types::TsType::TypeofClass(interface) => {
        self.scope.ambient(interface.text())?;
      }
      crate::domain::ts_module::types::TsType::Union(left, right) => {
        self.hold_classes(left)?;
        self.hold_classes(right)?;
      }
      crate::domain::ts_module::types::TsType::ArrayOf(inner)
      | crate::domain::ts_module::types::TsType::PromiseOf(inner)
      | crate::domain::ts_module::types::TsType::RecordOf(inner)
      | crate::domain::ts_module::types::TsType::ReadonlyArrayOf(inner) => {
        self.hold_classes(inner)?;
      }
      crate::domain::ts_module::types::TsType::FunctionOf { params, returns } => {
        for (_, param) in params {
          self.hold_classes(param)?;
        }
        self.hold_classes(returns)?;
      }
      crate::domain::ts_module::types::TsType::FunctionWithRest {
        params,
        rest,
        returns,
      } => {
        for (_, param) in params {
          self.hold_classes(param)?;
        }
        self.hold_classes(&rest.1)?;
        self.hold_classes(returns)?;
      }
      crate::domain::ts_module::types::TsType::ObjectOf(members) => {
        for member in members {
          self.hold_classes(&member.ty)?;
        }
      }
      crate::domain::ts_module::types::TsType::Generic(generic) => {
        for argument in generic.arguments() {
          self.hold_classes(argument)?;
        }
      }
      crate::domain::ts_module::types::TsType::DomOf(of) => {
        for argument in of.arguments() {
          self.hold_classes(argument)?;
        }
      }
      crate::domain::ts_module::types::TsType::Dom(_)
      | crate::domain::ts_module::types::TsType::Void
      | crate::domain::ts_module::types::TsType::Null
      | crate::domain::ts_module::types::TsType::String
      | crate::domain::ts_module::types::TsType::Number
      | crate::domain::ts_module::types::TsType::Boolean
      | crate::domain::ts_module::types::TsType::Undefined
      | crate::domain::ts_module::types::TsType::Unknown
      | crate::domain::ts_module::types::TsType::Any
      | crate::domain::ts_module::types::TsType::NodeListOf(_)
      | crate::domain::ts_module::types::TsType::Named(_)
      | crate::domain::ts_module::types::TsType::StringLiteral(_)
      | crate::domain::ts_module::types::TsType::BooleanLiteral(_)
      | crate::domain::ts_module::types::TsType::Lib(_)
      | crate::domain::ts_module::types::TsType::Qualified(_)
      | crate::domain::ts_module::types::TsType::Never
      | crate::domain::ts_module::types::TsType::TypeofGlobalThis
      | crate::domain::ts_module::types::TsType::Import { .. } => {}
    }
    std::result::Result::Ok(())
  }
}
