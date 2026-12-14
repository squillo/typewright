//! The pure core of the one script generator: typed values in, deterministic script text out.
//!
//! typewright-v1 W0-A charter. Every script a the consumer surface ships is meant to be built here as a typed
//! value, printed by one deterministic printer through one encoder, and accepted only when
//! Rust-declared vectors run through the one Boa harness (`typewright-boa`) return what Rust
//! expected. the design book ch15 §527 is this crate's canon home; ch15 §526 is the law it serves.
//!
//! ## What lives here (filled at the charter)
//!
//! - [`domain::js_literal`]: THE ONE ENCODER ([`domain::js_literal::encode::encode`] and its writer
//!   form [`domain::js_literal::encode_into::encode_into`]) in three quote styles, the script-data
//!   hazard scanner, [`domain::js_literal::js_ident::JsIdent`] (value bindings: no reserved word, no
//!   restricted global) and the ordered-slice printers (`string_list`, `object_body`, `pair_rows`).
//! - [`domain::artifact`]: `ScriptKind` and `ScriptArtifact { kind, ts, js }`, with no digest and a
//!   crate-private constructor: only the generator builds one.
//! - [`domain::vectors`]: the round-trip vector, session and outcome data every executor runs, and
//!   [`domain::vectors::host`], the host state a session seeds and returns.
//! - [`error`]: one closed error enum per area (identifier, regular expression, printer, vector
//!   data).
//!
//! ## What is partly filled (M1A and M1B, the subset the first generated seam needs)
//!
//! - [`domain::ts_module`]: the language-neutral body model (`Binding`, `MemberName`, `Literal`,
//!   `Reference`, `Expr`, `Stmt`, the operator enums, `DomInterface`), the TypeScript-only `TsType`,
//!   `TsModule` (the house IIFE), `Projection`, `PrintStyle::SingleQuote`, and THE ONE PRINTER
//!   over a crate-private typed writer that owns plan D5's token-boundary rule.
//! - [`domain::compile_native::compile_native`]: the one builder of a `ScriptArtifact`, the one
//!   printer run in both projections over the same typed value (the owner's R-Q: no Node in any build).
//! - [`domain::ts_module::html_sink`]: `TrustedHtml` and `HtmlSinkWrite`, the typed HTML sink: the
//!   three DOM APIs it covers (`innerHTML`, `outerHTML`, `insertAdjacentHTML`) are written through it
//!   (plan D10); `document.write` has no sink write, and `MemberName` refuses every name of
//!   `html_sink_names::HTML_SINK_NAMES`, theirs, `document.write`'s and the other HTML parsers'.
//! - [`rust`]: the typed layer, a construction facade over the body model so that an
//!   ill-typed script has no constructor. It covers a small subset (the `click`, `ended` and `play`
//!   listeners and what they read and write, and the `transitionend` and `transitioncancel` event
//!   keys), not the whole DOM.
//! - `domain::syntax`, behind the `syntax` feature: the parse-only check, does a script parse, with
//!   no engine.
//! - [`examples`]: worked programs shared by the byte pins and the Boa harness: typed ones, an ES
//!   module pair, and eight small practical applications (the module's own `//!` says which layer
//!   each is, and so which claims cover it).
//! - `script_url!`, `hook_contract!` and `hook_entry!`: the only implementations of the sealed traits
//!   `rust::script_url::ScriptUrl`, `rust::hook_contract::HookContract` and `rust::hook_entry::HookEntry`. Each
//!   checks its literal in a `const` item of the consumer's crate, so a bad URL, digest or hook name fails
//!   `cargo check` at the consumer's line. `__private`, hidden from the documentation, holds the seals and checks
//!   they name, and nothing a program should name itself.
//! - `state_record!`: the only implementation of the sealed `rust::state_decl::StateDecl`, whose seal is in
//!   `__private` too. It writes a state record's shape, literal and field handles from one list of fields, so they
//!   agree; `BuildError::StateMismatch` is the backstop of a seal bypassed through `__private`.
//! - `module_contract!`, `module_export!` and `record_keys!`: the only implementations of the sealed traits
//!   `rust::module_contract::ModuleContract`, `rust::module_export::ModuleExport` and
//!   `rust::record_keys::RecordKeys`. A read of an export its contract does not list, an export's name `narrow`
//!   could not type, and a keyed record's key that is no member name, is `__proto__` or is another key's each fail
//!   `cargo check` at the consumer's line; a keyed record's values come from a closure that must name every key.
//!
//! ## What is pre-declared and empty (each module's `//!` names its owning section)
//!
//! The remaining `domain::ts_module` leaves (`decl`, `fragment`, `ident`, `layout`, `param_slot`,
//! `regex_literal`, `trailing_comment`: M1A, M1B), `domain::py_module` (W5-HERMES), [`ports`]
//! (QA-BROWSER) and [`hex_arch`] (W0-E). A later section edits only its own leaf files, never a
//! `mod.rs` another lane needs. [`dev_dependency_links`] holds only test-only links and nothing
//! else.
//!
//! ## Snapp Boundary — none yet
//!
//! This crate is the pure core of the one script generator (the design book ch15 §527). It owns no
//! port. The one planned port, `ScriptExecutorPort` (`S-SCRIPT-EXECUTOR-1`, reserved), is minted
//! open in the change that adds its second adapter. A `ScriptArtifact` is the payload realizer/1
//! `EmitTimeBytes` carries under `S-PRD687-REALIZER-PROTOCOL-1`; the digest is realizer/1's, not
//! ours.
//!
//! ## What is DELIBERATELY not here
//!
//! - No port, no seal, no adapter, no bin, no file writer, no digest, no clock, no I/O and no lock
//!   primitive (typewright-v1 plan D1, D3, D7; ch15 §10). Writing generated files and running external
//!   tools belong to the nlang_x Unified Codegen Engine (`DirectorySink`, `TargetToolchain`).
//! - No serde derive and no wire codec: `serde_json::Value` appears only as data (a call argument,
//!   a value read back), never as a format this crate owns.
//! - No `HashMap`, and no map iteration whose order reaches an output: every printer takes an
//!   ordered slice, and the one walk of a `serde_json::Map` (`domain::vectors::json_member_order`,
//!   the order an executor converts an object argument in) sorts what it collects, so the output is
//!   the same in every cargo root whatever `serde_json`'s `preserve_order` is (plan D11).
//! - No consumer domain (ch15 §478): this crate names no product, site or surface.
//! - Boa is never a default dependency; the default features are wasm32-clean.
//!
//! ## Extraction-ready (typewright-v1 plan §8.2 F2)
//!
//! Born in the consumer OS with zero path dependencies on any the consumer OS crate, so the one dated move to
//! the neutral repository (plan T2) changes pins, not code.
//!
//! ## Layers (ch15 §348, the "remove the port" test)
//!
//! Every public type at the charter is DOMAIN: a value object or a pure function over values. There
//! is no port to remove, so nothing here can be an adapter or an application service. The host types
//! (`domain::vectors::host`) are domain data too: every executor (Boa, Chrome, WebKit) realizes
//! them, and the core never names a type from an executor's crate (dependencies point inward).
//!
//! ## Canon
//!
//! - the design book ch15 §527 (this generator), §526 (the law), §187 (escaping for a medium that
//!   compiles is the generator's, never its caller's), §151 and §120 (the printer is a byte-pinned
//!   projection contract), §172 (every enum and struct here evolves LAST-POSITION), §128 (no port
//!   without a second adapter), §31 (the boundary paragraph above). §355:84-94 is the kernel-free
//!   leaf class the executor port does NOT claim (§527, corrected 2026-10-15): when QA-BROWSER mints
//!   it, the port states its own basis in its `//!`.
//! - The body model is language-neutral (the owner's F3): `ts_module`'s statements and expressions carry
//!   no TypeScript-only syntax, so the Python printer (`py_module`) prints the same nodes.
//! - N_BOOK `2. Fundamentals/4. Functions.md:1589, :1624` (pure functions) and
//!   `3. Reference/17. Macros/5. Code Generation.md:535-537` (deterministic output).
//!
//! Revision History
//! - 2026-10-15T01:40:00Z @AI(typewright-v1 W0-A): NEW crate. Crate root: module declarations only.
//! - 2026-10-15T05:00:00Z @AI(typewright-v1 W0-A review fix): `dev_dependency_links` declared (the two
//!   test-only links); the D11 claim restated for `json_member_order`; four error areas; the
//!   artifact's constructor is crate-private.
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   docs only: the "partly filled" section names the typed model, the one printer and
//!   `compile_native`; the "pre-declared and empty" list keeps only the still-empty leaves.
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): docs only: `DomInterface` joins
//!   the body model, and `ident` is listed as a still-empty leaf again (`Binding` has its own leaf).
//!   The F3 statement below now matches the code: the model has no type-assertion node.
//! - 2026-10-23T15:44:22Z @AI(typewright-v1 P1): `examples` declared: worked typed-layer specimens shared by the byte pins and the Boa harness.
//! - 2026-11-05T14:49:19Z @AI(typewright-v1 D0): docs only: the charter paragraph names the harness `typewright-boa`.
//! - 2026-11-05T15:36:59Z @AI(typewright-v1 D0): docs only. The "pre-declared and empty" list is now measured: `html_sink` (399 lines, 20 items) and `domain::syntax` (the parse-only check) are filled and move to the "partly filled" list with `domain::typed` and `examples`, which it never named; `dev_dependency_links` holds three test-only links, so no count is written.
//! - 2026-11-08T21:58:36Z @AI(typewright-v1 W6 landing): docs only. The typed-layer sentence names the `transitionend` and
//!   `transitioncancel` event keys the W6 landing added.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-20T05:03:01Z @AI(typewright-v1 TW-10 E2, the capability audit, on the owner's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): `adapters`, appended last.
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 TW-7 security landing, on the owner's ruling "One reductive landing first"): the `html_sink` line names the one table of HTML-sink names `MemberName` refuses.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-5, on the owner's ruling "One reductive landing first"): doc only: the typed HTML sink covers three DOM APIs; `document.write`'s sink write is deleted.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): `__private`, appended last and hidden from the documentation: the seals and `const fn` checks `script_url!`, `hook_contract!` and `hook_entry!` name in a consumer's crate; the crate documentation names the three macros.
//! - 2026-12-14T14:03:00Z @AI(typewright-v1 0.2.0 Phase C F, on the owner's ruling "Seal, keep backstop (Recommended)"): doc only: the crate documentation names `state_record!` as the only implementation of the now sealed `StateDecl`, and `StateMismatch` as the backstop of a seal bypassed through `__private`.
//! - 2026-12-14T15:07:22Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): the crate documentation names `module_contract!`, `module_export!` and `record_keys!`, the only implementations of the now sealed `ModuleContract`, `ModuleExport` and `RecordKeys`; docs only.

#![forbid(unsafe_code)]

pub mod dev_dependency_links;
pub mod domain;
pub mod error;
pub mod examples;
pub mod hex_arch;
pub mod ports;
// typewright-v1 (2026-11-19, the owner's rulings "Move and re-pin" and "Move now, first"), appended last: the typed layer.
pub mod rust;
// typewright-v1 TW-10 E2 (2026-11-20, the owner's ruling "Port + two adapters"), appended last: the vendor adapters.
pub mod adapters;
// typewright-v1 0.2.0 Phase C P (2026-12-14, the owner's ruling "Sealed macros (Recommended)"), appended last: what the
// sealed macros name in a consumer's crate. Not part of the API.
#[doc(hidden)]
pub mod __private;
