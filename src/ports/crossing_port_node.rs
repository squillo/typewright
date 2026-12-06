//! `CrossingPortNode`: the `CrossingPort` as a node of the hexagonal graph (TW-10 E2).
//!
//! hexser registers a type, not a trait, so this marker stands for the port; its `port_trait` ties the node to
//! `CrossingPort`, and an adapter that names it in `implements(...)` compiles only if it implements the trait.
//! The role is `OutputPort`: the port reaches out to an external system, the browser vendor's extension host.
//!
//! Revision History
//! - 2026-11-20T05:03:01Z @AI(typewright-v1 TW-10 E2, the capability audit, on the owner's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The `CrossingPort`'s node.
#[derive(hexser::HexPort)]
#[hex(role = "OutputPort", port_trait = crate::ports::crossing_port::CrossingPort)]
pub struct CrossingPortNode;
