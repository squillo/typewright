//! `check_es_markers`: each hand ES marker's spelling, ancestry and reach against the ES lib's model.
//!
//! For a marker `M` naming the ES type `L`:
//! - `spelling of M`: `spelling` is `TsType::Named` of `L` (`Named(L)`); a marker spelled any other way reads
//!   `another TsType` and disagrees. A generic marker's spelling (`generic_spellings`, `Map<string, T>`) is set against
//!   `L` over its own type parameters (`Map<K, V>`, `generic_spelling`): it agrees when the two are one text and it is
//!   the spelling the member check reads the marker as (`hand_lib_type`), and it is `instantiated` when it is that
//!   spelling and names `L` with as many arguments as `L` has type parameters, each a type parameter of the marker where
//!   `L`'s has no constraint or where it is bounded by the trait `ES_BOUND_TRAITS` pairs with the constraint
//!   (`WeakSet<T>` over `T: WeakKey` for `WeakSet<T extends WeakKey>`), or a type that meets the constraint; a
//!   spelling whose text is the lib's agrees only where every constraint is met so;
//! - `M extends A` and `ancestors of M`: as `check_markers` compares them, over the ES lib's interfaces (its own
//!   spelling facts, which name the DOM's table, are not the ES markers');
//! - `reach of M`: its `impl Ambient`'s reach is `Everywhere`, since the ES library is part of every place's lib (the
//!   strict check compiles every typed program with `--lib es2022,dom`); a marker with no `Ambient` impl reads
//!   `(none)` and disagrees. A generic marker's reach that is its type parameter's (`<T as Ambient>::Reach`) is
//!   `argument-reach`: a map of DOM elements is reached where they are, which is never wider than everywhere.
//!
//! Revision History
//! - 2026-12-24T21:18:23Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Hand-typed, lib-checked (Recommended)"): NEW.
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's ruling "Check in place (Recommended)"): a generic marker's spelling is set against its interface over its own type parameters, `instantiated` when sound (`generic_spelling`, appended last), and a reach that is its type parameter's is `argument-reach`; a test of each.
//! - 2026-12-30T15:10:22Z @AI(typewright-v1 0.2.0 Phase D step (b), WeakSet, on the owner's ruling "Sealed WeakKey trait (Recommended)"): a type parameter of a generic marker meets a constraint where its bound is the trait `ES_BOUND_TRAITS` pairs with it, and a spelling agrees only where every constraint is met; a test, appended last.

/// The findings for every marker of `surface`, whose spellings `es` holds, against `declarations` (the ES lib's model)
/// named by `lib_names`: every spelling, then each marker's ancestry, then every reach.
pub fn check_es_markers(
  declarations: &crate::declarations::Declarations,
  surface: &crate::hand_surface::HandSurface,
  es: &crate::es_surface::EsSurface,
  lib_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
) -> std::vec::Vec<crate::finding::Finding> {
  let mut findings: std::vec::Vec<crate::finding::Finding> = surface
    .markers
    .iter()
    .map(|marker| {
      if let std::option::Option::Some(generic) = es.generic_spellings.get(&marker.name) {
        return generic_spelling(marker, generic, declarations, lib_names);
      }
      let hand = es.spellings.get(&marker.name).map_or_else(
        || std::string::String::from("another TsType"),
        |name| std::format!("Named({name})"),
      );
      let lib = std::format!("Named({})", marker.lib);
      crate::finding::Finding {
        fact: std::format!("spelling of {}", marker.name),
        agrees: hand == lib,
        hand,
        lib,
        sound: std::vec::Vec::new(),
      }
    })
    .collect();
  findings.extend(
    crate::check_markers::check_markers(declarations, surface, lib_names)
      .into_iter()
      .filter(|finding| !finding.fact.starts_with("spelling of ")),
  );
  findings.extend(surface.markers.iter().map(|marker| {
    let hand = surface
      .reaches
      .get(&marker.name)
      .cloned()
      .unwrap_or_else(|| std::string::String::from("(none)"));
    let argument = es
      .generic_spellings
      .get(&marker.name)
      .is_some_and(|generic| {
        generic
          .parameters
          .iter()
          .any(|parameter| hand == std::format!("<{parameter} as Ambient>::Reach"))
      });
    crate::finding::Finding {
      fact: std::format!("reach of {}", marker.name),
      agrees: hand == "Everywhere",
      hand,
      lib: std::string::String::from("Everywhere"),
      sound: if argument {
        std::vec![crate::deviation_kind::DeviationKind::ArgumentReach]
      } else {
        std::vec::Vec::new()
      },
    }
  }));
  findings
}

/// The `spelling of M` fact of the generic marker `marker`, spelled `generic`.
fn generic_spelling(
  marker: &crate::hand_marker::HandMarker,
  generic: &crate::hand_generic_spelling::HandGenericSpelling,
  declarations: &crate::declarations::Declarations,
  lib_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
) -> crate::finding::Finding {
  let mut names = lib_names.clone();
  for parameter in &generic.parameters {
    names.insert(parameter.clone(), parameter.clone());
  }
  let named = |name: &std::string::String| crate::hand_type::HandType {
    name: name.clone(),
    arguments: std::vec::Vec::new(),
  };
  let mapped: std::option::Option<std::vec::Vec<crate::lib_type::LibType>> = generic
    .arguments
    .iter()
    .map(|argument| crate::hand_lib_type::hand_lib_type(argument, &names))
    .collect();
  let spelled = mapped
    .clone()
    .map(|arguments| crate::lib_type::LibType::Reference {
      name: generic.class.clone(),
      arguments,
    });
  let read = crate::hand_lib_type::hand_lib_type(
    &crate::hand_type::HandType {
      name: marker.name.clone(),
      arguments: generic.parameters.iter().map(named).collect(),
    },
    &names,
  );
  let parameters = declarations
    .interfaces
    .get(&marker.lib)
    .map(|interface| interface.type_parameters.as_slice())
    .unwrap_or_default();
  let lib = crate::lib_type::LibType::Reference {
    name: marker.lib.clone(),
    arguments: parameters
      .iter()
      .map(|parameter| crate::lib_type::LibType::Reference {
        name: parameter.name.clone(),
        arguments: std::vec::Vec::new(),
      })
      .collect(),
  };
  let hand = spelled.as_ref().map_or_else(
    || std::string::String::from("another TsType"),
    crate::render_type::render_type,
  );
  let lib = crate::render_type::render_type(&lib);
  let bound = spelled.is_some() && spelled == read;
  let met = generic
    .arguments
    .iter()
    .zip(mapped.iter().flatten())
    .zip(parameters)
    .all(|((argument, ty), parameter)| match &parameter.constraint {
      std::option::Option::None => true,
      std::option::Option::Some(constraint) if generic.parameters.contains(&argument.name) => {
        generic.meets.get(&argument.name).is_some_and(|met| {
          met.iter().any(|lib| {
            *constraint
              == crate::lib_type::LibType::Reference {
                name: lib.clone(),
                arguments: std::vec::Vec::new(),
              }
          })
        })
      }
      std::option::Option::Some(constraint) => {
        crate::is_subtype::is_subtype(declarations, ty, constraint)
      }
    });
  let fits = generic.class == marker.lib && generic.arguments.len() == parameters.len() && met;
  crate::finding::Finding {
    fact: std::format!("spelling of {}", marker.name),
    agrees: bound && hand == lib && met,
    hand,
    lib,
    sound: if bound && fits {
      std::vec![crate::deviation_kind::DeviationKind::Instantiated]
    } else {
      std::vec::Vec::new()
    },
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_marker_agrees_when_it_is_named_as_its_type_reached_everywhere_and_extends_its_ancestors() {
    // Test: with the ES interfaces `Error` and `RangeError extends Error`: `Error` spelled `Named(Error)`, reached
    // `Everywhere`, with no edge, agrees on its three facts; `RangeError`, spelled `Named(Error)`, reached `DomOnly`
    // and extending `Error`, agrees on its edge and ancestors and disagrees on its spelling and reach; a marker with no
    // `Named` spelling reads `another TsType` and one with no reach `(none)`; and no DOM spelling fact is among them.
    // Justification: these are the facts that hold an ES marker to its type; a spelling of another type would let a
    // value be annotated as what it is not, and a reach narrower than `Everywhere` would refuse an ES built-in where
    // every place has it.
    let declarations = match crate::parse_declarations::parse_declarations(
      "interface Error { message: string; }\ninterface RangeError extends Error {}\ninterface URIError extends Error {}\n",
    ) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let lib_names = match crate::lib_names::lib_names(&declarations) {
      std::result::Result::Ok(lib_names) => lib_names,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let marker = |name: &str, lib: &str, extends: &[&str]| crate::hand_marker::HandMarker {
      name: std::string::String::from(name),
      lib: std::string::String::from(lib),
      spelling: crate::hand_spelling::HandSpelling::Other,
      extends: extends
        .iter()
        .map(|edge| std::string::String::from(*edge))
        .collect(),
      file: std::string::String::from("src/rust/es/m.rs"),
    };
    let text = |text: &str| std::string::String::from(text);
    let surface = crate::hand_surface::HandSurface {
      markers: std::vec![
        marker("Error", "Error", &[]),
        marker("RangeError", "RangeError", &["Error"]),
        marker("UriError", "URIError", &[])
      ],
      reaches: std::collections::BTreeMap::from([
        (text("Error"), text("Everywhere")),
        (text("RangeError"), text("DomOnly")),
      ]),
      ..crate::hand_surface::HandSurface::default()
    };
    let es = crate::es_surface::EsSurface {
      generic_spellings: std::collections::BTreeMap::new(),
      spellings: std::collections::BTreeMap::from([
        (text("Error"), text("Error")),
        (text("RangeError"), text("Error")),
      ]),
      constructors: std::vec::Vec::new(),
    };
    let found: std::vec::Vec<(
      std::string::String,
      bool,
      std::string::String,
      std::string::String,
    )> = super::check_es_markers(&declarations, &surface, &es, &lib_names)
      .into_iter()
      .map(|finding| {
        std::assert!(finding.sound.is_empty() || finding.fact.starts_with("ancestors of "));
        (finding.fact, finding.agrees, finding.hand, finding.lib)
      })
      .collect();
    let row =
      |fact: &str, agrees: bool, hand: &str, lib: &str| (text(fact), agrees, text(hand), text(lib));
    std::assert_eq!(
      found,
      [
        row("spelling of Error", true, "Named(Error)", "Named(Error)"),
        row(
          "spelling of RangeError",
          false,
          "Named(Error)",
          "Named(RangeError)"
        ),
        row(
          "spelling of UriError",
          false,
          "another TsType",
          "Named(URIError)"
        ),
        row("ancestors of Error", true, "", ""),
        row("RangeError extends Error", true, "Error", "Error"),
        row("ancestors of RangeError", true, "Error", "Error"),
        row("ancestors of UriError", false, "", "Error"),
        row("reach of Error", true, "Everywhere", "Everywhere"),
        row("reach of RangeError", false, "DomOnly", "Everywhere"),
        row("reach of UriError", false, "(none)", "Everywhere"),
      ]
    );
  }
  #[test]
  fn a_generic_marker_is_spelled_and_reached_over_its_own_type_parameters() {
    // Test: with the ES interfaces `Map<K, V>` and `Set<T>`: `TsSet` spelling `Set<T>` agrees; `TsMap` spelling
    // `Map<string, T>` disagrees and is `instantiated`, as it is where `Map`'s `K extends string`, but not where
    // `K extends number` (its argument misses the constraint) or `V extends number` (a type parameter of the marker
    // stands where the interface's is constrained, even by `unknown`); spelt `Map<number, T>`, where the member check
    // reads it as `Map<string, T>`, it is not; one spelling `Set<string, T>` (another arity), one spelling
    // `Map<string, T>` for the lib `Set`, `TsSet` spelling `Set<T>` for the lib `Bag<T>` (another class of one arity) or
    // for a `Set<T, U>` (an interface of another arity), and `TsBag` spelling `Set<T>`, which the member check reads as
    // nothing, are not, though `TsBag`'s text is the lib's; a spelling with an argument the check cannot map reads
    // `another TsType`; and a reach of `<T as Ambient>::Reach` is `argument-reach`, where `<U as Ambient>::Reach`, naming
    // no type parameter of the marker, is not.
    // Justification: `instantiated` excuses a generic marker's spelling; on any of these unsound spellings it would let
    // a map be annotated as a type whose members are not the ones the hand checked.
    let parse = |text: &str| match crate::parse_declarations::parse_declarations(text) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let set = "interface Set<T> { size: number; }\ninterface Bag<T> { size: number; }\n";
    let declarations = parse(&std::format!(
      "interface Map<K, V> {{ size: number; }}\n{set}"
    ));
    let mut lib_names = match crate::lib_names::lib_names(&declarations) {
      std::result::Result::Ok(lib_names) => lib_names,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let text = |text: &str| std::string::String::from(text);
    for (rust, lib) in [("TsMap", "Map"), ("TsSet", "Set")] {
      lib_names.insert(text(rust), text(lib));
    }
    let named = |name: &str| crate::hand_type::HandType {
      name: text(name),
      arguments: std::vec::Vec::new(),
    };
    let check = |declarations: &crate::declarations::Declarations,
                 name: &str,
                 lib: &str,
                 class: &str,
                 arguments: &[&str],
                 reach: &str| {
      let surface = crate::hand_surface::HandSurface {
        markers: std::vec![crate::hand_marker::HandMarker {
          name: text(name),
          lib: text(lib),
          spelling: crate::hand_spelling::HandSpelling::Other,
          extends: std::vec::Vec::new(),
          file: text("src/rust/m.rs"),
        }],
        reaches: std::collections::BTreeMap::from([(text(name), text(reach))]),
        ..crate::hand_surface::HandSurface::default()
      };
      let es = crate::es_surface::EsSurface {
        generic_spellings: std::collections::BTreeMap::from([(
          text(name),
          crate::hand_generic_spelling::HandGenericSpelling {
            class: text(class),
            arguments: arguments.iter().map(|argument| named(argument)).collect(),
            parameters: std::vec![text("T")],
            meets: std::collections::BTreeMap::new(),
          },
        )]),
        ..crate::es_surface::EsSurface::default()
      };
      super::check_es_markers(declarations, &surface, &es, &lib_names)
        .into_iter()
        .filter(|finding| !finding.fact.starts_with("ancestors of "))
        .map(|finding| {
          (
            finding.fact,
            finding.agrees,
            finding.hand,
            finding.lib,
            finding.sound,
          )
        })
        .collect::<std::vec::Vec<_>>()
    };
    let instantiated = || std::vec![crate::deviation_kind::DeviationKind::Instantiated];
    let argument = || std::vec![crate::deviation_kind::DeviationKind::ArgumentReach];
    let spelling = |name: &str, agrees: bool, hand: &str, lib: &str, sound| {
      (
        std::format!("spelling of {name}"),
        agrees,
        text(hand),
        text(lib),
        sound,
      )
    };
    let reach = |name: &str, hand: &str, sound| {
      (
        std::format!("reach of {name}"),
        false,
        text(hand),
        text("Everywhere"),
        sound,
      )
    };
    let a = "<T as Ambient>::Reach";
    let map = ["TsString", "T"];
    std::assert_eq!(
      check(&declarations, "TsSet", "Set", "Set", &["T"], a),
      [
        spelling("TsSet", true, "Set<T>", "Set<T>", instantiated()),
        reach("TsSet", a, argument())
      ]
    );
    std::assert_eq!(
      check(
        &declarations,
        "TsMap",
        "Map",
        "Map",
        &map,
        "<U as Ambient>::Reach"
      ),
      [
        spelling(
          "TsMap",
          false,
          "Map<string, T>",
          "Map<K, V>",
          instantiated()
        ),
        reach("TsMap", "<U as Ambient>::Reach", std::vec::Vec::new())
      ]
    );
    for (constraints, sound) in [
      ("K extends string, V", instantiated()),
      ("K extends number, V", std::vec::Vec::new()),
      ("K, V extends number", std::vec::Vec::new()),
      ("K, V extends unknown", std::vec::Vec::new()),
    ] {
      let constrained = parse(&std::format!(
        "interface Map<{constraints}> {{ size: number; }}\n{set}"
      ));
      std::assert_eq!(
        check(&constrained, "TsMap", "Map", "Map", &map, a)[0].4,
        sound,
        "{constraints}"
      );
    }
    std::assert_eq!(
      check(&declarations, "TsMap", "Map", "Map", &["TsNumber", "T"], a)[0],
      spelling(
        "TsMap",
        false,
        "Map<number, T>",
        "Map<K, V>",
        std::vec::Vec::new()
      )
    );
    std::assert_eq!(
      check(&declarations, "TsSet", "Set", "Set", &map, a)[0],
      spelling(
        "TsSet",
        false,
        "Set<string, T>",
        "Set<T>",
        std::vec::Vec::new()
      )
    );
    std::assert_eq!(
      check(&declarations, "TsSet", "Set", "Map", &map, a)[0],
      spelling(
        "TsSet",
        false,
        "Map<string, T>",
        "Set<T>",
        std::vec::Vec::new()
      )
    );
    std::assert_eq!(
      check(&declarations, "TsSet", "Bag", "Set", &["T"], a)[0],
      spelling("TsSet", false, "Set<T>", "Bag<T>", std::vec::Vec::new())
    );
    let pair =
      parse("interface Map<K, V> { size: number; }\ninterface Set<T, U> { size: number; }\n");
    std::assert_eq!(
      check(&pair, "TsSet", "Set", "Set", &["T"], a)[0],
      spelling("TsSet", false, "Set<T>", "Set<T, U>", std::vec::Vec::new())
    );
    std::assert_eq!(
      check(&declarations, "TsBag", "Set", "Set", &["T"], a)[0],
      spelling("TsBag", false, "Set<T>", "Set<T>", std::vec::Vec::new())
    );
    std::assert_eq!(
      check(
        &declarations,
        "TsMap",
        "Map",
        "Map",
        &["Unknowable", "T"],
        a
      )[0],
      spelling(
        "TsMap",
        false,
        "another TsType",
        "Map<K, V>",
        std::vec::Vec::new()
      )
    );
  }
  #[test]
  fn a_type_parameter_meets_a_constraint_only_by_the_trait_that_stands_for_it() {
    // Test: with the ES interfaces `WeakKey`, `Other` and `WeakSet<T extends WeakKey>`, a marker `WeakSet` spelling
    // `WeakSet<T>` agrees and is `instantiated` where its `T` meets `WeakKey`, alone or among others; where `T` meets
    // nothing, meets only `Other`, or where only another name (`U`) meets `WeakKey`, its text is the lib's and it
    // neither agrees nor is `instantiated`.
    // Justification: a `WeakSet` holds only objects; a spelling agreed over a `T` that is not bounded by the trait
    // standing for `WeakKey` would let a typed program declare a weak set of strings, which TypeScript refuses.
    let declarations = match crate::parse_declarations::parse_declarations(
      "interface WeakKey { size: number; }\ninterface Other { size: number; }\ninterface WeakSet<T extends WeakKey> { size: number; }\n",
    ) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let lib_names = match crate::lib_names::lib_names(&declarations) {
      std::result::Result::Ok(lib_names) => lib_names,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let text = |text: &str| std::string::String::from(text);
    let spelling = |meets: &[(&str, &[&str])]| {
      let surface = crate::hand_surface::HandSurface {
        markers: std::vec![crate::hand_marker::HandMarker {
          name: text("WeakSet"),
          lib: text("WeakSet"),
          spelling: crate::hand_spelling::HandSpelling::Other,
          extends: std::vec::Vec::new(),
          file: text("src/rust/es/weak_set.rs"),
        }],
        ..crate::hand_surface::HandSurface::default()
      };
      let es = crate::es_surface::EsSurface {
        generic_spellings: std::collections::BTreeMap::from([(
          text("WeakSet"),
          crate::hand_generic_spelling::HandGenericSpelling {
            class: text("WeakSet"),
            arguments: std::vec![crate::hand_type::HandType {
              name: text("T"),
              arguments: std::vec::Vec::new(),
            }],
            parameters: std::vec![text("T")],
            meets: meets
              .iter()
              .map(|(parameter, constraints)| {
                (
                  text(parameter),
                  constraints
                    .iter()
                    .map(|constraint| text(constraint))
                    .collect(),
                )
              })
              .collect(),
          },
        )]),
        ..crate::es_surface::EsSurface::default()
      };
      super::check_es_markers(&declarations, &surface, &es, &lib_names)
        .into_iter()
        .find(|finding| finding.fact == "spelling of WeakSet")
        .map(|finding| (finding.agrees, finding.hand, finding.lib, finding.sound))
    };
    let lib = || (text("WeakSet<T>"), text("WeakSet<T>"));
    for meets in [
      &[("T", &["WeakKey"][..])][..],
      &[("T", &["Other", "WeakKey"][..])][..],
    ] {
      let (hand, file) = lib();
      std::assert_eq!(
        spelling(meets),
        std::option::Option::Some((
          true,
          hand,
          file,
          std::vec![crate::deviation_kind::DeviationKind::Instantiated]
        )),
        "{meets:?}"
      );
    }
    for meets in [
      &[][..],
      &[("T", &["Other"][..])][..],
      &[("U", &["WeakKey"][..])][..],
    ] {
      let (hand, file) = lib();
      std::assert_eq!(
        spelling(meets),
        std::option::Option::Some((false, hand, file, std::vec::Vec::new())),
        "{meets:?}"
      );
    }
  }
}
