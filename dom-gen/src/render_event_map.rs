//! `render_event_map`: the items of a generated event map's file.
//!
//! The map is an empty enum (no value has its type) sealed by `KeySeal`, an `EventMap`, and one `EventIn<Map>` impl
//! per flattened name (`key_impls`), each with a doc line naming the type lib.dom.d.ts gives and where, and gated on
//! the areas its event needs beyond the map's own.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The items of the event map `lib`, whose Rust name is `rust`, with its `impls`.
pub fn render_event_map(
  lib: &str,
  rust: &str,
  impls: &[crate::key_impl::KeyImpl],
) -> std::string::String {
  let mut text = std::format!(
    "/// The DOM's `{lib}`: the event each name delivers on a target whose listener it keys.\n#[derive(Debug)]\npub enum {rust} {{}}\n\nimpl crate::rust::key_seal::KeySeal for {rust} {{}}\n\nimpl crate::rust::event_map::EventMap for {rust} {{}}\n"
  );
  for one in impls {
    text.push_str(&std::format!(
      "\n/// `{:?}` delivers `{}` (lib.dom.d.ts line {}).\n{}impl crate::rust::event_in::EventIn<{rust}> for {} {{\n  type Event = {};\n}}\n",
      one.dom,
      one.lib,
      one.line,
      crate::render_cfg::render_cfg(&one.gate),
      one.key,
      one.value
    ));
  }
  text
}

#[cfg(test)]
mod tests {
  #[test]
  fn an_event_map_is_a_sealed_enum_with_one_gated_impl_per_name() {
    // Test: `HTMLElementEventMap` with `click` (a `PointerEvent`, gated on `dom-ui-events`) and `load` (the hand
    // `Event`, ungated) renders the enum, its `KeySeal` and `EventMap` impls, then the two `EventIn` impls in order,
    // each after its doc line.
    // Justification: these lines are the generated Rust; an impl with the wrong key, map or event would type a
    // listener's event wrongly, and one without its gate would not compile with the map's feature alone.
    let s = std::string::String::from;
    let impls = [
      crate::key_impl::KeyImpl {
        key: s("crate::rust::click::Click"),
        dom: s("click"),
        value: s("crate::rust::dom::ui_events::pointer_event::PointerEvent"),
        lib: s("PointerEvent"),
        line: 9,
        gate: [s("ui-events")].into_iter().collect(),
      },
      crate::key_impl::KeyImpl {
        key: s("crate::rust::dom::events::Load"),
        dom: s("load"),
        value: s("crate::rust::event::Event"),
        lib: s("Event"),
        line: 4,
        gate: std::collections::BTreeSet::new(),
      },
    ];
    std::assert_eq!(
      super::render_event_map("HTMLElementEventMap", "HtmlElementEventMap", &impls),
      "/// The DOM's `HTMLElementEventMap`: the event each name delivers on a target whose listener it keys.\n#[derive(Debug)]\npub enum HtmlElementEventMap {}\n\nimpl crate::rust::key_seal::KeySeal for HtmlElementEventMap {}\n\nimpl crate::rust::event_map::EventMap for HtmlElementEventMap {}\n\n/// `\"click\"` delivers `PointerEvent` (lib.dom.d.ts line 9).\n#[cfg(feature = \"dom-ui-events\")]\nimpl crate::rust::event_in::EventIn<HtmlElementEventMap> for crate::rust::click::Click {\n  type Event = crate::rust::dom::ui_events::pointer_event::PointerEvent;\n}\n\n/// `\"load\"` delivers `Event` (lib.dom.d.ts line 4).\nimpl crate::rust::event_in::EventIn<HtmlElementEventMap> for crate::rust::dom::events::Load {\n  type Event = crate::rust::event::Event;\n}\n"
    );
  }
}
