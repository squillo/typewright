//! Test: subtracting a string from a number does not compile.
//! Justification: JavaScript's `-`, `*`, `/` and `%` coerce a string to a number in silence (`'a' - 1` is `NaN`),
//! so each number operator takes only a number; the wrong operand is a bound value, so rustc's diagnostic stays in
//! this file.
//!
//! Revision History
//! - 2026-12-30T04:15:00Z @AI(typewright-v1 0.2.0 Phase D step (b), number operators): NEW.

fn build(
  count: &typewright::rust::ex::Ex<'_, typewright::rust::ts_number::TsNumber>,
  label: &typewright::rust::ex::Ex<'_, typewright::rust::ts_string::TsString>,
) {
  let _ = count.minus_number(label);
}

fn main() {}
