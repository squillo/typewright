//! A string duration cannot supply a CSS numeric value.
//!
//! Revision History
//! - 2026-11-29T03:08:18Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): NEW.

// Test: a string, a mixed primitive union, and a CSS value outside the numeric hierarchy fail.
// Justification: the number arm admits neither an arbitrary string nor an arbitrary CSS object.
fn wrong<'s>(
  text: &typewright::rust::ex::Ex<'s, typewright::rust::ts_string::TsString>,
  pair: &typewright::rust::ex::Ex<'s, typewright::rust::string_or_number::StringOrNumber>,
  style: &typewright::rust::ex::Ex<'s, typewright::rust::dom::css::css_style_value::CssStyleValue>,
) {
  type Timing = typewright::rust::dom::animation::computed_effect_timing::ComputedEffectTiming;
  let _ = Timing::new().start_time(text);
  let _ = Timing::new().active_duration(pair);
  let _ = Timing::new().end_time(style);
}

fn main() {}
