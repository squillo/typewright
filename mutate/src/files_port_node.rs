//! `FilesPortNode`: the `FilesPort` as a node of the hexagonal graph.
//!
//! hexser registers a type, not a trait, so this marker stands for the port; its `port_trait` ties the node to
//! `FilesPort`, and an adapter that names it in `implements(...)` compiles only if it implements the trait. The
//! role is `OutputPort`: the port reaches out to an external system, the file system.
//!
//! Revision History
//! - 2026-12-31T04:39:17Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): NEW, as the typewright crate's `CrossingPortNode` is.

/// The `FilesPort`'s node.
#[derive(hexser::HexPort)]
#[hex(role = "OutputPort", port_trait = crate::files_port::FilesPort)]
pub struct FilesPortNode;
