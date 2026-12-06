//! `json_member_order`: the one order in which an executor turns a JSON object into a script value.
//!
//! A kickoff's arguments are `serde_json::Value`s, and an object argument becomes a JavaScript
//! object whose own-property order a script can observe (`Object.keys`, `JSON.stringify`). A
//! `serde_json::Map` iterates in insertion order when `serde_json`'s `preserve_order` feature is on
//! (this workspace's root row turns it on) and in key order when it is off (an own-root realizer may
//! leave it off), so converting in iteration order would give one vector two answers in two cargo
//! roots (typewright-v1 plan D11). Every executor (Boa, Chrome over CDP, WebKit) therefore creates an
//! object's members in THIS order, ascending by key bytes, at every depth; the engine then applies
//! JavaScript's own rule (integer-like keys first), identically in every executor.
//!
//! This is the one walk of a `serde_json::Map` in `domain/`, and it sorts what it collects, so no
//! iteration order reaches an output.
//!
//! Revision History
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): NEW. `json_member_order`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The members of `object`, ascending by key bytes, whatever the map's own iteration order.
pub fn json_member_order(
  object: &serde_json::Map<std::string::String, serde_json::Value>,
) -> std::vec::Vec<(&str, &serde_json::Value)> {
  let mut members: std::vec::Vec<(&str, &serde_json::Value)> = object
    .iter()
    .map(|(key, value)| (key.as_str(), value))
    .collect();
  members.sort_unstable_by(|left, right| left.0.cmp(right.0));
  members
}

#[cfg(test)]
mod tests {
  #[test]
  fn members_come_out_in_key_order_whatever_the_insertion_order() {
    // Test: keys inserted as b, a, 10, 2 come out as 10, 2, a, b (byte order), with their values.
    // Justification: this workspace builds serde_json with `preserve_order`, so the map iterates
    // b, a, 10, 2 here; an own-root build iterates 10, 2, a, b; both must convert identically.
    let mut object = serde_json::Map::new();
    for (key, value) in [("b", 1), ("a", 2), ("10", 3), ("2", 4)] {
      object.insert(
        std::string::String::from(key),
        serde_json::Value::from(value),
      );
    }
    let ordered: std::vec::Vec<(&str, i64)> = super::json_member_order(&object)
      .into_iter()
      .map(|(key, value)| (key, value.as_i64().unwrap_or(-1)))
      .collect();
    std::assert_eq!(ordered, std::vec![("10", 3), ("2", 4), ("a", 2), ("b", 1)]);
  }

  #[test]
  fn an_empty_object_has_no_members() {
    // Test: an empty map yields nothing.
    // Justification: `{}` converts to an object with no own properties.
    std::assert!(super::json_member_order(&serde_json::Map::new()).is_empty());
  }
}
