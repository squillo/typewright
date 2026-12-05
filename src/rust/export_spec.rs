//! `ExportSpec`: an export's name and its function type, read from its `ModuleExport`.
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(PRD-875-EXT 16-module-contract, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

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
      ty: <X::Signature as crate::rust::export_signature::ExportSignature>::function_type(),
    }
  }

  /// The exported name.
  pub fn name(&self) -> &'static str {
    self.name
  }

  /// The function type, or `None` when a part has no spelling.
  pub fn ty(&self) -> std::option::Option<&crate::domain::ts_module::types::TsType> {
    self.ty.as_ref()
  }

  /// `(labels…) => R` over `params`, or `None` when any part has no spelling.
  pub(crate) fn function_of(
    params: std::vec::Vec<(
      &'static str,
      std::option::Option<crate::domain::ts_module::types::TsType>,
    )>,
    returns: std::option::Option<crate::domain::ts_module::types::TsType>,
  ) -> std::option::Option<crate::domain::ts_module::types::TsType> {
    let mut spelled = std::vec::Vec::new();
    for (label, ty) in params {
      spelled.push((
        crate::domain::js_literal::js_ident::JsIdent::fixed(label),
        ty?,
      ));
    }
    std::option::Option::Some(crate::domain::ts_module::types::TsType::function(
      spelled, returns?,
    ))
  }
}
