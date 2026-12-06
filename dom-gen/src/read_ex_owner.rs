//! `read_ex_owner`: the marker an `impl .. Ex<'s, _>` block is for.
//!
//! `impl<'s> Ex<'s, HtmlVideoElement>` is for `HtmlVideoElement`; `impl<'s, I: Extends<Element>> Ex<'s, I>` is for
//! `Element` (and, through `Extends`, everything that extends it); `impl<'s, P: NonNull> Ex<'s, Nullable<P>>` is for
//! `Nullable`. A generic parameter bounded by anything but `Extends<_>` (`impl<'s, T: Ty> Ex<'s, T>`) is for no
//! marker.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The Rust name of the marker `block` adds methods to, if its self type is `Ex<'s, _>` for one.
pub fn read_ex_owner(block: &syn::ItemImpl) -> std::option::Option<std::string::String> {
  let crate::hand_type::HandType { name, arguments } =
    crate::syn_hand_type::syn_hand_type(&block.self_ty)?;
  let [subject] = <[crate::hand_type::HandType; 1]>::try_from(arguments).ok()?;
  if name != "Ex" {
    return std::option::Option::None;
  }
  let generic = block
    .generics
    .params
    .iter()
    .find_map(|parameter| match parameter {
      syn::GenericParam::Type(ty) if ty.ident == subject.name => std::option::Option::Some(ty),
      _ => std::option::Option::None,
    });
  match generic {
    std::option::Option::None => std::option::Option::Some(subject.name),
    std::option::Option::Some(parameter) => parameter.bounds.iter().find_map(|bound| match bound {
      syn::TypeParamBound::Trait(bound) => {
        match crate::syn_segment_type::syn_segment_type(bound.path.segments.last()?)? {
          crate::hand_type::HandType { name, arguments } if name == "Extends" => {
            arguments.into_iter().next().map(|marker| marker.name)
          }
          _ => std::option::Option::None,
        }
      }
      _ => std::option::Option::None,
    }),
  }
}

#[cfg(test)]
mod tests {
  fn owner(source: &str) -> std::option::Option<std::string::String> {
    match syn::parse_str::<syn::ItemImpl>(source) {
      std::result::Result::Ok(block) => super::read_ex_owner(&block),
      std::result::Result::Err(error) => std::panic!("{source}: {error}"),
    }
  }

  #[test]
  fn an_exact_or_an_extends_bounded_impl_names_its_marker() {
    // Test: an exact impl, an `Extends`-bounded generic impl (after another bound), and a wrapper's impl name their
    // marker; a `Ty`-bounded generic impl, a non-`Ex` self type, an `Ex` with two type arguments and a lifetime-only
    // bound name none.
    // Justification: a member is checked against the owner read here; the wrong owner would check it against
    // another interface's members.
    let some = |name: &str| std::option::Option::Some(std::string::String::from(name));
    std::assert_eq!(
      owner("impl<'s> crate::rust::ex::Ex<'s, HtmlVideoElement> {}"),
      some("HtmlVideoElement")
    );
    std::assert_eq!(
      owner(
        "impl<'s, I: Copy + crate::rust::extends::Extends<Element>> crate::rust::ex::Ex<'s, I> {}"
      ),
      some("Element")
    );
    std::assert_eq!(
      owner("impl<'s, P: NonNull> Ex<'s, Nullable<P>> {}"),
      some("Nullable")
    );
    for none in [
      "impl<'s, T: crate::rust::ty::Ty> Ex<'s, T> {}",
      "impl<'s, T: 's> Ex<'s, T> {}",
      "impl<'s, T: Fn(Element)> Ex<'s, T> {}",
      "impl<'s, T: Extends> Ex<'s, T> {}",
      "impl<'s> Block<'s, Element> {}",
      "impl<'s> Ex<'s, A, B> {}",
      "impl<'s> Ex<'s, (A, B)> {}",
    ] {
      std::assert_eq!(owner(none), std::option::Option::None, "{none}");
    }
  }
}
