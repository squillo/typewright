//! Stable names for competing supplied tuples of one family.
//!
//! Revision History
//! - 2026-11-29T20:11:12Z @AI(typewright-v1 TW-7 overloads, on the owner's ruling "Supplied JS arguments (Recommended)"): NEW.
//! - 2026-11-29T21:36:41Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Stable type suffix each (Recommended)"): the constructor ties of `MediaStream` (`stream`, `tracks`) and `ImageData` (`size`), appended LAST; their test, appended LAST.
//! - 2026-11-30T01:25:18Z @AI(typewright-v1 take-in of TW-7 string or URLPatternInit and overloads slice 2, on the owner's ruling "Stable type suffix each (Recommended)"): the width-two constructor tie of `URLPattern` (`url` for a base URL, `options` for the options), reachable once its input maps, appended LAST; its test cases, appended LAST.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
    ("MediaStream", "new", ["MediaStream"]) => Some("stream"),
    ("MediaStream", "new", ["MediaStreamTrack[]"]) => Some("tracks"),
    ("ImageData", "new", ["number", "number"] | ["number", "number", "ImageDataSettings"]) => {
      Some("size")
    }
    ("URLPattern", "new", ["string | URLPatternInit", "string | URL"]) => Some("url"),
    ("URLPattern", "new", ["string | URLPatternInit", "URLPatternOptions"]) => Some("options"),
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

  #[test]
  fn constructor_ties_name_the_one_argument_a_stream_takes_and_the_image_size() {
    // Test: `MediaStream`'s two one-argument constructors are `stream` and `tracks`, `ImageData`'s width-two and
    // width-three size tuples are `size`, and its data tuple and a stream of the wrong element have no label.
    // Justification: these labels are public names (`new_1_stream`, `new_2_size`); a tuple no one reviewed must
    // fail generation rather than borrow one.
    for (owner, types, expected) in [
      ("MediaStream", &["MediaStream"][..], Some("stream")),
      ("MediaStream", &["MediaStreamTrack[]"][..], Some("tracks")),
      ("MediaStream", &["MediaStreamTrack"][..], None),
      ("ImageData", &["number", "number"][..], Some("size")),
      (
        "ImageData",
        &["number", "number", "ImageDataSettings"][..],
        Some("size"),
      ),
      ("ImageData", &["ImageDataArray", "number"][..], None),
      (
        "URLPattern",
        &["string | URLPatternInit", "string | URL"][..],
        Some("url"),
      ),
      (
        "URLPattern",
        &["string | URLPatternInit", "URLPatternOptions"][..],
        Some("options"),
      ),
      ("URLPattern", &["string | URLPatternInit"][..], None),
    ] {
      let types = types
        .iter()
        .map(|s| std::string::String::from(*s))
        .collect::<std::vec::Vec<_>>();
      std::assert_eq!(
        super::overload_label(owner, "new", &types),
        expected,
        "{owner}"
      );
    }
  }
}
