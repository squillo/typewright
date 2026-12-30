//! `HandGenericSpelling`: what a generic marker's `spelling` gives, a lib class applied to type arguments.
//!
//! `TsMap<T>` spells `Map<string, T>`: the class `Map` and the arguments `TsString` and `T`, its type parameter.
//!
//! Revision History
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's ruling "Check in place (Recommended)"): NEW.

/// The class a generic marker's spelling applies, its arguments, and the marker's type parameters.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HandGenericSpelling {
  /// The lib class the spelling names (`Map`).
  pub class: std::string::String,
  /// Its type arguments, as hand types: a keyword marker (`TsString`) or one of `parameters` (`T`).
  pub arguments: std::vec::Vec<crate::hand_type::HandType>,
  /// The marker's type parameters, by name, in order (`T` of `TsMap<T>`).
  pub parameters: std::vec::Vec<std::string::String>,
}
