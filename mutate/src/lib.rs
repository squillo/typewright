//! typewright-mutate: the mutation-gate orchestrator for the typewright repository.
//!
//! A test suite that stays green on broken code proves nothing, so a gate breaks the code on purpose, one small
//! literal edit at a time (a MUTANT), and requires the tests to fail. This crate is the typed, tested home of
//! that tool, replacing `scripts/mutate.sh` and `scripts/mutate-all.sh`; the lists they read
//! (`scripts/mutants*.tsv`) keep their format.
//!
//! PHASE 1 (this file's state) is the PURE CORE: no cargo is run and no file is edited.
//! - lists: `MutantRow`, `parse_list`, `read_list`, `ListError`;
//! - one definition of "the nth occurrence": `occurrences` (and `occurrence_count`, `locate_nth`,
//!   `replace_nth` built on it);
//! - where an occurrence falls and whether a row is usable: `classify_occurrence`, `check_fragment`;
//! - the gate table: `GATES`;
//! - what one judge run amounted to: `classify_judge` and `Judged`.
//!
//! WHAT IS NEW IN SUBSTANCE is `classify_judge`. The bash tool called every non-zero exit after a successful
//! compile a KILL; a test process that aborts also exits 101, so a crash read as the tests catching a bug. Here
//! a kill needs a failing test NAMED in the log; the rest is `Crashed`, a result that is neither a kill nor a
//! survivor: the gate could not measure that mutant.
//!
//! Plan: `PRDs/plans/PRD-875-EXT-TYPEWRIGHT-LANDING/P14-MUTATION-LEDGER-PLAN.md`. Canon: SQUILLO_BOOK ch15
//! §119, §235, §312, §320, §329, §401, and `docs/rules/gate-failure-domains.md` under §78.
//!
//! Revision History
//! - 2026-10-26T04:40:00Z @AI(PRD-875-EXT P14 phase 1): NEW.

pub mod classify_judge;
pub mod classify_occurrence;
pub mod code_position;
pub mod compile_failed;
pub mod crash_hint;
pub mod failing_tests;
pub mod fragment_check;
pub mod gate;
pub mod gates;
pub mod has_failed_result;
pub mod judged;
pub mod lane;
pub mod list_error;
pub mod locate_nth;
pub mod mutant_row;
pub mod occurrence_count;
pub mod occurrences;
pub mod parse_list;
pub mod position;
pub mod read_list;
pub mod replace_nth;
pub mod tests_ran;
