//! The hexagonal shape, proven: the domain value objects are in hexser's graph, and no file of the core
//! constructs an adapter (SQUILLO_BOOK ch15 §527 "Hexagonal shape").
//!
//! PRESENCE-ONLY. Each registered name is asked for and must be found as a Domain value object, and no edge is
//! asserted between them. The one count (the tripwire M4) is over this crate's own modules: the value objects
//! hexser holds from `typewright::` are exactly the listed ones, so a registration deleted, or added without
//! being listed, reds it, while another crate's registrations in the same inventory cannot. Each check has an
//! arm that shows it can fail.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(PRD-875-EXT TW-2/§527 hexagonal shape): NEW.
//! - 2026-11-18T16:40:00Z @AI(PRD-875-EXT TW-11, Unicode names, on Scott's word "Yes, register Name"): `Name` added, last, to the
//!   presence list (16 to 17); no entry changed.
//! - 2026-11-18T23:12:58Z @AI(PRD-875-EXT lane H, hexser 0.6 to 0.7, on Scott's word "Yes, all ten in 1.1.70, in parallel"): the graph cell `the_architecture_graph_has_no_findings`, with an arm that shows the reader reports a dangling edge.
//! - 2026-11-19T15:56:14Z @AI(PRD-875-EXT, the Rust front end, on Scott's ruling "Trace its serde impl"): the `serde-trace` feature's two crates marked, present only on an `--all-features` leg.
//! - 2026-11-20T05:11:40Z @AI(PRD-875-EXT TW-10 E2, on Scott's ruling "Port + two adapters"): the cell `each_crossing_adapter_proves_the_crossing_port`, with an arm that shows the edge check can fail.
//! - 2026-11-20T14:59:24Z @AI(PRD-875-EXT TW-10 E4, the sibling session shape): `EnvironmentSession` added, last, to the registered value objects.
//! - 2026-11-20T15:16:13Z @AI(PRD-875-EXT TW-10 E5, the tripwire M4): the count cell `the_value_objects_hexser_holds_from_this_crate_are_exactly_the_listed_ones`, with an arm that shows one listed name missing reds it; the header says what is counted.

// The crate's other dependencies are not exercised here; the house marker keeps
// `unused_crate_dependencies` (workspace `warn`) quiet for this test target.
extern crate proptest as _;
extern crate serde_json as _;
extern crate squillo_neutrality_guard as _;
extern crate thiserror as _;
extern crate trybuild as _;
extern crate unicode_ident as _;
extern crate unicode_normalization as _;
// Present only when the optional parse-only `syntax` feature is on (an `--all-features` leg).
#[cfg(feature = "syntax")]
extern crate boa_ast as _;
#[cfg(feature = "syntax")]
extern crate boa_interner as _;
#[cfg(feature = "syntax")]
extern crate boa_parser as _;
// Present only when the optional `serde-trace` feature is on (an `--all-features` leg).
#[cfg(feature = "serde-trace")]
extern crate serde as _;
#[cfg(feature = "serde-trace")]
extern crate serde_reflection as _;

type Failure = std::boxed::Box<dyn std::error::Error>;

/// The value objects `src/hex_arch.rs` registers, by type name.
const REGISTERED: [&str; 18] = [
  "ScriptArtifact",
  "ScriptSession",
  "SessionOutcome",
  "RoundTripVector",
  "JsIdent",
  "UnicodeIdent",
  "TsModule",
  "Comment",
  "FunctionDecl",
  "FetchRow",
  "ResponseHeaders",
  "HeaderName",
  "HostFixture",
  "Capability",
  "Environment",
  "EnvironmentProfile",
  "Name",
  "EnvironmentSession",
];

/// The node hexser's inventory holds for a type of this crate named `type_name`, if any.
fn node_of(type_name: &str) -> std::option::Option<hexser::registry::NodeInfo> {
  hexser::registry::inventory_integration::iter_components()
    .map(|entry| entry.node_info())
    .find(|info| info.type_name == type_name && info.module_path.starts_with("typewright::"))
}

#[test]
fn every_registered_value_object_is_a_domain_node_of_the_graph() {
  // Test: each name `hex_arch` registers is found in hexser's inventory, in a module of this crate, as a
  // Domain-layer value object; and a name nobody registered is NOT found.
  // Justification: §527 says the generator's types are domain value objects registered with hexser's own
  // macros. The last assertion is the must-fail arm: a lookup that found everything would prove nothing.
  for name in REGISTERED {
    match node_of(name) {
      std::option::Option::Some(info) => {
        std::assert_eq!(info.layer, hexser::Layer::Domain, "{name}");
        std::assert_eq!(info.role, hexser::Role::ValueObject, "{name}");
      }
      std::option::Option::None => std::panic!("{name} is not in hexser's graph"),
    }
  }
  std::assert!(node_of("NoSuchValueObject").is_none());
}

#[test]
fn a_registered_type_answers_for_itself_through_the_registrable_trait() {
  // Test: `JsIdent` and `TsModule` answer `node_info()` directly with the Domain layer, the ValueObject role
  // and their own names, and declare no dependency.
  // Justification: the inventory lookup above depends on link-time collection; this asks the types
  // themselves, so a registration that compiled but was not collected still shows which half is missing.
  let ident =
    <typewright::domain::js_literal::js_ident::JsIdent as hexser::registry::Registrable>::node_info(
    );
  std::assert_eq!(ident.type_name, "JsIdent");
  std::assert_eq!(ident.layer, hexser::Layer::Domain);
  std::assert_eq!(ident.role, hexser::Role::ValueObject);
  let module =
    <typewright::domain::ts_module::module::TsModule as hexser::registry::Registrable>::node_info();
  std::assert_eq!(module.type_name, "TsModule");
  std::assert!(
    <typewright::domain::ts_module::module::TsModule as hexser::registry::Registrable>::dependencies()
      .is_empty()
  );
}

/// Whether a line of Rust source NAMES an adapter crate in code (a comment may name one).
fn names_an_adapter(line: &str) -> bool {
  let code = line.trim_start();
  !code.starts_with("//") && (code.contains("boa_engine") || code.contains("typewright_boa"))
}

/// Every `.rs` file under `directory`, at any depth.
fn rust_files(directory: &std::path::Path) -> std::io::Result<std::vec::Vec<std::path::PathBuf>> {
  let mut found = std::vec::Vec::new();
  let mut pending = std::vec![directory.to_path_buf()];
  while let std::option::Option::Some(next) = pending.pop() {
    for entry in std::fs::read_dir(&next)? {
      let path = entry?.path();
      if path.is_dir() {
        pending.push(path);
      } else if path.extension().is_some_and(|extension| extension == "rs") {
        found.push(path);
      }
    }
  }
  std::result::Result::Ok(found)
}

#[test]
fn no_file_of_the_core_constructs_an_adapter() -> std::result::Result<(), Failure> {
  // Test: no code line under `src/` names the engine crate or the harness crate; the walk read files; and the
  // predicate flags a line that does name one while passing a comment that does.
  // Justification: §527: adapters depend on the core and never the reverse, and only a composition root
  // (a test, a QA bin) constructs one. A core that named the engine would be an adapter in disguise and
  // would stop being wasm32-clean.
  let files = rust_files(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"))?;
  std::assert!(
    !files.is_empty(),
    "the walk read no file, so it proved nothing"
  );
  let mut violations = std::vec::Vec::new();
  for file in &files {
    let text = std::fs::read_to_string(file)?;
    for (index, line) in text.lines().enumerate() {
      if names_an_adapter(line) {
        violations.push(std::format!("{}:{}", file.display(), index + 1));
      }
    }
  }
  std::assert!(
    violations.is_empty(),
    "the core names an adapter: {violations:?}"
  );
  std::assert!(names_an_adapter(
    "  let context = boa_engine::Context::default();"
  ));
  std::assert!(names_an_adapter(
    "typewright_boa::run_session::run_session(&session)"
  ));
  std::assert!(!names_an_adapter(
    "  // the harness (typewright_boa) binds these types"
  ));
  std::assert!(!names_an_adapter(
    "let parser = boa_parser::Parser::new(source);"
  ));
  std::result::Result::Ok(())
}

#[test]
fn the_architecture_graph_has_no_findings() {
  // Test: the graph hexser builds from its inventory reports no finding (no short-name collision, no adapter
  // without a proved port, no edge to an unregistered node); and a graph holding one edge between two ids that
  // are not nodes reports exactly that edge.
  // Justification: hexser 0.7 reports what is wrong with a graph as values; 0.6 merged a collision in silence.
  // The second graph shows the reader can fail, so an empty answer here is a measurement and not a blind spot.
  std::assert_eq!(
    hexser::registry::ComponentRegistry::build_graph().findings(),
    std::vec::Vec::<hexser::GraphFinding>::new()
  );
  let (source, target) = (
    hexser::NodeId::from_name("NotANodeSource"),
    hexser::NodeId::from_name("NotANodeTarget"),
  );
  let dangling = hexser::GraphBuilder::new()
    .with_edge(hexser::HexEdge::new(
      source,
      target,
      hexser::Relationship::Depends,
    ))
    .build();
  std::assert_eq!(
    dangling.findings(),
    std::vec![hexser::GraphFinding::EdgeToUnregisteredNode {
      source,
      target,
      relationship: hexser::Relationship::Depends,
    }]
  );
}

#[test]
fn each_crossing_adapter_proves_the_crossing_port() {
  // Test: `CrossingPortNode` answers as a Port-layer OutputPort node and `ChromiumScripting` and
  // `WebExtensionScripting` as Adapter-layer nodes, each of the three is in hexser's inventory, and the graph
  // hexser builds holds an `Implements` edge from each adapter onto the port; no adapter has one onto a node it
  // does not implement.
  // Justification: Scott's ruling "Port + two adapters" puts the vendor spelling of `executeScript` behind a
  // port; `implements(...)` compiles only when the adapter implements `CrossingPort`, and this cell proves the
  // edge reached the graph. A derive names its node by the full type path, so each is asked for itself rather
  // than looked up by a short name. The last assertion is the must-fail arm.
  let in_inventory = |info: &hexser::registry::NodeInfo| {
    hexser::registry::inventory_integration::iter_components()
      .any(|entry| entry.node_info().type_name == info.type_name)
  };
  let port =
    <typewright::ports::crossing_port_node::CrossingPortNode as hexser::registry::Registrable>::node_info();
  std::assert_eq!(port.layer, hexser::Layer::Port);
  std::assert_eq!(port.role, hexser::Role::OutputPort);
  std::assert!(
    in_inventory(&port),
    "the crossing port is not in hexser's inventory"
  );
  for adapter in [
    <typewright::adapters::chromium_scripting::ChromiumScripting as hexser::registry::Registrable>::node_info(),
    <typewright::adapters::web_extension_scripting::WebExtensionScripting as hexser::registry::Registrable>::node_info(),
  ] {
    std::assert_eq!(adapter.layer, hexser::Layer::Adapter, "{}", adapter.type_name);
    std::assert!(in_inventory(&adapter), "{} is not in hexser's inventory", adapter.type_name);
  }
  let graph = hexser::registry::ComponentRegistry::build_graph();
  std::assert!(hexser::templates::implements_edge_exists::<
    typewright::adapters::chromium_scripting::ChromiumScripting,
    typewright::ports::crossing_port_node::CrossingPortNode,
  >(&graph));
  std::assert!(hexser::templates::implements_edge_exists::<
    typewright::adapters::web_extension_scripting::WebExtensionScripting,
    typewright::ports::crossing_port_node::CrossingPortNode,
  >(&graph));
  std::assert!(!hexser::templates::implements_edge_exists::<
    typewright::adapters::chromium_scripting::ChromiumScripting,
    typewright::domain::ts_module::module::TsModule,
  >(&graph));
}

/// The type names of the Domain value objects hexser's inventory holds from a module of this crate that `listed`
/// does not name.
fn unlisted_value_objects(listed: &[&str]) -> std::collections::BTreeSet<&'static str> {
  hexser::registry::inventory_integration::iter_components()
    .map(|entry| entry.node_info())
    .filter(|info| info.module_path.starts_with("typewright::"))
    .filter(|info| info.layer == hexser::Layer::Domain && info.role == hexser::Role::ValueObject)
    .map(|info| info.type_name)
    .filter(|name| !listed.contains(name))
    .collect()
}

#[test]
fn the_value_objects_hexser_holds_from_this_crate_are_exactly_the_listed_ones() {
  // Test: every Domain value object hexser's inventory holds from a module of this crate is named in
  // `REGISTERED` (the presence cell above proves the converse); and the same reading against `REGISTERED` without
  // its last name reports that one name.
  // Justification: the tripwire M4 (the ENV-BIFURCATION plan's §10.2) counts the nodes: with presence alone, a
  // value object registered and never listed would pass unseen, and a registration deleted with its list entry
  // would too. Reading only this crate's modules keeps another crate's registrations out. The last assertion is
  // the must-fail arm, the plan's "delete one registration and the walker reds".
  std::assert_eq!(
    unlisted_value_objects(&REGISTERED),
    std::collections::BTreeSet::new()
  );
  let (last, rest) = REGISTERED
    .split_last()
    .expect("REGISTERED names at least one value object");
  std::assert_eq!(
    unlisted_value_objects(rest),
    std::collections::BTreeSet::from([*last])
  );
}
