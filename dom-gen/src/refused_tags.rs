//! `REFUSED_TAGS`: the tag names dom-gen makes no key for, so no typed member makes or finds their element.
//!
//! `script`, in the HTML and SVG tag maps: a script element a script makes has not run, and a text node put in it
//! (`Range.insertNode` and `Range.surroundContents` are generated, being no TypeScript generics) is its source, run
//! once it is connected, as a `textContent` write's would be (SEC-2, the owner's ruling "One reductive landing first").
//! `render_key_code` leaves a refused tag out of the names the tag table of `dom-gen/keys.toml` must key, so the
//! ledger has no entry for it (`key_names` refuses one as an entry no map declares) and no map gets an impl for it:
//! `createElement`, `querySelector` and `closest` cannot take it. The element markers (`HtmlScriptElement`,
//! `SvgScriptElement`) are still generated; no generated member gives one.
//!
//! Revision History
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-2, on the owner's ruling "One reductive landing first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The refused tag names, in order.
pub const REFUSED_TAGS: &[&str] = &["script"];
