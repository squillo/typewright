//! `record_keys!`: the only implementation of the sealed `RecordKeys`, checked when the consumer's crate is checked.
//!
//! Revision History
//! - 2026-12-14T15:00:01Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): NEW.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// Declares a keyed record's key set: an enum of the consumer's, one variant per key, each given the name the record
/// prints for it. The macro derives `Clone` and `Copy` for the enum, implements `RecordKeys` and its seal, and adds
/// two `const` items that check the names, so a name that is not a member name (an ASCII identifier, a reserved word
/// allowed, not an HTML sink name such as `innerHTML`), is `__proto__`, or is the name of another key fails
/// `cargo check`, at this macro's line. A name is any constant `&'static str` expression: a literal, or a path to a
/// constant. The enum takes at least one variant, and no explicit discriminant.
///
/// `Block::keyed_record::<K, T>` takes the record's values from a closure over the keys, so its `match` must name
/// every key; `KeyedRecord::key` and `choose` take a key of the record's own set.
///
/// ```
/// typewright::record_keys! {
///   /// The scores' keys.
///   pub enum Score {
///     /// The first.
///     A = "a",
///     /// The second.
///     B = "b",
///   }
/// }
/// let program = typewright::rust::script::Script::iife(
///   typewright::rust::script_kind::ScriptKind::Classic,
///   typewright::rust::print_style::PrintStyle::SingleQuote,
///   |b| {
///     let one = b.number(1.0);
///     let two = b.number(2.0);
///     let scores = b.keyed_record("scores", |key: Score| match key {
///       Score::A => one.clone(),
///       Score::B => two.clone(),
///     })?;
///     b.constant("copy", &scores.key(Score::B).get())?;
///     std::result::Result::Ok(())
///   },
/// )?;
/// std::assert_eq!(
///   program.js(),
///   "(function () {\n  const scores = { a: 1, b: 2 };\n  const copy = scores['b'];\n})();\n"
/// );
/// # std::result::Result::<(), typewright::error::build_error::BuildError>::Ok(())
/// ```
///
/// Two keys of one name do not compile:
///
/// ```compile_fail,E0080
/// typewright::record_keys! {
///   enum Score {
///     A = "a",
///     B = "a",
///   }
/// }
/// ```
///
/// Nor does a record whose values leave a key out:
///
/// ```compile_fail,E0004
/// typewright::record_keys! {
///   enum Score {
///     A = "a",
///     B = "b",
///   }
/// }
/// let _ = typewright::rust::script::Script::iife(
///   typewright::rust::script_kind::ScriptKind::Classic,
///   typewright::rust::print_style::PrintStyle::SingleQuote,
///   |b| {
///     let one = b.number(1.0);
///     b.keyed_record("scores", |key: Score| match key {
///       Score::A => one.clone(),
///     })?;
///     std::result::Result::Ok(())
///   },
/// );
/// ```
#[macro_export]
macro_rules! record_keys {
  (
    $(#[$meta:meta])*
    $vis:vis enum $keys:ident {
      $($(#[$key_meta:meta])* $key:ident = $name:expr),+ $(,)?
    }
  ) => {
    $(#[$meta])*
    #[derive(::std::clone::Clone, ::std::marker::Copy)]
    $vis enum $keys {
      $($(#[$key_meta])* $key,)+
    }

    // Unlisted in diagnostics: an unsealed impl's error names the macro, not the types that used it.
    #[diagnostic::do_not_recommend]
    impl $crate::__private::record_keys_seal::RecordKeysSeal for $keys {}

    impl $crate::rust::record_keys::RecordKeys for $keys {
      const KEYS: &'static [(&'static str, Self)] = &[$(($name, Self::$key)),+];

      fn position(self) -> usize {
        self as usize
      }
    }

    const _: () = ::std::assert!(
      $crate::__private::valid_record_keys::valid_record_keys(
        <$keys as $crate::rust::record_keys::RecordKeys>::KEYS
      ),
      "record_keys!: a key's name is not an ASCII identifier, or is an HTML sink name such as `innerHTML`, or \
       is `__proto__`"
    );

    const _: () = ::std::assert!(
      $crate::__private::distinct_names::distinct_names(
        <$keys as $crate::rust::record_keys::RecordKeys>::KEYS
      ),
      "record_keys!: two keys have the same name"
    );
  };
}
