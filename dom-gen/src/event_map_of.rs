//! `event_map_of`: the event map an interface's `addEventListener` is keyed by.
//!
//! lib.dom writes each target's listener as `addEventListener<K extends keyof DocumentEventMap>(type: K, ...)`; the
//! map is the interface named by that first type parameter's `keyof` constraint, on the nearest declaration.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-21T00:42:23Z @AI(typewright-v1 TW-7 step (a), mutation review): a test that of two keyed overloads the first is the map (kills DG183).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The event map of the interface `target`, or nothing if its `addEventListener` is not keyed by one.
pub fn event_map_of(
  declarations: &crate::declarations::Declarations,
  target: &str,
) -> std::option::Option<std::string::String> {
  let (_, members) = crate::find_member::find_member(declarations, target, "addEventListener")?;
  members.iter().find_map(|member| match &member.kind {
    crate::member_kind::MemberKind::Method { signature, .. } => {
      match signature.type_parameters.first()?.constraint.as_ref()? {
        crate::lib_type::LibType::Keyof(map) => match map.as_ref() {
          crate::lib_type::LibType::Reference { name, arguments } if arguments.is_empty() => {
            std::option::Option::Some(name.clone())
          }
          _ => std::option::Option::None,
        },
        _ => std::option::Option::None,
      }
    }
    _ => std::option::Option::None,
  })
}

#[cfg(test)]
mod tests {
  #[test]
  fn the_map_is_the_keyof_constraint_of_the_first_keyed_overload() {
    // Test: an untyped overload first and a keyed one second gives the keyed map; a descendant inherits it; a keyof of
    // a generic map, a constraint that is not a keyof, an overload with no type parameter, a property named
    // `addEventListener` and an interface with none all give nothing.
    // Justification: every event key's delivered event is looked up in this map; the wrong map would check `click`
    // against another target's events.
    match crate::parse_declarations::parse_declarations(
      "interface T { addEventListener(type: string): void; addEventListener<K extends keyof TMap>(type: K): void; }\ninterface U extends T {}\ninterface G { addEventListener<K extends keyof M<X>>(type: K): void; }\ninterface S { addEventListener<K extends string>(type: K): void; }\ninterface P { addEventListener: number; }\ninterface N {}\n",
    ) {
      std::result::Result::Ok(declarations) => {
        std::assert_eq!(
          super::event_map_of(&declarations, "T").as_deref(),
          std::option::Option::Some("TMap")
        );
        std::assert_eq!(
          super::event_map_of(&declarations, "U").as_deref(),
          std::option::Option::Some("TMap")
        );
        for target in ["G", "S", "P", "N"] {
          std::assert_eq!(
            super::event_map_of(&declarations, target),
            std::option::Option::None,
            "{target}"
          );
        }
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn of_two_keyed_overloads_the_first_is_the_map() {
    // Test: an interface with a `keyof AMap` overload and then a `keyof BMap` one is keyed by AMap.
    // Justification: the map is the first keyed overload as the file declares it (the module doc); reading the last
    // would check every key against the other map, and nothing else orders the overloads.
    match crate::parse_declarations::parse_declarations(
      "interface Two { addEventListener<K extends keyof AMap>(type: K): void; addEventListener<K extends keyof BMap>(type: K): void; }\n",
    ) {
      std::result::Result::Ok(declarations) => std::assert_eq!(
        super::event_map_of(&declarations, "Two").as_deref(),
        std::option::Option::Some("AMap")
      ),
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }
}
