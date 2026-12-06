//! `EventMap`: one of lib.dom.d.ts's event maps (`HTMLElementEventMap`), as a type that only keys `EventIn`.
//!
//! lib.dom.d.ts types every keyed listener as `addEventListener<K extends keyof XMap>(type: K, listener: (ev:
//! XMap[K]) => any)`: the map says which event each name delivers on the targets it keys. dom-gen generates each map
//! as an empty enum in its area's module, flattened over the maps it extends, with one `EventIn<Map>` impl per name
//! it declares or inherits. A map is not a `Ty`: no value has a map's type, so it never reaches a script's output.
//! Sealed through `KeySeal`. Compiled with `dom-core`.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// An event map: which event each name delivers on the targets it keys.
pub trait EventMap: crate::rust::key_seal::KeySeal {}
