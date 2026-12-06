//! `key_impls`: the impls one generated map gets, one per name whose type maps to a non-null marker.
//!
//! A name whose type does not map (the six `ProgressEvent<FileReader>` and fourteen
//! `ProgressEvent<XMLHttpRequestEventTarget>` pairs, which wait for the generic mechanism) gets none, so a listener
//! for it is refused at compile time rather than typed wrongly; widening it to `ProgressEvent` would be sound but is
//! not what the file says.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The impls of the map `map` of `dom`: each entry (`map_entries`) whose type maps through `places` and that `names`
/// keys, gated on the areas its marker needs beyond `owned` (the map's closure).
pub fn key_impls(
  dom: &crate::declarations::Declarations,
  places: &std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  >,
  map: &str,
  names: &std::collections::BTreeMap<std::string::String, crate::key_name::KeyName>,
  owned: &std::collections::BTreeSet<std::string::String>,
) -> std::vec::Vec<crate::key_impl::KeyImpl> {
  crate::map_entries::map_entries(dom, map)
    .into_iter()
    .filter_map(|(name, (ty, line))| {
      let value = crate::map_type::map_type(dom, places, &ty).filter(|mapped| !mapped.nullable)?;
      let key = names.get(&name)?;
      std::option::Option::Some(crate::key_impl::KeyImpl {
        key: key.path.clone(),
        lib: crate::render_type::render_type(&ty),
        gate: value.areas.difference(owned).cloned().collect(),
        value: value.rust,
        dom: name,
        line,
      })
    })
    .collect()
}

#[cfg(test)]
mod tests {
  #[test]
  fn each_mapped_keyed_name_is_an_impl_gated_beyond_the_maps_closure() {
    // Test: of `M`'s names, `a` (a `UIEvent`, in `ui-events`) is an impl gated on `ui-events`, `b` (the hand `Event`)
    // one with no gate, and `g` (a `CoreEvent`, in `core`, which the map's closure holds) one with no gate; `c` (a type
    // with no marker), `d` (a generic), `e` (no key) and `f` (`Event | null`) are none.
    // Justification: an impl naming a marker outside its map's features does not compile with them alone, a gate the
    // map's feature already turns on is noise, and an impl for a type that does not map, or is nullable, would type the
    // handler's event wrongly.
    let source = "interface Event {}\ninterface UIEvent extends Event {}\ninterface M { \"a\": UIEvent; \"b\": Event; \"c\": Missing; \"d\": G<X>; \"e\": Event; \"f\": Event | null; \"g\": CoreEvent; }\ninterface CoreEvent extends Event {}\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let s = std::string::String::from;
    let places = [
      (
        s("Event"),
        (s("crate::rust::event::Event"), std::option::Option::None),
      ),
      (
        s("UIEvent"),
        (
          s("crate::rust::dom::ui_events::ui_event::UiEvent"),
          std::option::Option::Some(s("ui-events")),
        ),
      ),
      (
        s("CoreEvent"),
        (
          s("crate::rust::dom::core::core_event::CoreEvent"),
          std::option::Option::Some(s("core")),
        ),
      ),
    ]
    .into_iter()
    .collect();
    let names = ["a", "b", "c", "d", "f", "g"]
      .map(|dom| {
        (
          s(dom),
          crate::key_name::KeyName {
            rust: dom.to_uppercase(),
            path: std::format!("k::{}", dom.to_uppercase()),
            hand: false,
          },
        )
      })
      .into_iter()
      .collect();
    let owned = [s("core")].into_iter().collect();
    std::assert_eq!(
      super::key_impls(&dom, &places, "M", &names, &owned),
      std::vec![
        crate::key_impl::KeyImpl {
          key: s("k::A"),
          dom: s("a"),
          value: s("crate::rust::dom::ui_events::ui_event::UiEvent"),
          lib: s("UIEvent"),
          line: 3,
          gate: [s("ui-events")].into_iter().collect(),
        },
        crate::key_impl::KeyImpl {
          key: s("k::B"),
          dom: s("b"),
          value: s("crate::rust::event::Event"),
          lib: s("Event"),
          line: 3,
          gate: std::collections::BTreeSet::new(),
        },
        crate::key_impl::KeyImpl {
          key: s("k::G"),
          dom: s("g"),
          value: s("crate::rust::dom::core::core_event::CoreEvent"),
          lib: s("CoreEvent"),
          line: 3,
          gate: std::collections::BTreeSet::new(),
        },
      ]
    );
  }
}
