//! `check_event_keys`: each hand event key against the listener target's event map.
//!
//! The map is the one `addEventListener` of the lib interface `Block::add_event_listener`'s `target` names is
//! keyed by (`event_map_of`). For a key `K`:
//! - `event K name`: its `NAME` is its Rust name lowercased (plan §3's invariant for event keys);
//! - `event K delivers`: its `Event` is the map's type for `NAME`; a supertype of it is `event-supertype`.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-21T00:43:28Z @AI(typewright-v1 TW-7 step (a), mutation review): a test that a non-marker for an event the map lacks does not agree (kills DG366).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The findings for every event key of `surface` against `declarations`.
pub fn check_event_keys(
  declarations: &crate::declarations::Declarations,
  surface: &crate::hand_surface::HandSurface,
  lib_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
) -> std::vec::Vec<crate::finding::Finding> {
  let map = surface
    .listener_target
    .as_ref()
    .and_then(|target| lib_names.get(target))
    .and_then(|target| crate::event_map_of::event_map_of(declarations, target));
  let mut findings = std::vec::Vec::new();
  for key in &surface.event_keys {
    let lowered = key.name.to_ascii_lowercase();
    findings.push(crate::finding::Finding {
      fact: std::format!("event {} name", key.name),
      hand: key.dom_name.clone(),
      agrees: key.dom_name == lowered,
      lib: lowered,
      sound: std::vec::Vec::new(),
    });
    let delivered = map
      .as_ref()
      .and_then(|map| crate::event_type::event_type(declarations, map, &key.dom_name));
    let hand = lib_names
      .get(&key.delivers)
      .map(|lib| crate::lib_type::LibType::Reference {
        name: lib.clone(),
        arguments: std::vec::Vec::new(),
      });
    let proved = match (&hand, &delivered) {
      (std::option::Option::Some(hand), std::option::Option::Some(delivered)) => {
        crate::is_subtype::is_subtype(declarations, delivered, hand)
      }
      _ => false,
    };
    findings.push(crate::finding::Finding {
      fact: std::format!("event {} delivers", key.name),
      hand: hand
        .as_ref()
        .map(crate::render_type::render_type)
        .unwrap_or_else(|| key.delivers.clone()),
      lib: delivered
        .as_ref()
        .map(crate::render_type::render_type)
        .unwrap_or_else(|| std::format!("(no `{}` in the listener's event map)", key.dom_name)),
      agrees: hand.is_some() && hand == delivered,
      sound: if proved {
        std::vec![crate::deviation_kind::DeviationKind::EventSupertype]
      } else {
        std::vec::Vec::new()
      },
    });
  }
  findings
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_key_is_named_by_its_lowercase_and_delivers_the_maps_event_or_a_supertype() {
    // Test: with Document's listener keyed by DocumentEventMap (which inherits `click`: PointerEvent): `Ended`
    // delivering Event for `ended` agrees; `Click` delivering MouseEvent for `click` is `event-supertype`; a
    // key delivering a subtype, a non-marker, or an event the map lacks disagrees with no kind; a `NAME` other
    // than the lowercased Rust name disagrees; with no listener target, every delivered fact disagrees.
    // Justification: a handler typed with a narrower event than the one delivered reads members that are not
    // there; only a supertype is sound.
    let declarations = match crate::parse_declarations::parse_declarations(
      "interface Event {}\ninterface MouseEvent extends Event {}\ninterface PointerEvent extends MouseEvent {}\ninterface GlobalEventHandlersEventMap { \"click\": PointerEvent; \"ended\": Event; \"wheel\": MouseEvent; }\ninterface DocumentEventMap extends GlobalEventHandlersEventMap {}\ninterface Document { addEventListener<K extends keyof DocumentEventMap>(type: K): void; }\n",
    ) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let lib_names = match crate::lib_names::lib_names(&declarations) {
      std::result::Result::Ok(lib_names) => lib_names,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let key = |name: &str, dom_name: &str, delivers: &str| crate::hand_event_key::HandEventKey {
      name: std::string::String::from(name),
      dom_name: std::string::String::from(dom_name),
      delivers: std::string::String::from(delivers),
      file: std::string::String::from("k.rs"),
    };
    let mut surface = crate::hand_surface::HandSurface {
      event_keys: std::vec![
        key("Ended", "ended", "Event"),
        key("Click", "click", "MouseEvent"),
        key("Wheel", "wheel", "PointerEvent"),
        key("Odd", "wheel", "TsString"),
        key("Gone", "gone", "Event"),
        key("TransitionEnd", "transition-end", "Event"),
      ],
      listener_target: std::option::Option::Some(std::string::String::from("Document")),
      ..crate::hand_surface::HandSurface::default()
    };
    let check = |surface: &crate::hand_surface::HandSurface| -> std::collections::BTreeMap<
      std::string::String,
      (
        bool,
        std::vec::Vec<crate::deviation_kind::DeviationKind>,
        std::string::String,
        std::string::String,
      ),
    > {
      super::check_event_keys(&declarations, surface, &lib_names)
        .into_iter()
        .map(|finding| {
          (
            finding.fact,
            (finding.agrees, finding.sound, finding.hand, finding.lib),
          )
        })
        .collect()
    };
    let found = check(&surface);
    let verdict = |fact: &str| {
      found
        .get(fact)
        .map(|(agrees, sound, hand, lib)| (*agrees, sound.clone(), hand.as_str(), lib.as_str()))
    };
    let none = std::vec::Vec::new();
    std::assert_eq!(
      verdict("event Ended name"),
      std::option::Option::Some((true, none.clone(), "ended", "ended"))
    );
    std::assert_eq!(
      verdict("event Ended delivers"),
      std::option::Option::Some((
        true,
        std::vec![crate::deviation_kind::DeviationKind::EventSupertype],
        "Event",
        "Event"
      ))
    );
    std::assert_eq!(
      verdict("event Click delivers"),
      std::option::Option::Some((
        false,
        std::vec![crate::deviation_kind::DeviationKind::EventSupertype],
        "MouseEvent",
        "PointerEvent"
      ))
    );
    std::assert_eq!(
      verdict("event Wheel delivers"),
      std::option::Option::Some((false, none.clone(), "PointerEvent", "MouseEvent"))
    );
    std::assert_eq!(
      verdict("event Odd delivers"),
      std::option::Option::Some((false, none.clone(), "TsString", "MouseEvent"))
    );
    std::assert_eq!(
      verdict("event Gone delivers"),
      std::option::Option::Some((
        false,
        none.clone(),
        "Event",
        "(no `gone` in the listener's event map)"
      ))
    );
    std::assert_eq!(
      verdict("event TransitionEnd name"),
      std::option::Option::Some((false, none.clone(), "transition-end", "transitionend"))
    );
    std::assert_eq!(found.len(), 12);
    surface.listener_target = std::option::Option::None;
    std::assert_eq!(
      check(&surface)
        .get("event Ended delivers")
        .map(|(agrees, ..)| *agrees),
      std::option::Option::Some(false)
    );
  }

  #[test]
  fn a_non_marker_for_an_event_the_map_lacks_does_not_agree() {
    // Test: a key delivering `TsString` (no marker) for `gone` (not in the map) disagrees, though neither side has a
    // type to compare.
    // Justification: two missing types are not one type; agreeing them would pass a key the check could not read.
    let declarations = match crate::parse_declarations::parse_declarations(
      "interface Event {}\ninterface DocumentEventMap { \"ended\": Event; }\ninterface Document { addEventListener<K extends keyof DocumentEventMap>(type: K): void; }\n",
    ) {
      std::result::Result::Ok(declarations) => declarations,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let lib_names = match crate::lib_names::lib_names(&declarations) {
      std::result::Result::Ok(lib_names) => lib_names,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let surface = crate::hand_surface::HandSurface {
      event_keys: std::vec![crate::hand_event_key::HandEventKey {
        name: std::string::String::from("Gone"),
        dom_name: std::string::String::from("gone"),
        delivers: std::string::String::from("TsString"),
        file: std::string::String::from("k.rs"),
      }],
      listener_target: std::option::Option::Some(std::string::String::from("Document")),
      ..crate::hand_surface::HandSurface::default()
    };
    std::assert_eq!(
      super::check_event_keys(&declarations, &surface, &lib_names)
        .into_iter()
        .find(|finding| finding.fact == "event Gone delivers")
        .map(|finding| (finding.agrees, finding.hand, finding.lib)),
      std::option::Option::Some((
        false,
        std::string::String::from("TsString"),
        std::string::String::from("(no `gone` in the listener's event map)")
      ))
    );
  }
}
