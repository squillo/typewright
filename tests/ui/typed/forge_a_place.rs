//! Test: a downstream crate cannot mint a place a typed script runs in.
//! Justification: `Place` is sealed, so no one outside this crate can make a place, give it `Has<Dom>` and so
//! reach `document` in a script that runs where there is none (TW-10 E3).

enum Everywhere {}

impl typewright::rust::place::Place for Everywhere {}

fn main() {}

// Revision History
// - 2026-11-20T06:29:23Z @AI(typewright-v1 TW-10 E3, the typed environment typestate): NEW.
