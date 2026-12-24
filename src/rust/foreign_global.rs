//! The Rust type of a consumer-declared global determines its ambient annotation, and the type of its places
//! determines where a script may read or call it.
//!
//! `ForeignGlobal<T, P>` declares a global of the host's whose annotation comes from `T` and whose places are `P`:
//! one place marker or a tuple of two to four different ones (`Places`). The declaration lists the environment of
//! each place `P` names, in its order; a constructor takes the global's name alone. Each constructor asks
//! `P: PlacesAdmit<T>`, so a type that names a decoded record, or, for a place with no DOM, a DOM interface that
//! lib.webworker.d.ts lacks, does not compile: in 0.2.0 that replaced the refusals `BuildError::Data` and
//! `BuildError::ForeignAnnotation` the constructors gave when the script was built (census mechanisms C and D). Both
//! run-time checks stay, the backstop of a state record or a module contract whose reach carrier was written by hand
//! through `__private`: `annotation` refuses a type with no plain annotation as `Data`, and `new` audits the
//! annotation in the environment of each place. Reading or calling the global in a block whose place `P` does not
//! include is a compile error through `Includes`, which replaced `BuildError::ForeignGlobal` in 0.2.0 (census
//! mechanism D).
//!
//! Revision History
//! - 2026-11-28T21:05:19Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): NEW. Typed value and unary function contracts.
//! - 2026-11-29T17:31:17Z @AI(typewright-v1 foreign function arity, on the owner's ruling "Fn0 to Fn3 (Recommended)"): Derive nullary, binary and ternary host signatures from their markers.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T02:17:55Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): `ForeignGlobal<T, P>`: its places are the type `P: Places`, whose environments the declaration and the annotation audit use, so every constructor drops its `&[Environment]` argument; module doc says where it is read.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): the one change the removal of `BuildError::Unannotatable` forces here: `annotation` refuses a type with no plain spelling, which is now only one that names a decoded record (`Data<R>`, or what holds one; its ambient declaration is deferred to the foreign-globals lane), as `Data` naming the type and the global, in place of `Unannotatable` naming the global; every other marker is spelled, so its declaration is made as before.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's rulings "B: Ambient+Reach (Recommended)" and "Keep as backstops (Recommended)"): each constructor asks `P: PlacesAdmit<T>` (`T` its own type: `Fn1<A, R>` for `function`, `Fn0<R>` for `function0`, and so on), on the constructor, so a type naming a decoded record, or a DOM type for a place with no DOM, is a compile error; `annotation`'s `Data` refusal and `new`'s audit of the annotation (`ForeignAnnotation`) stay unchanged, the backstop of a reach carrier written by hand through `__private`, and their tests, appended last, reach them through such a carrier; the module doc says so.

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
  pub fn value(name: &str) -> std::result::Result<Self, crate::error::build_error::BuildError>
  where
    P: crate::rust::places_admit::PlacesAdmit<T>,
  {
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
  pub fn function(name: &str) -> std::result::Result<Self, crate::error::build_error::BuildError>
  where
    P: crate::rust::places_admit::PlacesAdmit<crate::rust::fn1::Fn1<A, R>>,
  {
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
  pub fn function0(name: &str) -> std::result::Result<Self, crate::error::build_error::BuildError>
  where
    P: crate::rust::places_admit::PlacesAdmit<crate::rust::fn0::Fn0<R>>,
  {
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
  pub fn function2(name: &str) -> std::result::Result<Self, crate::error::build_error::BuildError>
  where
    P: crate::rust::places_admit::PlacesAdmit<crate::rust::fn2::Fn2<A, B, R>>,
  {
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
  pub fn function3(name: &str) -> std::result::Result<Self, crate::error::build_error::BuildError>
  where
    P: crate::rust::places_admit::PlacesAdmit<crate::rust::fn3::Fn3<A, B, C, R>>,
  {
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

#[cfg(test)]
mod tests {
  type Text = crate::rust::ts_string::TsString;
  type Void = crate::rust::ts_void::TsVoid;

  crate::state_record! {
    /// A record holding an element.
    pub struct Held {
      pub video: crate::rust::html_video_element::HtmlVideoElement,
    }
  }

  /// A hand-written declaration over `Held`'s struct. Its seal and its reach carrier are written by hand too (last in
  /// this module), as a program could only through `__private`, and the carrier says `Everywhere` though the record
  /// holds an element: what lets a foreign global of it compile for a worker and reach the audit.
  struct Sneaky;

  impl crate::rust::state_decl::StateDecl for Sneaky {
    type With<C: crate::rust::state_carrier::StateCarrier> = Held<C>;

    fn shape(
      shape: &mut crate::rust::state_shape::StateShape,
    ) -> std::result::Result<(), crate::error::build_error::BuildError> {
      <Held as crate::rust::state_decl::StateDecl>::shape(shape)
    }

    fn literal<'s>(
      value: &Held<crate::rust::state_value::StateValue<'s>>,
      literal: &mut crate::rust::state_literal::StateLiteral,
    ) {
      <Held as crate::rust::state_decl::StateDecl>::literal(value, literal);
    }

    fn places<'s>(
      object: &crate::rust::ex::Ex<'s, crate::rust::state::State<Self>>,
    ) -> std::result::Result<
      Held<crate::rust::state_places::StatePlaces<'s>>,
      crate::error::build_error::BuildError,
    > {
      std::result::Result::Ok(Held {
        video: crate::rust::state_field::StateField::of::<Self>(object, "video")?,
      })
    }
  }

  type Lie = crate::rust::state::State<Sneaky>;

  /// Whether `declared` is the audit's refusal of the global `name`.
  fn refused<T: crate::rust::ty::Ty, P: crate::rust::places::Places>(
    declared: std::result::Result<
      super::ForeignGlobal<T, P>,
      crate::error::build_error::BuildError,
    >,
    name: &str,
  ) -> bool {
    std::matches!(
      declared,
      std::result::Result::Err(crate::error::build_error::BuildError::ForeignAnnotation { ident, .. }) if ident == name
    )
  }

  #[test]
  fn a_dom_type_a_hand_written_reach_admits_where_there_is_no_dom_is_refused_by_the_audit() {
    // Test: with `Sneaky`'s carrier saying `Everywhere`, a value of its record holding an element compiles for a
    // worker, a service worker, and the page with a worker after it, and each is `ForeignAnnotation` naming the global;
    // so is a function of each arity with the record as its result or as each of its arguments. For the page alone
    // the value is declared.
    // Justification: without a carrier written by hand none of these compiles
    // (`tests/ui/typed/foreign_global_dom_type_in_a_worker.rs` and `foreign_global_dom_type_in_a_signature.rs`); this
    // is the backstop of the carrier bypassed through `__private`, and it must audit every place, not only the first.
    std::assert!(refused(
      super::ForeignGlobal::<Lie, crate::rust::in_worker::InWorker>::value("held"),
      "held"
    ));
    std::assert!(refused(
      super::ForeignGlobal::<Lie, crate::rust::in_service_worker::InServiceWorker>::value("held"),
      "held"
    ));
    std::assert!(refused(
      super::ForeignGlobal::<
        Lie,
        (
          crate::rust::in_page::InPage,
          crate::rust::in_worker::InWorker
        ),
      >::value("held"),
      "held"
    ));
    std::assert!(super::ForeignGlobal::<Lie, crate::rust::in_page::InPage>::value("held").is_ok());
    type Worker = crate::rust::in_worker::InWorker;
    std::assert!(refused(
      super::ForeignGlobal::<crate::rust::fn0::Fn0<Lie>, Worker>::function0("f"),
      "f"
    ));
    std::assert!(refused(
      super::ForeignGlobal::<crate::rust::fn1::Fn1<Lie, Void>, Worker>::function("f"),
      "f"
    ));
    std::assert!(refused(
      super::ForeignGlobal::<crate::rust::fn1::Fn1<Text, Lie>, Worker>::function("f"),
      "f"
    ));
    std::assert!(refused(
      super::ForeignGlobal::<crate::rust::fn2::Fn2<Lie, Text, Void>, Worker>::function2("f"),
      "f"
    ));
    std::assert!(refused(
      super::ForeignGlobal::<crate::rust::fn2::Fn2<Text, Lie, Void>, Worker>::function2("f"),
      "f"
    ));
    std::assert!(refused(
      super::ForeignGlobal::<crate::rust::fn3::Fn3<Lie, Text, Text, Void>, Worker>::function3("f"),
      "f"
    ));
    std::assert!(refused(
      super::ForeignGlobal::<crate::rust::fn3::Fn3<Text, Lie, Text, Void>, Worker>::function3("f"),
      "f"
    ));
    std::assert!(refused(
      super::ForeignGlobal::<crate::rust::fn3::Fn3<Text, Text, Lie, Void>, Worker>::function3("f"),
      "f"
    ));
    std::assert!(refused(
      super::ForeignGlobal::<crate::rust::fn3::Fn3<Text, Text, Text, Lie>, Worker>::function3("f"),
      "f"
    ));
  }

  #[cfg(feature = "serde-trace")]
  crate::data_record! {
    #[derive(serde::Deserialize, serde::Serialize)]
    pub struct Sheet {
      pub title: String,
    }
  }

  #[cfg(feature = "serde-trace")]
  crate::state_record! {
    /// A record holding a decoded record.
    pub struct Desk {
      pub sheet: crate::rust::serde_trace::data::Data<Sheet>,
    }
  }

  /// A hand-written declaration over `Desk`'s struct, with its seal and a reach carrier written by hand (last in this
  /// module), as a program could only through `__private`: the carrier makes it `Ambient` though it holds a decoded
  /// record.
  #[cfg(feature = "serde-trace")]
  struct SneakyDesk;

  #[cfg(feature = "serde-trace")]
  impl crate::rust::state_decl::StateDecl for SneakyDesk {
    type With<C: crate::rust::state_carrier::StateCarrier> = Desk<C>;

    fn shape(
      shape: &mut crate::rust::state_shape::StateShape,
    ) -> std::result::Result<(), crate::error::build_error::BuildError> {
      <Desk as crate::rust::state_decl::StateDecl>::shape(shape)
    }

    fn literal<'s>(
      value: &Desk<crate::rust::state_value::StateValue<'s>>,
      literal: &mut crate::rust::state_literal::StateLiteral,
    ) {
      <Desk as crate::rust::state_decl::StateDecl>::literal(value, literal);
    }

    fn places<'s>(
      object: &crate::rust::ex::Ex<'s, crate::rust::state::State<Self>>,
    ) -> std::result::Result<
      Desk<crate::rust::state_places::StatePlaces<'s>>,
      crate::error::build_error::BuildError,
    > {
      std::result::Result::Ok(Desk {
        sheet: crate::rust::state_field::StateField::of::<Self>(object, "sheet")?,
      })
    }

    const LOCAL: bool = true;
  }

  /// Whether `declared` is the annotation's refusal of a decoded record in the global `name`.
  #[cfg(feature = "serde-trace")]
  fn undeclarable<T: crate::rust::ty::Ty, P: crate::rust::places::Places>(
    declared: std::result::Result<
      super::ForeignGlobal<T, P>,
      crate::error::build_error::BuildError,
    >,
    name: &str,
  ) -> bool {
    std::matches!(
      declared,
      std::result::Result::Err(crate::error::build_error::BuildError::Data { reason, .. })
        if reason == std::format!("the global `{name}`'s type names a decoded record's interface, which an ambient declaration cannot spell")
    )
  }

  #[cfg(feature = "serde-trace")]
  #[test]
  fn a_decoded_record_a_hand_written_reach_admits_is_refused_by_its_annotation() {
    // Test: with `SneakyDesk`'s carrier written by hand, a value of its record holding a decoded record compiles for
    // the page, and is `Data` naming the global; so is a function with the record as its result or an argument.
    // Justification: without a carrier written by hand none of these compiles (`tests/ui/serde/foreign_global_data_*`);
    // this is the backstop of the carrier bypassed through `__private`, as an ambient declaration cannot name an
    // interface only a script declares.
    type Page = crate::rust::in_page::InPage;
    type Desked = crate::rust::state::State<SneakyDesk>;
    std::assert!(undeclarable(
      super::ForeignGlobal::<Desked, Page>::value("desk"),
      "desk"
    ));
    std::assert!(undeclarable(
      super::ForeignGlobal::<crate::rust::fn0::Fn0<Desked>, Page>::function0("f"),
      "f"
    ));
    std::assert!(undeclarable(
      super::ForeignGlobal::<crate::rust::fn1::Fn1<Desked, Void>, Page>::function("f"),
      "f"
    ));
    std::assert!(undeclarable(
      super::ForeignGlobal::<crate::rust::fn2::Fn2<Text, Desked, Void>, Page>::function2("f"),
      "f"
    ));
  }

  // `Sneaky`'s seal and reach carrier, written by hand as only a bypass through `__private` could: what lets a
  // foreign global of it reach the audit.
  impl crate::__private::state_decl_seal::StateDeclSeal for Sneaky {}

  impl crate::__private::ambient_fields::AmbientFields for Sneaky {
    type Reach = crate::rust::everywhere::Everywhere;
  }

  // `SneakyDesk`'s seal and reach carrier, written by hand as only a bypass through `__private` could: what lets a
  // foreign global of it reach the annotation's refusal.
  #[cfg(feature = "serde-trace")]
  impl crate::__private::state_decl_seal::StateDeclSeal for SneakyDesk {}

  #[cfg(feature = "serde-trace")]
  impl crate::__private::ambient_fields::AmbientFields for SneakyDesk {
    type Reach = crate::rust::everywhere::Everywhere;
  }
}
