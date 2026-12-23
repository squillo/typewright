//! The Rust type of a consumer-declared global determines its ambient annotation, and the type of its places
//! determines where a script may read or call it.
//!
//! `ForeignGlobal<T, P>` declares a global of the host's whose annotation comes from `T` and whose places are `P`:
//! one place marker or a tuple of two to four different ones (`Places`). The declaration lists, and the annotation
//! audit checks, the environment of each place `P` names, in its order; a constructor takes the global's name alone.
//! Reading or calling it in a block whose place `P` does not include is a compile error through `Includes`, which
//! replaced `BuildError::ForeignGlobal` in 0.2.0 (census mechanism D).
//!
//! Revision History
//! - 2026-11-28T21:05:19Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): NEW. Typed value and unary function contracts.
//! - 2026-11-29T17:31:17Z @AI(typewright-v1 foreign function arity, on the owner's ruling "Fn0 to Fn3 (Recommended)"): Derive nullary, binary and ternary host signatures from their markers.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T02:17:55Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): `ForeignGlobal<T, P>`: its places are the type `P: Places`, whose environments the declaration and the annotation audit use, so every constructor drops its `&[Environment]` argument; module doc says where it is read.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): the one change the removal of `BuildError::Unannotatable` forces here: `annotation` refuses a type with no plain spelling, which is now only one that names a decoded record (`Data<R>`, or what holds one; its ambient declaration is deferred to the foreign-globals lane), as `Data` naming the type and the global, in place of `Unannotatable` naming the global; every other marker is spelled, so its declaration is made as before.

/// A host contract. Only constructors that derive the TypeScript annotation can mint a typed handle. `P` is the
/// places the host supplies the global in, one place marker or a tuple of different ones; `Block::foreign_read` and
/// the `Block::foreign_call*` methods take it only in a block whose place `P` includes.
#[derive(Debug)]
pub struct ForeignGlobal<T: crate::rust::ty::Ty, P: crate::rust::places::Places> {
  pub(crate) declaration: crate::domain::ts_module::decl::ForeignDecl,
  marker: std::marker::PhantomData<T>,
  places: std::marker::PhantomData<P>,
}

impl<T: crate::rust::ty::Ty, P: crate::rust::places::Places> ForeignGlobal<T, P> {
  /// Declares a value whose type has a TypeScript spelling.
  pub fn value(name: &str) -> std::result::Result<Self, crate::error::build_error::BuildError> {
    Self::new(name, Self::annotation::<T>(name)?)
  }

  fn annotation<U: crate::rust::ty::Ty>(
    name: &str,
  ) -> std::result::Result<
    crate::domain::ts_module::types::TsType,
    crate::error::build_error::BuildError,
  > {
    U::ts_type().ok_or_else(|| crate::error::build_error::BuildError::Data {
      rust: std::string::String::from(std::any::type_name::<U>()),
      reason: std::format!(
        "the global `{name}`'s type names a decoded record's interface, which an ambient declaration cannot spell"
      ),
    })
  }

  fn new(
    name: &str,
    ty: crate::domain::ts_module::types::TsType,
  ) -> std::result::Result<Self, crate::error::build_error::BuildError> {
    let environments = <P as crate::rust::places_seal::PlacesSeal>::ENVIRONMENTS;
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
      places: std::marker::PhantomData,
    })
  }

  fn declare_function<R: crate::rust::ty::Ty>(
    name: &str,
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
    Self::new(name, signature)
  }
}

impl<A: crate::rust::ty::Ty, R: crate::rust::ty::Ty, P: crate::rust::places::Places>
  ForeignGlobal<crate::rust::fn1::Fn1<A, R>, P>
{
  /// Declares a function of one argument. The parameter and return annotations come from its two markers.
  pub fn function(name: &str) -> std::result::Result<Self, crate::error::build_error::BuildError> {
    Self::new(
      name,
      crate::domain::ts_module::types::TsType::FunctionOf {
        params: std::vec![(
          crate::domain::js_literal::js_ident::JsIdent::fixed("arg"),
          Self::annotation::<A>(name)?
        )],
        returns: std::boxed::Box::new(Self::annotation::<R>(name)?),
      },
    )
  }
}

impl<R: crate::rust::ty::Ty, P: crate::rust::places::Places>
  ForeignGlobal<crate::rust::fn0::Fn0<R>, P>
{
  /// Declares a host function of no arguments with the given result type.
  pub fn function0(name: &str) -> std::result::Result<Self, crate::error::build_error::BuildError> {
    Self::declare_function::<R>(name, [])
  }
}

impl<
  A: crate::rust::ty::Ty,
  B: crate::rust::ty::Ty,
  R: crate::rust::ty::Ty,
  P: crate::rust::places::Places,
> ForeignGlobal<crate::rust::fn2::Fn2<A, B, R>, P>
{
  /// Declares a host function of two arguments with the given result type.
  pub fn function2(name: &str) -> std::result::Result<Self, crate::error::build_error::BuildError> {
    Self::declare_function::<R>(
      name,
      [
        ("a", Self::annotation::<A>(name)?),
        ("b", Self::annotation::<B>(name)?),
      ],
    )
  }
}

impl<
  A: crate::rust::ty::Ty,
  B: crate::rust::ty::Ty,
  C: crate::rust::ty::Ty,
  R: crate::rust::ty::Ty,
  P: crate::rust::places::Places,
> ForeignGlobal<crate::rust::fn3::Fn3<A, B, C, R>, P>
{
  /// Declares a host function of three arguments with the given result type.
  pub fn function3(name: &str) -> std::result::Result<Self, crate::error::build_error::BuildError> {
    Self::declare_function::<R>(
      name,
      [
        ("a", Self::annotation::<A>(name)?),
        ("b", Self::annotation::<B>(name)?),
        ("c", Self::annotation::<C>(name)?),
      ],
    )
  }
}
