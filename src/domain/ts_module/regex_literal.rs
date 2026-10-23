//! `RegexLiteral` — PRE-DECLARED and empty at the charter; owned by M1A.
//!
//! Prints `/body/flags` after validation; refuses with `crate::error::regex_error::RegexError` (W0-A,
//! filled). Per plan D5 (CORRECTED 2026-10-15) the printer writes `<\/script` and `<[!]--` instead
//! of refusing them (plan §8.3 O-16, 2026-10-15: `<[!]--` is a character class, valid under every
//! flag including `u` and `v`; a backslash before the `!` is an invalid identity escape, a
//! SyntaxError under `u` and `v`), and every rule has a Boa vector and an html5ever vector.
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(PRD-875 W0-A): NEW placeholder, no items. Owner: M1A.
//! - 2026-10-15T08:14:00Z @AI(PRD-875 W0-A review fix, round 2): the `<!--` spelling corrected to
//!   `<[!]--` per plan §8.3 O-16 (it had named the backslash-escaped `!`); docs only.
