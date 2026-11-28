//! The Rust type of a consumer-declared global determines its ambient annotation.
//!
//! Revision History
//! - 2026-11-28T21:05:19Z @AI(PRD-875-EXT CRIT-1, on Scott's ruling "we NEVER hardcord a vendor into typewright"): NEW. Typed value and unary function contracts.

/// A host contract. Only constructors that derive the TypeScript annotation can mint a typed handle.
#[derive(Debug)]
pub struct ForeignGlobal<T: crate::rust::ty::Ty> {
  pub(crate) declaration: crate::domain::ts_module::decl::ForeignDecl,
  marker: std::marker::PhantomData<T>,
}

impl<T: crate::rust::ty::Ty> ForeignGlobal<T> {
  /// Declares a value whose type has a TypeScript spelling.
  pub fn value(
    name: &str,
    environments: &[crate::domain::environment::target_environment::Environment],
  ) -> std::result::Result<Self, crate::error::build_error::BuildError> {
    Self::new(name, Self::annotation::<T>(name)?, environments)
  }

  fn annotation<U: crate::rust::ty::Ty>(
    name: &str,
  ) -> std::result::Result<
    crate::domain::ts_module::types::TsType,
    crate::error::build_error::BuildError,
  > {
    U::ts_type().ok_or_else(|| crate::error::build_error::BuildError::Unannotatable {
      ident: name.to_owned(),
    })
  }

  fn new(
    name: &str,
    ty: crate::domain::ts_module::types::TsType,
    environments: &[crate::domain::environment::target_environment::Environment],
  ) -> std::result::Result<Self, crate::error::build_error::BuildError> {
    let declaration = crate::domain::ts_module::decl::ForeignDecl::new(name, ty, environments)?;
    for &environment in environments {
      crate::domain::environment::audit::ty(declaration.ty(), environment).map_err(|reason| {
        crate::error::build_error::BuildError::ForeignAnnotation {
          ident: name.to_owned(),
          reason,
        }
      })?;
    }
    Ok(Self {
      declaration,
      marker: std::marker::PhantomData,
    })
  }
}

impl<A: crate::rust::ty::Ty, R: crate::rust::ty::Ty> ForeignGlobal<crate::rust::fn1::Fn1<A, R>> {
  /// Declares a function of one argument. The parameter and return annotations come from its two markers.
  pub fn function(
    name: &str,
    environments: &[crate::domain::environment::target_environment::Environment],
  ) -> std::result::Result<Self, crate::error::build_error::BuildError> {
    Self::new(
      name,
      crate::domain::ts_module::types::TsType::FunctionOf {
        params: std::vec![(
          crate::domain::js_literal::js_ident::JsIdent::fixed("arg"),
          Self::annotation::<A>(name)?
        )],
        returns: std::boxed::Box::new(Self::annotation::<R>(name)?),
      },
      environments,
    )
  }
}
