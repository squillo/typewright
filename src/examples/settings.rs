//! `settings`: apply per-visitor settings read from the URL, with a `__proto__` key refused when the program is
//! BUILT.
//!
//! The problem it solves. A page applies per-visitor settings taken from the URL
//! (`?theme=dark&accept-language=fr`) by writing them into an object literal. A key named `__proto__` must
//! not reach that literal: written as a non-computed key it sets the new object's prototype instead of
//! creating a property (prototype pollution, with the entry silently lost), and a second one is an early
//! SyntaxError. The library refuses it while the program is built, with `PrintError::ProtoKey`, so no
//! program exists to run for the refused case: the absence of a `TsModule` is the assertion. Every other
//! key, including `proto`, `__Proto__`, `__proto` and `constructor`, builds; a key that is not
//! identifier-shaped, such as `accept-language`, is printed quoted.
//!
//! Layer and claim. This is an L0 program (`domain::ts_module`), built through the shared kit
//! `examples::l0`; the typed layer has no object literal, no `console` and no `Object` yet. The typewright-v1
//! claims "well-typed by construction" and "zero `tsc` diagnostics" cover the typed layer only, so they do
//! NOT cover this example, and it is not worded as type-checked, `tsc`-clean, or proven in browsers (rungs
//! R6 and R7 are not run). It IS covered by the refusal being a build-time rule with a negative test (the
//! doctest below, the unit test beside `check_property_key`, and `tests/suite/examples_tour.rs`), by the
//! printer's own well-formedness (the oxc parse-back, R3, and the erasure equivalence, R4, through the
//! corpus pair), and by the Boa half of "erases to JavaScript whose behaviour equals the declared
//! vectors". Boa cannot show the refusal itself: the entry constructor is crate-private.
//!
//! Where it is pinned. Its printed bytes and the `ProtoKey` refusal with its `Display` text:
//! `tests/suite/examples_tour.rs`. Its behaviour vector, run in Boa against a DOM:
//! `harness/tests/suite/examples_tour.rs`, which calls this function and never rebuilds the program.
//! GENERIC ONLY (the design book ch15 §478).
//!
//! Revision History
//! - 2026-11-05T14:27:33Z @AI(typewright-v1 D0): NEW. An L0 example of a typed build-time refusal: `Expr::object`
//!   fails with `PrintError::ProtoKey` for a `__proto__` key, and the boxed error stays downcastable.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): the test files its comments name moved to `tests/suite/`, each a module of the crate's one test binary; comments only.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A page applies per-visitor settings read from the URL, and a key named `__proto__` must not become the
/// settings object's prototype, so the library refuses it when the program is built.
///
/// The program binds the entries, in order, to a local `const settings`, logs
/// `Object.keys(settings).join(',')`, and then logs whether the prototype of `settings` is still
/// `Object.prototype`. There is no annotation slot, so the TypeScript and the JavaScript are equal:
///
/// ```
/// let module = typewright::examples::settings::settings(&[
///   ("theme", "dark"),
///   ("accept-language", "fr"),
/// ])?;
/// let artifact = typewright::domain::compile_native::compile_native(&module);
/// std::assert_eq!(artifact.ts(), artifact.js());
/// std::assert!(artifact.js().contains("const settings = { theme: 'dark', 'accept-language': 'fr' };"));
/// std::assert!(artifact.js().contains("console.log(Object.keys(settings).join(','));"));
/// std::assert!(artifact.js().contains("Object.getPrototypeOf(settings) === Object.prototype"));
/// # std::result::Result::Ok::<(), std::boxed::Box<dyn std::error::Error>>(())
/// ```
///
/// A `__proto__` key is refused at build time. The failure is boxed, and the box holds the refusal itself,
/// so it can be downcast to `PrintError::ProtoKey` and names the position of the refused entry (here the
/// second, index 1). A near twin, `proto`, builds:
///
/// ```
/// let refusal = typewright::examples::settings::settings(&[("theme", "dark"), ("__proto__", "x")]);
/// std::assert!(refusal.is_err());
/// let failure = refusal.err();
/// std::assert_eq!(
///   failure
///     .as_ref()
///     .and_then(|boxed| boxed.downcast_ref::<typewright::error::print_error::PrintError>()),
///   std::option::Option::Some(&typewright::error::print_error::PrintError::ProtoKey { entry: 1 }),
/// );
/// std::assert!(failure.as_ref().is_some_and(|boxed| {
///   boxed.to_string().contains("entry 1") && boxed.to_string().contains("`__proto__`")
/// }));
/// std::assert!(typewright::examples::settings::settings(&[("theme", "dark"), ("proto", "x")]).is_ok());
/// ```
pub fn settings(entries: &[(&str, &str)]) -> crate::examples::l0::Built {
  let pairs: std::vec::Vec<(&str, crate::domain::ts_module::expr::Expr)> = entries
    .iter()
    .map(|&(key, value)| (key, crate::domain::ts_module::expr::Expr::string(value)))
    .collect();
  let object = crate::domain::ts_module::expr::Expr::object(pairs)?;
  let keys = crate::examples::l0::call(
    crate::examples::l0::call(
      crate::examples::l0::id("Object")?,
      "keys",
      std::vec![crate::examples::l0::id("settings")?],
    )?,
    "join",
    std::vec![crate::domain::ts_module::expr::Expr::string(",")],
  )?;
  let clean = crate::examples::l0::eq(
    crate::examples::l0::call(
      crate::examples::l0::id("Object")?,
      "getPrototypeOf",
      std::vec![crate::examples::l0::id("settings")?],
    )?,
    crate::examples::l0::dot(crate::examples::l0::id("Object")?, "prototype")?,
  );
  std::result::Result::Ok(crate::examples::l0::page(std::vec![
    crate::examples::l0::bind("settings", std::option::Option::None, object)?,
    crate::examples::l0::run(crate::examples::l0::call(
      crate::examples::l0::id("console")?,
      "log",
      std::vec![keys],
    )?),
    crate::examples::l0::run(crate::examples::l0::call(
      crate::examples::l0::id("console")?,
      "log",
      std::vec![clean],
    )?),
  ]))
}
