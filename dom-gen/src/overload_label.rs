//! Stable names for competing supplied tuples of one family.
//!
//! Revision History
//! - 2026-11-29T20:11:12Z @AI(PRD-875-EXT TW-7 overloads, on Scott's ruling "Supplied JS arguments (Recommended)"): NEW.

/// The table is keyed by declaring owner, JS name and complete alias-expanded tuple before area gates.
/// `CanvasFillRule` is the two-literal union. The WebGL size overload takes three numeric aliases.
pub fn overload_label(owner: &str, name: &str, types: &[String]) -> Option<&'static str> {
  let types = types
    .iter()
    .map(String::as_str)
    .collect::<std::vec::Vec<_>>();
  match (owner, name, types.as_slice()) {
    ("AudioNode", "connect" | "disconnect", ["AudioNode"] | ["AudioNode", "number"]) => {
      Some("node")
    }
    ("AudioNode", "connect" | "disconnect", ["AudioParam"] | ["AudioParam", "number"]) => {
      Some("param")
    }
    ("AudioNode", "disconnect", ["number"]) => Some("output"),
    ("CanvasDrawPath", "clip" | "fill", [r#""evenodd" | "nonzero""#]) => Some("rule"),
    ("CanvasDrawPath", "clip" | "fill", ["Path2D"]) => Some("path"),
    ("CanvasDrawPath", "isPointInPath", ["number", "number", r#""evenodd" | "nonzero""#]) => {
      Some("rule")
    }
    ("CanvasDrawPath", "isPointInPath", ["Path2D", "number", "number"]) => Some("path"),
    ("CookieStore", "delete" | "get" | "getAll", ["string"]) => Some("string"),
    ("CookieStore", "delete", ["CookieStoreDeleteOptions"])
    | ("CookieStore", "get" | "getAll", ["CookieStoreGetOptions"]) => Some("options"),
    ("FormData", "append" | "set", ["string", "string"])
    | ("RTCDataChannel", "send", ["string"])
    | ("Probe", "over", ["string"]) => Some("string"),
    ("FormData", "append" | "set", ["string", "Blob"]) | ("RTCDataChannel", "send", ["Blob"]) => {
      Some("blob")
    }
    (
      "WebGLRenderingContextOverloads" | "WebGL2RenderingContextOverloads",
      "bufferData",
      ["number", "number", "number"],
    ) => Some("size"),
    ("Probe", "over", ["number"]) => Some("number"),
    _ => None,
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn reviewed_width_ties_keep_both_domains_and_their_labels() {
    // Test: each colliding family discriminates by its full supplied tuple, independently of source order.
    // Justification: changing a label renames a public call; checking just a single operand can admit a mixed tuple.
    for (owner, name, types, expected) in [
      ("AudioNode", "connect", &["AudioNode", "number"][..], "node"),
      ("AudioNode", "connect", &["AudioParam"][..], "param"),
      ("AudioNode", "disconnect", &["number"][..], "output"),
      ("CookieStore", "delete", &["string"][..], "string"),
      (
        "CookieStore",
        "delete",
        &["CookieStoreDeleteOptions"][..],
        "options",
      ),
      (
        "CanvasDrawPath",
        "fill",
        &[r#""evenodd" | "nonzero""#][..],
        "rule",
      ),
      ("CanvasDrawPath", "clip", &["Path2D"][..], "path"),
      (
        "CanvasDrawPath",
        "isPointInPath",
        &["number", "number", r#""evenodd" | "nonzero""#][..],
        "rule",
      ),
      (
        "CanvasDrawPath",
        "isPointInPath",
        &["Path2D", "number", "number"][..],
        "path",
      ),
      ("FormData", "append", &["string", "Blob"][..], "blob"),
      ("RTCDataChannel", "send", &["string"][..], "string"),
      (
        "WebGL2RenderingContextOverloads",
        "bufferData",
        &["number", "number", "number"][..],
        "size",
      ),
      ("Probe", "over", &["number"][..], "number"),
    ] {
      let types = types
        .iter()
        .map(|s| s.to_string())
        .collect::<std::vec::Vec<_>>();
      assert_eq!(super::overload_label(owner, name, &types), Some(expected));
    }
    assert_eq!(
      super::overload_label(
        "AudioNode",
        "connect",
        &["AudioParam".into(), "string".into()]
      ),
      None
    );
  }
}
