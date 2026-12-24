//! The TypeScript union `string | URLPatternInit`.
//!
//! Revision History
//! - 2026-11-29T21:29:10Z @AI(typewright-v1 TW-7 string or URLPatternInit, on the owner's ruling "Structural name (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling` in place of `ts_type`: the union of `string` and the other arm's spelling.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `Ambient`, appended last: its reach is `Everywhere`, since it names no DOM interface that lib.webworker.d.ts lacks, so a foreign global of it can be declared for every place.

/// A string (including a string-literal type) or a DOM URLPatternInit dictionary: lib.dom's `URLPatternInput`, the
/// input a URL pattern matches.
#[derive(Debug)]
pub enum StringOrUrlPatternInit {}

impl crate::rust::seal::Seal for StringOrUrlPatternInit {}

impl crate::rust::ty::Ty for StringOrUrlPatternInit {
  fn spelling()
  -> std::result::Result<crate::rust::spelling::Spelling, crate::error::build_error::BuildError> {
    std::result::Result::Ok(
      <crate::rust::dom::core::url_pattern_init::UrlPatternInit as crate::rust::ty::Ty>::spelling(
      )?
      .map(|arm| {
        crate::domain::ts_module::types::TsType::union(
          crate::domain::ts_module::types::TsType::String,
          arm,
        )
      }),
    )
  }
}

impl crate::rust::non_null::NonNull for StringOrUrlPatternInit {}

#[diagnostic::do_not_recommend]
impl<T: crate::rust::extends::Extends<crate::rust::ts_string::TsString>>
  crate::rust::extends::Extends<StringOrUrlPatternInit> for T
{
}

#[diagnostic::do_not_recommend]
impl crate::rust::ambient::Ambient for StringOrUrlPatternInit {
  type Reach = crate::rust::everywhere::Everywhere;
}

#[cfg(test)]
mod tests {
  #[test]
  fn either_arm_lifts_to_the_nullable_union() {
    // Test: pass a string, a URLPatternInit, a literal, the union, and their nullable forms to a nullable union parameter.
    // Justification: optional nullability preserves both union arms and literal widening.
    type Maybe<T> = crate::rust::nullable::Nullable<T>;
    type Union = super::StringOrUrlPatternInit;
    type Text = crate::rust::ts_string::TsString;
    type Init = crate::rust::dom::core::url_pattern_init::UrlPatternInit;
    type Mode = crate::rust::dom::core::request_mode::RequestMode;
    fn accepts<T: crate::rust::assignable::Assignable<Maybe<Union>>>() {}
    accepts::<Text>();
    accepts::<Init>();
    accepts::<Mode>();
    accepts::<Union>();
    accepts::<Maybe<Text>>();
    accepts::<Maybe<Init>>();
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
        <Init as crate::rust::ty::Ty>::ts_type().unwrap(),
      ))),
    );
  }

  #[test]
  fn a_nullable_string_cannot_supply_a_required_pattern_input() {
    // Test: method lookup selects the direct implementation only for an assignable marker: a string, but neither a
    // possibly null string nor the URL pattern's options dictionary.
    // Justification: widening a string literal must never widen a possibly null string to a required pattern input,
    // and only the URLPatternInit dictionary fills the dictionary arm.
    trait AcceptsInput {
      fn accepts_input(self) -> bool;
    }
    impl<T: crate::rust::assignable::Assignable<super::StringOrUrlPatternInit>> AcceptsInput
      for &std::marker::PhantomData<T>
    {
      fn accepts_input(self) -> bool {
        true
      }
    }
    impl<T> AcceptsInput for &&std::marker::PhantomData<T> {
      fn accepts_input(self) -> bool {
        false
      }
    }
    type Text = crate::rust::ts_string::TsString;
    std::assert!((&std::marker::PhantomData::<Text>).accepts_input());
    std::assert!(
      !(&std::marker::PhantomData::<crate::rust::nullable::Nullable<Text>>).accepts_input()
    );
    #[cfg(feature = "dom-net")]
    std::assert!(
      !(&std::marker::PhantomData::<crate::rust::dom::net::url_pattern_options::UrlPatternOptions>)
        .accepts_input()
    );
  }
}
