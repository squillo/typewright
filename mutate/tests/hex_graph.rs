//! The orchestrator's one port in hexser's graph: `FilesPort` and its two adapters (typewright-v1 0.2.0 no scratch
//! trees).
//!
//! Every file the orchestrator touches goes through `files_port::FilesPort`: the command line builds `DiskFiles`, the
//! tests build `MemoryFiles`. This file proves the port is an OutputPort node of the graph hexser builds, that each
//! adapter is an Adapter node holding an `Implements` edge onto it, and that the graph reports no finding.
//!
//! Revision History
//! - 2026-12-31T04:39:17Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)", "Read fixtures + gate (Recommended)" and "Tracked fixture in place (Recommended)"): NEW, as the root crate's `tests/suite/hex_graph.rs` proves its crossing port.

extern crate sha2 as _;
extern crate thiserror as _;

#[test]
fn the_files_port_and_both_adapters_are_in_the_graph_and_it_has_no_findings() {
  // Test: `FilesPortNode` answers as a Port-layer OutputPort node, `DiskFiles` and `MemoryFiles` as Adapter-layer
  // nodes, each of the three is in hexser's inventory, the graph holds an `Implements` edge from each adapter onto
  // the port and none from an adapter onto a node it does not implement, and the graph reports no finding.
  // Justification: the owner's ruling "Data in, port at the edge" puts every disk call behind one port;
  // `implements(...)` compiles only when the adapter implements `FilesPort`, and this proves the edge reached the
  // graph. A derive names its node by the full type path, so each is asked for itself rather than looked up by a
  // short name. The last edge assertion is the must-fail arm.
  let in_inventory = |info: &hexser::registry::NodeInfo| {
    hexser::registry::inventory_integration::iter_components()
      .any(|entry| entry.node_info().type_name == info.type_name)
  };
  let port =
    <typewright_mutate::files_port_node::FilesPortNode as hexser::registry::Registrable>::node_info(
    );
  std::assert_eq!(port.layer, hexser::Layer::Port);
  std::assert_eq!(port.role, hexser::Role::OutputPort);
  std::assert!(
    in_inventory(&port),
    "the files port is not in hexser's inventory"
  );
  for adapter in [
    <typewright_mutate::disk_files::DiskFiles as hexser::registry::Registrable>::node_info(),
    <typewright_mutate::memory_files::MemoryFiles as hexser::registry::Registrable>::node_info(),
  ] {
    std::assert_eq!(
      adapter.layer,
      hexser::Layer::Adapter,
      "{}",
      adapter.type_name
    );
    std::assert!(
      in_inventory(&adapter),
      "{} is not in hexser's inventory",
      adapter.type_name
    );
  }
  let graph = hexser::registry::ComponentRegistry::build_graph();
  std::assert!(hexser::templates::implements_edge_exists::<
    typewright_mutate::disk_files::DiskFiles,
    typewright_mutate::files_port_node::FilesPortNode,
  >(&graph));
  std::assert!(hexser::templates::implements_edge_exists::<
    typewright_mutate::memory_files::MemoryFiles,
    typewright_mutate::files_port_node::FilesPortNode,
  >(&graph));
  std::assert!(!hexser::templates::implements_edge_exists::<
    typewright_mutate::disk_files::DiskFiles,
    typewright_mutate::memory_files::MemoryFiles,
  >(&graph));
  std::assert_eq!(
    graph.findings(),
    std::vec::Vec::<hexser::GraphFinding>::new()
  );
}
