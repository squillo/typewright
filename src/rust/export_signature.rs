//! `ExportSignature`: the function markers a module export may have, `Fn0` to `Fn3`, and the TypeScript function
//! type each spells (`(a: A, b: B) => R`), for the namespace type `Namespace<C>`. Sealed through `Ty`.
//!
//! Revision History
//! - 2026-12-05T09:37:26Z @AI(PRD-875-EXT 16-module-contract, on Scott's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.

/// A function marker a module export may have.
pub trait ExportSignature: crate::rust::ty::Ty {
  /// `(a: A, …) => R`, or `None` when a parameter or the result has no spelling.
  fn function_type() -> std::option::Option<crate::domain::ts_module::types::TsType>;
}

impl<R: crate::rust::ty::Ty> ExportSignature for crate::rust::fn0::Fn0<R> {
  fn function_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    crate::rust::export_spec::ExportSpec::function_of(std::vec::Vec::new(), R::ts_type())
  }
}

impl<A: crate::rust::ty::Ty, R: crate::rust::ty::Ty> ExportSignature
  for crate::rust::fn1::Fn1<A, R>
{
  fn function_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    crate::rust::export_spec::ExportSpec::function_of(std::vec![("a", A::ts_type())], R::ts_type())
  }
}

impl<A: crate::rust::ty::Ty, B: crate::rust::ty::Ty, R: crate::rust::ty::Ty> ExportSignature
  for crate::rust::fn2::Fn2<A, B, R>
{
  fn function_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    crate::rust::export_spec::ExportSpec::function_of(
      std::vec![("a", A::ts_type()), ("b", B::ts_type())],
      R::ts_type(),
    )
  }
}

impl<A: crate::rust::ty::Ty, B: crate::rust::ty::Ty, C: crate::rust::ty::Ty, R: crate::rust::ty::Ty>
  ExportSignature for crate::rust::fn3::Fn3<A, B, C, R>
{
  fn function_type() -> std::option::Option<crate::domain::ts_module::types::TsType> {
    crate::rust::export_spec::ExportSpec::function_of(
      std::vec![
        ("a", A::ts_type()),
        ("b", B::ts_type()),
        ("c", C::ts_type())
      ],
      R::ts_type(),
    )
  }
}
