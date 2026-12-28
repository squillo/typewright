//! `state_record!`: a consumer's state record, declared in Rust as a struct of field markers.
//!
//! ```
//! typewright::state_record! {
//!   /// What a tab remembers.
//!   pub struct Visit {
//!     pub url: typewright::rust::ts_string::TsString,
//!     pub count: typewright::rust::ts_number::TsNumber,
//!   }
//! }
//! let program = typewright::rust::script::Script::iife(
//!   typewright::rust::script_kind::ScriptKind::Classic,
//!   typewright::rust::print_style::PrintStyle::SingleQuote,
//!   |b| {
//!     let visit = b.state::<Visit>("visit", Visit { url: b.string("/"), count: b.number(0.0) })?;
//!     let fields = visit.places()?;
//!     b.set_field(&fields.count, &fields.count.get().plus_number(&b.number(1.0)))?;
//!     std::result::Result::Ok(())
//!   },
//! )?;
//! std::assert_eq!(
//!   program.ts(),
//!   "(function () {\n  const visit: { url: string; count: number } = { url: '/', count: 0 };\n  visit.count = visit.count + 1;\n})();\n"
//! );
//! # std::result::Result::Ok::<(), typewright::error::build_error::BuildError>(())
//! ```
//!
//! The macro writes the struct once, generic over its carrier (`StateCarrier`): `Visit` alone is the declaration
//! `State<Visit>` names, `Visit { url: .., count: .. }` with values is the literal `Block::state` takes, and
//! `places()` gives a `Visit` of field handles. So a literal that leaves out a field (E0063), names a field the
//! record does not have (E0560) or gives a value of another type (E0308) does not compile, and nor does a read or a
//! write of a field the record does not have (E0609). A `P | null` field is given `into()` of a `P | null` or of a bare
//! `null` (`label: b.null().into()`, a `NullableInit`), since the record's `const` is annotated; every other field is
//! given its value. It also writes the `StateDecl` implementation. Only documentation attributes are accepted, on the
//! struct and on each field; a struct of no field matches no rule.
//!
//! `StateDecl` is sealed, and the macro implements its seal too: it is the trait's only implementation. It writes the
//! shape, the literal and the field handles from the one list of fields, so a record declared with it is never
//! `StateMismatch`; only a seal bypassed through `__private` reaches that check.
//!
//! It also writes the record's reach carrier (`__private::ambient_fields::AmbientFields`), from the same list of field
//! types, over a higher-ranked bound that is checked where the record is used: so `State<Visit>` is `Ambient` with its
//! fields' reach joined, a foreign global of it is declared only where every field can be named, and a record holding
//! a decoded record still compiles and is not `Ambient`.
//!
//! Revision History
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): NEW.
//! - 2026-12-14T14:01:25Z @AI(typewright-v1 0.2.0 Phase C F, on the owner's ruling "Seal, keep backstop (Recommended)"): the expansion also implements `__private::state_decl_seal::StateDeclSeal`, appended last, so the macro is the only implementation of the now sealed `StateDecl`; the documentation says so.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): the expansion writes `StateDecl::LOCAL`, appended last in its impl, from the fields' types, so `module_export!` sees a record that holds a decoded record.
//! - 2026-12-22T04:04:22Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): the documentation says how a `P | null` field is given a value or a bare `null` (`into()`, a `NullableInit`); the macro is unchanged.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "Carry via macros (Recommended)"): the expansion also implements `__private::ambient_fields::AmbientFields`, appended last, with the reach of the fields' types joined, over `for<'__a> (A, (B, ())): AmbientList<Reach = __R>`, the list written by the internal rule `@reach`, appended last; the documentation says so.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// Writes a state record's struct, its `StateDecl` implementation, the trait's seal and the record's reach carrier;
/// see the module documentation.
#[macro_export]
macro_rules! state_record {
  (
    $(#[doc = $doc:literal])*
    $vis:vis struct $name:ident {
      $(
        $(#[doc = $field_doc:literal])*
        $field_vis:vis $field:ident : $ty:ty
      ),+ $(,)?
    }
  ) => {
    $(#[doc = $doc])*
    $vis struct $name<
      C: $crate::rust::state_carrier::StateCarrier = $crate::rust::state_mark::StateMark,
    > {
      $(
        $(#[doc = $field_doc])*
        $field_vis $field: <C as $crate::rust::state_carrier::StateCarrier>::Of<$ty>,
      )+
    }

    impl $crate::rust::state_decl::StateDecl for $name {
      type With<C: $crate::rust::state_carrier::StateCarrier> = $name<C>;

      fn shape(
        shape: &mut $crate::rust::state_shape::StateShape,
      ) -> ::std::result::Result<(), $crate::error::build_error::BuildError> {
        $( shape.field::<$ty>(::std::stringify!($field))?; )+
        ::std::result::Result::Ok(())
      }

      fn literal<'s>(
        value: &$name<$crate::rust::state_value::StateValue<'s>>,
        literal: &mut $crate::rust::state_literal::StateLiteral,
      ) {
        $( literal.field::<$ty>(::std::stringify!($field), &value.$field); )+
      }

      fn places<'s>(
        object: &$crate::rust::ex::Ex<'s, $crate::rust::state::State<$name>>,
      ) -> ::std::result::Result<
        $name<$crate::rust::state_places::StatePlaces<'s>>,
        $crate::error::build_error::BuildError,
      > {
        ::std::result::Result::Ok($name {
          $( $field: $crate::rust::state_field::StateField::of::<$name>(object, ::std::stringify!($field))?, )+
        })
      }

      const LOCAL: bool = false $( || <$ty as $crate::rust::ty::Ty>::LOCAL )+;
    }

    // Unlisted in diagnostics: an unsealed impl's error names the macro, not the types that used it.
    #[diagnostic::do_not_recommend]
    impl $crate::__private::state_decl_seal::StateDeclSeal for $name {}

    // Higher-ranked, so a field type that is not `Ambient` leaves the impl out where the record is used rather than
    // failing here: a record may hold a decoded record.
    impl<__R: $crate::rust::reach::Reach> $crate::__private::ambient_fields::AmbientFields for $name
    where
      for<'__a> $crate::state_record!(@reach $($ty),+): $crate::__private::ambient_list::AmbientList<Reach = __R>,
    {
      type Reach = __R;
    }
  };
  // The field types as an `AmbientList`: `(A, (B, ()))`.
  (@reach) => { () };
  (@reach $head:ty $(, $tail:ty)*) => { ($head, $crate::state_record!(@reach $($tail),*)) };
}
