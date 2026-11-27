//! `names_array`: whether a text names an array marker, `TsArray<T>` or `TsReadonlyArray<T>`.
//!
//! Only the full paths count: a generated file's prose already says "Plain Ex, like TsArray" (the index reads line),
//! and no code before the arrays mechanism names either path, so a match on the path is a match on a type the arrays
//! mechanism mapped.
//!
//! Revision History
//! - 2026-11-26T14:23:42Z @AI(PRD-875-EXT TW-7 arrays, on Scott's rulings "Make it NonNull", "New `TsReadonlyArray<T>`" and "Exact element only"): NEW.
//! - 2026-11-27T23:05:48Z @AI(PRD-875-EXT, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.

/// Whether `text` names `crate::rust::ts_array::TsArray<..>` or `crate::rust::ts_readonly_array::TsReadonlyArray<..>`.
pub fn names_array(text: &str) -> bool {
  text.contains("crate::rust::ts_array::TsArray<")
    || text.contains("crate::rust::ts_readonly_array::TsReadonlyArray<")
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_the_full_path_of_either_array_counts() {
    // Test: a text naming `TsArray<..>` by its full path, and one naming `TsReadonlyArray<..>` by its full path, each
    // name an array; the index reads line's prose "Plain Ex, like TsArray", a bare `TsReadonlyArray<T>`, a path to
    // some other module's `TsArray`, and the empty text do not.
    // Justification: a file's arrays revision line and its earlier views are decided by this, so prose already in
    // generated files, or a look-alike name, must not count as a type the arrays mechanism mapped.
    std::assert!(super::names_array(
      "V: crate::rust::assignable::Assignable<crate::rust::ts_array::TsArray<crate::rust::ts_string::TsString>>"
    ));
    std::assert!(super::names_array(
      "crate::rust::ex::Ex<'s, crate::rust::ts_readonly_array::TsReadonlyArray<crate::rust::element::Element>>"
    ));
    for text in [
      "on Scott's ruling \"Plain Ex, like TsArray\"): its index read",
      "`TsReadonlyArray<T>`",
      "crate::rust::other::TsArray<crate::rust::ts_string::TsString>",
      "",
    ] {
      std::assert!(!super::names_array(text), "{text}");
    }
  }
}
