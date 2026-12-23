//! `ExportSpec`: an export's name and its function type, read from its `ModuleExport`.
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `of` reads the signature's own `ts_type`, since every function marker is spelled; `function_of` removed with `ExportSignature::function_type`; `ty`'s doc says when it is `None`; `member`, appended last: the export's name and type, or the backstop's refusal of a bypassed seal, which `Namespace` and `contract_declaration` share.

/// An export's name and function type.
#[derive(Debug, Clone, PartialEq)]
pub struct ExportSpec {
  name: &'static str,
  ty: std::option::Option<crate::domain::ts_module::types::TsType>,
}

impl ExportSpec {
  /// The spec of `X`.
  pub fn of<X: crate::rust::module_export::ModuleExport>() -> ExportSpec {
    ExportSpec {
      name: X::NAME,
      ty: <X::Signature as crate::rust::ty::Ty>::ts_type(),
    }
  }

  /// The exported name.
  pub fn name(&self) -> &'static str {
    self.name
  }

  /// The function type. `None` only for a signature that names a decoded record's interface, which `module_export!`
  /// refuses at `cargo check`: only a `ModuleExport` whose seal was bypassed through `__private` has one.
  pub fn ty(&self) -> std::option::Option<&crate::domain::ts_module::types::TsType> {
    self.ty.as_ref()
  }

  /// The export as a member of its namespace's object type: its name and its function type.
  ///
  /// # Errors
  ///
  /// What `module_export!` refuses at `cargo check`, which only a `ModuleExport` whose seal was bypassed through
  /// `__private` reaches, the backstop of that bypass: the identifier area's refusal of a name that is not a member
  /// name, and `Data` for a signature that names a decoded record's interface, which only the script that declares the
  /// record can spell.
  pub(crate) fn member(
    &self,
  ) -> std::result::Result<
    (
      crate::domain::ts_module::member_name::MemberName,
      crate::domain::ts_module::types::TsType,
    ),
    crate::error::build_error::BuildError,
  > {
    let name = crate::domain::ts_module::member_name::MemberName::new(self.name)?;
    let ty = self.ty.clone().ok_or_else(|| crate::error::build_error::BuildError::Data {
      rust: std::string::String::from(self.name),
      reason: std::string::String::from(
        "the export's signature names a decoded record's interface, which only the script that declares the record \
         can spell: declare the export with `module_export!`, which refuses it",
      ),
    })?;
    std::result::Result::Ok((name, ty))
  }
}
