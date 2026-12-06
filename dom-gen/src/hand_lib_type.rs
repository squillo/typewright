//! `hand_lib_type`: the lib type a hand type stands for.
//!
//! `TsString`, `TsNumber`, `TsBoolean`, `TsVoid` and `Unknown` are the keywords; `Nullable<T>` is `T | null`,
//! `OrUndefined<T>` is `T | undefined`, `Promise<T>` is `Promise<T>` and `TsArray<T>` is `T[]`; a marker is a
//! reference to the lib type its name folds from. Anything else stands for nothing the check can compare.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The lib type `hand` stands for, or nothing.
pub fn hand_lib_type(
  hand: &crate::hand_type::HandType,
  lib_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
) -> std::option::Option<crate::lib_type::LibType> {
  let keyword = |keyword| std::option::Option::Some(crate::lib_type::LibType::Keyword(keyword));
  match (hand.name.as_str(), hand.arguments.as_slice()) {
    ("TsString", []) => keyword(crate::keyword::Keyword::String),
    ("TsNumber", []) => keyword(crate::keyword::Keyword::Number),
    ("TsBoolean", []) => keyword(crate::keyword::Keyword::Boolean),
    ("TsVoid", []) => keyword(crate::keyword::Keyword::Void),
    ("Unknown", []) => keyword(crate::keyword::Keyword::Unknown),
    ("Nullable", [inner]) => std::option::Option::Some(crate::lib_type::LibType::Union(std::vec![
      hand_lib_type(inner, lib_names)?,
      crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Null),
    ])),
    ("OrUndefined", [inner]) => {
      std::option::Option::Some(crate::lib_type::LibType::Union(std::vec![
        hand_lib_type(inner, lib_names)?,
        crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Undefined),
      ]))
    }
    ("Promise", [inner]) => std::option::Option::Some(crate::lib_type::LibType::Reference {
      name: std::string::String::from("Promise"),
      arguments: std::vec![hand_lib_type(inner, lib_names)?],
    }),
    ("TsArray", [inner]) => std::option::Option::Some(crate::lib_type::LibType::Array(
      std::boxed::Box::new(hand_lib_type(inner, lib_names)?),
    )),
    (name, []) => lib_names
      .get(name)
      .map(|lib| crate::lib_type::LibType::Reference {
        name: lib.clone(),
        arguments: std::vec::Vec::new(),
      }),
    _ => std::option::Option::None,
  }
}

#[cfg(test)]
mod tests {
  fn hand(
    name: &str,
    arguments: std::vec::Vec<crate::hand_type::HandType>,
  ) -> crate::hand_type::HandType {
    crate::hand_type::HandType {
      name: std::string::String::from(name),
      arguments,
    }
  }

  #[test]
  fn each_language_marker_and_each_dom_marker_stands_for_its_lib_type() {
    // Test: each keyword marker, each wrapper (around a DOM marker), and a DOM marker render as their lib types; a
    // wrapper with no argument or two, a wrapper of something unknown, an unknown name and a DOM marker given an
    // argument stand for nothing.
    // Justification: every hand parameter, return and delivered event is compared with the file through this map;
    // a wrong lib type would agree a narrowing that is not one, or refuse an exact match.
    let lib_names: std::collections::BTreeMap<std::string::String, std::string::String> =
      std::iter::once((
        std::string::String::from("HtmlElement"),
        std::string::String::from("HTMLElement"),
      ))
      .collect();
    let element = || hand("HtmlElement", std::vec::Vec::new());
    let text = |hand: &crate::hand_type::HandType| {
      super::hand_lib_type(hand, &lib_names).map(|ty| crate::render_type::render_type(&ty))
    };
    let some = |text: &str| std::option::Option::Some(std::string::String::from(text));
    for (name, expected) in [
      ("TsString", "string"),
      ("TsNumber", "number"),
      ("TsBoolean", "boolean"),
      ("TsVoid", "void"),
      ("Unknown", "unknown"),
      ("HtmlElement", "HTMLElement"),
    ] {
      std::assert_eq!(
        text(&hand(name, std::vec::Vec::new())),
        some(expected),
        "{name}"
      );
    }
    for (name, expected) in [
      ("Nullable", "HTMLElement | null"),
      ("OrUndefined", "HTMLElement | undefined"),
      ("Promise", "Promise<HTMLElement>"),
      ("TsArray", "HTMLElement[]"),
    ] {
      std::assert_eq!(
        text(&hand(name, std::vec![element()])),
        some(expected),
        "{name}"
      );
      std::assert_eq!(
        text(&hand(name, std::vec::Vec::new())),
        std::option::Option::None,
        "{name}"
      );
      std::assert_eq!(
        text(&hand(name, std::vec![element(), element()])),
        std::option::Option::None,
        "{name}"
      );
      std::assert_eq!(
        text(&hand(name, std::vec![hand("TsMap", std::vec::Vec::new())])),
        std::option::Option::None,
        "{name}"
      );
    }
    std::assert_eq!(
      text(&hand("TsString", std::vec![element()])),
      std::option::Option::None
    );
    std::assert_eq!(
      text(&hand("HtmlElement", std::vec![element()])),
      std::option::Option::None
    );
    std::assert_eq!(
      text(&hand("TsMap", std::vec::Vec::new())),
      std::option::Option::None
    );
  }
}
