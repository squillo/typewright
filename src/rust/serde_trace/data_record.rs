//! A serde record and its typed field view.
//!
//! Revision History
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-03T21:41:58Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Refuse conflicting declarations and preserve empty record shapes.
//! - 2026-12-03T23:18:12Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Visit each declared field when tracing a decoder.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-09T03:30:58Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): a `#[ts(…)]` attribute is admitted, as ts-rs's derive reads it; what it changes is held to the serde trace by the agreement check.

/// Writes the struct, its view and its `Record` implementation; see the module documentation.
#[macro_export]
macro_rules! data_record {
  ($(#[$($meta:tt)*])* $vis:vis struct $name:ident {}) => {
    $( $crate::data_record!(@check $($meta)*); )*
    $(#[$($meta)*])* $vis struct $name {}
    impl $crate::rust::serde_trace::record::Record for $name {
      type View<'s> = ();
      fn view<'s>(
        _: &mut $crate::rust::serde_trace::field_reads::FieldReads<'s>,
      ) -> ::std::result::Result<(), $crate::error::build_error::BuildError> {
        ::std::result::Result::Ok(())
      }
    }
  };
  (
    $(#[$($meta:tt)*])*
    $vis:vis struct $name:ident {
      $(
        $(#[$($field_meta:tt)*])*
        $field_vis:vis $field:ident : $ty:ty
      ),* $(,)?
    }
  ) => {
    $( $crate::data_record!(@check $($meta)*); )*
    $( $( $crate::data_record!(@check $($field_meta)*); )* )*
    $(#[$($meta)*])*
    $vis struct $name {
      $(
        $(#[$($field_meta)*])*
        $field_vis $field: $ty,
      )*
    }

    const _: () = {
      /// The typed reads of a decoded value, one per field, in declaration order.
      pub struct View<'s> {
        $(
          /// The field, read from the decoded value at its Rust type.
          pub $field: $crate::rust::ex::Ex<
            's,
            <$ty as $crate::rust::serde_trace::wire::Wire>::Marker,
          >,
        )*
      }

      // Written out, not derived: a derived `Clone` is not a read of the fields, so a field the script never read
      // would be reported as dead code in the author's crate.
      impl<'s> ::std::clone::Clone for View<'s> {
        fn clone(&self) -> View<'s> {
          View {
            $( $field: self.$field.clone(), )*
          }
        }
      }

      impl $crate::rust::serde_trace::record::Record for $name {
        type View<'s> = View<'s>;

        fn trace_fields(trace: $crate::rust::serde_trace::data_trace::DataTrace) -> ::std::result::Result<$crate::rust::serde_trace::data_trace::DataTrace, $crate::error::serde_trace_error::SerdeTraceError> {
          $(let trace = <$ty as $crate::rust::serde_trace::wire::Wire>::trace_nested(trace)?;)*
          ::std::result::Result::Ok(trace)
        }

        fn view<'s>(
          fields: &mut $crate::rust::serde_trace::field_reads::FieldReads<'s>,
        ) -> ::std::result::Result<View<'s>, $crate::error::build_error::BuildError> {
          ::std::result::Result::Ok(View {
            $( $field: fields.next_field::<$ty>()?, )*
          })
        }
      }
    };
  };
  (@check derive($($names:path),* $(,)?)) => {};
  (@check doc = $text:literal) => {};
  (@check serde(rename = $name:literal)) => {};
  (@check serde(rename_all = $rule:literal)) => {};
  (@check ts($($ts:tt)*)) => {};
  (@check $($other:tt)*) => { compile_error!("data_record! supports derive, documentation, serde rename and rename_all attributes"); };

}
