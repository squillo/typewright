//! `expand_hand_alias`: a hand type with each type alias it names replaced by the type the alias stands for.
//!
//! A hand ES file may name a type through an alias of `src/rust/es/` (`pub type PromiseExecutor<T> = Fn2<…>;`), as
//! clippy asks of a type too complex to spell in a signature. The ES lib has no type of the alias's name, so the ES
//! agreement check reads each name of an alias as the type it stands for, the alias's type parameters replaced by the
//! arguments given to it. Arguments are expanded first. An alias given another count of arguments than it has type
//! parameters is left as written, and an alias of an alias stands for the alias it names unexpanded, so the check
//! finds no lib type for either and disagrees.
//!
//! Revision History
//! - 2026-12-28T18:55:12Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's ruling "resolve + Error reject (Recommended)"): NEW. clippy's `type_complexity` refuses `new_promise`'s executor spelled out, so it names `PromiseExecutor<T>`.

fn substituted(
  aliased: &crate::hand_type::HandType,
  parameters: &[std::string::String],
  arguments: &[crate::hand_type::HandType],
) -> crate::hand_type::HandType {
  match parameters
    .iter()
    .zip(arguments)
    .find(|(parameter, _)| **parameter == aliased.name)
  {
    std::option::Option::Some((_, argument)) => argument.clone(),
    std::option::Option::None => crate::hand_type::HandType {
      name: aliased.name.clone(),
      arguments: aliased
        .arguments
        .iter()
        .map(|argument| substituted(argument, parameters, arguments))
        .collect(),
    },
  }
}

/// `hand`, with each name of an alias of `aliases` (by name, its type parameters and the type it stands for) given
/// as many arguments as it has type parameters replaced by that type, each type parameter by its argument.
pub fn expand_hand_alias(
  hand: &crate::hand_type::HandType,
  aliases: &std::collections::BTreeMap<
    std::string::String,
    (
      std::vec::Vec<std::string::String>,
      crate::hand_type::HandType,
    ),
  >,
) -> crate::hand_type::HandType {
  let arguments: std::vec::Vec<crate::hand_type::HandType> = hand
    .arguments
    .iter()
    .map(|argument| expand_hand_alias(argument, aliases))
    .collect();
  match aliases.get(&hand.name) {
    std::option::Option::Some((parameters, aliased)) if parameters.len() == arguments.len() => {
      substituted(aliased, parameters, &arguments)
    }
    _ => crate::hand_type::HandType {
      name: hand.name.clone(),
      arguments,
    },
  }
}

#[cfg(test)]
mod tests {
  fn named(
    name: &str,
    arguments: std::vec::Vec<crate::hand_type::HandType>,
  ) -> crate::hand_type::HandType {
    crate::hand_type::HandType {
      name: std::string::String::from(name),
      arguments,
    }
  }

  fn bare(name: &str) -> crate::hand_type::HandType {
    named(name, std::vec::Vec::new())
  }

  #[test]
  fn an_alias_is_its_type_with_each_parameter_its_argument_even_inside_another_type() {
    // Test: with `Executor<T> = Fn2<Fn1<T, TsVoid>, Fn1<Error, TsVoid>, TsVoid>`, `Executor<TsString>` is that type
    // with `TsString` for `T`, nested two deep; `Promise<Executor<TsString>>` expands its argument; `Executor` given
    // two arguments, `Executor` given none and a name of no alias are left as written, and `Again`, an alias of
    // `Executor<TsString>`, is that alias unexpanded.
    // Justification: the ES agreement check compares the expanded type with lib's, so a parameter left in place, or
    // an argument not expanded, would compare a type lib never declared; an alias given the wrong arguments is no
    // type Rust accepts, and an alias of an alias is not expanded twice, so each reaches the check and disagrees.
    let executor = |value: crate::hand_type::HandType| {
      named(
        "Fn2",
        std::vec![
          named("Fn1", std::vec![value, bare("TsVoid")]),
          named("Fn1", std::vec![bare("Error"), bare("TsVoid")]),
          bare("TsVoid"),
        ],
      )
    };
    let aliases = std::collections::BTreeMap::from([
      (
        std::string::String::from("Executor"),
        (
          std::vec![std::string::String::from("T")],
          executor(bare("T")),
        ),
      ),
      (
        std::string::String::from("Again"),
        (
          std::vec::Vec::new(),
          named("Executor", std::vec![bare("TsString")]),
        ),
      ),
    ]);
    let expand = |hand: &crate::hand_type::HandType| super::expand_hand_alias(hand, &aliases);
    std::assert_eq!(
      expand(&named("Executor", std::vec![bare("TsString")])),
      executor(bare("TsString"))
    );
    std::assert_eq!(
      expand(&named(
        "Promise",
        std::vec![named("Executor", std::vec![bare("TsString")])]
      )),
      named("Promise", std::vec![executor(bare("TsString"))])
    );
    let left = [
      named("Executor", std::vec![bare("TsString"), bare("TsNumber")]),
      bare("Executor"),
      named("Promise", std::vec![bare("T")]),
    ];
    for hand in &left {
      std::assert_eq!(&expand(hand), hand);
    }
    std::assert_eq!(
      expand(&bare("Again")),
      named("Executor", std::vec![bare("TsString")])
    );
  }
}
