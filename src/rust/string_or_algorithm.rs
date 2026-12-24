//! The TypeScript union `string | Algorithm`.
//!
//! Revision History
//! - 2026-11-29T20:10:57Z @AI(typewright-v1 TW-7 string or Algorithm, on the owner's ruling "Structural name (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`: the union of `string` and the other arm's spelling.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `Everywhere`, since it names no DOM interface that lib.webworker.d.ts lacks, so a foreign global of it can be declared for every place.

/// A string (including a string-literal type) or a DOM Algorithm dictionary.
#[derive(Debug)]
pub enum StringOrAlgorithm {}

impl crate::rust::seal::Seal for StringOrAlgorithm {}

impl crate::rust::ty::Ty for StringOrAlgorithm {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(
      <crate::rust::dom::crypto::algorithm::Algorithm as crate::rust::ty::Ty>::spelling()?.map(
        |arm| {
          crate::domain::ts_module::types::TsType::union(
            crate::domain::ts_module::types::TsType::String,
            arm,
          )
        },
      ),
    )
  }
}

impl crate::rust::non_null::NonNull for StringOrAlgorithm {}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::extends::Extends<crate::rust::ts_string::TsString>>
  crate::rust::extends::Extends<StringOrAlgorithm> for T
{
}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for StringOrAlgorithm {
  type Reach = crate::rust::everywhere::Everywhere;
}

#[cfg(test)]
mod tests {
  #[test]
  fn either_arm_lifts_to_the_nullable_union() {
    // Test: pass a string, an Algorithm, a literal, the union, and their nullable forms to a nullable union parameter.
    // Justification: optional nullability preserves both union arms and literal widening.
    type Maybe<T> = crate::rust::nullable::Nullable<T>;
    type Union = super::StringOrAlgorithm;
    type Text = crate::rust::ts_string::TsString;
    type Algorithm = crate::rust::dom::crypto::algorithm::Algorithm;
    type Mode = crate::rust::dom::core::request_mode::RequestMode;
    fn accepts<T: crate::rust::assignable::Assignable<Maybe<Union>>>() {}
    accepts::<Text>();
    accepts::<Algorithm>();
    type Rsa = crate::rust::dom::crypto::rsa_hashed_import_params::RsaHashedImportParams;
    accepts::<Rsa>();
    accepts::<Maybe<Rsa>>();
    accepts::<Mode>();
    accepts::<Union>();
    accepts::<Maybe<Text>>();
    accepts::<Maybe<Algorithm>>();
    accepts::<Maybe<Mode>>();
    accepts::<Maybe<Union>>();
    fn settled<T: crate::rust::awaited::Awaited>() -> bool {
      std::any::TypeId::of::<T::Value>() == std::any::TypeId::of::<T>()
    }
    std::assert!(settled::<Union>());
    type Type = crate::domain::ts_module::types::TsType;
    std::assert_eq!(
      <Maybe<Union> as crate::rust::ty::Ty>::ts_type(),
      std::option::Option::Some(Type::or_null(Type::union(
        Type::String,
        <Algorithm as crate::rust::ty::Ty>::ts_type().unwrap(),
      ))),
    );
  }

  #[test]
  fn a_nullable_string_cannot_supply_a_required_algorithm() {
    // Test: method lookup selects the direct implementation only for an assignable marker.
    // Justification: widening a string literal must never widen a possibly null string to a required algorithm.
    trait AcceptsAlgorithm {
      fn accepts_algorithm(self) -> bool;
    }
    impl<T: crate::rust::assignable::Assignable<super::StringOrAlgorithm>> AcceptsAlgorithm
      for &std::marker::PhantomData<T>
    {
      fn accepts_algorithm(self) -> bool {
        true
      }
    }
    impl<T> AcceptsAlgorithm for &&std::marker::PhantomData<T> {
      fn accepts_algorithm(self) -> bool {
        false
      }
    }
    type Text = crate::rust::ts_string::TsString;
    std::assert!((&std::marker::PhantomData::<Text>).accepts_algorithm());
    std::assert!(
      !(&std::marker::PhantomData::<crate::rust::nullable::Nullable<Text>>).accepts_algorithm()
    );
  }
}
