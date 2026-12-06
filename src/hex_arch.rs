//! The crate's hexser registration: the domain value objects, as nodes of the hexagonal graph.
//!
//! The generator's hexagonal shape (the design book ch15 §527 "Hexagonal shape") is: the model, the printers and
//! the capability audit are DOMAIN; the one port, `CrossingPort` (`ports::crossing_port`, TW-10 E2), answers
//! which host call hands code between environments, and its two adapters (`adapters`) are vendor data that
//! depend on the core, never the reverse; `ScriptExecutorPort` is reserved and not minted (`ports`); the
//! executors (the Boa executor, the QA executors) live in other crates and depend on this one, never the
//! reverse; and only composition roots (tests, QA bins, a consumer's) construct an adapter. The port and its
//! adapters register themselves through hexser's derives in their own files (`HexPort`, `HexAdapter`).
//!
//! This file registers the domain half through hexser's EXPORTED macro, `hexser::hex_register_domain!(T,
//! Role)`, which implements `hexser::registry::Registrable` for the type and submits it to hexser's inventory.
//! There is no crate-local registration macro. Every type here is a VALUE OBJECT: defined by its values,
//! validated at construction where it has rules, with no identity of its own.
//!
//! NOT REGISTERED, and why:
//! - the enums of the body model (`Expr`, `Stmt`, `ModuleItem`, `TsType`): they are the parts of `TsModule`, the
//!   value object a consumer holds; registering each part would describe the grammar, not the architecture;
//! - any generic type: the macro implements a trait for ONE concrete type and names it by
//!   `std::any::type_name`, so a generic has no single node;
//! - the typed layer's markers (`rust`): uninhabited labels, never values.
//!
//! The graph test (`tests/suite/hex_graph.rs`) is presence-only: it asks for each name below and never counts.
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(typewright-v1 W0-A): NEW placeholder, no items. Owner: W0-E.
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-2/§527 hexagonal shape): FILLED. Thirteen domain value objects
//!   registered through `hexser::hex_register_domain!`; the doc states the shape and what is left out.
//! - 2026-11-18T16:40:00Z @AI(typewright-v1 TW-11, Unicode names, on the owner's word "Yes, register Name"): `Name` registered, last.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-20T05:35:07Z @AI(typewright-v1 TW-10 E2, on the owner's ruling "Port + two adapters"): docs only. The shape names the crossing port and its two adapters; no registration changed.
//! - 2026-11-20T14:59:24Z @AI(typewright-v1 TW-10 E4, the sibling session shape): `EnvironmentSession` registered, last, as its sibling `ScriptSession` is.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

hexser::hex_register_domain!(
  crate::domain::artifact::script_artifact::ScriptArtifact,
  hexser::Role::ValueObject
);
hexser::hex_register_domain!(
  crate::domain::vectors::script_session::ScriptSession,
  hexser::Role::ValueObject
);
hexser::hex_register_domain!(
  crate::domain::vectors::session_outcome::SessionOutcome,
  hexser::Role::ValueObject
);
hexser::hex_register_domain!(
  crate::domain::vectors::round_trip_vector::RoundTripVector,
  hexser::Role::ValueObject
);
hexser::hex_register_domain!(
  crate::domain::js_literal::js_ident::JsIdent,
  hexser::Role::ValueObject
);
hexser::hex_register_domain!(
  crate::domain::js_literal::unicode_ident::UnicodeIdent,
  hexser::Role::ValueObject
);
hexser::hex_register_domain!(
  crate::domain::ts_module::module::TsModule,
  hexser::Role::ValueObject
);
hexser::hex_register_domain!(
  crate::domain::ts_module::comment::Comment,
  hexser::Role::ValueObject
);
hexser::hex_register_domain!(
  crate::domain::ts_module::function_decl::FunctionDecl,
  hexser::Role::ValueObject
);
hexser::hex_register_domain!(
  crate::domain::vectors::host::fetch_row::FetchRow,
  hexser::Role::ValueObject
);
hexser::hex_register_domain!(
  crate::domain::vectors::host::response_headers::ResponseHeaders,
  hexser::Role::ValueObject
);
hexser::hex_register_domain!(
  crate::domain::vectors::host::header_name::HeaderName,
  hexser::Role::ValueObject
);
hexser::hex_register_domain!(
  crate::domain::vectors::host::host_fixture::HostFixture,
  hexser::Role::ValueObject
);
hexser::hex_register_domain!(
  crate::domain::environment::capability::Capability,
  hexser::Role::ValueObject
);
hexser::hex_register_domain!(
  crate::domain::environment::target_environment::Environment,
  hexser::Role::ValueObject
);
hexser::hex_register_domain!(
  crate::domain::environment::environment_profile::EnvironmentProfile,
  hexser::Role::ValueObject
);
hexser::hex_register_domain!(
  crate::domain::js_literal::name::Name,
  hexser::Role::ValueObject
);
hexser::hex_register_domain!(
  crate::domain::vectors::environment_session::EnvironmentSession,
  hexser::Role::ValueObject
);
