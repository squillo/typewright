//! `map_function`: a lib function signature as the `FnN` marker the typed layer has for it, or nothing yet.
//!
//! A signature maps when it has no type parameters and at most five parameters, each required, not a rest parameter
//! and of a type that maps, and when it returns `void` or `any` (the owner's rulings "Fn1 through Fn5 now" and "Void
//! returns only"). Two narrowings make it a typed arrow's type, and both are sound, since such an arrow neither
//! returns a value nor reads `this`: `any` is narrowed to `void`, and a `this:` type is dropped. Its marker is `Fn0`
//! to `Fn5` by its parameter count, over the parameters' markers in order and then `TsVoid`, and it needs every area
//! they need.
//!
//! Revision History
//! - 2026-11-22T22:19:00Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's rulings "Exact type only", "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): NEW.
//! - 2026-11-26T14:54:44Z @AI(typewright-v1 TW-7 arrays, on the owner's ruling "Swap to Missing[]"): the test uses `Missing[]` where it used `string[]` as a type that does not map, since arrays map now; no expected value changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `signature` as an `FnN` marker, given `places` (as for `map_type`), or `None` when it does not map yet.
pub fn map_function(
  dom: &crate::declarations::Declarations,
  places: &std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  >,
  signature: &crate::signature::Signature,
) -> std::option::Option<crate::mapped_type::MappedType> {
  let returns_nothing = std::matches!(
    signature.returns,
    crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Void | crate::keyword::Keyword::Any)
  );
  // `Fn5` is the widest function marker.
  if !returns_nothing || !signature.type_parameters.is_empty() || signature.parameters.len() > 5 {
    return std::option::Option::None;
  }
  let parameters = signature
    .parameters
    .iter()
    .map(|parameter| {
      if parameter.optional || parameter.rest {
        std::option::Option::None
      } else {
        crate::map_type::map_type(dom, places, &parameter.ty)
      }
    })
    .collect::<std::option::Option<std::vec::Vec<crate::mapped_type::MappedType>>>()?;
  let arity = parameters.len();
  let markers: std::vec::Vec<std::string::String> = parameters
    .iter()
    .map(|parameter| parameter.rust.clone())
    .chain(std::iter::once(std::string::String::from(
      "crate::rust::ts_void::TsVoid",
    )))
    .collect();
  std::option::Option::Some(crate::mapped_type::MappedType {
    rust: std::format!("crate::rust::fn{arity}::Fn{arity}<{}>", markers.join(", ")),
    areas: parameters
      .into_iter()
      .flat_map(|parameter| parameter.areas)
      .collect(),
    nullable: false,
  })
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_void_function_of_up_to_five_required_mapped_parameters_maps_and_nothing_else_does() {
    // Test: functions of zero, two (dropping `this`, narrowing `any`, one parameter nullable) and five parameters map
    // to `Fn0`, `Fn2` and `Fn5` over their parameters' markers in order and `TsVoid`, needing the parameters' areas;
    // six parameters, an optional parameter, a rest parameter (of `string`, a type that maps, so that only the rest
    // rule refuses it), a parameter that does not map, a type parameter and a return of `number` do not.
    // Justification: a function type that mapped too widely would let a generated member take an arrow TypeScript
    // refuses, or claim a return the arrow never gives; and a rest parameter takes any count of arguments, which no
    // arrow of fixed parameters is, even once its array type maps.
    let source = "interface Probe { a: () => void; b: (this: Node, ev: Node | null, flag: boolean) => any; c: (a: string, b: string, c: string, d: string, e: Node) => void; d: (a: string, b: string, c: string, d: string, e: string, f: string) => void; e: (a?: string) => void; f: (...a: string) => void; g: (a: Missing[]) => void; h: <T>(a: string) => void; i: (a: string) => number; }\n";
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
    let mapped: std::vec::Vec<
      std::option::Option<(std::string::String, std::vec::Vec<std::string::String>)>,
    > = dom.interfaces["Probe"]
      .members
      .iter()
      .map(|member| match &member.kind {
        crate::member_kind::MemberKind::WritableProperty {
          ty: crate::lib_type::LibType::Function(signature),
          ..
        } => super::map_function(&dom, &places, signature)
          .map(|mapped| (mapped.rust, mapped.areas.into_iter().collect())),
        other => std::panic!("{other:?}"),
      })
      .collect();
    let some = |rust: &str, areas: &[&str]| {
      std::option::Option::Some((
        std::string::String::from(rust),
        areas
          .iter()
          .map(|area| std::string::String::from(*area))
          .collect(),
      ))
    };
    let string = "crate::rust::ts_string::TsString";
    std::assert_eq!(
      mapped,
      [
        some("crate::rust::fn0::Fn0<crate::rust::ts_void::TsVoid>", &[]),
        some(
          "crate::rust::fn2::Fn2<crate::rust::nullable::Nullable<crate::rust::dom::core::node::Node>, crate::rust::ts_boolean::TsBoolean, crate::rust::ts_void::TsVoid>",
          &["core"]
        ),
        some(
          &std::format!(
            "crate::rust::fn5::Fn5<{string}, {string}, {string}, {string}, crate::rust::dom::core::node::Node, crate::rust::ts_void::TsVoid>"
          ),
          &["core"]
        ),
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::None,
      ]
    );
  }
}
