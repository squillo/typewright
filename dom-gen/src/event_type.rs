//! `event_type`: the event an event map delivers for one event name.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The type the event map `map` gives the event named `event`, or nothing if the map has no such event.
pub fn event_type(
  declarations: &crate::declarations::Declarations,
  map: &str,
  event: &str,
) -> std::option::Option<crate::lib_type::LibType> {
  let (_, members) = crate::find_member::find_member(declarations, map, event)?;
  members.iter().find_map(|member| match &member.kind {
    crate::member_kind::MemberKind::ReadonlyProperty { ty, .. }
    | crate::member_kind::MemberKind::WritableProperty { ty, .. } => {
      std::option::Option::Some(ty.clone())
    }
    _ => std::option::Option::None,
  })
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_event_is_its_property_in_the_map_or_an_inherited_one() {
    // Test: `DMap extends GMap` with `"ended": Event` in DMap and `"click": PointerEvent` and `readonly "x": E` in GMap:
    // each is found from DMap; a method named like an event and an absent event give nothing.
    // Justification: an event key's delivered event is checked against this; a map's inherited events (the
    // `GlobalEventHandlersEventMap` every target map extends) are most of them.
    match crate::parse_declarations::parse_declarations(
      "interface GMap { \"click\": PointerEvent; readonly \"x\": E; }\ninterface DMap extends GMap { \"ended\": Event; m(): void; }\n",
    ) {
      std::result::Result::Ok(declarations) => {
        let named = |name: &str| crate::lib_type::LibType::Reference {
          name: std::string::String::from(name),
          arguments: std::vec::Vec::new(),
        };
        std::assert_eq!(
          super::event_type(&declarations, "DMap", "ended"),
          std::option::Option::Some(named("Event"))
        );
        std::assert_eq!(
          super::event_type(&declarations, "DMap", "click"),
          std::option::Option::Some(named("PointerEvent"))
        );
        std::assert_eq!(
          super::event_type(&declarations, "DMap", "x"),
          std::option::Option::Some(named("E"))
        );
        std::assert_eq!(
          super::event_type(&declarations, "DMap", "m"),
          std::option::Option::None
        );
        std::assert_eq!(
          super::event_type(&declarations, "DMap", "absent"),
          std::option::Option::None
        );
      }
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }
}
