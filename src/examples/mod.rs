//! Worked examples, shared by the test suites.
//!
//! Each is a complete program: a specimen to read, a fixture whose printed bytes are pinned, and a
//! program the Boa harness (`harness/`) executes. They live in the library, not in a test file, so
//! the byte pins and the behaviour vectors build the SAME program. There are three kinds.
//!
//! - Typed layer: `click_handler`, `media_listeners`, `primary_click_gate` and `extension_popup` are
//!   built ONLY through `rust`; `extension_popup` is an extension page whose every member is spelled by
//!   a typed builder.
//! - Model form: `es_module_pair` and `theme_hook` are built from the model's `ModuleItem` forms, because
//!   the typed layer does not cover ES module structure yet. `theme_hook` is a SvelteKit server hook that
//!   applies a theme from a query parameter or a cookie only when it is `dark`, `light` or `system`.
//! - Practical applications: eight small programs, each named for the problem it solves. Seven are
//!   typed: `unmute`, and the six tour programs whose names start with `typed_`, each behind the DOM
//!   features it uses (`typed_load_more` also needs `serde-trace`). Their untyped L0 originals are
//!   retired. `settings` is the one L0 program left, built from the shared kit `l0` (the body model's
//!   builders, with the constructs slated for removal kept in one place): it is covered by the printer's
//!   well-formedness and by its Boa vector, not by the typed-layer claims (see `l0`).
//!   - `unmute`: a click turns the sound on for an autoplay-muted video, and a page with no video
//!     does not throw (the README quick start).
//!   - `safe_greeting`: a visitor's name holding a quote or a script-closing tag stays text.
//!   - `settings`: a `__proto__` key read from the URL is refused when the program is built.
//!   - `consent_banner`: ask for cookie consent once and remember the answer.
//!   - `theme_toggle`: dark mode is persisted and announced with `aria-pressed`.
//!   - `disclosure`: an FAQ button says whether its panel is open (`aria-expanded`) and hides it.
//!   - `autosave`: one save, 300 ms after the last change, on virtual time.
//!   - `load_more`: the next page loads on demand, a failure is visible, and a retry asks for the
//!     same page.
//!
//! Revision History
//! - 2026-10-23T15:44:08Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-23T15:55:51Z @AI(typewright-v1 P1): `primary_click_gate` added: the specimen that reaches `Ex::and` and `Ex::strict_eq`.
//! - 2026-10-23T19:05:00Z @AI(typewright-v1 P1): `es_module_pair` added (LAST-POSITION): a consumer and
//!   its two stub modules, built from `ModuleItem`s; the intro names the one exception to "typed only".
//! - 2026-11-05T14:30:44Z @AI(typewright-v1 D0): `l0` and the eight practical applications declared
//!   LAST-POSITION; the intro now names three kinds of example instead of four.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-20T00:53:31Z @AI(typewright-v1, the closed theme read, on the owner's ruling Q145 "TypeWright prints fix now"): `theme_hook` declared, appended last, a second model-form example.
//! - 2026-12-03T21:24:35Z @AI(typewright-v1 tour rebuild, on the owner's ruling "Rebuild on typed layer"): Decode before rendering the next page of results.
//! - 2026-12-04T04:13:16Z @AI(typewright-v1 tour retirement, on the owner's ruling "Approve, retire old later (Recommended)"): the intro names the six typed tour programs and `settings` as the one L0 program left; no declaration changes.
//! - 2026-12-05T02:26:09Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `extension_popup`, appended last: the extension page built from the typed builders alone.
//! - 2026-12-05T03:35:33Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `page_activation`, `content_script` and `extension_storage`, appended last, with `serde-trace`: the extension page's JSON writes built from typed parts.
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `popup_module`, appended last: the popup's consumer-declared contract for its WASM shim.
//! - 2026-12-05T14:59:41Z @AI(typewright-v1 18-hook-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `popup_hooks`, appended last: the popup's consumer-declared test hook contract.
//! - 2026-12-05T21:59:19Z @AI(typewright-v1 21-literal-guard, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `verb`, appended last: the example's literal set, declared with `literal_enum!`.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-09T03:31:17Z @AI(typewright-v1 ts-rs integration, on the owner's ruling "Build option A (Recommended)"): `shared_item`, `shared_page` and `shared_load`, appended last with `ts-rs`: a data model that ts-rs declares and the serde trace decodes, and a program that imports its declarations.
//! - 2026-12-10T13:21:34Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): `fn_calls`, `negation`, `port_map` and `toggle_read`, appended last: the typed programs of G11, G12, G14 and G15, shared by their byte pins and their Boa vectors.
//! - 2026-12-12T18:24:57Z @AI(typewright-v1 0.2.0 Phase B, on the owner's ruling "Contracts only (Recommended)"): `media_hook`, appended last: the page hook contract `media_listeners` narrows its hook to.
//! - 2026-12-22T03:48:16Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): `shared_load_page` and `shared_load_classic`, appended last with `ts-rs` and the DOM features `shared_load` needs: `shared_load`'s statements, now shared, and the same page as a classic script that aliases ts-rs's declarations.

pub mod click_handler;
pub mod media_listeners;
pub mod primary_click_gate;

pub mod es_module_pair;

// The modules below keep their design order: each blank line ends a group, so rustfmt's
// alphabetical `mod` ordering cannot move one past another.
pub mod l0;
pub mod unmute;

pub mod safe_greeting;
pub mod settings;

pub mod consent_banner;
pub mod theme_toggle;

pub mod disclosure;

pub mod autosave;
pub mod load_more;

// typewright-v1, the closed theme read (2026-11-20), appended last.
pub mod theme_hook;

// The declared JSON response of the list tour.
#[cfg(all(
  feature = "serde-trace",
  feature = "dom-net",
  feature = "dom-html",
  feature = "dom-ui-events"
))]
mod items_page;
// The typed builders an extension popup needs, in one classic script.
pub mod extension_popup;
// The record an extension page stores when a page is activated, with `serde-trace`.
#[cfg(feature = "serde-trace")]
pub mod page_activation;
// The content script record an extension page registers, with `serde-trace`.
#[cfg(feature = "serde-trace")]
pub mod content_script;
// The extension page's JSON writes built from typed parts, with `serde-trace`.
#[cfg(feature = "serde-trace")]
pub mod extension_storage;
// The popup's consumer-declared module contract for its WASM shim.
pub mod popup_module;
// The popup's consumer-declared test hook contract.
pub mod popup_hooks;
// `Verb`: the example's closed set of request verbs (`literal_enum!`).
pub mod verb;
// One entry of the shared page: serde and ts-rs, with `ts-rs`.
#[cfg(feature = "ts-rs")]
pub mod shared_item;
// The shared page: serde and ts-rs, with `ts-rs`.
#[cfg(feature = "ts-rs")]
pub mod shared_page;
// A program that imports ts-rs's declarations and decodes with the serde trace's decoder.
#[cfg(all(
  feature = "ts-rs",
  feature = "dom-net",
  feature = "dom-html",
  feature = "dom-ui-events"
))]
pub mod shared_load;
// G11: calls of functions of two to five parameters.
pub mod fn_calls;
// G12: `!x` over booleans, a compound operand grouped.
pub mod negation;
// G14: a `chrome.runtime.Port` as an arrow parameter and a map value.
pub mod port_map;
// G15: the popup's toggle, an own field read by a run-time key and guarded as a boolean.
pub mod toggle_read;
// The media listeners' consumer-declared page hook contract.
pub mod media_hook;
// The statements of `shared_load`'s page, for its module and its classic form.
#[cfg(all(
  feature = "ts-rs",
  feature = "dom-net",
  feature = "dom-html",
  feature = "dom-ui-events"
))]
pub mod shared_load_page;
// `shared_load`'s page as a classic script, aliasing ts-rs's declarations with local import types.
#[cfg(all(
  feature = "ts-rs",
  feature = "dom-net",
  feature = "dom-html",
  feature = "dom-ui-events"
))]
pub mod shared_load_classic;
