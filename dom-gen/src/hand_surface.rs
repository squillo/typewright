//! `HandSurface`: everything the agreement check reads from the hand-written source.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's ruling "Traits + prelude"): `every_value`, appended last: the methods every `Ex` or `Var` has.
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) gated globals): `block_methods`, appended LAST: the names of the hand `Block` methods.
//! - 2026-11-28T20:57:53Z @AI(typewright-v1 iteration landing I3, on the owner's ruling "Full combinator set"): document which expression methods can shadow every generated receiver.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `reaches`, appended last: each hand marker's reach, which `check_reach` holds to lib.webworker.d.ts.
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's ruling "Check in place (Recommended)"): `generic_owners`, appended last; `reaches` may hold a type parameter's reach.

/// The hand markers, members, event keys, listener target and `DomInterface` table, as read from the source.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HandSurface {
  /// The markers that name a lib type, in source order.
  pub markers: std::vec::Vec<crate::hand_marker::HandMarker>,
  /// The members of those markers, in source order.
  pub members: std::vec::Vec<crate::hand_member::HandMember>,
  /// The event keys, in source order.
  pub event_keys: std::vec::Vec<crate::hand_event_key::HandEventKey>,
  /// The Rust name of the marker `Block::add_event_listener` takes its `target` as, if the source has that method.
  pub listener_target: std::option::Option<std::string::String>,
  /// The `DomInterface` variants, in declaration order.
  pub dom_interfaces: std::vec::Vec<crate::hand_dom_interface::HandDomInterface>,
  /// The names of the methods every `Ex` or every `Var` has (an impl for `Ex<'s, T>` or `Var<'s, T>` whose `T` has
  /// no inline trait bound narrower than `Ty`, its trait impls included), sorted, each once: a generated member of one of these names
  /// would be shadowed by it.
  pub every_value: std::collections::BTreeSet<std::string::String>,
  /// The names of the hand `Block` methods, sorted, each once. A generated global of one of these names is left to
  /// the hand method (`document`), since two methods of one name on `Block` do not compile.
  pub block_methods: std::collections::BTreeSet<std::string::String>,
  /// The reach each marker's `impl Ambient` gives, by the marker's Rust name: the last segment of its `type Reach`
  /// (`Everywhere`, `DomOnly`), or a type parameter's reach written whole (`<T as Ambient>::Reach`).
  pub reaches: std::collections::BTreeMap<std::string::String, std::string::String>,
  /// The generic owners of members, by the owner's Rust name: the type arguments its `impl Ex` blocks give it
  /// (`TsMap<T>`) and their type parameters. A non-generic owner is not in it.
  pub generic_owners:
    std::collections::BTreeMap<std::string::String, crate::generic_owner::GenericOwner>,
}
