//! `syn_segment_type`: a path segment as a `HandType`.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(PRD-875-EXT TW-7 step (a), on Scott's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.

/// `segment` by its name and type arguments (lifetimes dropped), or nothing if it has `Fn`-style arguments or an
/// argument that is neither a lifetime nor a path or `()`.
pub fn syn_segment_type(
  segment: &syn::PathSegment,
) -> std::option::Option<crate::hand_type::HandType> {
  let arguments = match &segment.arguments {
    syn::PathArguments::None => std::vec::Vec::new(),
    syn::PathArguments::AngleBracketed(bracketed) => bracketed
      .args
      .iter()
      .filter_map(|argument| match argument {
        syn::GenericArgument::Lifetime(_) => std::option::Option::None,
        syn::GenericArgument::Type(inner) => {
          std::option::Option::Some(crate::syn_hand_type::syn_hand_type(inner))
        }
        _ => std::option::Option::Some(std::option::Option::None),
      })
      .collect::<std::option::Option<std::vec::Vec<_>>>()?,
    syn::PathArguments::Parenthesized(_) => return std::option::Option::None,
  };
  std::option::Option::Some(crate::hand_type::HandType {
    name: segment.ident.to_string(),
    arguments,
  })
}
