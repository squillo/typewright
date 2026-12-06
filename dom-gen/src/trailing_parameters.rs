//! `trailing_parameters`: the optional and rest parameters of a method that its generated call takes.
//!
//! They follow the required ones, and each may be left out, so a call that stops before any of them is one TypeScript
//! accepts. The call takes them in order up to the first whose type does not map yet (the owner's ruling "Stop at first
//! unmapped"): an optional parameter at its type, and a rest parameter, which the file writes as an array `T[]`, at its
//! element type `T`. That one and every one after it are left out, named in the call's doc as waiting, and the call
//! gains them when their mechanism lands. A rest parameter not written as `T[]` is left out the same way. A required
//! parameter after an optional one is not TypeScript, and then the method is not offered.
//!
//! Revision History
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) optional and rest arguments, on the owner's rulings "Given or None" and "Stop at first unmapped"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The optional and rest parameters the call takes, given the `trailing` parameters after the required ones, the
/// model `dom` and the marker `places` (as `map_type` takes them); `None` when one of `trailing` is required.
pub fn trailing_parameters(
  dom: &crate::declarations::Declarations,
  places: &std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  >,
  trailing: &[crate::parameter::Parameter],
) -> std::option::Option<crate::trailing::Trailing> {
  if trailing
    .iter()
    .any(|parameter| !parameter.optional && !parameter.rest)
  {
    return std::option::Option::None;
  }
  let mut taken = crate::trailing::Trailing::default();
  for (index, parameter) in trailing.iter().enumerate() {
    let ty = match (&parameter.ty, parameter.rest) {
      (crate::lib_type::LibType::Array(element), true) => {
        std::option::Option::Some(element.as_ref())
      }
      (_, true) => std::option::Option::None,
      (ty, false) => std::option::Option::Some(ty),
    };
    let std::option::Option::Some(mapped) =
      ty.and_then(|ty| crate::map_type::map_type(dom, places, ty))
    else {
      taken.waiting = trailing
        .iter()
        .skip(index)
        .map(|left| {
          let name = crate::fold_member_name::fold_member_name(&left.name);
          if left.rest {
            std::format!("...{name}")
          } else {
            std::format!("{name}?")
          }
        })
        .collect();
      break;
    };
    let name = crate::fold_member_name::fold_member_name(&parameter.name);
    if parameter.rest {
      taken.rest = std::option::Option::Some((name, mapped));
    } else {
      taken.optional.push((name, mapped));
    }
  }
  std::option::Option::Some(taken)
}

#[cfg(test)]
mod tests {
  fn trailing(source: &str) -> std::option::Option<crate::trailing::Trailing> {
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let places = std::collections::BTreeMap::from([(
      std::string::String::from("Node"),
      (
        std::string::String::from("crate::rust::dom::core::node::Node"),
        std::option::Option::Some(std::string::String::from("core")),
      ),
    )]);
    let parameters = match &dom.interfaces["Probe"].members[0].kind {
      crate::member_kind::MemberKind::Method { signature, .. } => signature.parameters.clone(),
      other => std::panic!("{other:?}"),
    };
    let lead = parameters
      .iter()
      .take_while(|parameter| !parameter.optional && !parameter.rest)
      .count();
    super::trailing_parameters(&dom, &places, &parameters[lead..])
  }

  fn ty(rust: &str, areas: &[&str], nullable: bool) -> crate::mapped_type::MappedType {
    crate::mapped_type::MappedType {
      rust: std::string::String::from(rust),
      areas: areas
        .iter()
        .map(|area| std::string::String::from(*area))
        .collect(),
      nullable,
    }
  }

  #[test]
  fn optional_and_rest_parameters_are_taken_in_order_with_a_rest_at_its_element_type() {
    // Test: `f(a: string, b?: number, c?: Node | null, ...type: string[])` takes `b` as `TsNumber`, `c` as
    // `Nullable<Node>` (with `Node`'s area) and the rest `type` (folded to `type_`) as `TsString`, its element type,
    // and leaves none waiting; a method with no trailing parameter takes none.
    // Justification: the call passes each trailing argument at its place, so one taken out of order, or a rest taken
    // at the array's type instead of its element's, would type or print a different call.
    let s = std::string::String::from;
    std::assert_eq!(
      trailing(
        "interface Probe { f(a: string, b?: number, c?: Node | null, ...type: string[]): void; }\n"
      ),
      std::option::Option::Some(crate::trailing::Trailing {
        optional: std::vec![
          (s("b"), ty("crate::rust::ts_number::TsNumber", &[], false)),
          (
            s("c"),
            ty(
              "crate::rust::nullable::Nullable<crate::rust::dom::core::node::Node>",
              &["core"],
              true
            )
          ),
        ],
        rest: std::option::Option::Some((
          s("type_"),
          ty("crate::rust::ts_string::TsString", &[], false)
        )),
        waiting: std::vec::Vec::new(),
      })
    );
    std::assert_eq!(
      trailing("interface Probe { f(a: string): void; }\n"),
      std::option::Option::Some(crate::trailing::Trailing::default())
    );
  }

  #[test]
  fn the_first_trailing_parameter_that_does_not_map_ends_them() {
    // Test: of `f(a?: string, b?: any, c?: number)` only `a` is taken, since `b` does not map, and `b?` and `c?`
    // wait; of `g(a?: string, ...b: any[])` only `a`, since the rest's element does not map, and `...b` waits; of
    // `h(a?: any, ...b: string[])` none, though the rest maps, since `a` before it does not, and both wait; of
    // `k(...b: string)` none, since the rest is not written as an array, and `...b` waits.
    // Justification: an argument after one left out must still be passed at its place, so taking `c` without `b`
    // would print `c`'s value where `b` belongs; a call that stops at the first unmapped parameter is a call
    // TypeScript accepts; and the ones left out are named so the call's doc says what it does not take yet.
    let s = std::string::String::from;
    let only_a = |waiting: &[&str]| {
      std::option::Option::Some(crate::trailing::Trailing {
        optional: std::vec![(s("a"), ty("crate::rust::ts_string::TsString", &[], false))],
        rest: std::option::Option::None,
        waiting: waiting
          .iter()
          .map(|name| std::string::String::from(*name))
          .collect(),
      })
    };
    let none = |waiting: &[&str]| {
      std::option::Option::Some(crate::trailing::Trailing {
        optional: std::vec::Vec::new(),
        rest: std::option::Option::None,
        waiting: waiting
          .iter()
          .map(|name| std::string::String::from(*name))
          .collect(),
      })
    };
    std::assert_eq!(
      trailing("interface Probe { f(a?: string, b?: any, c?: number): void; }\n"),
      only_a(&["b?", "c?"])
    );
    std::assert_eq!(
      trailing("interface Probe { g(a?: string, ...b: any[]): void; }\n"),
      only_a(&["...b"])
    );
    std::assert_eq!(
      trailing("interface Probe { h(a?: any, ...b: string[]): void; }\n"),
      none(&["a?", "...b"])
    );
    std::assert_eq!(
      trailing("interface Probe { k(...b: string): void; }\n"),
      none(&["...b"])
    );
  }

  #[test]
  fn a_required_parameter_after_an_optional_one_offers_nothing() {
    // Test: the trailing parameters `a?: string, b: string`, built as the model holds them, are `None`.
    // Justification: TypeScript refuses a required parameter after an optional one, so the model of such a method
    // is not one a call can follow; offering it would guess at what the file means. The parser may refuse the
    // source itself, so the model is built directly.
    let parameter = |name: &str, optional: bool| crate::parameter::Parameter {
      name: std::string::String::from(name),
      ty: crate::lib_type::LibType::Keyword(crate::keyword::Keyword::String),
      optional,
      rest: false,
    };
    std::assert_eq!(
      super::trailing_parameters(
        &crate::declarations::Declarations::default(),
        &std::collections::BTreeMap::new(),
        &[parameter("a", true), parameter("b", false)]
      ),
      std::option::Option::None
    );
  }
}
