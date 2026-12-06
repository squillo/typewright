//! `RESPONSE_MEMBERS`: the read-only members of `Response.prototype`, one accessor each, by name.
//!
//! `response_getter` is built for a row of this table and answers by the name in it, so adding a member is one row
//! here and one arm there. `statusText` is the empty string (a scripted row has no reason phrase) and `type` is
//! `"basic"` (a same-origin response).
//!
//! Revision History
//! - 2026-10-24T23:20:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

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
