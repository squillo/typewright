//! `unmute`: switch a muted, autoplaying hero video's sound on at the visitor's first click, built only
//! through the typed layer (`rust`).
//!
//! The problem it solves. Browsers refuse to play sound before a user gesture, so a page autoplays its hero
//! video muted. The first click anywhere on the page must turn the sound on, and a page whose `video` is
//! missing, or whose match is not a video, must not throw. The handler looks the video up on every click,
//! narrows it with an `instanceof` guard, and only then assigns `muted`.
//!
//! This is the README quick start and the only example of the typed layer (L1): its nine builder calls name
//! no `Expr` and no `Stmt`. Which claim covers it (typewright-v1 section 3.7, honest layers): it is covered by
//! "well-typed by construction" (a program that mixes types has no constructor, shown by the second doctest
//! on `unmute` and pinned by `tests/suite/typed_compile_fail.rs`) and by the Boa half of "erases to JavaScript
//! whose behaviour equals the declared vectors". Its corpus pairs are typed-layer pairs, so the strict type check
//! (rung R6, `verify.sh` step 13) checks their TypeScript with the pinned `tsc`. It is NOT stated here as run in
//! real browsers (R7 is not run).
//!
//! Where it is pinned. Its printed bytes: `tests/suite/examples_tour.rs` (the TypeScript byte for byte, the
//! JavaScript as that text minus the annotation spellings, and a corpus pair for the independent oxc
//! oracle). Its behaviour vectors, run in Boa against a DOM: `harness/tests/suite/examples_tour.rs`, which
//! calls this function and never rebuilds the program. The doctests below state structure, not a byte table.
//! GENERIC ONLY (the design book ch15 §478).
//!
//! Revision History
//! - 2026-11-05T14:25:33Z @AI(typewright-v1 D0): NEW. The README quick start: the one typed example, with a
//!   doctest that builds and erases it and a `compile_fail,E0308` doctest that makes typing level 1 visible.
//! - 2026-11-19T14:55:20Z @AI(typewright-v1, the typed layer's move, on the owner's rulings "Move and re-pin" and "Move now, first"): `src/domain/typed` is `src/rust`, and every `domain::typed` path is `rust` (path only; no behaviour change).
//! - 2026-11-20T19:26:22Z @AI(typewright-v1 TW-9, on the owner's ruling "SingleQuote / DoubleQuote"): `PrintStyle::HouseClassic` is `PrintStyle::SingleQuote` and `PrintStyle::HouseDouble` is `PrintStyle::DoubleQuote` (names only; no printed byte and no expected value changes).
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-12T17:10:49Z @AI(typewright-v1 0.2.0 Phase A, on the owner's ruling "Close all four as 0.2.0 (Recommended)"): the doc says its typed-layer pairs are checked by the strict type check (R6, `verify.sh` step 13), which now runs; no code changed.
//! - 2026-12-22T19:19:41Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Convert all, re-pin (Recommended)"): the second doctest is `compile_fail,E0277`, as `strict_eq`'s operand is now a `&dyn Given`, and its doc says so; the program and the pinned trybuild case it names are unchanged but for that code.
//! - 2026-12-24T17:58:30Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): a `Script` constructor returns a `Program`, so this file reads one (a test that still needs the body model reads it through the transitional `module()`).

/// A page autoplays a muted hero video, and the visitor's first click must switch the sound on without
/// throwing when the page has no `video` or the match is not a video.
///
/// It listens for `click` on the document (capture phase), looks up `video`, leaves the handler early
/// unless the match is an `HTMLVideoElement`, and then sets `muted` to `false`. It is built ONLY through
/// the typed layer, as a script of the given kind.
///
/// The program builds, prints two projections that differ, and the JavaScript is the TypeScript with the
/// two annotations (`: MouseEvent` on the listener parameter, `: void` on its return) removed:
///
/// ```
/// let program = typewright::examples::unmute::unmute(
///   typewright::rust::script_kind::ScriptKind::Classic,
/// )?;
/// // The TypeScript carries two annotations the JavaScript does not.
/// std::assert_ne!(program.ts(), program.js());
/// std::assert!(program.ts().contains("(event: MouseEvent): void =>"));
/// // The JavaScript is the TypeScript with exactly those two annotations removed.
/// let erased = program.ts().replace(": MouseEvent", "").replace(": void", "");
/// std::assert_eq!(program.js(), erased);
/// std::assert!(!program.js().contains("MouseEvent"));
/// std::assert!(!program.js().contains(": void"));
/// // The handler is the one the problem describes.
/// std::assert!(program.js().contains("document.querySelector('video')"));
/// std::assert!(program.js().contains("film.muted = false;"));
/// # std::result::Result::Ok::<(), typewright::error::build_error::BuildError>(())
/// ```
///
/// Typing level 1 is visible to a reader here: the typed layer gives a string and a number different
/// types, so comparing them with `strict_eq` does not compile (TypeScript reports the same mistake as
/// TS2367, but here the mistake has no constructor). This program is the one in
/// `tests/ui/typed/eq_different_types.rs`, and that trybuild case, run by `tests/suite/typed_compile_fail.rs`
/// with its expected rustc output pinned in `eq_different_types.stderr`, is the contract. The doctest
/// below only shows it: it passes on any E0277 (`strict_eq`'s operand is given where the receiver's type is
/// wanted, and a number is not given where a string is), while the trybuild case pins the exact message.
///
/// ```compile_fail,E0277
/// let _ = typewright::rust::script::Script::iife(
///   typewright::rust::script_kind::ScriptKind::Classic,
///   typewright::rust::print_style::PrintStyle::SingleQuote,
///   |b| {
///     let text = b.string("a");
///     let number = b.number(1.0);
///     let _ = text.strict_eq(&number);
///     std::result::Result::Ok(())
///   },
/// );
/// ```
pub fn unmute(
  kind: crate::domain::artifact::script_kind::ScriptKind,
) -> std::result::Result<crate::rust::program::Program, crate::error::build_error::BuildError> {
  crate::rust::script::Script::iife(
    kind,
    crate::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let document = b.document();
      b.add_event_listener(
        &document,
        crate::rust::click::Click,
        "event",
        true,
        |h, _event| {
          let selector = h.string("video");
          let found = document.query_selector(&selector)?;
          let film = h.constant("film", &found)?;
          let film =
            h.guard_instance_of::<_, crate::rust::html_video_element::HtmlVideoElement>(&film)?;
          let off = h.boolean(false);
          film.set_muted(h, &off)
        },
      )
    },
  )
}
