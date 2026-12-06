//! Test: a numeric echo constraint and a boolean duration are refused.
//! Justification: sharing the string arm does not make the two other arms interchangeable.
//!
//! Revision History
//! - 2026-11-29T02:58:35Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): NEW.

// Test: both fields reject an unrelated primitive and a union with an extra arm.
// Justification: a shared string alternative cannot justify a different complete union.
fn wrong<'s>(
  number: &typewright::rust::ex::Ex<'s, typewright::rust::ts_number::TsNumber>,
  flag: &typewright::rust::ex::Ex<'s, typewright::rust::ts_boolean::TsBoolean>,
  duration: &typewright::rust::ex::Ex<'s, typewright::rust::string_or_number::StringOrNumber>,
) {
  type Constraint = typewright::rust::dom::core::constrain_boolean_or_dom_string_parameters::ConstrainBooleanOrDomStringParameters;
  type Timing = typewright::rust::dom::animation::optional_effect_timing::OptionalEffectTiming;
  let _ = Constraint::new().exact(number);
  let _ = Timing::new().duration(flag);
  let _ = Constraint::new().ideal(duration);
}

fn main() {}
