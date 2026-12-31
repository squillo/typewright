//! `hand_lib_type`: the lib type a hand type stands for.
//!
//! `TsString`, `TsNumber`, `TsBoolean`, `TsVoid` and `Unknown` are the keywords; `Nullable<T>` is `T | null`,
//! `OrUndefined<T>` is `T | undefined`, `Promise<T>` is `Promise<T>`, `TsArray<T>` is `T[]`, `TsMap<T>` is
//! `Map<string, T>`, `TsSet<T>` is `Set<T>` and `WeakSet<T>` is `WeakSet<T>`; `FnN<A, .., R>` is the function
//! `(a: A, ..) => R` of its N parameters, named `a`, `b` and on in order; a marker is a reference to the lib type its
//! name folds from. Anything else stands for nothing the check can compare.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-28T15:58:54Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's rulings "resolve + Error reject (Recommended)" and "Keep what lowers (Recommended)"): `FnN<A, .., R>` stands for the function of its N parameters; a test appended last.
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's ruling "Check in place (Recommended)"): `TsMap<T>` is `Map<string, T>` and `TsSet<T>` is `Set<T>`, with a test.
//! - 2026-12-30T15:10:22Z @AI(typewright-v1 0.2.0 Phase D step (b), WeakSet, on the owner's ruling "Sealed WeakKey trait (Recommended)"): `WeakSet<T>` stands for `WeakSet<T>`; a test, appended last.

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
    ("TsMap", [value]) => std::option::Option::Some(crate::lib_type::LibType::Reference {
      name: std::string::String::from("Map"),
      arguments: std::vec![
        crate::lib_type::LibType::Keyword(crate::keyword::Keyword::String),
        hand_lib_type(value, lib_names)?,
      ],
    }),
    ("TsSet", [value]) => std::option::Option::Some(crate::lib_type::LibType::Reference {
      name: std::string::String::from("Set"),
      arguments: std::vec![hand_lib_type(value, lib_names)?],
    }),
    ("WeakSet", [value]) => std::option::Option::Some(crate::lib_type::LibType::Reference {
      name: std::string::String::from("WeakSet"),
      arguments: std::vec![hand_lib_type(value, lib_names)?],
    }),
    (name, [parameters @ .., returns])
      if name
        .strip_prefix("Fn")
        .and_then(|arity| arity.parse::<usize>().ok())
        == std::option::Option::Some(parameters.len()) =>
    {
      std::option::Option::Some(crate::lib_type::LibType::Function(std::boxed::Box::new(
        crate::signature::Signature {
          type_parameters: std::vec::Vec::new(),
          this: std::option::Option::None,
          parameters: parameters
            .iter()
            .zip('a'..='z')
            .map(|(parameter, name)| {
              std::option::Option::Some(crate::parameter::Parameter {
                name: name.to_string(),
                ty: hand_lib_type(parameter, lib_names)?,
                optional: false,
                rest: false,
              })
            })
            .collect::<std::option::Option<std::vec::Vec<_>>>()?,
          returns: hand_lib_type(returns, lib_names)?,
        },
      )))
    }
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

  #[test]
  fn a_function_marker_stands_for_the_function_of_its_parameters() {
    // Test: `Fn2<Fn1<T, TsVoid>, Error, TsNumber>`, with `T` and `Error` named, renders `(a: (a: T) => void, b: Error)
    // => number`; `Fn0<TsVoid>` renders `() => void`; `Fn2` given two arguments, `Fn` given one and `Fn1` of an
    // unknown name stand for nothing.
    // Justification: the hand `new_promise` takes its executor as nested function markers, which the check compares
    // with lib's executor; a marker whose arity does not match its arguments is no function TypeScript would print.
    let lib_names: std::collections::BTreeMap<std::string::String, std::string::String> =
      [("T", "T"), ("Error", "Error")]
        .map(|(hand, lib)| {
          (
            std::string::String::from(hand),
            std::string::String::from(lib),
          )
        })
        .into_iter()
        .collect();
    let rendered = |hand: &crate::hand_type::HandType| {
      super::hand_lib_type(hand, &lib_names).map(|ty| crate::render_type::render_type(&ty))
    };
    let void = || hand("TsVoid", std::vec::Vec::new());
    std::assert_eq!(
      rendered(&hand(
        "Fn2",
        std::vec![
          hand("Fn1", std::vec![hand("T", std::vec::Vec::new()), void()]),
          hand("Error", std::vec::Vec::new()),
          hand("TsNumber", std::vec::Vec::new()),
        ]
      ))
      .as_deref(),
      std::option::Option::Some("(a: (a: T) => void, b: Error) => number")
    );
    std::assert_eq!(
      rendered(&hand("Fn0", std::vec![void()])).as_deref(),
      std::option::Option::Some("() => void")
    );
    std::assert_eq!(
      rendered(&hand("Fn2", std::vec![void(), void()])),
      std::option::Option::None
    );
    std::assert_eq!(
      rendered(&hand("Fn", std::vec![void()])),
      std::option::Option::None
    );
    std::assert_eq!(
      rendered(&hand(
        "Fn1",
        std::vec![hand("Missing", std::vec::Vec::new()), void()]
      )),
      std::option::Option::None
    );
  }
  #[test]
  fn a_map_and_a_set_stand_for_their_classes_of_their_arguments() {
    // Test: `TsMap<TsNumber>` stands for `Map<string, number>` and `TsSet<HtmlElement>` for `Set<HTMLElement>`; a map
    // or a set of something unknown, or given two arguments or none, stands for nothing.
    // Justification: a map's members are checked on this type; a wrong key or value type would agree a member that
    // takes another.
    let lib_names: std::collections::BTreeMap<std::string::String, std::string::String> =
      std::iter::once((
        std::string::String::from("HtmlElement"),
        std::string::String::from("HTMLElement"),
      ))
      .collect();
    let named = |name: &str| hand(name, std::vec::Vec::new());
    let text = |hand: &crate::hand_type::HandType| {
      super::hand_lib_type(hand, &lib_names).map(|ty| crate::render_type::render_type(&ty))
    };
    std::assert_eq!(
      text(&hand("TsMap", std::vec![named("TsNumber")])).as_deref(),
      std::option::Option::Some("Map<string, number>")
    );
    std::assert_eq!(
      text(&hand("TsSet", std::vec![named("HtmlElement")])).as_deref(),
      std::option::Option::Some("Set<HTMLElement>")
    );
    for name in ["TsMap", "TsSet"] {
      for arguments in [
        std::vec![named("Unknowable")],
        std::vec![named("TsNumber"), named("TsNumber")],
        std::vec::Vec::new(),
      ] {
        std::assert_eq!(
          text(&hand(name, arguments.clone())),
          std::option::Option::None,
          "{name}{arguments:?}"
        );
      }
    }
  }
  #[test]
  fn a_weak_set_stands_for_its_class_of_its_argument() {
    // Test: `WeakSet<HtmlElement>` stands for `WeakSet<HTMLElement>`; a weak set of something unknown, or given two
    // arguments or none, stands for nothing.
    // Justification: a weak set's members are checked on this type; another class or argument would agree an `add`
    // that marks another kind of value.
    let lib_names: std::collections::BTreeMap<std::string::String, std::string::String> =
      std::iter::once((
        std::string::String::from("HtmlElement"),
        std::string::String::from("HTMLElement"),
      ))
      .collect();
    let named = |name: &str| hand(name, std::vec::Vec::new());
    let text = |hand: &crate::hand_type::HandType| {
      super::hand_lib_type(hand, &lib_names).map(|ty| crate::render_type::render_type(&ty))
    };
    std::assert_eq!(
      text(&hand("WeakSet", std::vec![named("HtmlElement")])).as_deref(),
      std::option::Option::Some("WeakSet<HTMLElement>")
    );
    for arguments in [
      std::vec![named("Unknowable")],
      std::vec![named("HtmlElement"), named("HtmlElement")],
      std::vec::Vec::new(),
    ] {
      std::assert_eq!(
        text(&hand("WeakSet", arguments.clone())),
        std::option::Option::None,
        "{arguments:?}"
      );
    }
  }
}
