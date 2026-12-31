//! `dom_gen_root`: the `dom-gen` gate's data, the crate files below the checkout that its tests read.
//!
//! The runner snapshots these paths from the unmutated tree before the lanes start and names the snapshot in
//! `TYPEWRIGHT_ROOT`, so no lane-B mutant reaches what the `dom-gen` gate reads, and the gate runs in lane A.
//!
//! Revision History
//! - 2026-11-28T01:06:53Z @AI(typewright-v1 gate speed SPD-2, on the owner's ruling "dom-gen to lane A"): NEW, in its own file (one item per file), with the security landing's `src/domain/ts_module/html_sink_names.rs`, which dom-gen's agreement test reads: thirteen paths.
//! - 2026-12-01T04:14:25Z @AI(typewright-v1 SPD-1 step R10, the release gate's dom-gen finding, on the owner's ruling "Add the path and entry (Recommended)"): the TypeScript 6.0.3 scanner excerpt dom-gen's vendored test reads, `src/domain/js_literal/typescript_identifier_ranges.txt` (moved into the root crate by 30f3c9d), appended LAST: fourteen paths. Without it the gate's baseline was red in a fresh tree.
//! - 2026-12-01T15:49:21Z @AI(typewright-v1 tour gap G4 take-in, on the owner's rulings "Check against lib.dom (Recommended)" and "Add the 15th path (Recommended)"): the harness's reflected ARIA list, `harness/src/dom/aria_reflected.rs`, which dom-gen's agreement test checks against lib.dom, appended LAST: fifteen paths (lane-B mutants ARI05 and ARI06 edit it live).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-30T21:37:45Z @AI(typewright-v1 0.2.0 gate fix, on the owner's ruling "Add the 16th path (Recommended)"): `src/domain/ts_module/host_member.rs`, appended LAST (sixteen): the ES check reads the core's names from it, and the M1 gate on 77551a7 found its snapshot without it (a red dom-gen baseline).

/// The `dom-gen` gate's data (the owner's ruling "dom-gen to lane A", 2026-11-27): the variable its tests read the
/// typewright checkout through (`dom-gen/src/crate_root.rs`), the name of the private snapshot under the output
/// directory the runner points it at, and every path below the checkout those tests read, each a file or a directory:
/// the rustfmt config `format_rust` lays generated code out with; the manifest whose `dom-*` features `tests/fresh.rs`
/// compares; dom-gen's own tables and vendored files, which it reads through the checkout too; the core's
/// `DomInterface` table, its table of HTML-sink names (the agreement test compares it with the exclusions) and the
/// three generated lib tables; `src/rust`, the hand markers and the generated tree; and the TypeScript scanner excerpt
/// the vendored test checks against `PROVENANCE.md`; the harness's reflected ARIA list, which the agreement test
/// checks against lib.dom; and the core's host-member names, which the ES check reads the language markers' members by.
/// A path left out reads as missing, which fails the unmutated baseline, so the list cannot fall short in silence;
/// `measure_receipt_facts` takes the same paths from the tree it measures.
pub const DOM_GEN_ROOT: (&str, &str, [&str; 16]) = (
  "TYPEWRIGHT_ROOT",
  "dom-gen-root",
  [
    ".rustfmt.toml",
    "Cargo.toml",
    "dom-gen/areas.toml",
    "dom-gen/exclusions.toml",
    "dom-gen/keys.toml",
    "dom-gen/lib-names.txt",
    "dom-gen/vendor",
    "src/domain/ts_module/dom_interface.rs",
    "src/domain/ts_module/html_sink_names.rs",
    "src/domain/ts_module/lib_class.rs",
    "src/domain/ts_module/lib_generic.rs",
    "src/domain/ts_module/lib_type.rs",
    "src/rust",
    "src/domain/js_literal/typescript_identifier_ranges.txt",
    "harness/src/dom/aria_reflected.rs",
    "src/domain/ts_module/host_member.rs",
  ],
);
