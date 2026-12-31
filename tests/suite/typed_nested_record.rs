//! A record of records, read by two run-time keys: `TsRecord` is `NonNull` (the owner's ruling "Make it NonNull
//! (Recommended)"), and a value body guards each read with `guard_defined_or` (the owner's ruling "Value guards
//! (Recommended)").
//!
//! The web i18n store holds a record of each locale's messages and reads it by the locale, then by the message key.
//! The program reads it so twice: in the script's body, each read guarded by `guard_defined`, and in a `translate`
//! that gives the key itself where either record holds none:
//!
//! ```text
//! (function () {
//!   const en: Record< string, string> = { greet: 'Hello' };
//!   const fr: Record< string, string> = { greet: 'Bonjour' };
//!   const messages: Record< string, Record< string, string>> = { en: en, fr: fr };
//!   const translate = (locale: string, key: string): string => {
//!     const table = Object.prototype.hasOwnProperty.call(messages, locale) ? messages[locale] : undefined;
//!     if (table === undefined) {
//!       return key;
//!     }
//!     const text = Object.prototype.hasOwnProperty.call(table, key) ? table[key] : undefined;
//!     if (text === undefined) {
//!       return key;
//!     }
//!     return text;
//!   };
//!   const locale = 'fr';
//!   const page = Object.prototype.hasOwnProperty.call(messages, locale) ? messages[locale] : undefined;
//!   if (page === undefined) {
//!     return;
//!   }
//!   const key = 'greet';
//!   const word = Object.prototype.hasOwnProperty.call(page, key) ? page[key] : undefined;
//!   if (word === undefined) {
//!     return;
//!   }
//!   const shown = word;
//!   const again = translate(locale, key);
//! })();
//! ```
//!
//! The program is byte-pinned in both projections and in its audit projection, and written to the corpus with its
//! typed-layer label.
//!
//! Revision History
//! - 2026-12-30T19:32:29Z @AI(typewright-v1 0.2.0 Phase D step (b), TsRecord NonNull for the web i18n store, on the owner's rulings "Make it NonNull (Recommended)" and "Value guards (Recommended)"): NEW.

/// The program's TypeScript.
const TYPESCRIPT: &str = "(function () {\n  const en: Record< string, string> = { greet: 'Hello' };\n  const fr: Record< string, string> = { greet: 'Bonjour' };\n  const messages: Record< string, Record< string, string>> = { en: en, fr: fr };\n  const translate = (locale: string, key: string): string => {\n    const table = Object.prototype.hasOwnProperty.call(messages, locale) ? messages[locale] : undefined;\n    if (table === undefined) {\n      return key;\n    }\n    const text = Object.prototype.hasOwnProperty.call(table, key) ? table[key] : undefined;\n    if (text === undefined) {\n      return key;\n    }\n    return text;\n  };\n  const locale = 'fr';\n  const page = Object.prototype.hasOwnProperty.call(messages, locale) ? messages[locale] : undefined;\n  if (page === undefined) {\n    return;\n  }\n  const key = 'greet';\n  const word = Object.prototype.hasOwnProperty.call(page, key) ? page[key] : undefined;\n  if (word === undefined) {\n    return;\n  }\n  const shown = word;\n  const again = translate(locale, key);\n})();\n";

/// The program's JavaScript: the TypeScript without its annotations.
const JAVASCRIPT: &str = "(function () {\n  const en = { greet: 'Hello' };\n  const fr = { greet: 'Bonjour' };\n  const messages = { en: en, fr: fr };\n  const translate = (locale, key) => {\n    const table = Object.prototype.hasOwnProperty.call(messages, locale) ? messages[locale] : undefined;\n    if (table === undefined) {\n      return key;\n    }\n    const text = Object.prototype.hasOwnProperty.call(table, key) ? table[key] : undefined;\n    if (text === undefined) {\n      return key;\n    }\n    return text;\n  };\n  const locale = 'fr';\n  const page = Object.prototype.hasOwnProperty.call(messages, locale) ? messages[locale] : undefined;\n  if (page === undefined) {\n    return;\n  }\n  const key = 'greet';\n  const word = Object.prototype.hasOwnProperty.call(page, key) ? page[key] : undefined;\n  if (word === undefined) {\n    return;\n  }\n  const shown = word;\n  const again = translate(locale, key);\n})();\n";

/// The audit projection: every binding annotated with the type the typed layer gave it.
const AUDITED: &str = "(function () {\n  const en: Record< string, string> = { greet: 'Hello' };\n  const fr: Record< string, string> = { greet: 'Bonjour' };\n  const messages: Record< string, Record< string, string>> = { en: en, fr: fr };\n  const translate: (a: string, b: string) => string = (locale: string, key: string): string => {\n    const table: Record< string, string> | undefined = Object.prototype.hasOwnProperty.call(messages, locale) ? messages[locale] : undefined;\n    if (table === undefined) {\n      return key;\n    }\n    const text: string | undefined = Object.prototype.hasOwnProperty.call(table, key) ? table[key] : undefined;\n    if (text === undefined) {\n      return key;\n    }\n    return text;\n  };\n  const locale: string = 'fr';\n  const page: Record< string, string> | undefined = Object.prototype.hasOwnProperty.call(messages, locale) ? messages[locale] : undefined;\n  if (page === undefined) {\n    return;\n  }\n  const key: string = 'greet';\n  const word: string | undefined = Object.prototype.hasOwnProperty.call(page, key) ? page[key] : undefined;\n  if (word === undefined) {\n    return;\n  }\n  const shown: string = word;\n  const again: string = translate(locale, key);\n})();\n";

/// Two locales' messages in one record, read by a locale and a key in the body and in `translate`.
fn nested_record() -> std::result::Result<
  typewright::rust::program::Program,
  typewright::error::build_error::BuildError,
> {
  type Text = typewright::rust::ts_string::TsString;
  type Table = typewright::rust::ts_record::TsRecord<Text>;
  typewright::rust::script::Script::iife(
    typewright::domain::artifact::script_kind::ScriptKind::Classic,
    typewright::domain::ts_module::print_style::PrintStyle::SingleQuote,
    |b| {
      let hello = b.string("Hello");
      let bonjour = b.string("Bonjour");
      let en = b.record::<Text>("en", &[("greet", &hello)])?;
      let fr = b.record::<Text>("fr", &[("greet", &bonjour)])?;
      let messages = b.record::<Table>("messages", &[("en", &en), ("fr", &fr)])?;
      let translate = b.arrow2::<Text, Text, Text, _>(["locale", "key"], |b, locale, key| {
        let found = b.record_get(&messages, locale)?;
        let table = b.constant("table", &found)?;
        let table = b.guard_defined_or(&table, key)?;
        let found = b.record_get(&table, key)?;
        let text = b.constant("text", &found)?;
        let text = b.guard_defined_or(&text, key)?;
        std::result::Result::Ok((*text).clone())
      })?;
      let translate = b.constant("translate", &translate)?;
      let fr_name = b.string("fr");
      let locale = b.constant("locale", &fr_name)?;
      let found = b.record_get(&messages, &locale)?;
      let page = b.constant("page", &found)?;
      let page = b.guard_defined(&page)?;
      let greet = b.string("greet");
      let key = b.constant("key", &greet)?;
      let found = b.record_get(&page, &key)?;
      let word = b.constant("word", &found)?;
      let word = b.guard_defined(&word)?;
      b.constant("shown", &word)?;
      b.constant("again", &translate.call2(&locale, &key))?;
      std::result::Result::Ok(())
    },
  )
}

/// The program: a record of records, read by two keys with each read guarded.
#[test]
fn a_record_of_records_is_read_by_two_keys_and_is_emitted_for_the_oracle()
-> std::result::Result<(), std::boxed::Box<dyn std::error::Error>> {
  // Test: the outer record holds the two inner records; each read prints the own-property guard,
  // `Object.prototype.hasOwnProperty.call(r, k) ? r[k] : undefined`, the outer read typed `Record<string, string> |
  // undefined` and the inner `string | undefined`; the body guards each read with `if (x === undefined) { return; }`
  // and `translate` with `return key;`; both projections and the audit projection are byte-pinned, and the pair the
  // corpus holds, with its typed-layer label, is the pair compiled.
  // Justification: a record read from a record is the web i18n store's two-key lookup, which needs `TsRecord` to be
  // `NonNull`; the oracle and the pinned TypeScript compiler check the written pair independently.
  let module = nested_record()?;
  let artifact = typewright::domain::compile_native::compile_native(module.module());
  std::assert_eq!(artifact.ts(), TYPESCRIPT);
  std::assert_eq!(artifact.js(), JAVASCRIPT);
  std::assert_eq!(artifact.audit_ts(), AUDITED);
  let (typescript, javascript) =
    crate::corpus_typed::emit_typed("typed_nested_record", module.module())?;
  std::assert_eq!(std::fs::read_to_string(&typescript)?, artifact.ts());
  std::assert_eq!(std::fs::read_to_string(&javascript)?, artifact.js());
  std::assert_eq!(
    std::fs::read_to_string(typescript.with_extension("audit.ts"))?,
    artifact.audit_ts()
  );
  std::assert_eq!(
    std::fs::read_to_string(typescript.with_extension("layer"))?,
    "typed\n"
  );
  std::result::Result::Ok(())
}
