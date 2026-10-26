//! `RESPONSE_MEMBERS`: the read-only members of `Response.prototype`, one accessor each, by name.
//!
//! `response_getter` is built for a row of this table and answers by the name in it, so adding a member is one row
//! here and one arm there. `statusText` is the empty string (a scripted row has no reason phrase) and `type` is
//! `"basic"` (a same-origin response).
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(PRD-875-EXT P1): NEW.

/// The read-only members of a `Response`.
pub const RESPONSE_MEMBERS: [&str; 8] = [
  "ok",
  "status",
  "statusText",
  "url",
  "redirected",
  "type",
  "bodyUsed",
  "headers",
];
