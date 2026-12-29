//! `map_type`: a lib type as the marker the typed layer already has for it, or nothing yet.
//!
//! `string`, `number` and `boolean` are the primitives; a name with a marker, hand or generated, is that marker; an
//! alias with no type parameters is what it names (`DOMHighResTimeStamp` is `number`, `WindowProxy` is `Window`);
//! and `T | null` is `Nullable<T>` when `T` maps and is not itself nullable. A function type is the `FnN` that
//! `map_function` gives it, and so is the name of a callback interface, through its one call signature (the owner's
//! ruling "Map structurally": `FrameRequestCallback` is `Fn1<TsNumber, TsVoid>`). `Promise<T>` is `Promise<V>`, with
//! `T`'s areas, when `T` maps to `V`, and `Promise<void>` is `Promise<TsVoid>` (the owner's ruling "Spell it"). `T[]` is
//! `TsArray<E>` and `ReadonlyArray<T>` is `TsReadonlyArray<E>`, with `T`'s areas and never nullable, when `T` maps to
//! `E` and is not itself nullable (the owner's rulings "Make it NonNull", "New `TsReadonlyArray<T>`", "Exact element only"
//! and "Refuse for now"), so `T[] | null` is `Nullable<TsArray<E>>`. A scalar and its array map to `ValueOrArray<T>`.
//! `string | number`, `string | boolean`, `number | CSSNumericValue`, `string | URL`, `string | Algorithm` and
//! `string | URLPatternInit` have structural markers. A boolean and a supported dictionary map to `ValueOrBoolean<T>`.
//! A number and a listed dictionary (`number_dictionary`) map to `ValueOrNumber<T>`.
//! Named arms retain their area. Types without a marker wait.
//!
//! Revision History
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): NEW.
//! - 2026-11-22T22:19:00Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's rulings "Exact type only", "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): a function type, and a callback interface's name, map through `map_function`; a generic alias still maps to nothing, now by its own arm; the callback test, appended LAST.
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) Promise spelling and `then`, on the owner's ruling "Spell it"): `Promise<T>` maps by its own arm, before the last; its test, appended LAST.
//! - 2026-11-26T14:56:15Z @AI(typewright-v1 TW-7 arrays, on the owner's rulings "Make it NonNull", "New `TsReadonlyArray<T>`", "Exact element only", "Refuse for now" and "Swap to Missing[]"): `T[]` and `ReadonlyArray<T>` (of one argument) map by their own arms, before the last, through `map_array`; the two tests that used `string[]` as a type that does not map use `Missing[]`, and no expected value changed; the arrays test, appended LAST.
//! - 2026-11-27T23:05:48Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.
//! - 2026-11-28T22:15:57Z @AI(typewright-v1 TW-7 unions, on the owner's ruling "All of §2, arrays first (Recommended)"): map a scalar and its mutable array to one marker, including the nullable form.
//! - 2026-11-29T02:58:35Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): map finite alias-expanded unions of supported primitives and DOM types.
//! - 2026-11-29T18:15:02Z @AI(typewright-v1 TW-7 string or URL, on the owner's ruling "Structural name (Recommended)"): map the exact string and URL pair with the URL marker's area.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): carry the checked DOM collection facts through map type.
//! - 2026-11-29T20:10:58Z @AI(typewright-v1 TW-7 string or Algorithm, on the owner's ruling "Structural name (Recommended)"): recognize the exact string and Algorithm pair after alias expansion.
//! - 2026-11-29T21:31:12Z @AI(typewright-v1 TW-7 string or URLPatternInit, on the owner's ruling "Structural name (Recommended)"): map the exact string and URLPatternInit pair, lib.dom's `URLPatternInput`, with the dictionary marker's area; its test, appended LAST.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-28T17:35:44Z @AI(typewright-v1 0.2.0 overlay animate, on the owner's ruling "Generated, with duration (Recommended)"): a number and a listed dictionary map to `ValueOrNumber<T>`; a test appended last.

/// `ty` as a marker, given `places`: each lib name with a marker, mapped to its path and its area (none for a hand
/// marker, which is always compiled).
pub fn map_type(
  dom: &crate::declarations::Declarations,
  places: &std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  >,
  ty: &crate::lib_type::LibType,
) -> std::option::Option<crate::mapped_type::MappedType> {
  let primitive = |module: &str, marker: &str| crate::mapped_type::MappedType {
    rust: std::format!("crate::rust::{module}::{marker}"),
    areas: std::collections::BTreeSet::new(),
    nullable: false,
  };
  match ty {
    crate::lib_type::LibType::Keyword(crate::keyword::Keyword::String) => {
      std::option::Option::Some(primitive("ts_string", "TsString"))
    }
    crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Number) => {
      std::option::Option::Some(primitive("ts_number", "TsNumber"))
    }
    crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Boolean) => {
      std::option::Option::Some(primitive("ts_boolean", "TsBoolean"))
    }
    crate::lib_type::LibType::Reference { name, arguments } if arguments.is_empty() => {
      match places.get(name) {
        std::option::Option::Some((rust, area)) => {
          std::option::Option::Some(crate::mapped_type::MappedType {
            rust: rust.clone(),
            areas: area.iter().cloned().collect(),
            nullable: false,
          })
        }
        std::option::Option::None => match dom.type_aliases.get(name) {
          std::option::Option::Some(alias) => {
            if alias.type_parameters.is_empty() {
              map_type(dom, places, &alias.ty)
            } else {
              std::option::Option::None
            }
          }
          std::option::Option::None => dom
            .interfaces
            .get(name)
            .filter(|callback| callback.type_parameters.is_empty())
            .and_then(|callback| match callback.members.as_slice() {
              [
                crate::member::Member {
                  kind: crate::member_kind::MemberKind::Call { signature },
                  ..
                },
              ] => crate::map_function::map_function(dom, places, signature),
              _ => std::option::Option::None,
            }),
        },
      }
    }
    crate::lib_type::LibType::Union(alternatives) => {
      let null = crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Null);
      match alternatives.as_slice() {
        [inner, other] | [other, inner] if *other == null && *inner != null => {
          map_type(dom, places, inner)
            .filter(|inner| !inner.nullable)
            .map(|inner| crate::mapped_type::MappedType {
              rust: std::format!("crate::rust::nullable::Nullable<{}>", inner.rust),
              areas: inner.areas,
              nullable: true,
            })
        }
        _ => {
          let expanded = crate::expand_union::expand_union(
            ty,
            &dom.type_aliases,
            &mut std::collections::BTreeSet::new(),
          )?;
          let ty = &expanded;
          let crate::lib_type::LibType::Union(arms) = crate::normalize_type::normalize_type(ty)
          else {
            return std::option::Option::None;
          };
          // The normalized set puts null before the scalar keyword and the array last.
          let non_null = arms.strip_prefix(std::slice::from_ref(&null));
          let mut union = match non_null.unwrap_or(&arms) {
            [
              scalar @ crate::lib_type::LibType::Keyword(_),
              crate::lib_type::LibType::Array(element),
            ] => {
              if scalar != element.as_ref() {
                return std::option::Option::None;
              }
              crate::map_array::map_array(dom, places, "value_or_array::ValueOrArray", scalar)?
            }
            [
              crate::lib_type::LibType::Keyword(crate::keyword::Keyword::String),
              crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Number),
            ] => primitive("string_or_number", "StringOrNumber"),
            [
              crate::lib_type::LibType::Keyword(crate::keyword::Keyword::String),
              crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Boolean),
            ] => primitive("string_or_boolean", "StringOrBoolean"),
            [
              crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Boolean),
              dictionary @ crate::lib_type::LibType::Reference { name, .. },
            ] if crate::boolean_dictionary::boolean_dictionary(name)
              && dom.interfaces.get(name).is_some_and(|interface| {
                interface.class == crate::interface_class::InterfaceClass::Dictionary
              }) =>
            {
              crate::map_array::map_array(
                dom,
                places,
                "value_or_boolean::ValueOrBoolean",
                dictionary,
              )?
            }
            [
              crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Number),
              dictionary @ crate::lib_type::LibType::Reference { name, .. },
            ] if crate::number_dictionary::number_dictionary(name)
              && dom.interfaces.get(name).is_some_and(|interface| {
                interface.class == crate::interface_class::InterfaceClass::Dictionary
              }) =>
            {
              crate::map_array::map_array(
                dom,
                places,
                "value_or_number::ValueOrNumber",
                dictionary,
              )?
            }
            [
              crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Number),
              crate::lib_type::LibType::Reference { name, arguments },
            ] if name == "CSSNumericValue" && arguments.is_empty() => {
              let (_, area) = places.get(name)?;
              crate::mapped_type::MappedType {
                areas: area.iter().cloned().collect(),
                ..primitive("number_or_css_numeric_value", "NumberOrCssNumericValue")
              }
            }
            [
              crate::lib_type::LibType::Keyword(crate::keyword::Keyword::String),
              crate::lib_type::LibType::Reference { name, arguments },
            ] if name == "URL" && arguments.is_empty() => {
              let (_, area) = places.get(name)?;
              crate::mapped_type::MappedType {
                areas: area.iter().cloned().collect(),
                ..primitive("string_or_url", "StringOrUrl")
              }
            }
            [
              crate::lib_type::LibType::Keyword(crate::keyword::Keyword::String),
              crate::lib_type::LibType::Reference { name, arguments },
            ] if name == "Algorithm" && arguments.is_empty() => {
              let (_, area) = places.get(name)?;
              crate::mapped_type::MappedType {
                areas: area.iter().cloned().collect(),
                ..primitive("string_or_algorithm", "StringOrAlgorithm")
              }
            }
            [
              crate::lib_type::LibType::Keyword(crate::keyword::Keyword::String),
              crate::lib_type::LibType::Reference { name, arguments },
            ] if name == "URLPatternInit" && arguments.is_empty() => {
              let (_, area) = places.get(name)?;
              crate::mapped_type::MappedType {
                areas: area.iter().cloned().collect(),
                ..primitive("string_or_url_pattern_init", "StringOrUrlPatternInit")
              }
            }
            _ => return std::option::Option::None,
          };
          if non_null.is_some() {
            union.rust = std::format!("crate::rust::nullable::Nullable<{}>", union.rust);
            union.nullable = true;
          }
          std::option::Option::Some(union)
        }
      }
    }
    crate::lib_type::LibType::Function(signature) => {
      crate::map_function::map_function(dom, places, signature)
    }
    crate::lib_type::LibType::Reference { name, arguments } if name == "Promise" => {
      match arguments.as_slice() {
        [crate::lib_type::LibType::Keyword(crate::keyword::Keyword::Void)] => {
          std::option::Option::Some(crate::mapped_type::MappedType {
            rust: std::string::String::from(
              "crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>",
            ),
            areas: std::collections::BTreeSet::new(),
            nullable: false,
          })
        }
        [value] => map_type(dom, places, value).map(|value| crate::mapped_type::MappedType {
          rust: std::format!("crate::rust::promise::Promise<{}>", value.rust),
          areas: value.areas,
          nullable: false,
        }),
        _ => std::option::Option::None,
      }
    }
    crate::lib_type::LibType::Array(element) => {
      crate::map_array::map_array(dom, places, "ts_array::TsArray", element)
    }
    crate::lib_type::LibType::Reference { name, arguments } if name == "ReadonlyArray" => {
      match arguments.as_slice() {
        [element] => {
          crate::map_array::map_array(dom, places, "ts_readonly_array::TsReadonlyArray", element)
        }
        _ => std::option::Option::None,
      }
    }
    crate::lib_type::LibType::Reference { name, arguments } => {
      crate::map_collection::map_collection(dom, places, name, arguments)
    }
    _ => std::option::Option::None,
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn primitives_markers_aliases_and_one_null_map_and_nothing_else_does() {
    // Test: `string`, `number`, `boolean`, a generated marker (with its area), a hand marker (with none), an alias of
    // `number`, an alias of a marker, `Node | null` and `null | Node` map; `Node | null | undefined`, `null`, a
    // nullable alias made nullable again, `Missing[]`, a literal, `any`, a generic alias, an unknown name and a
    // marker given a type argument do not.
    // Justification: a member is generated exactly when every type it names maps, so a type mapped too widely
    // gives a member a type its value does not have.
    let source = "type Stamp = number;\ntype Proxy = Node;\ntype MaybeNode = Node | null;\ntype Box<T> = T;\ninterface Probe { a: string; b: number; c: boolean; d: Node; e: Element; f: Stamp; g: Proxy; h: Node | null; i: null | Node; j: Node | null | undefined; k: null; l: MaybeNode | null; m: Missing[]; n: \"x\"; o: any; p: Box<string>; q: Missing; r: Node<string>; }\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let places = [
      (
        "Node",
        "crate::rust::dom::core::node::Node",
        std::option::Option::Some("core"),
      ),
      (
        "Element",
        "crate::rust::element::Element",
        std::option::Option::None,
      ),
    ]
    .into_iter()
    .map(|(lib, rust, area)| {
      (
        std::string::String::from(lib),
        (
          std::string::String::from(rust),
          area.map(std::string::String::from),
        ),
      )
    })
    .collect();
    let mapped: std::vec::Vec<
      std::option::Option<(std::string::String, std::vec::Vec<std::string::String>)>,
    > = dom.interfaces["Probe"]
      .members
      .iter()
      .map(|member| match &member.kind {
        crate::member_kind::MemberKind::WritableProperty { ty, .. } => {
          super::map_type(&dom, &places, ty)
            .map(|mapped| (mapped.rust, mapped.areas.into_iter().collect()))
        }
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
    let node = "crate::rust::dom::core::node::Node";
    let nullable_node = "crate::rust::nullable::Nullable<crate::rust::dom::core::node::Node>";
    std::assert_eq!(
      mapped,
      [
        some("crate::rust::ts_string::TsString", &[]),
        some("crate::rust::ts_number::TsNumber", &[]),
        some("crate::rust::ts_boolean::TsBoolean", &[]),
        some(node, &["core"]),
        some("crate::rust::element::Element", &[]),
        some("crate::rust::ts_number::TsNumber", &[]),
        some(node, &["core"]),
        some(nullable_node, &["core"]),
        some(nullable_node, &["core"]),
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::None,
      ]
    );
  }

  #[test]
  fn a_generic_alias_does_not_map_even_where_its_default_would() {
    // Test: `Tagged`, an alias with a defaulted type parameter whose body is `number`, written with no argument, does
    // not map.
    // Justification: a generic alias means what its argument makes it, so it waits for the generics mechanism; the
    // vendored file names no such alias bare, so only this test holds the rule.
    let dom = match crate::parse_declarations::parse_declarations(
      "type Tagged<T = string> = number;\ninterface Probe { a: Tagged; }\n",
    ) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let mapped = match &dom.interfaces["Probe"].members[0].kind {
      crate::member_kind::MemberKind::WritableProperty { ty, .. } => {
        super::map_type(&dom, &std::collections::BTreeMap::new(), ty)
      }
      other => std::panic!("{other:?}"),
    };
    std::assert_eq!(mapped, std::option::Option::None);
  }

  #[test]
  fn a_callback_interface_maps_through_its_one_call_signature() {
    // Test: `Tick`, a callback whose one call signature is `(time: number): void`, maps to `Fn1<TsNumber, TsVoid>`;
    // `Twice`, with two call signatures, `Held`, a generic callback whose type parameter is named `Node`, and `Shape`,
    // whose one member is a property, do not.
    // Justification: a callback is its call signature to TypeScript, so it takes any arrow of that shape; but an
    // overloaded callback has no one shape, a generic one's parameter names a type of its own (here shadowing the
    // marker `Node`), and an interface of properties is not a function at all.
    let source = "interface Tick { (time: number): void; }\ninterface Twice { (a: string): void; (a: number): void; }\ninterface Held<Node = string> { (value: Node): void; }\ninterface Shape { size: number; }\ninterface Probe { a: Tick; b: Twice; c: Held; d: Shape; }\n";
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
    let mapped: std::vec::Vec<std::option::Option<std::string::String>> = dom.interfaces["Probe"]
      .members
      .iter()
      .map(|member| match &member.kind {
        crate::member_kind::MemberKind::WritableProperty { ty, .. } => {
          super::map_type(&dom, &places, ty).map(|mapped| mapped.rust)
        }
        other => std::panic!("{other:?}"),
      })
      .collect();
    std::assert_eq!(
      mapped,
      [
        std::option::Option::Some(std::string::String::from(
          "crate::rust::fn1::Fn1<crate::rust::ts_number::TsNumber, crate::rust::ts_void::TsVoid>"
        )),
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::None,
      ]
    );
  }

  #[test]
  fn a_promise_maps_to_the_promise_of_its_value_and_no_other_generic_does() {
    // Test: `Promise<void>` maps to `Promise<TsVoid>`, `Promise<Node>` to `Promise<Node>` with `Node`'s area, and
    // `Promise<Node | null>` to `Promise<Nullable<Node>>`, not itself nullable; `Promise<any>`, `Promise<Missing[]>`,
    // a `Promise` of two arguments and `PromiseLike<string>` do not map.
    // Justification: a promise is as typed as its value, so one whose value does not map must not map, or `then`
    // would hand its handler a type the value does not have; a promise is never null, whatever its value; and a
    // look-alike generic is not a promise.
    let source = "interface Node { a: string; }\ninterface Probe { a: Promise<void>; b: Promise<Node>; c: Promise<Node | null>; d: Promise<any>; e: Promise<Missing[]>; f: Promise<string, number>; g: PromiseLike<string>; }\n";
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
      std::option::Option<(
        std::string::String,
        std::vec::Vec<std::string::String>,
        bool,
      )>,
    > = dom.interfaces["Probe"]
      .members
      .iter()
      .map(|member| match &member.kind {
        crate::member_kind::MemberKind::WritableProperty { ty, .. } => {
          super::map_type(&dom, &places, ty).map(|mapped| {
            (
              mapped.rust,
              mapped.areas.into_iter().collect(),
              mapped.nullable,
            )
          })
        }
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
        false,
      ))
    };
    std::assert_eq!(
      mapped,
      [
        some(
          "crate::rust::promise::Promise<crate::rust::ts_void::TsVoid>",
          &[]
        ),
        some(
          "crate::rust::promise::Promise<crate::rust::dom::core::node::Node>",
          &["core"]
        ),
        some(
          "crate::rust::promise::Promise<crate::rust::nullable::Nullable<crate::rust::dom::core::node::Node>>",
          &["core"]
        ),
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::None,
      ]
    );
  }

  #[test]
  fn an_array_maps_to_the_array_of_its_exact_element_and_never_of_a_nullable_one() {
    // Test: `Node[]` maps to `TsArray<Node>` and `ReadonlyArray<Node>` to `TsReadonlyArray<Node>`, each with `Node`'s
    // area and not nullable; `Node[] | null` maps to `Nullable<TsArray<Node>>`, nullable; `string[][]` to
    // `TsArray<TsArray<TsString>>`; `List`, an alias of `Node[]`, to `TsArray<Node>`; and
    // `Promise<ReadonlyArray<string>>` to `Promise<TsReadonlyArray<TsString>>`. `(Node | null)[]`,
    // `ReadonlyArray<Node | null>`, `any[]`, a `ReadonlyArray` of two arguments and `Array<string>` do not map.
    // Justification: an array is as typed as its element, exactly (the owner's ruling "Exact element only"), so one whose
    // element does not map must not map; an element that may be null waits (the owner's ruling "Refuse for now"), since
    // `index` needs a non-null element; an array is never null unless written `| null`; and a look-alike generic, or
    // the `Array<T>` spelling lib.dom.d.ts never writes, is not an array marker.
    let source = "type List = Node[];\ninterface Node { a: string; }\ninterface Probe { a: Node[]; b: ReadonlyArray<Node>; c: Node[] | null; d: string[][]; e: List; f: Promise<ReadonlyArray<string>>; g: (Node | null)[]; h: ReadonlyArray<Node | null>; i: any[]; j: ReadonlyArray<string, number>; k: Array<string>; }\n";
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
      std::option::Option<(
        std::string::String,
        std::vec::Vec<std::string::String>,
        bool,
      )>,
    > = dom.interfaces["Probe"]
      .members
      .iter()
      .map(|member| match &member.kind {
        crate::member_kind::MemberKind::WritableProperty { ty, .. } => {
          super::map_type(&dom, &places, ty).map(|mapped| {
            (
              mapped.rust,
              mapped.areas.into_iter().collect(),
              mapped.nullable,
            )
          })
        }
        other => std::panic!("{other:?}"),
      })
      .collect();
    let some = |rust: &str, areas: &[&str], nullable: bool| {
      std::option::Option::Some((
        std::string::String::from(rust),
        areas
          .iter()
          .map(|area| std::string::String::from(*area))
          .collect(),
        nullable,
      ))
    };
    std::assert_eq!(
      mapped,
      [
        some(
          "crate::rust::ts_array::TsArray<crate::rust::dom::core::node::Node>",
          &["core"],
          false
        ),
        some(
          "crate::rust::ts_readonly_array::TsReadonlyArray<crate::rust::dom::core::node::Node>",
          &["core"],
          false
        ),
        some(
          "crate::rust::nullable::Nullable<crate::rust::ts_array::TsArray<crate::rust::dom::core::node::Node>>",
          &["core"],
          true
        ),
        some(
          "crate::rust::ts_array::TsArray<crate::rust::ts_array::TsArray<crate::rust::ts_string::TsString>>",
          &[],
          false
        ),
        some(
          "crate::rust::ts_array::TsArray<crate::rust::dom::core::node::Node>",
          &["core"],
          false
        ),
        some(
          "crate::rust::promise::Promise<crate::rust::ts_readonly_array::TsReadonlyArray<crate::rust::ts_string::TsString>>",
          &[],
          false
        ),
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::None,
        std::option::Option::None,
      ]
    );
  }

  #[test]
  fn scalar_and_array_arms_share_one_marker_only_when_the_element_matches() {
    // Test: map aliases, reordered arms and an optional null. Refuse mismatched, unsupported and extra arms.
    // Justification: a read can yield any declared arm and an argument must have exactly an admitted type.
    let dom = crate::parse_declarations::parse_declarations(
      "type A = number | number[]; type B = number[] | number; type C = string[] | null | string; type D = boolean | boolean[]; type E = string | number[]; type F = number | number[] | string; type G = unknown | unknown[]; type H = null | boolean | boolean[]; type I = string | string[] | null; interface Probe { take(pattern: A): number[] | number; }"
    ).unwrap();
    let places = std::collections::BTreeMap::new();
    let map = |name: &str| {
      super::map_type(&dom, &places, &dom.type_aliases[name].ty).map(|ty| (ty.rust, ty.nullable))
    };
    let expected = |scalar: &str, nullable: bool| {
      let marker = std::format!("crate::rust::value_or_array::ValueOrArray<crate::rust::{scalar}>");
      std::option::Option::Some((
        if nullable {
          std::format!("crate::rust::nullable::Nullable<{marker}>")
        } else {
          marker
        },
        nullable,
      ))
    };
    std::assert_eq!(map("A"), expected("ts_number::TsNumber", false));
    std::assert_eq!(map("B"), map("A"));
    std::assert_eq!(map("C"), expected("ts_string::TsString", true));
    std::assert_eq!(map("D"), expected("ts_boolean::TsBoolean", false));
    std::assert_eq!(map("E"), std::option::Option::None);
    std::assert_eq!(map("F"), std::option::Option::None);
    std::assert_eq!(map("G"), std::option::Option::None);
    std::assert_eq!(map("H"), expected("ts_boolean::TsBoolean", true));
    std::assert_eq!(map("I"), map("C"));
    let crate::member_kind::MemberKind::Method { signature, .. } =
      &dom.interfaces["Probe"].members[0].kind
    else {
      std::panic!("expected a method");
    };
    let (parameters, returns, _) = crate::map_call::map_call(&dom, &places, signature).unwrap();
    std::assert_eq!(parameters[0].1, returns);
    std::assert_eq!(
      std::option::Option::Some((returns.rust, returns.nullable)),
      map("A")
    );
  }

  #[test]
  fn mixed_primitive_pairs_keep_every_arm() {
    // Test: aliases and permutations share the structural marker, including inside arrays and under null.
    // Justification: narrowing a wider set to a recognized pair would give reads a false type.
    let dom = crate::parse_declarations::parse_declarations(
      "type A = number | string; type B = string | number | string; type C = (boolean | string)[]; type D = string | null | boolean; type E = unknown | string; type F = boolean | number | string; type G = A; type H = string | boolean | Missing; type I = unknown | number; type J = unknown | boolean; interface Probe { call(x: G): B; }",
    ).unwrap();
    let places = std::collections::BTreeMap::new();
    let map = |alias: &str| super::map_type(&dom, &places, &dom.type_aliases[alias].ty);
    let number = "crate::rust::string_or_number::StringOrNumber";
    let boolean = "crate::rust::string_or_boolean::StringOrBoolean";
    let a = map("A").unwrap();
    std::assert_eq!(a.rust, number);
    std::assert!(!a.nullable && a.areas.is_empty());
    std::assert_eq!(map("B"), map("G"));
    std::assert_eq!(map("G"), std::option::Option::Some(a.clone()));
    std::assert_eq!(
      map("C").unwrap().rust,
      std::format!("crate::rust::ts_array::TsArray<{boolean}>")
    );
    let d = map("D").unwrap();
    std::assert!(d.nullable);
    std::assert_eq!(
      d.rust,
      std::format!("crate::rust::nullable::Nullable<{boolean}>")
    );
    std::assert_eq!(map("E"), std::option::Option::None);
    std::assert_eq!(map("H"), std::option::Option::None);
    std::assert_eq!(map("I"), std::option::Option::None);
    std::assert_eq!(map("J"), std::option::Option::None);
    std::assert_eq!(map("F"), std::option::Option::None);
    let crate::member_kind::MemberKind::Method { signature, .. } =
      &dom.interfaces["Probe"].members[0].kind
    else {
      std::panic!("expected Probe.call");
    };
    let (parameters, returns, _) = crate::map_call::map_call(&dom, &places, signature).unwrap();
    std::assert_eq!(parameters[0].1, a);
    std::assert_eq!(returns, a);
  }

  #[test]
  fn named_union_arms_keep_their_area_and_require_the_whole_shape() {
    // Test: map both orders, aliases inside unions, nested arrays and nullable CSS values. Reject partial shapes.
    // Justification: a named arm needs its feature and every possible result must fit the marker.
    let dom = crate::parse_declarations::parse_declarations(
      "interface ScrollIntoViewOptions { flag?: boolean; } interface Rogue { other?: string; }\ntype Stamp = number; type Tick = Stamp; type Pair = string | Tick; type Nest = Pair | Tick; type Arr = Stamp[] | Tick; type Cycle = Cycle | string; type Generic<T> = number; type Bad = string | Generic<number>; type BadBare = string | Generic; type Loop = string | Cycle; type B = ScrollIntoViewOptions | boolean; type C = number | CSSNumericValue; type D = CSSNumericValue | number | null; type E = (CSSNumericValue | number)[]; type F = CSSNumericValue | number | string; type G = boolean | CSSNumericValue; type H = boolean | ScrollIntoViewOptions<string>; type I = number | CSSNumericValue<string>; type J = boolean | Rogue; type K = boolean | ImportNodeOptions; type L = number | ScrollIntoViewOptions; type M = string | Stamp<boolean>; type N = number | ScrollIntoViewOptions | boolean; type O = null | number | CSSNumericValue | number; interface CSSNumericValue { f(): void; } interface ImportNodeOptions { f(): void; }",
    ).unwrap();
    let places = [
      "ScrollIntoViewOptions",
      "CSSNumericValue",
      "Rogue",
      "ImportNodeOptions",
    ]
    .map(|name| {
      (
        name.to_owned(),
        (
          name.to_owned(),
          std::option::Option::Some(
            if name == "CSSNumericValue" {
              "css"
            } else {
              "core"
            }
            .to_owned(),
          ),
        ),
      )
    })
    .into_iter()
    .collect();
    let map = |name: &str| super::map_type(&dom, &places, &dom.type_aliases[name].ty);
    let boolean = map("B").unwrap();
    std::assert_eq!(
      boolean.rust,
      "crate::rust::value_or_boolean::ValueOrBoolean<ScrollIntoViewOptions>"
    );
    std::assert_eq!(boolean.areas, ["core".to_owned()].into());
    let css = map("C").unwrap();
    std::assert_eq!(
      css.rust,
      "crate::rust::number_or_css_numeric_value::NumberOrCssNumericValue"
    );
    std::assert_eq!(css.areas, ["css".to_owned()].into());
    let nullable = map("D").unwrap();
    std::assert!(nullable.nullable);
    std::assert_eq!(
      nullable.rust,
      std::format!("crate::rust::nullable::Nullable<{}>", css.rust)
    );
    std::assert_eq!(nullable.areas, css.areas);
    std::assert_eq!(
      map("E").unwrap().rust,
      std::format!("crate::rust::ts_array::TsArray<{}>", css.rust)
    );
    std::assert_eq!(
      map("Pair").unwrap().rust,
      "crate::rust::string_or_number::StringOrNumber"
    );
    std::assert_eq!(map("Pair"), map("Nest"));
    std::assert_eq!(
      map("Arr").unwrap().rust,
      "crate::rust::value_or_array::ValueOrArray<crate::rust::ts_number::TsNumber>"
    );
    for name in [
      "Loop", "Bad", "BadBare", "F", "G", "H", "I", "J", "K", "L", "M", "N",
    ] {
      std::assert_eq!(map(name), std::option::Option::None, "{name}");
    }
    std::assert_eq!(map("D"), map("O"));
    for name in ["B", "C"] {
      std::assert_eq!(
        super::map_type(
          &dom,
          &std::collections::BTreeMap::new(),
          &dom.type_aliases[name].ty
        ),
        std::option::Option::None
      );
    }
  }

  #[test]
  fn string_or_url_needs_both_exact_arms_and_the_url_area() {
    // Test: map either order, an alias, nullable and array positions. Reject a third arm or a missing URL marker.
    // Justification: a caller must be able to pass every declared arm with only the required features enabled.
    let dom = crate::parse_declarations::parse_declarations(
      "
        type Direct = string | URL;
        type Reverse = URL | string;
        type Address = URL;
        type Alias = Address | string;
        type Maybe = URL | null | string;
        type List = Direct[];
        type Extra = URL | string | number;
        type OtherObject = URL | Window | string;
        type Wrong = string | Request;
        type Applied = string | URL<number>;
        type WrongScalar = URL | number;
      ",
    )
    .unwrap();
    let places = ["URL", "Request", "Window"]
      .map(|name| {
        (
          name.to_owned(),
          (name.to_owned(), std::option::Option::Some("net".to_owned())),
        )
      })
      .into();
    let map = |name: &str| super::map_type(&dom, &places, &dom.type_aliases[name].ty);
    let union = map("Direct").unwrap();
    std::assert_eq!(union.rust, "crate::rust::string_or_url::StringOrUrl");
    std::assert_eq!(union.areas, ["net".to_owned()].into());
    std::assert!(!union.nullable);
    for name in ["Reverse", "Alias"] {
      std::assert_eq!(map(name).unwrap(), union);
    }
    let maybe = map("Maybe").unwrap();
    std::assert!(maybe.nullable);
    std::assert_eq!(
      maybe.rust,
      std::format!("crate::rust::nullable::Nullable<{}>", union.rust)
    );
    std::assert_eq!(maybe.areas, union.areas);
    let list = map("List").unwrap();
    std::assert_eq!(
      list.rust,
      std::format!("crate::rust::ts_array::TsArray<{}>", union.rust)
    );
    std::assert_eq!(list.areas, union.areas);
    for name in ["Extra", "OtherObject", "Wrong", "Applied", "WrongScalar"] {
      std::assert_eq!(map(name), std::option::Option::None, "{name}");
    }
    std::assert!(
      super::map_type(
        &dom,
        &std::collections::BTreeMap::new(),
        &dom.type_aliases["Direct"].ty
      )
      .is_none()
    );
  }

  #[test]
  fn string_or_algorithm_needs_both_exact_arms_and_the_algorithm_area() {
    // Test: map either order, an alias, nullable and array positions. Reject a third arm or a missing Algorithm marker.
    // Justification: a caller must be able to pass every declared arm with only the required features enabled.
    let dom = crate::parse_declarations::parse_declarations(
      "
        interface Algorithm { name: string; }
        interface RsaHashedImportParams extends Algorithm { hash: HashAlgorithmIdentifier; }
        type Direct = string | Algorithm;
        type Reverse = Algorithm | string;
        type AlgorithmIdentifier = Algorithm | string;
        type HashAlgorithmIdentifier = AlgorithmIdentifier;
        type Nested = HashAlgorithmIdentifier;
        type ObjectArm = Algorithm;
        type Alias = ObjectArm | string;
        type Maybe = Algorithm | null | string;
        type List = Direct[];
        type Extra = Algorithm | string | number;
        type OtherObject = Algorithm | Window | string;
        type Wrong = string | RsaHashedImportParams;
        type Applied = string | Algorithm<number>;
        type WrongScalar = Algorithm | number;
      ",
    )
    .unwrap();
    let places = ["Algorithm", "RsaHashedImportParams", "Window"]
      .map(|name| {
        (
          name.to_owned(),
          (
            name.to_owned(),
            std::option::Option::Some("crypto".to_owned()),
          ),
        )
      })
      .into();
    let map = |name: &str| super::map_type(&dom, &places, &dom.type_aliases[name].ty);
    let union = map("Direct").unwrap();
    std::assert_eq!(
      union.rust,
      "crate::rust::string_or_algorithm::StringOrAlgorithm"
    );
    std::assert_eq!(union.areas, ["crypto".to_owned()].into());
    std::assert!(!union.nullable);
    for name in [
      "Reverse",
      "Alias",
      "AlgorithmIdentifier",
      "HashAlgorithmIdentifier",
      "Nested",
    ] {
      std::assert_eq!(map(name).unwrap(), union);
    }
    let maybe = map("Maybe").unwrap();
    std::assert!(maybe.nullable);
    std::assert_eq!(
      maybe.rust,
      std::format!("crate::rust::nullable::Nullable<{}>", union.rust)
    );
    std::assert_eq!(maybe.areas, union.areas);
    let list = map("List").unwrap();
    std::assert_eq!(
      list.rust,
      std::format!("crate::rust::ts_array::TsArray<{}>", union.rust)
    );
    std::assert_eq!(list.areas, union.areas);
    for name in ["Extra", "OtherObject", "Wrong", "Applied", "WrongScalar"] {
      std::assert_eq!(map(name), std::option::Option::None, "{name}");
    }
    std::assert!(
      super::map_type(
        &dom,
        &std::collections::BTreeMap::new(),
        &dom.type_aliases["Direct"].ty
      )
      .is_none()
    );
  }

  #[test]
  fn string_or_url_pattern_init_needs_both_exact_arms_and_the_dictionary_area() {
    // Test: map either order, the `URLPatternInput` alias, an alias of it, a dictionary alias arm, nullable and array
    // positions. Reject a third arm, another dictionary, an applied dictionary, another scalar or a missing marker.
    // Justification: a caller must be able to pass every declared arm with only the required features enabled.
    let dom = crate::parse_declarations::parse_declarations(
      "
        interface URLPatternInit { pathname?: string; }
        interface URLPatternOptions { ignoreCase?: boolean; }
        type Direct = string | URLPatternInit;
        type Reverse = URLPatternInit | string;
        type URLPatternInput = string | URLPatternInit;
        type Nested = URLPatternInput;
        type Parts = URLPatternInit;
        type Alias = Parts | string;
        type Maybe = URLPatternInit | null | string;
        type List = URLPatternInput[];
        type Extra = URLPatternInit | string | number;
        type OtherObject = URLPatternInit | URLPatternOptions | string;
        type Wrong = string | URLPatternOptions;
        type Applied = string | URLPatternInit<number>;
        type WrongScalar = URLPatternInit | number;
      ",
    )
    .unwrap();
    let places = ["URLPatternInit", "URLPatternOptions"]
      .map(|name| {
        (
          name.to_owned(),
          (
            name.to_owned(),
            std::option::Option::Some("core".to_owned()),
          ),
        )
      })
      .into();
    let map = |name: &str| super::map_type(&dom, &places, &dom.type_aliases[name].ty);
    let union = map("Direct").unwrap();
    std::assert_eq!(
      union.rust,
      "crate::rust::string_or_url_pattern_init::StringOrUrlPatternInit"
    );
    std::assert_eq!(union.areas, ["core".to_owned()].into());
    std::assert!(!union.nullable);
    for name in ["Reverse", "URLPatternInput", "Nested", "Alias"] {
      std::assert_eq!(map(name).unwrap(), union, "{name}");
    }
    let maybe = map("Maybe").unwrap();
    std::assert!(maybe.nullable);
    std::assert_eq!(
      maybe.rust,
      std::format!("crate::rust::nullable::Nullable<{}>", union.rust)
    );
    std::assert_eq!(maybe.areas, union.areas);
    let list = map("List").unwrap();
    std::assert_eq!(
      list.rust,
      std::format!("crate::rust::ts_array::TsArray<{}>", union.rust)
    );
    std::assert_eq!(list.areas, union.areas);
    std::assert!(!list.nullable);
    for name in ["Extra", "OtherObject", "Wrong", "Applied", "WrongScalar"] {
      std::assert_eq!(map(name), std::option::Option::None, "{name}");
    }
    std::assert!(
      super::map_type(
        &dom,
        &std::collections::BTreeMap::new(),
        &dom.type_aliases["Direct"].ty
      )
      .is_none()
    );
  }

  #[test]
  fn a_number_beside_a_listed_dictionary_is_a_value_or_number_and_beside_another_waits() {
    // Test: `number | KeyframeAnimationOptions`, in either order, maps to `ValueOrNumber<KeyframeAnimationOptions>` in
    // the dictionary's area; `number | KeyframeEffectOptions`, a dictionary not listed, maps to nothing.
    // Justification: `animate` takes a duration or its options; a dictionary not listed has no `NumberDictionary`
    // evidence, so a `ValueOrNumber` of it would not compile.
    let dom = match crate::parse_declarations::parse_declarations(
      "interface KeyframeAnimationOptions { id?: string; } interface KeyframeEffectOptions { delay?: number; }\ntype N = number | KeyframeAnimationOptions; type R = KeyframeAnimationOptions | number; type M = number | KeyframeEffectOptions;\n",
    ) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let places = ["KeyframeAnimationOptions", "KeyframeEffectOptions"]
      .map(|name| {
        (
          name.to_owned(),
          (
            name.to_owned(),
            std::option::Option::Some("core".to_owned()),
          ),
        )
      })
      .into_iter()
      .collect();
    let map = |name: &str| super::map_type(&dom, &places, &dom.type_aliases[name].ty);
    for name in ["N", "R"] {
      let mapped = map(name).unwrap();
      std::assert_eq!(
        mapped.rust,
        "crate::rust::value_or_number::ValueOrNumber<KeyframeAnimationOptions>"
      );
      std::assert_eq!(mapped.areas, ["core".to_owned()].into());
    }
    std::assert!(map("M").is_none());
  }
}
