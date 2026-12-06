//! The Rust type of a consumer-declared global determines its ambient annotation.
//!
//! Revision History
//! - 2026-11-28T21:05:19Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): NEW. Typed value and unary function contracts.
//! - 2026-11-29T17:31:17Z @AI(typewright-v1 foreign function arity, on the owner's ruling "Fn0 to Fn3 (Recommended)"): Derive nullary, binary and ternary host signatures from their markers.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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

  fn declare_function<R: crate::rust::ty::Ty>(
    name: &str,
    environments: &[crate::domain::environment::target_environment::Environment],
    parameters: impl std::iter::IntoIterator<
      Item = (&'static str, crate::domain::ts_module::types::TsType),
    >,
  ) -> std::result::Result<Self, crate::error::build_error::BuildError> {
    let params = parameters
      .into_iter()
      .map(|(label, ty)| {
        (
          crate::domain::js_literal::js_ident::JsIdent::fixed(label),
          ty,
        )
      })
      .collect();
    let signature =
      crate::domain::ts_module::types::TsType::function(params, Self::annotation::<R>(name)?);
    Self::new(name, signature, environments)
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

impl<R: crate::rust::ty::Ty> ForeignGlobal<crate::rust::fn0::Fn0<R>> {
  /// Declares a host function of no arguments with the given result type.
  pub fn function0(
    name: &str,
    environments: &[crate::domain::environment::target_environment::Environment],
  ) -> std::result::Result<Self, crate::error::build_error::BuildError> {
    Self::declare_function::<R>(name, environments, [])
  }
}

impl<A: crate::rust::ty::Ty, B: crate::rust::ty::Ty, R: crate::rust::ty::Ty>
  ForeignGlobal<crate::rust::fn2::Fn2<A, B, R>>
{
  /// Declares a host function of two arguments with the given result type.
  pub fn function2(
    name: &str,
    environments: &[crate::domain::environment::target_environment::Environment],
  ) -> std::result::Result<Self, crate::error::build_error::BuildError> {
    Self::declare_function::<R>(
      name,
      environments,
      [
        ("a", Self::annotation::<A>(name)?),
        ("b", Self::annotation::<B>(name)?),
      ],
    )
  }
}

impl<A: crate::rust::ty::Ty, B: crate::rust::ty::Ty, C: crate::rust::ty::Ty, R: crate::rust::ty::Ty>
  ForeignGlobal<crate::rust::fn3::Fn3<A, B, C, R>>
{
  /// Declares a host function of three arguments with the given result type.
  pub fn function3(
    name: &str,
    environments: &[crate::domain::environment::target_environment::Environment],
  ) -> std::result::Result<Self, crate::error::build_error::BuildError> {
    Self::declare_function::<R>(
      name,
      environments,
      [
        ("a", Self::annotation::<A>(name)?),
        ("b", Self::annotation::<B>(name)?),
        ("c", Self::annotation::<C>(name)?),
      ],
    )
  }
}
