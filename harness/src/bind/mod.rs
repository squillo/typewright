//! The binding toolkit: how a host part is bound into Boa, whichever world it belongs to (TW-10 E4).
//!
//! An interface's constructor and prototype (`install_interface`, refusing `new` with `illegal_constructor`), a
//! method or an accessor on a prototype (`define_method`, `define_accessor`), an object's internal state in
//! non-enumerable own properties (`hidden`), and the two argument readers every native uses (`this_object`,
//! `arg_string`). The DOM (`crate::dom`) and the host state (`crate::host`) are both built with it, so the host
//! state binds into a world that has no DOM without naming the DOM's module.
//!
//! Revision History
//! - 2026-11-20T13:56:03Z @AI(typewright-v1 TW-10 E4, the neutral binding toolkit): NEW. The seven files moved here from `dom/`, unchanged.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

pub mod arg_string;
pub mod define_accessor;
pub mod define_method;
pub mod hidden;
pub mod illegal_constructor;
pub mod install_interface;
pub mod this_object;
