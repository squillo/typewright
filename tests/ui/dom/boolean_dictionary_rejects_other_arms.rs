//! A media stream requires its own constraint dictionary or a boolean.
//!
//! Revision History
//! - 2026-11-29T03:03:42Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): NEW.

// Test: a number, another shape's dictionary, and its union cannot be passed as a track constraint.
// Justification: sharing a primitive arm does not make the dictionary arms interchangeable.
fn wrong<'s>(
  n: &typewright::rust::ex::Ex<'s, typewright::rust::ts_number::TsNumber>,
  scroll: &typewright::rust::ex::Ex<'s, typewright::rust::dom::core::scroll_into_view_options::ScrollIntoViewOptions>,
  union: &typewright::rust::ex::Ex<'s, typewright::rust::value_or_boolean::ValueOrBoolean<typewright::rust::dom::core::scroll_into_view_options::ScrollIntoViewOptions>>,
) {
  type Stream = typewright::rust::dom::media::media_stream_constraints::MediaStreamConstraints;
  let _ = Stream::new().audio(n);
  let _ = Stream::new().video(scroll);
  let _ = Stream::new().audio(union);
}

// The structural marker itself accepts only a declared dictionary arm.
fn invalid_marker(_: typewright::rust::value_or_boolean::ValueOrBoolean<typewright::rust::ts_number::TsNumber>) {}

fn main() {}
