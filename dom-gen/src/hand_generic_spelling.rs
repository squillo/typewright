//! `HandGenericSpelling`: what a generic marker's `spelling` gives, a lib class applied to type arguments.
//!
//! `TsMap<T>` spells `Map<string, T>`: the class `Map` and the arguments `TsString` and `T`, its type parameter.
//! `WeakSet<T: WeakKey>` spells `WeakSet<T>`, and its `T` meets the lib's `WeakKey` by its bound.
//!
//! Revision History
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's ruling "Check in place (Recommended)"): NEW.
//! - 2026-12-30T15:10:22Z @AI(typewright-v1 0.2.0 Phase D step (b), WeakSet, on the owner's ruling "Sealed WeakKey trait (Recommended)"): `meets`, appended last: the lib constraints a type parameter's bounds meet.

/// The class a generic marker's spelling applies, its arguments, the marker's type parameters, and the constraints
/// they meet.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HandGenericSpelling {
  /// The lib class the spelling names (`Map`).
  pub class: std::string::String,
  /// Its type arguments, as hand types: a keyword marker (`TsString`) or one of `parameters` (`T`).
  pub arguments: std::vec::Vec<crate::hand_type::HandType>,
  /// The marker's type parameters, by name, in order (`T` of `TsMap<T>`).
  pub parameters: std::vec::Vec<std::string::String>,
  /// The lib constraints each type parameter's bounds meet, by `ES_BOUND_TRAITS` (`T: WeakKey` meets `WeakKey`); a
  /// parameter with no such bound has no entry.
  pub meets: std::collections::BTreeMap<std::string::String, std::vec::Vec<std::string::String>>,
}
