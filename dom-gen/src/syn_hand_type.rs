//! `syn_hand_type`: a Rust type as a `HandType`, if it is a path or `()`.
//!
//! A qualified path (`<T as Trait>::X`) is read by its last segment like any path; the hand markers do not use one
//! in a member's signature.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `ty` by its last path segment and type arguments, or nothing if it is not a path or `()`, or an argument is
/// neither a lifetime nor such a type.
pub fn syn_hand_type(ty: &syn::Type) -> std::option::Option<crate::hand_type::HandType> {
  match ty {
    syn::Type::Tuple(tuple) if tuple.elems.is_empty() => {
      std::option::Option::Some(crate::hand_type::HandType {
        name: std::string::String::from("()"),
        arguments: std::vec::Vec::new(),
      })
    }
    syn::Type::Path(path) => crate::syn_segment_type::syn_segment_type(path.path.segments.last()?),
    _ => std::option::Option::None,
  }
}

#[cfg(test)]
mod tests {
  fn read(source: &str) -> std::option::Option<crate::hand_type::HandType> {
    match syn::parse_str::<syn::Type>(source) {
      std::result::Result::Ok(ty) => super::syn_hand_type(&ty),
      std::result::Result::Err(error) => std::panic!("{source}: {error}"),
    }
  }

  fn named(
    name: &str,
    arguments: std::vec::Vec<crate::hand_type::HandType>,
  ) -> crate::hand_type::HandType {
    crate::hand_type::HandType {
      name: std::string::String::from(name),
      arguments,
    }
  }

  #[test]
  fn paths_and_unit_are_read_and_nothing_else_is() {
    // Test: a full path with a lifetime and a nested argument, a bare name and `()` are read; a reference, a
    // non-empty tuple, a trait-object argument and a const argument are not.
    // Justification: every hand parameter and return is read through this; a type read as some other type would
    // compare the wrong thing with the file.
    std::assert_eq!(
      read("crate::rust::ex::Ex<'s, crate::rust::nullable::Nullable<Element>>"),
      std::option::Option::Some(named(
        "Ex",
        std::vec![named(
          "Nullable",
          std::vec![named("Element", std::vec::Vec::new())]
        )]
      ))
    );
    std::assert_eq!(
      read("()"),
      std::option::Option::Some(named("()", std::vec::Vec::new()))
    );
    for refused in ["&Element", "(A, B)", "Box<dyn Fn(A) -> B>", "F<{ 1 }>"] {
      std::assert_eq!(read(refused), std::option::Option::None, "{refused}");
    }
  }
}
