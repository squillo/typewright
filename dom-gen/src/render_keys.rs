//! `render_keys`: `src/rust/dom/events.rs` or `src/rust/dom/tags.rs`, one unit struct per generated key.
//!
//! Each generated key is a unit struct (a script passes it by value, as it passes `Click`), sealed by `KeySeal`, with
//! its name trait's `NAME`. A hand key keeps its own file and struct; it gets only its `KeySeal` and name impls here,
//! whose `NAME` is its `EventKey::NAME`, so the two cannot disagree. No key is re-exported: a second path to a hand
//! key could change the path rustc prints for it in a pinned diagnostic.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The file: `head` (its documentation), then each of `names` (DOM name to key) in name order, implementing
/// `name_trait`; `noun` (`event`, `tag`) is what a struct's doc calls its name.
pub fn render_keys(
  head: &str,
  name_trait: &str,
  noun: &str,
  names: &std::collections::BTreeMap<std::string::String, crate::key_name::KeyName>,
) -> std::string::String {
  let mut text = std::string::String::from(head);
  for (dom, key) in names {
    let (target, name) = if key.hand {
      (
        key.path.clone(),
        std::format!("<{} as crate::rust::event_key::EventKey>::NAME", key.path),
      )
    } else {
      text.push_str(&std::format!(
        "\n/// The `{dom}` {noun}.\n#[derive(Debug, Clone, Copy)]\npub struct {};\n",
        key.rust
      ));
      (key.rust.clone(), std::format!("{dom:?}"))
    };
    text.push_str(&std::format!(
      "\nimpl crate::rust::key_seal::KeySeal for {target} {{}}\n\nimpl {name_trait} for {target} {{\n  const NAME: &'static str = {name};\n}}\n"
    ));
  }
  text
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_generated_key_is_a_named_unit_struct_and_a_hand_key_gets_its_impls_only() {
    // Test: after the head, the hand `Click` gets `KeySeal` and `EventName` impls whose `NAME` is its `EventKey`'s,
    // and `keydown` a `KeyDown` struct with its doc, derive, `KeySeal` and `NAME = "keydown"`, in name order.
    // Justification: a second `Click` struct would shadow the hand one in diagnostics, and a `NAME` other than the DOM
    // name is a listener for another event.
    let s = std::string::String::from;
    let names = [
      (
        s("click"),
        crate::key_name::KeyName {
          rust: s("Click"),
          path: s("crate::rust::click::Click"),
          hand: true,
        },
      ),
      (
        s("keydown"),
        crate::key_name::KeyName {
          rust: s("KeyDown"),
          path: s("crate::rust::dom::events::KeyDown"),
          hand: false,
        },
      ),
    ]
    .into_iter()
    .collect();
    std::assert_eq!(
      super::render_keys(
        "//! Head.\n",
        "crate::rust::event_name::EventName",
        "event",
        &names
      ),
      "//! Head.\n\nimpl crate::rust::key_seal::KeySeal for crate::rust::click::Click {}\n\nimpl crate::rust::event_name::EventName for crate::rust::click::Click {\n  const NAME: &'static str = <crate::rust::click::Click as crate::rust::event_key::EventKey>::NAME;\n}\n\n/// The `keydown` event.\n#[derive(Debug, Clone, Copy)]\npub struct KeyDown;\n\nimpl crate::rust::key_seal::KeySeal for KeyDown {}\n\nimpl crate::rust::event_name::EventName for KeyDown {\n  const NAME: &'static str = \"keydown\";\n}\n"
    );
  }
}
