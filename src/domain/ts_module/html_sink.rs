//! `TrustedHtml` and `LegacyHtmlSink` — PRE-DECLARED and empty at the charter; owned by M1B.
//!
//! HTML sinks are typed (plan D10): unrepresentable except through `TrustedHtml` (emit-time
//! constants or a text-only builder) or the counted, shrink-only `LegacyHtmlSink`; `TrustedHtml`
//! refuses a script element inside foreign content (`svg`, `math`). The closed set of sink APIs
//! already has its one home, `domain::vectors::host::html_sink_api::HtmlSinkApi` (W0-A); this module
//! names that set rather than a second one.
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(PRD-875 W0-A): NEW placeholder, no items. Owner: M1B.
