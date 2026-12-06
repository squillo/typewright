//! Generate a wire enum and its typed variant view from one declaration.
//!
//! Revision History
//! - 2026-12-03T23:19:02Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Generate a wire enum and its typed variant view from one declaration.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Declare a serde enum and name its typed branch view after `=>`.
#[macro_export]
macro_rules! data_enum {
  (
    $(#[$($meta:tt)*])* $vis:vis enum $name:ident => $view:ident {
      $( $(#[$($attr:tt)*])* $variant:ident $(($ty:ty))?
        $({ $( $(#[$($fa:tt)*])* $field:ident : $ft:ty ),* $(,)? })?
      ),+ $(,)?
    }
  ) => {
    $( $crate::data_record!(@check $($meta)*); )*
    $( $( $crate::data_record!(@check $($attr)*); )*
       $( $( $( $crate::data_record!(@check $($fa)*); )* )* )? )+
    $(#[$($meta)*])* $vis enum $name {
      $( $(#[$($attr)*])* $variant $(($ty))?
        $({ $( $(#[$($fa)*])* $field: $ft ),* })? ),+
    }
    $crate::data_enum!(@view [$( $($ty,)? $($($ft,)*)? )+]
      $vis $view { $( $variant $(($ty))? $({ $($field: $ft),* })? ),+ } $name);
    impl $crate::rust::serde_trace::schema::Schema for $name {
      fn trace_fields(trace: $crate::rust::serde_trace::data_trace::DataTrace) ->
        ::std::result::Result<$crate::rust::serde_trace::data_trace::DataTrace, $crate::error::serde_trace_error::SerdeTraceError> {
        $( $(let trace = <$ty as $crate::rust::serde_trace::wire::Wire>::trace_nested(trace)?;)?
           $( $(let trace = <$ft as $crate::rust::serde_trace::wire::Wire>::trace_nested(trace)?;)* )? )+
        ::std::result::Result::Ok(trace)
      }
    }
  };
  (@view [] $vis:vis $view:ident { $($body:tt)* } $name:ident) => {
    $crate::data_enum!(@declare [] $vis $view { $($body)* } $name);
  };
  (@view [$($types:tt)+] $vis:vis $view:ident { $($body:tt)* } $name:ident) => {
    $crate::data_enum!(@declare [<'s>] $vis $view { $($body)* } $name);
  };
  (@declare [$($life:tt)*] $vis:vis $view:ident {
      $( $variant:ident $(($ty:ty))? $({ $($field:ident: $ft:ty),* })? ),+
    } $name:ident) => {
    /// Typed view of the active wire variant.
    $vis enum $view $($life)* {
      $( $variant $(($crate::rust::ex::Ex<'s, <$ty as $crate::rust::serde_trace::wire::Wire>::Marker>))?
        $({ $($field: $crate::rust::ex::Ex<'s, <$ft as $crate::rust::serde_trace::wire::Wire>::Marker>),* })? ),+
    }
    impl $crate::rust::serde_trace::enum_view::EnumView for $name {
      type Variant<'s> = $view $($life)*;
      fn variant<'s>(index: usize, fields: &mut $crate::rust::serde_trace::field_reads::FieldReads<'s>)
        -> ::std::option::Option<::std::result::Result<Self::Variant<'s>, $crate::error::build_error::BuildError>> {
        let builders: &[fn(&mut $crate::rust::serde_trace::field_reads::FieldReads<'s>)
          -> ::std::result::Result<Self::Variant<'s>, $crate::error::build_error::BuildError>] = &[
          $( |_reads| ::std::result::Result::Ok($view::$variant $((_reads.next_field::<$ty>()?))?
            $({ $($field: _reads.next_field::<$ft>()?),* })?), )+
        ];
        builders.get(index).map(|build| build(fields))
      }
    }
  };
}
