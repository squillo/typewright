//! `render_key_code`: the event and tag keys, and the items of every generated map.
//!
//! The event maps are every interface classed `EventMap` that is placed; the tag maps are the `lookup` order
//! (`tag_lookup`), so the deprecated tag map, which only deprecated overloads name, is not generated. Each table of
//! `dom-gen/keys.toml` names exactly the names its maps declare (`key_names`); a name already taken by a lib type, a
//! hand marker or the prelude gains the suffix `Key`. A map's impls (`key_impls`) are gated against its own closure.
//! A tag's `TagKey` impl goes in the first map of `lookup` that declares it. A refused tag (`REFUSED_TAGS`: `script`)
//! is not among the names the tag table keys, so it has no key and no impl in any map.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-2, on the owner's ruling "One reductive landing first"): a refused tag (`script`) is left out of the names the tag table keys, so it has no key and no impl in any map, and the doc of `tags.rs` says so; the existing tests' maps declare no `script`, so no expected value changes; a test, appended LAST.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The module documentation of `src/rust/dom/events.rs`.
const EVENTS_HEAD: &str = "//! The event keys of lib.dom.d.ts: one unit struct per event name a generated event map declares, named by\n\
//! `dom-gen/keys.toml`.\n\
//!\n\
//! A key is the name `addEventListener` takes (`NAME`); which event it delivers is its `EventIn` impl in each map that\n\
//! declares it, so `Block::listen` takes a key only on a target whose map has it. The five hand keys (`Click`, `Ended`,\n\
//! `Play`, `TransitionEnd`, `TransitionCancel`) keep their own files and get their `EventName` impls here. A name a lib\n\
//! type or the prelude already has gains the suffix `Key` (`CopyKey`, `FormDataKey`).\n\
//!\n\
//! Do not edit: change dom-gen or `dom-gen/keys.toml`, then run `cargo run --locked` in `dom-gen/`.\n\
//!\n\
//! Revision History\n\
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings \"Two new traits\", \"Block::listen + ListenTarget\", \"capture: bool now\", \"Checked ledger\" and \"Skip them\"): NEW, generated.\n";

/// The module documentation of `src/rust/dom/tags.rs`.
const TAGS_HEAD: &str = "//! The tag keys of lib.dom.d.ts: one unit struct per tag name a generated tag map declares but `script`, named\n\
//! by `dom-gen/keys.toml` with the suffix `Tag`.\n\
//!\n\
//! A key is the name `createElement` and `querySelector` take (`NAME`); the element it makes is its `TagIn` impl in\n\
//! each tag map that declares it, and the element a lookup finds is its one `TagKey` impl, in the first. `script` has\n\
//! no key (dom-gen's `REFUSED_TAGS`), so no typed member makes or finds a script element.\n\
//!\n\
//! Do not edit: change dom-gen or `dom-gen/keys.toml`, then run `cargo run --locked` in `dom-gen/`.\n\
//!\n\
//! Revision History\n\
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) TagKey, on the owner's rulings \"`TagIn<M>` + first-wins TagKey\", \"Checked ledger\" and \"Required-parameter shapes\"): NEW, generated.\n\
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-2, on the owner's ruling \"One reductive landing first\"): no key for `script`, so no typed member makes or finds a script element, generated.\n";

/// The key code for `dom`, given the hand `surface`, the lib-to-Rust name map `rust_names`, the key `ledger`, the
/// `places` (the maps among them), the areas' direct `dependencies` and the tag maps' `lookup` order.
pub fn render_key_code(
  dom: &crate::declarations::Declarations,
  surface: &crate::hand_surface::HandSurface,
  rust_names: &std::collections::BTreeMap<std::string::String, std::string::String>,
  ledger: &crate::key_ledger::KeyLedger,
  places: &std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  >,
  dependencies: &std::collections::BTreeMap<
    std::string::String,
    std::collections::BTreeSet<std::string::String>,
  >,
  lookup: &[std::string::String],
) -> std::result::Result<crate::key_code::KeyCode, crate::dom_gen_error::DomGenError> {
  let taken: std::collections::BTreeSet<std::string::String> = rust_names
    .values()
    .cloned()
    .chain(surface.markers.iter().map(|marker| marker.name.clone()))
    .chain(
      crate::reserved_names::RESERVED_NAMES
        .iter()
        .map(|name| std::string::String::from(*name)),
    )
    .collect();
  let hand: std::collections::BTreeMap<
    std::string::String,
    (std::string::String, std::string::String),
  > = surface
    .event_keys
    .iter()
    .map(|key| {
      (
        key.name.clone(),
        (
          key.dom_name.clone(),
          crate::hand_key_path::hand_key_path(key),
        ),
      )
    })
    .collect();
  let event_maps: std::vec::Vec<&std::string::String> = places
    .keys()
    .filter(|name| {
      dom.interfaces.get(*name).is_some_and(|interface| {
        interface.class == crate::interface_class::InterfaceClass::EventMap
      })
    })
    .collect();
  let declared = |maps: &[&std::string::String]| {
    maps
      .iter()
      .flat_map(|map| crate::map_entries::map_entries(dom, map).into_keys())
      .collect::<std::collections::BTreeSet<std::string::String>>()
  };
  let events = crate::key_names::key_names(
    &ledger.event,
    &declared(&event_maps),
    &hand,
    &taken,
    "",
    "crate::rust::dom::events",
  )?;
  let tag_maps: std::vec::Vec<&std::string::String> = lookup.iter().collect();
  // A refused tag (`script`) is no name the ledger keys, so it has no key and, below, no impl in any map.
  let keyed: std::collections::BTreeSet<std::string::String> = declared(&tag_maps)
    .into_iter()
    .filter(|tag| !crate::refused_tags::REFUSED_TAGS.contains(&tag.as_str()))
    .collect();
  let tags = crate::key_names::key_names(
    &ledger.tag,
    &keyed,
    &std::collections::BTreeMap::new(),
    &taken,
    "Tag",
    "crate::rust::dom::tags",
  )?;
  let owned = |map: &str| {
    let area = places
      .get(map)
      .and_then(|(_, area)| area.clone())
      .unwrap_or_else(|| std::string::String::from("core"));
    crate::area_closure::area_closure(dependencies, &area)
  };
  let rust_of = |map: &str| {
    places
      .get(map)
      .and_then(|(path, _)| path.rsplit("::").next())
      .map(std::string::String::from)
      .unwrap_or_default()
  };
  let mut code = crate::key_code::KeyCode {
    events: crate::render_keys::render_keys(
      EVENTS_HEAD,
      "crate::rust::event_name::EventName",
      "event",
      &events,
    ),
    tags: crate::render_keys::render_keys(
      TAGS_HEAD,
      "crate::rust::tag_name::TagName",
      "tag",
      &tags,
    ),
    ..crate::key_code::KeyCode::default()
  };
  for map in event_maps {
    let impls = crate::key_impls::key_impls(dom, places, map, &events, &owned(map));
    code.maps.insert(
      map.clone(),
      crate::render_event_map::render_event_map(map, &rust_of(map), &impls),
    );
  }
  let mut earlier: std::collections::BTreeSet<std::string::String> =
    std::collections::BTreeSet::new();
  for map in tag_maps {
    let impls = crate::key_impls::key_impls(dom, places, map, &tags, &owned(map));
    let names: std::collections::BTreeSet<std::string::String> =
      crate::map_entries::map_entries(dom, map)
        .into_keys()
        .collect();
    let first = names.difference(&earlier).cloned().collect();
    code.maps.insert(
      map.clone(),
      crate::render_tag_map::render_tag_map(map, &rust_of(map), &impls, &first),
    );
    earlier.extend(names);
  }
  std::result::Result::Ok(code)
}

#[cfg(test)]
mod tests {
  const SOURCE: &str = "interface Event {}\ninterface MouseEvent extends Event {}\ninterface AEventMap { \"click\": MouseEvent; \"copy\": Event; }\ninterface BEventMap extends AEventMap { \"click\": Event; }\ninterface HTMLTagNameMap { \"a\": HA; }\ninterface SVGTagNameMap { \"a\": SA; \"g\": SG; }\ninterface HA {}\ninterface SA {}\ninterface SG {}\n";

  fn places() -> std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  > {
    let s = std::string::String::from;
    let core = || std::option::Option::Some(s("core"));
    [
      (
        s("Event"),
        (s("crate::rust::event::Event"), std::option::Option::None),
      ),
      (
        s("MouseEvent"),
        (
          s("crate::rust::mouse_event::MouseEvent"),
          std::option::Option::None,
        ),
      ),
      (
        s("AEventMap"),
        (s("crate::rust::dom::core::a_event_map::AEventMap"), core()),
      ),
      (
        s("BEventMap"),
        (s("crate::rust::dom::core::b_event_map::BEventMap"), core()),
      ),
      (
        s("HTMLTagNameMap"),
        (
          s("crate::rust::dom::core::html_tag_name_map::HtmlTagNameMap"),
          core(),
        ),
      ),
      (
        s("SVGTagNameMap"),
        (
          s("crate::rust::dom::core::svg_tag_name_map::SvgTagNameMap"),
          core(),
        ),
      ),
      (
        s("HA"),
        (
          s("crate::rust::dom::html::ha::Ha"),
          std::option::Option::Some(s("html")),
        ),
      ),
      (
        s("SA"),
        (
          s("crate::rust::dom::svg::sa::Sa"),
          std::option::Option::Some(s("svg")),
        ),
      ),
      (
        s("SG"),
        (
          s("crate::rust::dom::svg::sg::Sg"),
          std::option::Option::Some(s("svg")),
        ),
      ),
    ]
    .into_iter()
    .collect()
  }

  fn surface() -> crate::hand_surface::HandSurface {
    crate::hand_surface::HandSurface {
      event_keys: std::vec![crate::hand_event_key::HandEventKey {
        name: std::string::String::from("Click"),
        dom_name: std::string::String::from("click"),
        delivers: std::string::String::from("MouseEvent"),
        file: std::string::String::from("src/rust/click.rs"),
      }],
      ..crate::hand_surface::HandSurface::default()
    }
  }

  #[test]
  fn each_map_gets_its_flattened_impls_and_each_name_one_key() {
    // Test: `click` is the hand `Click` and `copy` is `CopyKey` (a prelude name); `BEventMap` delivers its own
    // `Event` for `click` and inherits `copy`; `a` and `g` are `ATag` and `GTag`; the SVG map gives `a` a `TagIn`
    // impl but no `TagKey` impl, which the HTML map, first in the lookup, has, and gives `g` both; the events file
    // declares `CopyKey` and no second `Click`.
    // Justification: this is the whole mechanism on one fixture: the hand keys are reused, a map's inherited names
    // are its keys, the nearest declaration wins, and each tag has one `TagKey` impl, the first map's.
    let dom = match crate::parse_declarations::parse_declarations(SOURCE) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let s = std::string::String::from;
    let ledger = crate::key_ledger::KeyLedger {
      event: [(s("click"), s("Click")), (s("copy"), s("Copy"))]
        .into_iter()
        .collect(),
      tag: [(s("a"), s("A")), (s("g"), s("G"))].into_iter().collect(),
    };
    let lookup = [s("HTMLTagNameMap"), s("SVGTagNameMap")];
    let code = match super::render_key_code(
      &dom,
      &surface(),
      &std::collections::BTreeMap::new(),
      &ledger,
      &places(),
      &std::collections::BTreeMap::new(),
      &lookup,
    ) {
      std::result::Result::Ok(code) => code,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert!(code.events.starts_with(super::EVENTS_HEAD));
    std::assert!(
      code.events.contains("pub struct CopyKey;\n"),
      "{}",
      code.events
    );
    std::assert!(
      !code.events.contains("pub struct Click;"),
      "{}",
      code.events
    );
    std::assert!(
      code.maps["BEventMap"].contains(
        "impl crate::rust::event_in::EventIn<BEventMap> for crate::rust::click::Click {\n  type Event = crate::rust::event::Event;\n}\n"
      ),
      "{}",
      code.maps["BEventMap"]
    );
    std::assert!(
      code.maps["BEventMap"].contains(
        "impl crate::rust::event_in::EventIn<BEventMap> for crate::rust::dom::events::CopyKey {\n"
      ),
      "{}",
      code.maps["BEventMap"]
    );
    std::assert!(
      code.maps["AEventMap"].contains(
        "impl crate::rust::event_in::EventIn<AEventMap> for crate::rust::click::Click {\n  type Event = crate::rust::mouse_event::MouseEvent;\n}\n"
      ),
      "{}",
      code.maps["AEventMap"]
    );
    let svg = &code.maps["SVGTagNameMap"];
    std::assert!(
      svg.contains(
        "impl crate::rust::tag_in::TagIn<SvgTagNameMap> for crate::rust::dom::tags::ATag {"
      ),
      "{svg}"
    );
    std::assert!(
      !svg.contains("impl crate::rust::tag_key::TagKey for crate::rust::dom::tags::ATag {"),
      "{svg}"
    );
    std::assert!(
      svg.contains("impl crate::rust::tag_key::TagKey for crate::rust::dom::tags::GTag {"),
      "{svg}"
    );
    std::assert!(
      code.maps["HTMLTagNameMap"]
        .contains("impl crate::rust::tag_key::TagKey for crate::rust::dom::tags::ATag {"),
      "{}",
      code.maps["HTMLTagNameMap"]
    );
    std::assert!(code.tags.contains("pub struct GTag;\n"), "{}", code.tags);
  }

  #[test]
  fn a_ledger_that_misses_a_declared_name_is_refused() {
    // Test: with `copy` missing from the ledger's events, the key code is `Keys`, naming it.
    // Justification: a declared name with no key would leave its listener unwritable with no word of why.
    let dom = match crate::parse_declarations::parse_declarations(SOURCE) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let s = std::string::String::from;
    let ledger = crate::key_ledger::KeyLedger {
      event: [(s("click"), s("Click"))].into_iter().collect(),
      tag: std::collections::BTreeMap::new(),
    };
    std::assert_eq!(
      super::render_key_code(
        &dom,
        &surface(),
        &std::collections::BTreeMap::new(),
        &ledger,
        &places(),
        &std::collections::BTreeMap::new(),
        &[],
      ),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Keys {
        reason: s("`copy` has no Rust name in dom-gen/keys.toml"),
      })
    );
  }

  #[test]
  fn a_refused_tag_gets_no_key_and_no_impl_in_any_map() {
    // Test: with `script` declared by both tag maps (as `HA` in `HTMLTagNameMap` and `SG` in `SVGTagNameMap`) and
    // absent from the ledger, the tags file declares `ATag` and `GTag` but no `ScriptTag`, and neither map's file has
    // an impl for `"script"`; a ledger that names `script` is `Keys`, as an entry no map declares.
    // Justification: a `script` key would let `createElement` make a script element and `querySelector` and
    // `closest` find one, and `Range.insertNode` or `surroundContents` can put a text node in a fresh one, which runs
    // as script once it is connected (SEC-2, the owner's ruling "One reductive landing first").
    let source = SOURCE
      .replace("{ \"a\": HA; }", "{ \"a\": HA; \"script\": HA; }")
      .replace("\"g\": SG; }", "\"g\": SG; \"script\": SG; }");
    let dom = match crate::parse_declarations::parse_declarations(&source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let s = std::string::String::from;
    let ledger = crate::key_ledger::KeyLedger {
      event: [(s("click"), s("Click")), (s("copy"), s("Copy"))]
        .into_iter()
        .collect(),
      tag: [(s("a"), s("A")), (s("g"), s("G"))].into_iter().collect(),
    };
    let lookup = [s("HTMLTagNameMap"), s("SVGTagNameMap")];
    let render = |table: &crate::key_ledger::KeyLedger| {
      super::render_key_code(
        &dom,
        &surface(),
        &std::collections::BTreeMap::new(),
        table,
        &places(),
        &std::collections::BTreeMap::new(),
        &lookup,
      )
    };
    let code = match render(&ledger) {
      std::result::Result::Ok(code) => code,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    std::assert!(
      code.tags.contains("pub struct ATag;\n")
        && code.tags.contains("pub struct GTag;\n")
        && !code.tags.contains("ScriptTag")
        && !code.tags.contains("\"script\""),
      "{}",
      code.tags
    );
    for map in ["HTMLTagNameMap", "SVGTagNameMap"] {
      std::assert!(
        code.maps[map].contains("crate::rust::dom::tags::ATag")
          && !code.maps[map].contains("ScriptTag")
          && !code.maps[map].contains("\"script\""),
        "{}",
        code.maps[map]
      );
    }
    let mut naming = ledger.clone();
    naming.tag.insert(s("script"), s("Script"));
    std::assert_eq!(
      render(&naming),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Keys {
        reason: s(
          "`script` is in dom-gen/keys.toml, but no generated map of `crate::rust::dom::tags` declares it"
        ),
      })
    );
  }
}
