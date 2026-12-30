//! `ES_LANGUAGE_MARKERS`: the language markers of `src/rust` that stand for an ES built-in, checked against the ES lib
//! where they live (the owner's ruling "Check in place (Recommended)").
//!
//! A hand ES marker is written under `src/rust/es/` and named as its built-in (`Error`). `TsMap` and `TsSet` predate
//! that rule: they are named as language markers and live at public paths of their own. So the ES check reads their
//! files too, and names each by this table.
//!
//! Revision History
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's ruling "Check in place (Recommended)"): NEW.

/// Each language marker's Rust name, the ES lib interface it stands for, and the file that declares it.
pub const ES_LANGUAGE_MARKERS: [(&str, &str, &str); 2] = [
  ("TsMap", "Map", "src/rust/ts_map.rs"),
  ("TsSet", "Set", "src/rust/ts_set.rs"),
];
