//! `MediaStream` is not constructed from nothing until the WebIDL allowlist names it.
//!
//! Revision History
//! - 2026-11-29T22:01:46Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Checked args to Block::construct (Recommended)"): NEW.

// Test: name the zero-argument width of `MediaStream`, which lib.dom.d.ts declares (line 24656).
// Justification: a zero-argument `new` is excluded unless the WebIDL-cited allowlist names it, and the allowlist
// names no class yet, so only the stream and tracks widths exist.
fn main() {
  let _ = typewright::rust::dom::media::media_stream::MediaStream::new_0;
}
