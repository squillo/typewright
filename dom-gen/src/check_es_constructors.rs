//! `check_es_constructors`: each hand ES constructor against the construct signatures of the class it reads.
//!
//! For a constructor `Block::new_c` reading the class `Class` and constructing the marker `M` (naming the ES type
//! `L`):
//! - `Block::new_c name`: `new_c` is `new_` and the naming rule's fold of `Class` (`new_error` for `Error`);
//! - `Block::new_c class`: `Class` is `L`, and the ES lib declares a global value `L` (a class read of another
//!   class, or of a name with no value, would construct something else, or nothing);
//! - its arguments are matched to a construct signature of the value `Class` (the `new (..)` members of its
//!   `declare var` object type, or of the interface its `declare var` names and that interface's ancestors) whose
//!   arity admits them, whose type parameters are the hand's in order when the hand has any (`T` of `new_promise<T>`,
//!   which then stands for itself), and whose result is `M`'s type, preferring one whose parameters are all the hand's over one
//!   whose parameters merely take them, with defaulted type parameters substituted: then `parameter i` is each exact
//!   or `parameter-subtype` and `return` agrees. With no such signature, `signature` fails.
//!
//! Revision History
//! - 2026-12-24T21:19:16Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Hand-typed, lib-checked (Recommended)"): NEW.
//! - 2026-12-24T22:43:44Z @AI(typewright-v1 0.2.0 Phase D step (b), lane take-in): a test appended last (and `Pair` in its lib): an argument count that fits no overload fits no signature, and an exact overload is chosen before a looser one.
//! - 2026-12-28T15:58:54Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's rulings "resolve + Error reject (Recommended)" and "Keep what lowers (Recommended)"): a hand constructor's type parameters stand for themselves, and an overload fits only when its type parameters are the hand's, in order; a test appended last.
//! - 2026-12-28T18:42:27Z @AI(typewright-v1 0.2.0 overlay promise, on the mutation gate's survivor DGE89): a test appended last, where only a generic overload's type parameter names tell a hand's `T` from a `U`.
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's ruling "Check in place (Recommended)"): the tests' `EsSurface` values name its new `generic_spellings`, empty.

fn construct_signatures<'d>(
  declarations: &'d crate::declarations::Declarations,
  class: &str,
) -> std::vec::Vec<&'d crate::signature::Signature> {
  let members: std::vec::Vec<&crate::member::Member> = match (
    declarations.constructors.get(class),
    declarations.globals.get(class),
  ) {
    (std::option::Option::Some(object), _) => object.members.iter().collect(),
    (
      std::option::Option::None,
      std::option::Option::Some(crate::global_value::GlobalValue {
        ty: crate::lib_type::LibType::Reference { name, arguments },
        ..
      }),
    ) if arguments.is_empty() => {
      let mut walk = std::vec![name.clone()];
      walk.extend(crate::ancestors::ancestors(declarations, name));
      walk
        .iter()
        .filter_map(|owner| declarations.interfaces.get(owner))
        .flat_map(|interface| interface.members.iter())
        .collect()
    }
    _ => std::vec::Vec::new(),
  };
  members
    .into_iter()
    .filter_map(|member| match &member.kind {
      crate::member_kind::MemberKind::Constructor { signature } => {
        std::option::Option::Some(signature)
      }
      _ => std::option::Option::None,
    })
    .collect()
}

/// The findings for every constructor of `es` against `declarations` (the ES lib's model), named by `lib_names`.
pub fn check_es_constructors(
  declarations: &crate::declarations::Declarations,
  es: &crate::es_surface::EsSurface,
  lib_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
) -> std::vec::Vec<crate::finding::Finding> {
  let mut findings = std::vec::Vec::new();
  for constructor in &es.constructors {
    let fact = |what: &str| std::format!("Block::{} {what}", constructor.rust_name);
    let named = std::format!(
      "new_{}",
      crate::fold_member_name::fold_member_name(&constructor.class)
    );
    findings.push(crate::finding::Finding {
      fact: fact("name"),
      hand: constructor.rust_name.clone(),
      agrees: constructor.rust_name == named,
      lib: named,
      sound: std::vec::Vec::new(),
    });
    let class = match lib_names.get(&constructor.constructs.name) {
      std::option::Option::Some(lib)
        if declarations.globals.contains_key(lib)
          || declarations.constructors.contains_key(lib) =>
      {
        lib.clone()
      }
      std::option::Option::Some(lib) => std::format!("(no global `{lib}`)"),
      std::option::Option::None => std::format!(
        "(`{}` names no type of the ES lib's model)",
        crate::hand_type_text::hand_type_text(&constructor.constructs)
      ),
    };
    findings.push(crate::finding::Finding {
      fact: fact("class"),
      hand: constructor.class.clone(),
      agrees: constructor.class == class,
      lib: class,
      sound: std::vec::Vec::new(),
    });
    let mut names = lib_names.clone();
    for parameter in &constructor.type_parameters {
      names.insert(parameter.clone(), parameter.clone());
    }
    let mapped =
      |hand: &crate::hand_type::HandType| crate::hand_lib_type::hand_lib_type(hand, &names);
    let text = |hand: &crate::hand_type::HandType| {
      mapped(hand)
        .map(|ty| crate::render_type::render_type(&ty))
        .unwrap_or_else(|| crate::hand_type_text::hand_type_text(hand))
    };
    let same = |hand: std::option::Option<&crate::lib_type::LibType>,
                lib: &crate::lib_type::LibType| {
      hand.is_some_and(|hand| {
        crate::normalize_type::normalize_type(hand) == crate::normalize_type::normalize_type(lib)
      })
    };
    let subtype = |hand: std::option::Option<&crate::lib_type::LibType>,
                   lib: &crate::lib_type::LibType| {
      hand.is_some_and(|hand| crate::is_subtype::is_subtype(declarations, hand, lib))
    };
    let hand_parameters: std::vec::Vec<std::option::Option<crate::lib_type::LibType>> =
      constructor.parameters.iter().map(mapped).collect();
    let hand_return = mapped(&constructor.constructs);
    let count = constructor.parameters.len();
    let overloads = construct_signatures(declarations, &constructor.class);
    let fitted: std::vec::Vec<(
      std::vec::Vec<crate::lib_type::LibType>,
      crate::lib_type::LibType,
    )> = overloads
      .iter()
      .filter(|overload| {
        let required = overload
          .parameters
          .iter()
          .filter(|each| !each.optional && !each.rest)
          .count();
        let fixed = overload.parameters.iter().filter(|each| !each.rest).count();
        required <= count
          && count <= fixed
          && (constructor.type_parameters.is_empty()
            || overload
              .type_parameters
              .iter()
              .map(|parameter| &parameter.name)
              .eq(&constructor.type_parameters))
      })
      .map(|overload| {
        let substituted =
          |ty| crate::substitute_defaults::substitute_defaults(ty, &overload.type_parameters);
        (
          overload
            .parameters
            .iter()
            .take(count)
            .map(|each| substituted(&each.ty))
            .collect(),
          substituted(&overload.returns),
        )
      })
      .collect();
    let matches = |(parameters, returns): &(
      std::vec::Vec<crate::lib_type::LibType>,
      crate::lib_type::LibType,
    ),
                   loose: bool| {
      same(hand_return.as_ref(), returns)
        && hand_parameters
          .iter()
          .zip(parameters)
          .all(|(hand, lib)| same(hand.as_ref(), lib) || (loose && subtype(hand.as_ref(), lib)))
    };
    let chosen = fitted
      .iter()
      .find(|overload| matches(overload, false))
      .or_else(|| fitted.iter().find(|overload| matches(overload, true)));
    match chosen {
      std::option::Option::Some((parameters, returns)) => {
        for (at, ((hand, mapped), lib)) in constructor
          .parameters
          .iter()
          .zip(&hand_parameters)
          .zip(parameters)
          .enumerate()
        {
          findings.push(crate::finding::Finding {
            fact: fact(&std::format!("parameter {}", at + 1)),
            hand: text(hand),
            lib: crate::render_type::render_type(lib),
            agrees: same(mapped.as_ref(), lib),
            sound: if subtype(mapped.as_ref(), lib) {
              std::vec![crate::deviation_kind::DeviationKind::ParameterSubtype]
            } else {
              std::vec::Vec::new()
            },
          });
        }
        findings.push(crate::finding::Finding {
          fact: fact("return"),
          hand: text(&constructor.constructs),
          lib: crate::render_type::render_type(returns),
          agrees: true,
          sound: std::vec::Vec::new(),
        });
      }
      std::option::Option::None => {
        let hand_texts: std::vec::Vec<std::string::String> =
          constructor.parameters.iter().map(text).collect();
        let lib_texts: std::vec::Vec<std::string::String> = overloads
          .iter()
          .map(|overload| {
            std::format!(
              "new {}",
              crate::render_type::render_type(&crate::lib_type::LibType::Function(
                std::boxed::Box::new((*overload).clone()),
              ))
            )
          })
          .collect();
        findings.push(crate::finding::Finding {
          fact: fact("signature"),
          hand: std::format!(
            "new ({}) => {}",
            hand_texts.join(", "),
            text(&constructor.constructs)
          ),
          lib: lib_texts.join(" / "),
          agrees: false,
          sound: std::vec::Vec::new(),
        });
      }
    }
  }
  findings
}

#[cfg(test)]
mod tests {
  const LIB: &str = "
interface Error { message: string; }
interface ErrorOptions { cause?: unknown; }
interface ErrorConstructor { new (message?: string, options?: ErrorOptions): Error; (message?: string): Error; readonly prototype: Error; }
declare var Error: ErrorConstructor;
interface Base { new (value: string | number): Wide; }
interface WideConstructor extends Base {}
interface Wide { value: string; }
declare var Wide: WideConstructor;
interface Plain { }
declare var Plain: { prototype: Plain; new (a: string, ...rest: string[]): Plain; };
interface Valueless { }
interface Pair { }
declare var Pair: { prototype: Pair; new (a: string | number): Pair; new (a: string): Pair; };
";

  fn check(
    constructors: &[(&str, &str, &[&str], &str)],
  ) -> std::vec::Vec<(
    std::string::String,
    bool,
    std::string::String,
    std::string::String,
    std::string::String,
  )> {
    let declarations = match crate::parse_declarations::parse_declarations(LIB) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let lib_names = match crate::lib_names::lib_names(&declarations) {
      std::result::Result::Ok(lib_names) => lib_names,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let hand = |name: &str| crate::hand_type::HandType {
      name: std::string::String::from(name),
      arguments: std::vec::Vec::new(),
    };
    let es = crate::es_surface::EsSurface {
      generic_spellings: std::collections::BTreeMap::new(),
      spellings: std::collections::BTreeMap::new(),
      constructors: constructors
        .iter()
        .map(|(rust_name, class, parameters, constructs)| {
          crate::hand_constructor::HandConstructor {
            rust_name: std::string::String::from(*rust_name),
            class: std::string::String::from(*class),
            parameters: parameters.iter().map(|parameter| hand(parameter)).collect(),
            constructs: hand(constructs),
            file: std::string::String::from("src/rust/es/c.rs"),
            type_parameters: std::vec::Vec::new(),
          }
        })
        .collect(),
    };
    super::check_es_constructors(&declarations, &es, &lib_names)
      .into_iter()
      .map(|finding| {
        (
          finding.fact,
          finding.agrees,
          finding.hand,
          finding.lib,
          finding
            .sound
            .iter()
            .map(|kind| kind.text())
            .collect::<std::vec::Vec<_>>()
            .join(", "),
        )
      })
      .collect()
  }

  fn row(
    fact: &str,
    agrees: bool,
    hand: &str,
    lib: &str,
  ) -> (
    std::string::String,
    bool,
    std::string::String,
    std::string::String,
    std::string::String,
  ) {
    proved(fact, agrees, hand, lib, "")
  }

  fn proved(
    fact: &str,
    agrees: bool,
    hand: &str,
    lib: &str,
    sound: &str,
  ) -> (
    std::string::String,
    bool,
    std::string::String,
    std::string::String,
    std::string::String,
  ) {
    (
      std::string::String::from(fact),
      agrees,
      std::string::String::from(hand),
      std::string::String::from(lib),
      std::string::String::from(sound),
    )
  }

  #[test]
  fn a_constructor_matching_a_construct_signature_agrees_on_every_fact() {
    // Test: `new_error` of `Error` taking a string, and of no argument, each agree on its name, class, parameters and
    // return (the `new` overload, never the call signature beside it); `new_wide` of `Wide` taking a string matches the
    // `new` its interface inherits from `Base`, its parameter a `parameter-subtype` of `string | number` (an exact
    // parameter is proved one too, as `check_members` proves it); and
    // `new_plain` of `Plain`, whose `declare var` is an object type, matches its `new` with the rest left unfilled.
    // Justification: these are the shapes the ES lib declares a constructor in; one misread would report a hand
    // constructor that agrees as a deviation, or match one to a signature TypeScript would not choose.
    std::assert_eq!(
      check(&[
        ("new_error", "Error", &["TsString"], "Error"),
        ("new_error", "Error", &[], "Error"),
      ]),
      [
        row("Block::new_error name", true, "new_error", "new_error"),
        row("Block::new_error class", true, "Error", "Error"),
        proved(
          "Block::new_error parameter 1",
          true,
          "string",
          "string",
          "parameter-subtype"
        ),
        row("Block::new_error return", true, "Error", "Error"),
        row("Block::new_error name", true, "new_error", "new_error"),
        row("Block::new_error class", true, "Error", "Error"),
        row("Block::new_error return", true, "Error", "Error"),
      ]
    );
    let wide = check(&[("new_wide", "Wide", &["TsString"], "Wide")]);
    std::assert_eq!(
      wide[2],
      proved(
        "Block::new_wide parameter 1",
        false,
        "string",
        "string | number",
        "parameter-subtype"
      )
    );
    std::assert_eq!(wide[3], row("Block::new_wide return", true, "Wide", "Wide"));
    std::assert_eq!(
      check(&[("new_plain", "Plain", &["TsString"], "Plain")]),
      [
        row("Block::new_plain name", true, "new_plain", "new_plain"),
        row("Block::new_plain class", true, "Plain", "Plain"),
        proved(
          "Block::new_plain parameter 1",
          true,
          "string",
          "string",
          "parameter-subtype"
        ),
        row("Block::new_plain return", true, "Plain", "Plain"),
      ]
    );
  }

  #[test]
  fn a_constructor_that_reads_another_class_or_fits_no_signature_disagrees() {
    // Test: a constructor misnamed for its class; one reading `Wide` for an `Error`; one constructing a type with no
    // global value, and one constructing a type the model does not hold; one taking a number, one taking three
    // strings, and one constructing a `Wide` from `Error`'s class each disagree, with no kind to excuse them.
    // Justification: these are the unsound constructors: the wrong class, a value of another type, or arguments no
    // construct signature takes, each of which would build `new C(..)` that TypeScript refuses or types otherwise.
    let found = check(&[
      ("new_err", "Error", &["TsString"], "Error"),
      ("new_wide", "Wide", &["TsString"], "Error"),
      ("new_valueless", "Valueless", &[], "Valueless"),
      ("new_other", "Other", &[], "Other"),
      ("new_error", "Error", &["TsNumber"], "Error"),
      (
        "new_error",
        "Error",
        &["TsString", "TsString", "TsString"],
        "Error",
      ),
      ("new_error", "Error", &["TsString"], "Wide"),
    ]);
    let failing: std::vec::Vec<_> = found.into_iter().filter(|finding| !finding.1).collect();
    std::assert_eq!(
      failing,
      [
        row("Block::new_err name", false, "new_err", "new_error"),
        row("Block::new_wide class", false, "Wide", "Error"),
        row(
          "Block::new_wide signature",
          false,
          "new (string) => Error",
          "new (value: string | number) => Wide"
        ),
        row(
          "Block::new_valueless class",
          false,
          "Valueless",
          "(no global `Valueless`)"
        ),
        row(
          "Block::new_valueless signature",
          false,
          "new () => Valueless",
          ""
        ),
        row(
          "Block::new_other class",
          false,
          "Other",
          "(`Other` names no type of the ES lib's model)"
        ),
        row("Block::new_other signature", false, "new () => Other", ""),
        row(
          "Block::new_error signature",
          false,
          "new (number) => Error",
          "new (message?: string, options?: ErrorOptions) => Error"
        ),
        row(
          "Block::new_error signature",
          false,
          "new (string, string, string) => Error",
          "new (message?: string, options?: ErrorOptions) => Error"
        ),
        row("Block::new_error class", false, "Error", "Wide"),
        row(
          "Block::new_error signature",
          false,
          "new (string) => Wide",
          "new (message?: string, options?: ErrorOptions) => Error"
        ),
      ]
    );
  }

  #[test]
  fn the_arguments_fit_an_overload_and_an_exact_overload_is_chosen_before_a_looser_one() {
    // Test: three arguments for `Error`, whose overload takes two, and none for `Plain`, whose overload needs one, each
    // fit no signature, even where the arguments they share with it agree; a string for `Pair`, whose first overload
    // takes `string | number` and whose second takes `string`, matches the second, exactly; and a boolean for `Pair`
    // fits neither, its signature fact naming both overloads.
    // Justification: TypeScript takes an overload only when the argument count fits it, and a construct signature
    // that matches exactly is the one to compare against: a looser one first would report a sound constructor as a
    // deviation, and a count that does not fit would match a constructor TypeScript refuses.
    std::assert_eq!(
      check(&[
        (
          "new_error",
          "Error",
          &["TsString", "ErrorOptions", "TsString"],
          "Error",
        ),
        ("new_plain", "Plain", &[], "Plain"),
        ("new_pair", "Pair", &["TsString"], "Pair"),
        ("new_pair", "Pair", &["TsBoolean"], "Pair"),
      ]),
      [
        row("Block::new_error name", true, "new_error", "new_error"),
        row("Block::new_error class", true, "Error", "Error"),
        row(
          "Block::new_error signature",
          false,
          "new (string, ErrorOptions, string) => Error",
          "new (message?: string, options?: ErrorOptions) => Error"
        ),
        row("Block::new_plain name", true, "new_plain", "new_plain"),
        row("Block::new_plain class", true, "Plain", "Plain"),
        row(
          "Block::new_plain signature",
          false,
          "new () => Plain",
          "new (a: string, ...rest: string[]) => Plain"
        ),
        row("Block::new_pair name", true, "new_pair", "new_pair"),
        row("Block::new_pair class", true, "Pair", "Pair"),
        proved(
          "Block::new_pair parameter 1",
          true,
          "string",
          "string",
          "parameter-subtype"
        ),
        row("Block::new_pair return", true, "Pair", "Pair"),
        row("Block::new_pair name", true, "new_pair", "new_pair"),
        row("Block::new_pair class", true, "Pair", "Pair"),
        row(
          "Block::new_pair signature",
          false,
          "new (boolean) => Pair",
          "new (a: string | number) => Pair / new (a: string) => Pair"
        ),
      ]
    );
  }

  #[test]
  fn a_generic_constructor_fits_when_its_type_parameters_are_the_hands_and_its_executor_narrows_libs()
   {
    // Test: `new_promise<T>` taking `Fn2<Fn1<T, TsVoid>, Fn1<Error, TsVoid>, TsVoid>` and constructing `Promise<T>`
    // agrees on its name, class and return, and takes lib's executor parameter as a proven parameter subtype; the same
    // hand whose type parameter is named `U` fits no signature.
    // Justification: `PromiseConstructor`'s construct signature is generic, so the hand's `T` must be lib's `T` for the
    // comparison to mean anything, and the narrowed executor (a settled resolve, an Error-only reject) is sound only
    // because lib's executor parameters are subtypes of the hand's; a `U` the lib never declares compares nothing.
    let declarations = match crate::parse_declarations::parse_declarations(
      "interface Error { message: string; }\ninterface Promise<T> { }\ninterface PromiseLike<T> { }\ninterface PromiseConstructor { new <T>(executor: (resolve: (value: T | PromiseLike<T>) => void, reject: (reason?: any) => void) => void): Promise<T>; }\ndeclare var Promise: PromiseConstructor;\n",
    ) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let lib_names = match crate::lib_names::lib_names(&declarations) {
      std::result::Result::Ok(lib_names) => lib_names,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let hand = |name: &str, arguments: std::vec::Vec<crate::hand_type::HandType>| {
      crate::hand_type::HandType {
        name: std::string::String::from(name),
        arguments,
      }
    };
    let findings = |parameter: &str| {
      let named = || hand(parameter, std::vec::Vec::new());
      let void = || hand("TsVoid", std::vec::Vec::new());
      let es = crate::es_surface::EsSurface {
        generic_spellings: std::collections::BTreeMap::new(),
        spellings: std::collections::BTreeMap::new(),
        constructors: std::vec![crate::hand_constructor::HandConstructor {
          rust_name: std::string::String::from("new_promise"),
          class: std::string::String::from("Promise"),
          parameters: std::vec![hand(
            "Fn2",
            std::vec![
              hand("Fn1", std::vec![named(), void()]),
              hand(
                "Fn1",
                std::vec![hand("Error", std::vec::Vec::new()), void()]
              ),
              void(),
            ]
          )],
          constructs: hand("Promise", std::vec![named()]),
          file: std::string::String::from("src/rust/es/new_promise.rs"),
          type_parameters: std::vec![std::string::String::from(parameter)],
        }],
      };
      super::check_es_constructors(&declarations, &es, &lib_names)
        .into_iter()
        .map(|finding| (finding.fact, finding.agrees, finding.sound))
        .collect::<std::vec::Vec<_>>()
    };
    let fact = |what: &str| std::format!("Block::new_promise {what}");
    std::assert_eq!(
      findings("T"),
      [
        (fact("name"), true, std::vec::Vec::new()),
        (fact("class"), true, std::vec::Vec::new()),
        (
          fact("parameter 1"),
          false,
          std::vec![crate::deviation_kind::DeviationKind::ParameterSubtype]
        ),
        (fact("return"), true, std::vec::Vec::new()),
      ]
    );
    std::assert_eq!(
      findings("U")
        .into_iter()
        .map(|(fact, agrees, _)| (fact, agrees))
        .collect::<std::vec::Vec<_>>(),
      [
        (fact("name"), true),
        (fact("class"), true),
        (fact("signature"), false),
      ]
    );
  }

  #[test]
  fn a_generic_overload_fits_only_the_hand_whose_type_parameters_are_its_own() {
    // Test: a hand `new_cell<T>` taking a `T` fits lib's `new <T>(value: any): Cell`, and takes `any` as a proven
    // parameter subtype; the same hand whose type parameter is named `U` fits no signature, though a `U` is an `any`.
    // Justification: a parameter of `any` takes every type, so only the type parameter's name tells that the hand's
    // `T` is lib's; a hand naming another would compare a type lib never declared.
    let declarations = match crate::parse_declarations::parse_declarations(
      "interface Cell { }\ninterface CellConstructor { new <T>(value: any): Cell; }\ndeclare var Cell: CellConstructor;\n",
    ) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let lib_names = match crate::lib_names::lib_names(&declarations) {
      std::result::Result::Ok(lib_names) => lib_names,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let hand = |name: &str| crate::hand_type::HandType {
      name: std::string::String::from(name),
      arguments: std::vec::Vec::new(),
    };
    let findings = |parameter: &str| {
      let es = crate::es_surface::EsSurface {
        generic_spellings: std::collections::BTreeMap::new(),
        spellings: std::collections::BTreeMap::new(),
        constructors: std::vec![crate::hand_constructor::HandConstructor {
          rust_name: std::string::String::from("new_cell"),
          class: std::string::String::from("Cell"),
          parameters: std::vec![hand(parameter)],
          constructs: hand("Cell"),
          file: std::string::String::from("src/rust/es/new_cell.rs"),
          type_parameters: std::vec![std::string::String::from(parameter)],
        }],
      };
      super::check_es_constructors(&declarations, &es, &lib_names)
        .into_iter()
        .map(|finding| (finding.fact, finding.agrees))
        .collect::<std::vec::Vec<_>>()
    };
    let fact = |what: &str| std::format!("Block::new_cell {what}");
    std::assert_eq!(
      findings("T"),
      [
        (fact("name"), true),
        (fact("class"), true),
        (fact("parameter 1"), false),
        (fact("return"), true),
      ]
    );
    std::assert_eq!(
      findings("U"),
      [
        (fact("name"), true),
        (fact("class"), true),
        (fact("signature"), false),
      ]
    );
  }
}
