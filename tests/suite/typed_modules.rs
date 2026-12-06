//! The ES module form end to end: a consumer and its two stub modules, pinned in both projections and
//! emitted to the corpus as `module` pairs for the independent oracle.
//!
//! GENERIC FIXTURE ONLY (the design book ch15 §478). The programs are `typewright::examples::es_module_pair`,
//! shared with the Boa harness, which EXECUTES them (`harness/tests/modules.rs`). The pinned text was read
//! against the program it should print before it was pinned, not blessed from the output.
//!
//! Revision History
//! - 2026-10-23T19:12:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-11-15T05:30:00Z @AI(typewright-v1 TW-11 S1, L14): the markers for the two new dependencies (`unicode-ident`, `unicode-normalization`).
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): the `serde-trace` feature's two crates marked, present only on an `--all-features` leg.
//! - 2026-11-20T00:53:31Z @AI(typewright-v1, the closed theme read, on the owner's ruling Q145 "TypeWright prints fix now"): `typewright::examples::theme_hook` pinned in both projections and written to the corpus as the module pair `theme_hook`.
//! - 2026-11-27T23:50:33Z @AI(typewright-v1 SPD-4, on the owner's ruling "Root tests into one binary"): moved from `tests/typed_modules.rs` into the one suite (`tests/suite/main.rs`) as a module; the dependency markers are in `main.rs` once, the `mod` lines of the shared corpus modules are gone (`main.rs` declares each once) and each call names its module by path (`crate::corpus`); no test body or expected value changes otherwise.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

type Failure = std::boxed::Box<dyn std::error::Error>;

/// `./values.js`, byte for byte (nothing in it is erasable, so both projections agree).
const VALUES: &str = "export const answer = 42;\nexport const label = 'values';\n";

/// `./effects.js`, byte for byte.
const EFFECTS: &str = "(function () {\n  globalThis.effect = 'ran';\n})();\n";

/// The consumer, byte for byte.
const CONSUMER: &str = "import { answer, label as title } from './values.js';\nimport './effects.js';\n(function () {\n  globalThis.answer = answer;\n  globalThis.title = title;\n})();\n";

/// One of the three programs: named as its corpus pair is, with the model it prints from, the artifact
/// that prints, and the text pinned for it.
struct Program {
  name: &'static str,
  module: typewright::domain::ts_module::module::TsModule,
  artifact: typewright::domain::artifact::script_artifact::ScriptArtifact,
  pinned: &'static str,
}

/// The three programs.
fn programs() -> std::result::Result<std::vec::Vec<Program>, Failure> {
  let program = |name: &'static str,
                 module: typewright::domain::ts_module::module::TsModule,
                 pinned: &'static str| {
    let artifact = typewright::domain::compile_native::compile_native(&module);
    Program {
      name,
      module,
      artifact,
      pinned,
    }
  };
  std::result::Result::Ok(std::vec![
    program(
      "es_values",
      typewright::examples::es_module_pair::values()?,
      VALUES
    ),
    program(
      "es_effects",
      typewright::examples::es_module_pair::effects()?,
      EFFECTS
    ),
    program(
      "es_consumer",
      typewright::examples::es_module_pair::consumer()?,
      CONSUMER
    ),
  ])
}

#[test]
fn the_three_modules_print_the_pinned_bytes_in_both_projections() -> std::result::Result<(), Failure>
{
  // Test: each of the consumer and its two stubs prints exactly the pinned text, as TypeScript and as
  // JavaScript.
  // Justification: the text is the program; these are the bytes the harness runs and the oracle parses,
  // so a drift here is a drift in what is verified.
  for program in programs()? {
    let name = program.name;
    std::assert_eq!(program.artifact.ts(), program.pinned, "{name}: TypeScript");
    std::assert_eq!(program.artifact.js(), program.pinned, "{name}: JavaScript");
  }
  std::result::Result::Ok(())
}

#[test]
fn every_es_module_artifact_is_a_module() -> std::result::Result<(), Failure> {
  // Test: all three artifacts carry the `Module` kind, including the stub that is only an IIFE.
  // Justification: the kind, not the text, tells an executor which grammar to parse under; an IIFE-only
  // stub whose text is identical to a classic script is still a module and must say so.
  for program in programs()? {
    std::assert_eq!(
      program.artifact.kind(),
      typewright::domain::artifact::script_kind::ScriptKind::Module,
      "{}",
      program.name
    );
  }
  std::result::Result::Ok(())
}

#[test]
fn the_modules_are_emitted_as_module_pairs_with_the_generators_own_bytes()
-> std::result::Result<(), Failure> {
  // Test: the corpus pair on disk holds exactly each artifact's two projections, labelled `module`.
  // Justification: the oxc oracle reads these files and nothing else, and parses a `module` pair under
  // the module grammar, where `import` and `export` are legal; a pair that differed from the generator's
  // output, or was labelled `classic`, would verify something the generator never printed.
  for program in programs()? {
    let name = program.name;
    let (typescript, javascript) = crate::corpus::emit(name, &program.module)?;
    std::assert!(typescript.ends_with(std::format!("{name}.module.ts")));
    std::assert!(javascript.ends_with(std::format!("{name}.module.js")));
    std::assert_eq!(std::fs::read_to_string(typescript)?, program.artifact.ts());
    std::assert_eq!(std::fs::read_to_string(javascript)?, program.artifact.js());
  }
  std::result::Result::Ok(())
}

/// `hooks.server.ts` in TypeScript, byte for byte.
const THEME_HOOK_TS: &str = "import { sequence } from '@sveltejs/kit/hooks';\nimport type { Handle } from '@sveltejs/kit';\nexport const handle: Handle = sequence(async (input) => {\n  const newTheme = input.event.url.searchParams.get('theme');\n  const cookieTheme = input.event.cookies.get('colortheme');\n  const theme = newTheme || cookieTheme;\n  if (theme === 'dark' || theme === 'light' || theme === 'system') {\n    return await input.resolve(input.event, { transformPageChunk: (chunk) => {\n      return chunk.html.replace('data-theme=\"\"', `data-theme=\"${theme}\"`);\n    } });\n  }\n  return await input.resolve(input.event);\n});\n";
/// `hooks.server.ts` in JavaScript, byte for byte: the type import and the annotation erased.
const THEME_HOOK_JS: &str = "import { sequence } from '@sveltejs/kit/hooks';\nexport const handle = sequence(async (input) => {\n  const newTheme = input.event.url.searchParams.get('theme');\n  const cookieTheme = input.event.cookies.get('colortheme');\n  const theme = newTheme || cookieTheme;\n  if (theme === 'dark' || theme === 'light' || theme === 'system') {\n    return await input.resolve(input.event, { transformPageChunk: (chunk) => {\n      return chunk.html.replace('data-theme=\"\"', `data-theme=\"${theme}\"`);\n    } });\n  }\n  return await input.resolve(input.event);\n});\n";

#[test]
fn the_theme_hook_applies_only_the_three_themes_and_is_written_for_the_oracle()
-> std::result::Result<(), Failure> {
  // Test: the SvelteKit hook prints exactly the pinned text in each projection: the theme is read from the query,
  // then the cookie, and written into `data-theme` only inside `if (theme === 'dark' || theme === 'light' ||
  // theme === 'system')`; any other value resolves the page untouched. The pair is written to the corpus as the
  // module pair `theme_hook`, holding the artifact's own bytes.
  // Justification: the owner's ruling Q145 (2026-11-20) and the closed read of the a consumer runtime chapter (§9.2,
  // NORMATIVE): the shipped hook wrote a raw query or cookie value into an attribute by string replacement, an
  // attribute-injection sink. The closed read is the fix, so its exact bytes are pinned, and the oracle parses both
  // projections and checks the JavaScript is the TypeScript with its types erased.
  let module = typewright::examples::theme_hook::hooks_server()?;
  let artifact = typewright::domain::compile_native::compile_native(&module);
  std::assert_eq!(artifact.ts(), THEME_HOOK_TS);
  std::assert_eq!(artifact.js(), THEME_HOOK_JS);
  std::assert_eq!(
    artifact.kind(),
    typewright::domain::artifact::script_kind::ScriptKind::Module
  );
  let (typescript, javascript) = crate::corpus::emit("theme_hook", &module)?;
  std::assert_eq!(std::fs::read_to_string(typescript)?, THEME_HOOK_TS);
  std::assert_eq!(std::fs::read_to_string(javascript)?, THEME_HOOK_JS);
  std::result::Result::Ok(())
}
