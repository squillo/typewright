//! `digest`: the structural digest of a program, computed from oxc's parse of its PRINTED text.
//!
//! This is the oracle's half of the printer-correctness check (the ladder's R3, parse-back). The
//! generator computes the same digest from its MODEL (`tests/corpus/digest.rs` in the `typewright`
//! crate, which also holds the grammar), and the two must be byte-equal. They are two independent
//! implementations of one grammar: this one reads oxc's tree, that one reads the generator's, so a printer
//! bug that makes the text parse to a different tree (a missing parenthesis, a wrong precedence, an ASI
//! hazard, two tokens run together) makes them differ. The oracle depends on oxc ONLY and shares no code
//! with the generator, so the grammar is restated here in its own words, not imported.
//!
//! GRAMMAR (tokens separated by exactly one space):
//!
//! ```text
//! program := (program ITEM*)        ITEM := (iife STMT*) | (import STR) | (import STR (names (NAME NAME)*))
//!                                         | (export const BIND EXPR) | (export let BIND [EXPR])
//! Also an ITEM: (import STR (default NAME)) | (import STR (namespace NAME)) | (export default EXPR)
//!          | (import type STR (names (NAME NAME)*))   a type import, also with (default NAME) or (namespace NAME);
//!            a LAST `export {};` with no other import or export beside it is read as nothing
//!          | (export interface NAME ((prop|opt) NAME TYPE)*) | (export type NAME TYPE)   TypeScript only; no
//!            `extends`, no type parameter, no `declare`
//! FUNCTION := ([async] function NAME (params BIND*) [(returns TYPE)] (body STMT*))   a STMT; as an ITEM, (export function NAME ...); a class likewise
//! STMT    := (const BIND EXPR) | (let BIND [EXPR]) | (expr EXPR) | (return [EXPR]) | (block STMT*)
//!          | (const (destructure PAT [TYPE]) EXPR) | (let (destructure PAT [TYPE]) EXPR)   a declaration only;
//!            PAT := (object (prop KEY TARGET [(default EXPR)])* [(rest NAME)]) | (array ELEM* [(rest NAME)]),
//!            TARGET := (bind NAME) | PAT, ELEM := (hole) | (elem TARGET [(default EXPR)])
//!          | (if EXPR (then STMT*) [(else STMT*)]) | COMMENT
//!          | (throw EXPR) | (try (block STMT*) [(catch [NAME] STMT*)] [(finally STMT*)])
//!          | (forof NAME EXPR (body STMT*)) | (while EXPR (body STMT*)) | (break) | (continue)
//!          | (class NAME [(extends EXPR)] (field [static] NAME [TYPE] [(init EXPR)])* [(constructor (params BIND*)
//!            (body STMT*))] (method [static] [async] NAME (params BIND*) [(returns TYPE)] (body STMT*))* (static-block STMT*)*)
//!          | (declare var BIND) | (declare global (var BIND)*)   the ambient forms, TypeScript only: `declare var NAME:
//!            TYPE;` and `declare global { var NAME: TYPE; }`, each with no initialiser
//! COMMENT := (comment block|doc STR+)   one STR per line, DECODED; also an ITEM. Written where it sits.
//! BIND    := (bind NAME [TYPE])     TYPE only where the TypeScript parse carries one
//! EXPR    := (str STR) | (num NUM) | (bool true|false) | (null) | (name NAME) | (member EXPR NAME)
//!          | (index EXPR (str STR)) | (index EXPR (num NUM))
//!          | (call EXPR ARG*) | (arrow (params BIND*) [(returns TYPE)] (body STMT*)) | (assign EXPR EXPR)
//!          | (unary not|typeof|neg EXPR) | (binary eq|ne|and|or|coalesce|pow|in|instanceof|add|gt|sub|mul|div|rem|lt|le|ge EXPR EXPR)
//!          | (object PROPERTY*)   PROPERTY := (entry STR EXPR) | (spread EXPR) | (computed EXPR EXPR)
//!          | (chain EXPR)   around the member or call that ends an optional chain; a link in it is (optmember EXPR NAME),
//!            (optcall EXPR ARG*) or (optindex EXPR KEY)
//! ARG     := EXPR | (spread EXPR)   an argument, or an item of an array; an array hole is unsupported
//!          | (cond EXPR EXPR EXPR) | (this) | (super ARG*)   the call that opens a derived constructor
//!          | (new EXPR ARG*) | (array ARG*) | (asyncarrow (params BIND*) [(returns TYPE)] (body STMT*)) | (await EXPR)
//!          | (template STR (EXPR STR)+)   the COOKED text of each part; a template with no hole is unsupported
//!          | (valuearrow (params BIND*) [(returns TYPE)] EXPR) | (asyncvaluearrow (params BIND*) [(returns TYPE)] EXPR)
//! TYPE    := (ty name NAME) | (ty void|null|string|number|boolean) | (ty union TYPE TYPE+)   unions FLATTENED
//!          | (ty undefined|unknown|any) | (ty array TYPE) | (ty promise TYPE) | (ty record TYPE) | (ty nodelist TYPE)
//!          | (ty readonlyarray TYPE)   `readonly T[]`; `readonly` before any other type is unsupported
//!          | (ty generic NAME TYPE+)   any other name with type arguments, except Promise, Record, NodeListOf, Array and
//!            ReadonlyArray
//!          | (ty literal STR) | (ty literal true) | (ty literal false)   a string or a boolean literal type
//!          | (ty fn (params (bind NAME TYPE)*) (returns TYPE)) | (ty object ((prop|opt) NAME TYPE)*)
//!          | (ty qualified NAME NAME+)   a qualified name with no type arguments, `a.b.C`: the leftmost name, then each
//!            member in order; one WITH type arguments stays `(unsupported type-reference)`
//!          | (ty import STR NAME)   `import('STR').NAME`, a type a module exports named with no import declaration: the
//!            specifier, then the one name read from it; one with import options, type arguments, no name or a dotted
//!            name is `(unsupported import-type)`
//!          | (ty typeof NAME)   a type query of one name with no type arguments, `typeof globalThis` or `typeof C`; any
//!            other query is `(unsupported type-query)`
//! NUM     := NaN | 0x and the 16 hex digits of the f64's IEEE-754 bits         STR := " ... " (see `string`)
//! ```
//!
//! Where the printer spells a value with a different tree, the parse is folded back: a unary minus on a
//! numeric literal is a negative number, the global reads `NaN` and `Infinity` are numbers, and the house
//! IIFE `(function () { ... })()` is `(iife ...)`, and a program whose ONLY statement is `export {};` is the
//! empty module `(program)` (the printer writes that to keep an empty module a module). Parentheses have no
//! node (the parse drops them).
//!
//! ANYTHING ELSE is written `(unsupported WHAT)` and never silently skipped, so a construct the grammar
//! does not cover makes the digests differ instead of vanishing from the comparison. A directive
//! (`'use strict'`) is `(directive STR)`: the printer guards against one, and this shows it if it fails.
//!
//! Revision History
//! - 2026-10-23T22:20:00Z @AI(typewright-v1 P2): NEW.
//! - 2026-10-23T23:30:00Z @AI(typewright-v1 P2): `variable` takes its opening text (the first real comparison found the
//!   export digest nested one level too deep); `num` lost an unreachable NaN case.
//! - 2026-10-24T01:30:00Z @AI(typewright-v1 P2): a program whose only statement is `export {};` digests as
//!   `(program)` (found by the generated corpus: the printer's empty-module idiom against the model's empty
//!   item list).
//! - 2026-11-01T15:17:42Z @AI(typewright-v1 P11 step A1): a conditional expression digests as `(cond TEST CONSEQUENT ALTERNATE)`, the same node the
//!   generator's digest writes for `Expr::Conditional`; no existing node changed.
//! - 2026-11-08T20:56:50Z @AI(typewright-v1 W6 landing lane E): a `new` expression digests as `(new CALLEE ARG*)`, an array literal as `(array ITEM*)` and the `>` operator as the
//!   binary word `gt`, the same words the generator's digest writes for `Expr::Construct`, `Expr::Array` and `BinaryOp::GreaterThan`; a `new` with type arguments, a spread argument or
//!   element and an array hole are marked unsupported; no existing node changed.
//! - 2026-11-14T15:05:00Z @AI(a consumer calculator seam, the owner 2026-11-14: "Fold it into rung-6"): the `-`, `*`, `/` and `%`
//!   operators digest as the binary words `sub`, `mul`, `div` and `rem` (oxc's `Subtraction`, `Multiplication`, `Division`, `Remainder`),
//!   the same words the generator's digest writes for `BinaryOp::Subtract`, `Multiply`, `Divide`, `Remainder`; no existing node changed.
//! - 2026-11-15T02:05:00Z @AI(typewright-v1 TW-11 S1, L11): comments are read: a `Sink` carries the parse's comments and writes `(comment block|doc STR+)` where each one sits, decoded by `comment_text`; a line comment or a shape the printer does not write is `(unsupported comment)`. Every function takes the sink in place of the string; no existing word changed.
//! - 2026-11-15T03:05:00Z @AI(typewright-v1 TW-11 S1, L6): the binary words `lt`, `le` and `ge` (oxc's `LessThan`, `LessEqualThan`, `GreaterEqualThan`); a call that carries type arguments is `(unsupported call-type-arguments)`, never read as a plain call.
//! - 2026-11-15T03:40:00Z @AI(typewright-v1 TW-11 S1, L1): a plain function declaration is `(function NAME ...)`, an exported one `(export function NAME ...)`; async, generator, `declare`, type parameters, a `this` parameter or a rest parameter make it `(unsupported function-form)`. `signature` is shared with the arrow, whose digest is unchanged.
//! - 2026-11-15T04:15:00Z @AI(typewright-v1 TW-11 S1, L2): an async arrow is `(asyncarrow ...)`, `await` is `(await EXPR)`, an async function declaration is `(async function NAME ...)`. An async generator stays `(unsupported function-form)`.
//! - 2026-11-15T06:20:00Z @AI(typewright-v1 TW-11 L9): a default import or a namespace import that stands alone is `(import STR (default NAME))` or `(import STR (namespace NAME))`; `export default EXPR` is `(export default EXPR)`. A default export of a function or class declaration, and a default or namespace import mixed with other specifiers, stay unsupported.
//! - 2026-11-17T01:00:00Z @AI(typewright-v1 TW-11 L3): a template literal with at least one hole is `(template STR (EXPR STR)+)`, from the cooked text of its parts. One with no hole stays `(unsupported expression)`, as before.
//! - 2026-11-17T17:00:00Z @AI(typewright-v1 TW-11 L5): `??` is the binary word `coalesce`.
//! - 2026-11-17T18:00:00Z @AI(typewright-v1 TW-11 L5): an optional chain is `(chain X)`, an optional link `(optmember EXPR NAME)`. The member and call arms became `member_digest` and `call_digest` so a chain reuses them; an optional CALL stays unsupported.
//! - 2026-11-17T19:00:00Z @AI(typewright-v1 TW-11 L7): `(throw EXPR)`, `(try (block STMT*) [(catch [NAME] STMT*)] [(finally STMT*)])`, `(forof NAME EXPR (body STMT*))`, `(while EXPR (body STMT*))`, `(break)`, `(continue)`. A `for`..`of` whose head is not `const NAME of` is `(unsupported for-of-form)`, a labelled jump `(unsupported labelled-jump)`, an annotated or destructured catch parameter `(unsupported catch-parameter)`. The classic `for` stays `(unsupported statement)`.
//! - 2026-11-17T19:40:00Z @AI(typewright-v1 TW-11 L10): the types `(ty undefined)`, `(ty unknown)`, `(ty array TYPE)`, `(ty promise TYPE)` for `Promise<T>` and `(ty record TYPE)` for `Record<string, T>`. Any other reference that carries type arguments, and a `Record` whose key is not `string`, stay `(unsupported type-reference)`.
//! - 2026-11-17T21:40:00Z @AI(typewright-v1 TW-11 L4): `object[key]` with a string or number literal key is `(index EXPR KEY)`, read, as an assignment target and as a chain element; a run-time key stays `(unsupported expression)`, an optional index is `(unsupported optional-index)`.
//! - 2026-11-17T23:00:00Z @AI(typewright-v1 TW-11 L6): the binary words `pow` (`**`) and `in`; a minus that is not of a bare numeric literal is `(unary neg EXPR)` (it was `(unsupported negation)`; no pinned row named that marker).
//! - 2026-11-18T00:00:00Z @AI(typewright-v1 TW-11 L7): `switch`, each case and the `default` in source order; a case body that is not exactly one block is `(unsupported case-form)`, since the printer writes no other.
//! - 2026-11-18T01:00:00Z @AI(typewright-v1 TW-11 L10): `(ty any)`, function types (`function_type`) and object types (`type_literal`), each in the one form the printer writes; anything else in them is marked.
//! - 2026-11-18T02:00:00Z @AI(typewright-v1 TW-11 L10): `x as T` is `(as EXPR TYPE)`.
//! - 2026-11-18T02:30:00Z @AI(typewright-v1 TW-11 L8): a class declaration is `(class NAME [(extends EXPR)] MEMBER*)` with `(field …)`, `(constructor …)` and `(method …)` members in source order, else `(unsupported class-form)` or `(unsupported class-member)`; `this` is `(this)`; a call of `super` is `(super EXPR*)`.
//! - 2026-11-18T02:50:00Z @AI(typewright-v1 TW-11 L10): `NodeListOf<T>` is `(ty nodelist TYPE)`.
//! - 2026-11-18T03:20:00Z @AI(typewright-v1 TW-11 L8): `export class` is `(export class …)`; `class_digest` takes the opening, as `function_digest` does, and a statement's digest is unchanged.
//! - 2026-11-18T04:40:00Z @AI(typewright-v1 TW-11 L5 follow-up): an optional call `EXPR?.(...)` is `(optcall EXPR EXPR*)`, in place of `(unsupported optional-call)` (the owner's permission for the row, 2026-11-18); the grammar block now lists the optional chain and the operator words it lacked (`neg`, `coalesce`, `pow`, `in`).
//! - 2026-11-18T05:06:00Z @AI(typewright-v1 TW-11, spread): a spread argument (in a call and a `new`) and a spread array item are `(spread EXPR)` in place of `(unsupported spread-argument)` and `(unsupported spread-element)` (the owner's permission for those rows, 2026-11-18); an object spread stays `(unsupported spread-property)`.
//! - 2026-11-18T12:55:00Z @AI(typewright-v1 TW-11 L10, on the owner's ruling (2026-11-18, "One neutral word")): a bare type name is `(ty name NAME)` in place of `(ty dom NAME)`: syntax cannot tell a DOM interface from any other named type, so the word claims only what the parse shows.
//! - 2026-11-18T13:04:00Z @AI(typewright-v1 TW-11 L10, named types): any other name with type arguments is `(ty generic NAME TYPE+)`; `Promise`, `Record`, `NodeListOf` and `Array` in any other form stay `(unsupported type-reference)`.
//! - 2026-11-18T13:21:00Z @AI(typewright-v1 TW-11 L9, type imports): a type import is `(import type STR …)` (it read as a value import before); a `type` modifier on one name is `(unsupported type-specifier)`. `is_the_empty_module` becomes `read_statements`: a LAST `export {};` is read as nothing when no other statement is an import or an export (alone, the empty module, as before; last, after the JavaScript projection erased every import and export); a type-kind `export type {};` is no longer the empty module.
//! - 2026-11-18T13:31:00Z @AI(typewright-v1 TW-11 L8, destructuring): a `const` or `let` whose binding is an object or an array pattern is `(destructure PAT [TYPE])`, nested, with defaults, holes and rests; a computed or string key, a rest that is a pattern, and a pattern anywhere but a declaration stay unsupported.
//! - 2026-11-18T14:03:00Z @AI(typewright-v1 TW-11 L12, the Svelte oracle): `expression_digest`, the digest of ONE expression as a component's markup holds it (`read_component`); `string` is crate-visible so the component reader quotes text and attribute values in the same one quoting.
//! - 2026-11-18T19:48:32Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's rulings "One ambient declaration" and "Module script, declare var"): the ambient forms the printer writes for `trustedTypes`: `declare var NAME: TYPE;` is `(declare var BIND)` and `declare global { var NAME: TYPE; }` is `(declare global (var BIND)*)` (`ambient_var`); any other ambient declaration is marked. A non-ambient declaration's digest is unchanged.
//! - 2026-11-18T21:50:53Z @AI(typewright-v1 TW-11, typed index, on the owner's permission "Yes, each as it lands"): a key computed at run time is in the grammar, `(index EXPR EXPR)`, for the typed layer's array read; it was `(unsupported expression)`. The marker row that pinned it moves to the optional index (`oracle/tests/digest.rs`).
//! - 2026-11-19T04:00:06Z @AI(typewright-v1, declaration slice, on the owner's rulings "Both" and "Next, after keyed record"): `(export interface NAME ((prop|opt) NAME TYPE)*)` and `(export type NAME TYPE)`; an interface with `extends`, a type parameter or `declare`, and a type alias with a type parameter or `declare`, are `(unsupported export-declaration)`. `type_members` is shared by the object type and the interface.
//! - 2026-11-19T04:42:12Z @AI(typewright-v1, literal types, for the a consumer lane's ports (a `Result` as a tagged union, a closed refusal set as a union of string literals); the owner's word "work this together" via the a consumer lane): `(ty literal STR)`, `(ty literal true)` and `(ty literal false)`; any other literal type (a number, a template, a negative) is `(unsupported literal-type)`.
//! - 2026-11-26T13:36:19Z @AI(typewright-v1 TW-7 arrays, on the owner's rulings "New `TsReadonlyArray<T>`" and "Reserve and re-pin"): `readonly T[]` is `(ty readonlyarray TYPE)`, as the model's digest writes `TsType::ReadonlyArrayOf`; `readonly` before any other type is `(unsupported readonly-type)`; `ReadonlyArray<...>`, now a reserved type name the model spells `readonly T[]`, is `(unsupported type-reference)`, never a generic. Every other operator still reads `(unsupported type)`.
//! - 2026-11-27T23:05:48Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.
//! - 2026-11-28T17:33:07Z @AI(typewright-v1 iteration landing I1, on the owner's ruling "Expression body when it can"): an arrow whose body is an expression digests as `(valuearrow (params BIND*) [(returns TYPE)] EXPR)` (`value_arrow_digest`, NEW, after `arrow_digest`); `parameters` is `signature`'s head, taken out ahead of it with its lines unchanged; an async expression-bodied arrow, or one with type parameters or a rest, is still unsupported.
//! - 2026-11-28T21:04:25Z @AI(typewright-v1 TW-11 L8, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): read spreads, computed data keys and static blocks from the parsed tree.
//! - 2026-11-28T22:15:43Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): digest the async expression body independently.
//! - 2026-11-29T19:25:07Z @AI(typewright-v1 TW-4 audit projection, per the PRD's §3.6 "The audit projection" and §3.2 "derived, never supplied"): read the same tree with executable annotation slots omitted.
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-03T23:20:37Z @AI(typewright-v1 G7 DEC, on the owner's instruction to build the recommended options ("get to work on the obvious")): Share recognition of the generated IIFE with the decoder check.
//! - 2026-12-05T01:48:55Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): a dynamic import digests as `(dynimport EXPR)`; one with import options or a phase is marked unsupported.
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 19-char-class, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): a regular-expression literal digests as `(regex STR STR)`, its pattern text and its flags.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T02:54:35Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): a qualified type name with no type arguments (`chrome.runtime.Port`) is `(ty qualified NAME NAME+)`, the leftmost name then each member, as the model's digest writes `TsType::Qualified` (`qualified_name`, NEW, appended last); one with type arguments stays `(unsupported type-reference)`.
//! - 2026-12-22T03:50:18Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): an import type with one name and nothing else (`import('./bindings/Page').Page`) is `(ty import STR NAME)`, the specifier then the name, as the model's digest writes `TsType::Import`; one with import options, type arguments, no name or a dotted name is `(unsupported import-type)`; no existing node changes.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): a type query of one name with no type arguments (`typeof globalThis`, `typeof AbortSignal`) is `(ty typeof NAME)`, a new grammar node; any other query is `(unsupported type-query)`; no existing node changes; five rows in `tests/digest.rs`.
//! - 2026-12-31T03:17:17Z @AI(typewright-v1 0.2.0 Phase D step (b), the optional index the web i18n store asked for (ICONS ask 2), under TW-11's optional chaining): an optional index is `(optindex EXPR KEY)`, a link of its chain, in place of `(index EXPR KEY)` under a chain; the grammar line names it.

/// The digest of `source` parsed as `language` under the grammar `kind` chooses, or why it did not parse.
pub fn digest(
  source: &str,
  language: crate::language::Language,
  kind: crate::source_kind::SourceKind,
) -> std::result::Result<std::string::String, crate::oracle_error::OracleError> {
  program_digest(source, language, kind, crate::digest_mode::DigestMode::Full)
}

/// Digests the parsed tree directly. The mode selects which type slots contribute.
pub(crate) fn program_digest(
  source: &str,
  language: crate::language::Language,
  kind: crate::source_kind::SourceKind,
  mode: crate::digest_mode::DigestMode,
) -> std::result::Result<std::string::String, crate::oracle_error::OracleError> {
  let allocator = oxc::allocator::Allocator::default();
  let options = oxc::parser::ParseOptions {
    preserve_parens: false,
    ..oxc::parser::ParseOptions::default()
  };
  let mut parsed = oxc::parser::Parser::new(&allocator, source, language.source_type(kind))
    .with_options(options)
    .parse();
  if parsed.fatal_error || parsed.diagnostics.has_errors() {
    return std::result::Result::Err(crate::oracle_error::OracleError::Parse {
      language,
      diagnostics: crate::describe::describe(&parsed.diagnostics),
    });
  }
  if mode == crate::digest_mode::DigestMode::Erased {
    parsed.program.body.retain(|item| match item {
      oxc::ast::ast::Statement::ImportDeclaration(import) => !import.import_kind.is_type(),
      declaration => !declaration.is_typescript_syntax(),
    });
  }
  let mut out = Sink {
    text: std::string::String::from("(program"),
    source,
    comments: parsed
      .program
      .comments
      .iter()
      .map(|comment| PrintedComment {
        start: comment.span.start,
        block: comment.is_block(),
        content: comment.content_span(),
      })
      .collect(),
    next: 0,
    mode,
  };
  for directive in &parsed.program.directives {
    out.push_str(" (directive ");
    out.push_str(&string(directive.directive.as_str()));
    out.push(')');
  }
  for statement in read_statements(&parsed.program.body) {
    out.comments_before(oxc::span::GetSpan::span(statement).start);
    out.push(' ');
    item(statement, &mut out);
  }
  out.comments_before(u32::MAX);
  out.push(')');
  std::result::Result::Ok(out.text)
}

/// The digest of `source` read as exactly ONE expression in `language`, as a component's markup holds one between
/// its braces, or why it is not one.
///
/// Two parses, because each alone admits too much. The strict one reads the text alone as an expression, so text
/// that is not one expression (`a)(b`) is refused; the second reads `(source)` as a program, which gives the
/// comments their places, and its one statement's expression is digested. A comment the walk does not place is
/// written at the end, so it shows as a difference, never as nothing.
pub fn expression_digest(
  source: &str,
  language: crate::language::Language,
) -> std::result::Result<std::string::String, crate::oracle_error::OracleError> {
  let allocator = oxc::allocator::Allocator::default();
  let options = oxc::parser::ParseOptions {
    preserve_parens: false,
    ..oxc::parser::ParseOptions::default()
  };
  let source_type = language.source_type(crate::source_kind::SourceKind::Module);
  let alone = oxc::parser::Parser::new(&allocator, source, source_type)
    .with_options(options)
    .parse_expression();
  if let std::result::Result::Err(diagnostics) = alone {
    return std::result::Result::Err(crate::oracle_error::OracleError::Parse {
      language,
      diagnostics: crate::describe::describe(&diagnostics),
    });
  }
  let wrapped = ["(", source, ")"].concat();
  let parsed = oxc::parser::Parser::new(&allocator, &wrapped, source_type)
    .with_options(options)
    .parse();
  if parsed.fatal_error || parsed.diagnostics.has_errors() {
    return std::result::Result::Err(crate::oracle_error::OracleError::Parse {
      language,
      diagnostics: crate::describe::describe(&parsed.diagnostics),
    });
  }
  let mut out = Sink {
    text: std::string::String::new(),
    source: &wrapped,
    comments: parsed
      .program
      .comments
      .iter()
      .map(|comment| PrintedComment {
        start: comment.span.start,
        block: comment.is_block(),
        content: comment.content_span(),
      })
      .collect(),
    next: 0,
    mode: crate::digest_mode::DigestMode::Full,
  };
  match (
    parsed.program.directives.is_empty(),
    parsed.program.body.as_slice(),
  ) {
    (true, [oxc::ast::ast::Statement::ExpressionStatement(statement)]) => {
      expr(&statement.expression, &mut out);
    }
    _ => out.push_str("(unsupported expression-text)"),
  }
  out.comments_before(u32::MAX);
  std::result::Result::Ok(out.text)
}

/// One comment of the parse: where it starts, whether it is a block comment, and the span of its text.
struct PrintedComment {
  start: u32,
  block: bool,
  content: oxc::span::Span,
}

/// The digest being written, with the comments of the parse that have not been written yet. A comment has
/// no node in oxc's tree, so it is written where it SITS: before the first statement that starts after it,
/// or at the end of the statement list that holds it.
struct Sink<'s> {
  text: std::string::String,
  source: &'s str,
  comments: std::vec::Vec<PrintedComment>,
  next: usize,
  mode: crate::digest_mode::DigestMode,
}

impl Sink<'_> {
  fn push(&mut self, ch: char) {
    self.text.push(ch);
  }

  fn push_str(&mut self, text: &str) {
    self.text.push_str(text);
  }

  /// ` (comment block|doc STR*)` for every comment not yet written that starts before `position`.
  fn comments_before(&mut self, position: u32) {
    while let std::option::Option::Some(comment) = self.comments.get(self.next) {
      if comment.start >= position {
        return;
      }
      let read = match comment.block {
        true => self
          .source
          .get(comment.content.start as usize..comment.content.end as usize)
          .and_then(crate::comment_text::comment_text),
        false => std::option::Option::None,
      };
      self.next += 1;
      match read {
        std::option::Option::Some((doc, lines)) => {
          self.text.push_str(match doc {
            true => " (comment doc",
            false => " (comment block",
          });
          for line in &lines {
            self.text.push(' ');
            self.text.push_str(&string(line));
          }
          self.text.push(')');
        }
        std::option::Option::None => self.text.push_str(" (unsupported comment)"),
      }
    }
  }
}

/// The statements the digest reads: all of `body`, or all but a LAST `export {};` when no other statement is an
/// import or an export. The printer writes that statement to keep a file a module: alone when the module is
/// empty, which is the empty program `(program)`, and last when the JavaScript projection erased every import
/// and export (a type import), as TypeScript's emit and oxc's strip do. Anywhere else (beside an import or an
/// export, or before another statement) it is not part of the grammar and is marked unsupported like any other
/// statement.
fn read_statements<'b, 'a>(
  body: &'b [oxc::ast::ast::Statement<'a>],
) -> &'b [oxc::ast::ast::Statement<'a>] {
  match body.split_last() {
    std::option::Option::Some((oxc::ast::ast::Statement::ExportNamedDeclaration(export), rest))
      if export.specifiers.is_empty()
        && export.export_kind.is_value()
        && !rest
          .iter()
          .any(oxc::ast::ast::Statement::is_module_declaration) =>
    {
      rest
    }
    _ => body,
  }
}

/// One top-level statement: an import, an export, the house IIFE, or (anything else) a statement.
fn item(statement: &oxc::ast::ast::Statement, out: &mut Sink<'_>) {
  match statement {
    oxc::ast::ast::Statement::ImportDeclaration(import) => {
      out.push_str("(import ");
      if import.import_kind.is_type() {
        out.push_str("type ");
      }
      out.push_str(&string_literal(&import.source));
      if let std::option::Option::Some(specifiers) = &import.specifiers {
        // A default or a namespace import that stands ALONE is its own form; mixed with other specifiers it
        // falls through to the list below and is marked unsupported there.
        match specifiers.as_slice() {
          [oxc::ast::ast::ImportDeclarationSpecifier::ImportDefaultSpecifier(only)] => {
            out.push_str(" (default ");
            out.push_str(only.local.name.as_str());
            out.push_str("))");
            return;
          }
          [oxc::ast::ast::ImportDeclarationSpecifier::ImportNamespaceSpecifier(only)] => {
            out.push_str(" (namespace ");
            out.push_str(only.local.name.as_str());
            out.push_str("))");
            return;
          }
          _ => {}
        }
        out.push_str(" (names");
        for specifier in specifiers {
          match specifier {
            // A `type` modifier on one name (`import { type A, b }`) is a form the printer never writes.
            oxc::ast::ast::ImportDeclarationSpecifier::ImportSpecifier(named)
              if named.import_kind.is_type() =>
            {
              out.push_str(" (unsupported type-specifier)");
            }
            oxc::ast::ast::ImportDeclarationSpecifier::ImportSpecifier(named) => {
              out.push_str(" (");
              out.push_str(&export_name(&named.imported));
              out.push(' ');
              out.push_str(named.local.name.as_str());
              out.push(')');
            }
            oxc::ast::ast::ImportDeclarationSpecifier::ImportDefaultSpecifier(_) => {
              out.push_str(" (unsupported default-import)");
            }
            oxc::ast::ast::ImportDeclarationSpecifier::ImportNamespaceSpecifier(_) => {
              out.push_str(" (unsupported namespace-import)");
            }
          }
        }
        out.push(')');
      }
      out.push(')');
    }
    oxc::ast::ast::Statement::ExportDefaultDeclaration(export) => {
      match export.declaration.as_expression() {
        std::option::Option::Some(value) => {
          out.push_str("(export default ");
          expr(value, out);
          out.push(')');
        }
        std::option::Option::None => out.push_str("(unsupported export-default-declaration)"),
      }
    }
    oxc::ast::ast::Statement::ExportDeclaration(export) => match &export.declaration {
      oxc::ast::ast::Declaration::VariableDeclaration(declaration) => {
        variable(declaration, "(export ", out);
      }
      oxc::ast::ast::Declaration::FunctionDeclaration(function) => {
        function_digest(function, "(export ", out);
      }
      oxc::ast::ast::Declaration::ClassDeclaration(class) => class_digest(class, "(export ", out),
      oxc::ast::ast::Declaration::TSInterfaceDeclaration(interface)
        if interface.type_parameters.is_none()
          && interface.extends.is_empty()
          && !interface.declare =>
      {
        out.push_str("(export interface ");
        out.push_str(interface.id.name.as_str());
        type_members(&interface.body.body, out);
        out.push(')');
      }
      oxc::ast::ast::Declaration::TSTypeAliasDeclaration(alias)
        if alias.type_parameters.is_none() && !alias.declare =>
      {
        out.push_str("(export type ");
        out.push_str(alias.id.name.as_str());
        out.push(' ');
        ty(&alias.type_annotation, out);
        out.push(')');
      }
      _ => out.push_str("(unsupported export-declaration)"),
    },
    oxc::ast::ast::Statement::ExpressionStatement(expression) => {
      match house_iife(&expression.expression) {
        std::option::Option::Some(body) => {
          out.push_str("(iife");
          statements(&body.statements, body.span.end, out);
          out.push(')');
        }
        std::option::Option::None => statement_digest(statement, out),
      }
    }
    other => statement_digest(other, out),
  }
}

/// The body of `(function () { ... })()`, when `expression` is exactly that.
pub(crate) fn house_iife<'a, 'b>(
  expression: &'b oxc::ast::ast::Expression<'a>,
) -> std::option::Option<&'b oxc::ast::ast::FunctionBody<'a>> {
  let oxc::ast::ast::Expression::CallExpression(call) = expression else {
    return std::option::Option::None;
  };
  if !call.arguments.is_empty() || call.optional {
    return std::option::Option::None;
  }
  let oxc::ast::ast::Expression::FunctionExpression(function) = &call.callee else {
    return std::option::Option::None;
  };
  let plain = function.id.is_none()
    && !function.generator
    && !function.r#async
    && function.params.items.is_empty()
    && function.params.rest.is_none();
  match (&function.body, plain) {
    (std::option::Option::Some(body), true) if body.directives.is_empty() => {
      std::option::Option::Some(body)
    }
    _ => std::option::Option::None,
  }
}

/// ` STMT` for each statement, each preceded by one space, with the comments that sit between them and
/// before `end`, the end of the list's own braces.
fn statements(list: &[oxc::ast::ast::Statement], end: u32, out: &mut Sink<'_>) {
  for statement in list {
    if out.mode == crate::digest_mode::DigestMode::Erased
      && matches!(
        statement,
        oxc::ast::ast::Statement::TSInterfaceDeclaration(_)
          | oxc::ast::ast::Statement::TSTypeAliasDeclaration(_)
      )
    {
      continue;
    }
    out.comments_before(oxc::span::GetSpan::span(statement).start);
    out.push(' ');
    statement_digest(statement, out);
  }
  out.comments_before(end);
}

/// One statement.
fn statement_digest(statement: &oxc::ast::ast::Statement, out: &mut Sink<'_>) {
  match statement {
    oxc::ast::ast::Statement::VariableDeclaration(declaration) if declaration.declare => {
      ambient_var(declaration, "(declare var ", out);
    }
    oxc::ast::ast::Statement::VariableDeclaration(declaration) => variable(declaration, "(", out),
    oxc::ast::ast::Statement::TSGlobalDeclaration(global)
      if global.declare && global.body.directives.is_empty() =>
    {
      out.push_str("(declare global");
      for inner in &global.body.body {
        out.push(' ');
        match inner {
          // Inside `declare global` the context is already ambient: the printer writes a bare `var`, and a
          // `declare` there is a TypeScript error, so it is not the same text.
          oxc::ast::ast::Statement::VariableDeclaration(declaration) if !declaration.declare => {
            ambient_var(declaration, "(var ", out);
          }
          _ => out.push_str("(unsupported ambient-statement)"),
        }
      }
      out.push(')');
    }
    oxc::ast::ast::Statement::FunctionDeclaration(function) => {
      function_digest(function, "(", out);
    }
    oxc::ast::ast::Statement::ExpressionStatement(expression) => {
      out.push_str("(expr ");
      expr(&expression.expression, out);
      out.push(')');
    }
    oxc::ast::ast::Statement::ReturnStatement(statement) => match &statement.argument {
      std::option::Option::Some(value) => {
        out.push_str("(return ");
        expr(value, out);
        out.push(')');
      }
      std::option::Option::None => out.push_str("(return)"),
    },
    oxc::ast::ast::Statement::BlockStatement(block) => {
      out.push_str("(block");
      statements(&block.body, block.span.end, out);
      out.push(')');
    }
    oxc::ast::ast::Statement::IfStatement(branch) => {
      out.push_str("(if ");
      expr(&branch.test, out);
      out.push_str(" (then");
      block_body(&branch.consequent, out);
      out.push(')');
      if let std::option::Option::Some(alternate) = &branch.alternate {
        out.push_str(" (else");
        block_body(alternate, out);
        out.push(')');
      }
      out.push(')');
    }
    oxc::ast::ast::Statement::ThrowStatement(thrown) => {
      out.push_str("(throw ");
      expr(&thrown.argument, out);
      out.push(')');
    }
    oxc::ast::ast::Statement::TryStatement(guarded) => {
      out.push_str("(try (block");
      statements(&guarded.block.body, guarded.block.span.end, out);
      out.push(')');
      if let std::option::Option::Some(clause) = &guarded.handler {
        out.push_str(" (catch");
        if let std::option::Option::Some(param) = &clause.param {
          out.push(' ');
          match plain_name(&param.pattern, param.type_annotation.is_some()) {
            std::option::Option::Some(name) => out.push_str(name),
            std::option::Option::None => out.push_str("(unsupported catch-parameter)"),
          }
        }
        statements(&clause.body.body, clause.body.span.end, out);
        out.push(')');
      }
      if let std::option::Option::Some(finalizer) = &guarded.finalizer {
        out.push_str(" (finally");
        statements(&finalizer.body, finalizer.span.end, out);
        out.push(')');
      }
      out.push(')');
    }
    oxc::ast::ast::Statement::ForOfStatement(each) => match for_of_item(each) {
      std::option::Option::Some(name) => {
        out.push_str("(forof ");
        out.push_str(name);
        out.push(' ');
        expr(&each.right, out);
        out.push_str(" (body");
        block_body(&each.body, out);
        out.push_str("))");
      }
      std::option::Option::None => out.push_str("(unsupported for-of-form)"),
    },
    oxc::ast::ast::Statement::WhileStatement(looped) => {
      out.push_str("(while ");
      expr(&looped.test, out);
      out.push_str(" (body");
      block_body(&looped.body, out);
      out.push_str("))");
    }
    oxc::ast::ast::Statement::BreakStatement(jump) => match jump.label {
      std::option::Option::None => out.push_str("(break)"),
      std::option::Option::Some(_) => out.push_str("(unsupported labelled-jump)"),
    },
    oxc::ast::ast::Statement::ContinueStatement(jump) => match jump.label {
      std::option::Option::None => out.push_str("(continue)"),
      std::option::Option::Some(_) => out.push_str("(unsupported labelled-jump)"),
    },
    oxc::ast::ast::Statement::SwitchStatement(choice) => {
      out.push_str("(switch ");
      expr(&choice.discriminant, out);
      for case in &choice.cases {
        match &case.test {
          std::option::Option::Some(test) => {
            out.push_str(" (case ");
            expr(test, out);
          }
          std::option::Option::None => out.push_str(" (default"),
        }
        out.push_str(" (body");
        match case.consequent.as_slice() {
          [oxc::ast::ast::Statement::BlockStatement(block)] => {
            statements(&block.body, block.span.end, out)
          }
          _ => out.push_str(" (unsupported case-form)"),
        }
        out.push_str("))");
      }
      out.push(')');
    }
    oxc::ast::ast::Statement::TSInterfaceDeclaration(interface)
      if interface.type_parameters.is_none()
        && interface.extends.is_empty()
        && !interface.declare =>
    {
      out.push_str("(interface ");
      out.push_str(interface.id.name.as_str());
      type_members(&interface.body.body, out);
      out.push(')');
    }
    oxc::ast::ast::Statement::TSTypeAliasDeclaration(alias)
      if alias.type_parameters.is_none() && !alias.declare =>
    {
      out.push_str("(type ");
      out.push_str(alias.id.name.as_str());
      out.push(' ');
      ty(&alias.type_annotation, out);
      out.push(')');
    }
    oxc::ast::ast::Statement::ClassDeclaration(class) => class_digest(class, "(", out),
    _ => out.push_str("(unsupported statement)"),
  }
}

/// `OPEN BIND)` for an ambient `var` of exactly one plain annotated name with no initialiser, the one form the
/// printer writes (`declare var NAME: TYPE;`, or `var NAME: TYPE;` inside `declare global`); else a marker.
fn ambient_var(declaration: &oxc::ast::ast::VariableDeclaration, open: &str, out: &mut Sink<'_>) {
  let one = match declaration.declarations.as_slice() {
    [one]
      if declaration.kind == oxc::ast::ast::VariableDeclarationKind::Var
        && one.init.is_none()
        && one.type_annotation.is_some()
        && std::matches!(one.id, oxc::ast::ast::BindingPattern::BindingIdentifier(_)) =>
    {
      one
    }
    _ => {
      out.push_str("(unsupported ambient-declaration)");
      return;
    }
  };
  out.push_str(open);
  binding(&one.id, one.type_annotation.as_deref(), out);
  out.push(')');
}

/// The name a pattern binds when it is one plain identifier with no annotation.
fn plain_name<'a>(
  pattern: &'a oxc::ast::ast::BindingPattern<'a>,
  annotated: bool,
) -> std::option::Option<&'a str> {
  match pattern {
    oxc::ast::ast::BindingPattern::BindingIdentifier(identifier) if !annotated => {
      std::option::Option::Some(identifier.name.as_str())
    }
    _ => std::option::Option::None,
  }
}

/// The name a `for`..`of` binds when its head is `const NAME of`, with no `await`, one declarator, no
/// annotation and no initialiser: the one head the printer writes.
fn for_of_item<'a>(each: &'a oxc::ast::ast::ForOfStatement<'a>) -> std::option::Option<&'a str> {
  let oxc::ast::ast::ForStatementLeft::VariableDeclaration(declaration) = &each.left else {
    return std::option::Option::None;
  };
  let [one] = declaration.declarations.as_slice() else {
    return std::option::Option::None;
  };
  let plain = !each.r#await
    && declaration.kind == oxc::ast::ast::VariableDeclarationKind::Const
    && one.init.is_none();
  match plain {
    true => plain_name(&one.id, one.type_annotation.is_some()),
    false => std::option::Option::None,
  }
}

/// The statements of `statement` when it is a block, else a marker (the printer only prints blocks).
fn block_body(statement: &oxc::ast::ast::Statement, out: &mut Sink<'_>) {
  match statement {
    oxc::ast::ast::Statement::BlockStatement(block) => statements(&block.body, block.span.end, out),
    _ => out.push_str(" (unsupported non-block-branch)"),
  }
}

/// `OPEN const BIND EXPR)` / `OPEN let BIND [EXPR])` for a declaration of exactly one `const` or `let`
/// binding, where `OPEN` is `(` for a statement and `(export ` for an export.
fn variable(declaration: &oxc::ast::ast::VariableDeclaration, open: &str, out: &mut Sink<'_>) {
  let word = match declaration.kind {
    oxc::ast::ast::VariableDeclarationKind::Const => "const",
    oxc::ast::ast::VariableDeclarationKind::Let => "let",
    _ => {
      out.push_str("(unsupported declaration-kind)");
      return;
    }
  };
  let [one] = declaration.declarations.as_slice() else {
    out.push_str("(unsupported multiple-declarators)");
    return;
  };
  out.push_str(open);
  out.push_str(word);
  out.push(' ');
  let annotation = one
    .type_annotation
    .as_deref()
    .filter(|_| out.mode == crate::digest_mode::DigestMode::Full);
  match &one.id {
    oxc::ast::ast::BindingPattern::ObjectPattern(_)
    | oxc::ast::ast::BindingPattern::ArrayPattern(_) => {
      out.push_str("(destructure ");
      pattern_digest(&one.id, out);
      if let std::option::Option::Some(annotation) = annotation {
        out.push(' ');
        ty(&annotation.type_annotation, out);
      }
      out.push(')');
    }
    _ => binding(&one.id, annotation, out),
  }
  if let std::option::Option::Some(init) = &one.init {
    out.push(' ');
    expr(init, out);
  }
  out.push(')');
}

/// `(bind NAME)`, `(object (prop KEY TARGET [(default EXPR)])* [(rest NAME)])` or `(array ELEM* [(rest NAME)])`:
/// one place of a destructuring declaration. A key the printer never writes (computed, a string, a number) is
/// `(unsupported pattern-key)`, and a rest that is itself a pattern `(unsupported pattern-rest)`. A default is read
/// where it stands, on the place it belongs to.
fn pattern_digest(pattern: &oxc::ast::ast::BindingPattern, out: &mut Sink<'_>) {
  match pattern {
    oxc::ast::ast::BindingPattern::BindingIdentifier(identifier) => {
      out.push_str("(bind ");
      out.push_str(identifier.name.as_str());
      out.push(')');
    }
    oxc::ast::ast::BindingPattern::ObjectPattern(object) => {
      out.push_str("(object");
      for property in &object.properties {
        match (&property.key, property.computed) {
          (oxc::ast::ast::PropertyKey::StaticIdentifier(key), false) => {
            out.push_str(" (prop ");
            out.push_str(key.name.as_str());
            out.push(' ');
            place_digest(&property.value, out);
            out.push(')');
          }
          _ => out.push_str(" (unsupported pattern-key)"),
        }
      }
      rest_digest(object.rest.as_deref(), out);
      out.push(')');
    }
    oxc::ast::ast::BindingPattern::ArrayPattern(array) => {
      out.push_str("(array");
      for element in &array.elements {
        match element {
          std::option::Option::Some(element) => {
            out.push_str(" (elem ");
            place_digest(element, out);
            out.push(')');
          }
          std::option::Option::None => out.push_str(" (hole)"),
        }
      }
      rest_digest(array.rest.as_deref(), out);
      out.push(')');
    }
    oxc::ast::ast::BindingPattern::AssignmentPattern(_) => {
      out.push_str("(unsupported pattern-default)")
    }
  }
}

/// `TARGET [(default EXPR)]`: a place of a pattern, its default split off.
fn place_digest(place: &oxc::ast::ast::BindingPattern, out: &mut Sink<'_>) {
  match place {
    oxc::ast::ast::BindingPattern::AssignmentPattern(defaulted) => {
      pattern_digest(&defaulted.left, out);
      out.push_str(" (default ");
      expr(&defaulted.right, out);
      out.push(')');
    }
    _ => pattern_digest(place, out),
  }
}

/// ` (rest NAME)` for a rest that is a name.
fn rest_digest(rest: std::option::Option<&oxc::ast::ast::BindingRestElement>, out: &mut Sink<'_>) {
  match rest.map(|rest| &rest.argument) {
    std::option::Option::Some(oxc::ast::ast::BindingPattern::BindingIdentifier(name)) => {
      out.push_str(" (rest ");
      out.push_str(name.name.as_str());
      out.push(')');
    }
    std::option::Option::Some(_) => out.push_str(" (unsupported pattern-rest)"),
    std::option::Option::None => {}
  }
}

/// `(bind NAME [TYPE])`.
fn binding(
  pattern: &oxc::ast::ast::BindingPattern,
  annotation: std::option::Option<&oxc::ast::ast::TSTypeAnnotation>,
  out: &mut Sink<'_>,
) {
  match pattern {
    oxc::ast::ast::BindingPattern::BindingIdentifier(identifier) => {
      out.push_str("(bind ");
      out.push_str(identifier.name.as_str());
      if let std::option::Option::Some(annotation) = annotation {
        out.push(' ');
        ty(&annotation.type_annotation, out);
      }
      out.push(')');
    }
    _ => out.push_str("(unsupported destructuring)"),
  }
}

/// One expression.
fn expr(expression: &oxc::ast::ast::Expression, out: &mut Sink<'_>) {
  match expression {
    oxc::ast::ast::Expression::StringLiteral(literal) => {
      out.push_str("(str ");
      out.push_str(&string_literal(literal));
      out.push(')');
    }
    oxc::ast::ast::Expression::NumericLiteral(literal) => {
      out.push_str("(num ");
      out.push_str(&num(literal.value));
      out.push(')');
    }
    oxc::ast::ast::Expression::BooleanLiteral(literal) => {
      out.push_str(if literal.value {
        "(bool true)"
      } else {
        "(bool false)"
      });
    }
    oxc::ast::ast::Expression::NullLiteral(_) => out.push_str("(null)"),
    oxc::ast::ast::Expression::Identifier(identifier) => match identifier.name.as_str() {
      "NaN" => out.push_str("(num NaN)"),
      "Infinity" => {
        out.push_str("(num ");
        out.push_str(&num(f64::INFINITY));
        out.push(')');
      }
      name => {
        out.push_str("(name ");
        out.push_str(name);
        out.push(')');
      }
    },
    oxc::ast::ast::Expression::StaticMemberExpression(access) => member_digest(access, out),
    oxc::ast::ast::Expression::ComputedMemberExpression(access) => index_digest(access, out),
    oxc::ast::ast::Expression::CallExpression(call) => call_digest(call, out),
    oxc::ast::ast::Expression::ThisExpression(_) => out.push_str("(this)"),
    oxc::ast::ast::Expression::TSAsExpression(assertion)
      if out.mode == crate::digest_mode::DigestMode::Erased =>
    {
      expr(&assertion.expression, out);
    }
    oxc::ast::ast::Expression::TSAsExpression(assertion) => {
      out.push_str("(as ");
      expr(&assertion.expression, out);
      out.push(' ');
      ty(&assertion.type_annotation, out);
      out.push(')');
    }
    // An optional chain: `(chain X)` around the member or call that ends it. A link inside it that is
    // optional is `optmember` or `optcall`. The wrapper is what tells `a?.b.c` (one chain) from `(a?.b).c` (a
    // member of one).
    oxc::ast::ast::Expression::ChainExpression(chain) => {
      out.push_str("(chain ");
      match &chain.expression {
        oxc::ast::ast::ChainElement::StaticMemberExpression(access) => member_digest(access, out),
        oxc::ast::ast::ChainElement::ComputedMemberExpression(access) => index_digest(access, out),
        oxc::ast::ast::ChainElement::CallExpression(call) => call_digest(call, out),
        _ => out.push_str("(unsupported chain-element)"),
      }
      out.push(')');
    }
    oxc::ast::ast::Expression::ArrowFunctionExpression(arrow) => arrow_digest(arrow, out),
    oxc::ast::ast::Expression::AssignmentExpression(assignment) => {
      if assignment.operator != oxc::ast::ast::AssignmentOperator::Assign {
        out.push_str("(unsupported compound-assignment)");
        return;
      }
      out.push_str("(assign ");
      target(&assignment.left, out);
      out.push(' ');
      expr(&assignment.right, out);
      out.push(')');
    }
    oxc::ast::ast::Expression::ConditionalExpression(conditional) => {
      out.push_str("(cond ");
      expr(&conditional.test, out);
      out.push(' ');
      expr(&conditional.consequent, out);
      out.push(' ');
      expr(&conditional.alternate, out);
      out.push(')');
    }
    oxc::ast::ast::Expression::UnaryExpression(unary) => unary_digest(unary, out),
    oxc::ast::ast::Expression::TemplateLiteral(template) => template_digest(template, out),
    oxc::ast::ast::Expression::AwaitExpression(awaited) => {
      out.push_str("(await ");
      expr(&awaited.argument, out);
      out.push(')');
    }
    oxc::ast::ast::Expression::BinaryExpression(binary) => {
      let word = match binary.operator {
        oxc::ast::ast::BinaryOperator::StrictEquality => "eq",
        oxc::ast::ast::BinaryOperator::StrictInequality => "ne",
        oxc::ast::ast::BinaryOperator::Instanceof => "instanceof",
        oxc::ast::ast::BinaryOperator::Addition => "add",
        oxc::ast::ast::BinaryOperator::GreaterThan => "gt",
        oxc::ast::ast::BinaryOperator::Subtraction => "sub",
        oxc::ast::ast::BinaryOperator::Multiplication => "mul",
        oxc::ast::ast::BinaryOperator::Division => "div",
        oxc::ast::ast::BinaryOperator::Remainder => "rem",
        oxc::ast::ast::BinaryOperator::LessThan => "lt",
        oxc::ast::ast::BinaryOperator::LessEqualThan => "le",
        oxc::ast::ast::BinaryOperator::GreaterEqualThan => "ge",
        oxc::ast::ast::BinaryOperator::Exponential => "pow",
        oxc::ast::ast::BinaryOperator::In => "in",
        _ => {
          out.push_str("(unsupported binary-operator)");
          return;
        }
      };
      out.push_str("(binary ");
      out.push_str(word);
      out.push(' ');
      expr(&binary.left, out);
      out.push(' ');
      expr(&binary.right, out);
      out.push(')');
    }
    oxc::ast::ast::Expression::LogicalExpression(logical) => {
      let word = match logical.operator {
        oxc::ast::ast::LogicalOperator::And => "and",
        oxc::ast::ast::LogicalOperator::Or => "or",
        oxc::ast::ast::LogicalOperator::Coalesce => "coalesce",
      };
      out.push_str("(binary ");
      out.push_str(word);
      out.push(' ');
      expr(&logical.left, out);
      out.push(' ');
      expr(&logical.right, out);
      out.push(')');
    }
    oxc::ast::ast::Expression::ObjectExpression(object) => {
      out.push_str("(object");
      for property in &object.properties {
        out.push(' ');
        entry(property, out);
      }
      out.push(')');
    }
    oxc::ast::ast::Expression::ParenthesizedExpression(inner) => expr(&inner.expression, out),
    oxc::ast::ast::Expression::NewExpression(construct) => construct_digest(construct, out),
    oxc::ast::ast::Expression::ArrayExpression(array) => array_digest(array, out),
    // A dynamic import: `(dynimport EXPR)`. Import options and a phase are marked, never skipped.
    oxc::ast::ast::Expression::ImportExpression(load)
      if load.options.is_none() && load.phase.is_none() =>
    {
      out.push_str("(dynimport ");
      expr(&load.source, out);
      out.push(')');
    }
    // A regular-expression literal: `(regex STR STR)`, its pattern text and its flags.
    oxc::ast::ast::Expression::RegExpLiteral(literal) => {
      out.push_str("(regex ");
      out.push_str(&string(literal.regex.pattern.text.as_str()));
      out.push(' ');
      out.push_str(&string(&literal.regex.flags.to_string()));
      out.push(')');
    }
    _ => out.push_str("(unsupported expression)"),
  }
}

/// A `new` expression: `(new CALLEE ARG*)`. Type arguments are marked, never skipped.
fn construct_digest(construct: &oxc::ast::ast::NewExpression, out: &mut Sink<'_>) {
  if construct.type_arguments.is_some() {
    out.push_str("(unsupported type-arguments)");
    return;
  }
  out.push_str("(new ");
  expr(&construct.callee, out);
  for argument in &construct.arguments {
    out.push(' ');
    argument_digest(argument, out);
  }
  out.push(')');
}

/// One argument of a call or a `new`: `EXPR`, or `(spread EXPR)` for `...EXPR`.
fn argument_digest(argument: &oxc::ast::ast::Argument, out: &mut Sink<'_>) {
  if let oxc::ast::ast::Argument::SpreadElement(spread) = argument {
    spread_digest(spread, out);
    return;
  }
  match argument.as_expression() {
    std::option::Option::Some(value) => expr(value, out),
    std::option::Option::None => out.push_str("(unsupported argument)"),
  }
}

/// `(spread EXPR)`, for `...EXPR` among the arguments of a call or a `new`, or the items of an array.
fn spread_digest(spread: &oxc::ast::ast::SpreadElement, out: &mut Sink<'_>) {
  out.push_str("(spread ");
  expr(&spread.argument, out);
  out.push(')');
}

/// An array literal: `(array ARG*)`. A hole is marked, never skipped.
fn array_digest(array: &oxc::ast::ast::ArrayExpression, out: &mut Sink<'_>) {
  out.push_str("(array");
  for element in &array.elements {
    out.push(' ');
    match element {
      oxc::ast::ast::ArrayExpressionElement::SpreadElement(spread) => spread_digest(spread, out),
      oxc::ast::ast::ArrayExpressionElement::Elision(_) => {
        out.push_str("(unsupported array-hole)");
      }
      other => match other.as_expression() {
        std::option::Option::Some(value) => expr(value, out),
        std::option::Option::None => out.push_str("(unsupported array-element)"),
      },
    }
  }
  out.push(')');
}

/// A unary expression: `!`, `typeof`, the minus of a bare numeric literal (a negative number), or any other minus,
/// `(unary neg EXPR)`. Parentheses have no node, so `-(1)` is `-1`, the negative number; `- -1` is a negation.
fn unary_digest(unary: &oxc::ast::ast::UnaryExpression, out: &mut Sink<'_>) {
  match unary.operator {
    oxc::ast::ast::UnaryOperator::LogicalNot => {
      out.push_str("(unary not ");
      expr(&unary.argument, out);
      out.push(')');
    }
    oxc::ast::ast::UnaryOperator::Typeof => {
      out.push_str("(unary typeof ");
      expr(&unary.argument, out);
      out.push(')');
    }
    oxc::ast::ast::UnaryOperator::UnaryNegation => {
      match negated_number(if out.mode == crate::digest_mode::DigestMode::Erased {
        unary.argument.get_inner_expression()
      } else {
        &unary.argument
      }) {
        std::option::Option::Some(value) => {
          out.push_str("(num ");
          out.push_str(&num(-value));
          out.push(')');
        }
        std::option::Option::None => {
          out.push_str("(unary neg ");
          expr(&unary.argument, out);
          out.push(')');
        }
      }
    }
    _ => out.push_str("(unsupported unary-operator)"),
  }
}

/// The value of a numeric literal or of the global read `Infinity`, if `expression` is one.
fn negated_number(expression: &oxc::ast::ast::Expression) -> std::option::Option<f64> {
  match expression {
    oxc::ast::ast::Expression::NumericLiteral(literal) => std::option::Option::Some(literal.value),
    oxc::ast::ast::Expression::Identifier(identifier) if identifier.name == "Infinity" => {
      std::option::Option::Some(f64::INFINITY)
    }
    _ => std::option::Option::None,
  }
}

/// An assignment target as the expression it is.
fn target(target: &oxc::ast::ast::AssignmentTarget, out: &mut Sink<'_>) {
  match target {
    oxc::ast::ast::AssignmentTarget::AssignmentTargetIdentifier(identifier) => {
      out.push_str("(name ");
      out.push_str(identifier.name.as_str());
      out.push(')');
    }
    oxc::ast::ast::AssignmentTarget::StaticMemberExpression(access) => {
      out.push_str("(member ");
      expr(&access.object, out);
      out.push(' ');
      out.push_str(access.property.name.as_str());
      out.push(')');
    }
    oxc::ast::ast::AssignmentTarget::ComputedMemberExpression(access) => index_digest(access, out),
    _ => out.push_str("(unsupported assignment-target)"),
  }
}

/// `(template STR (EXPR STR)+)`: the COOKED text of each part, a hole between each two. A template with no hole
/// is outside the grammar (the generator writes a string for one), and so is a part with no cooked value.
fn template_digest(template: &oxc::ast::ast::TemplateLiteral, out: &mut Sink<'_>) {
  if template.expressions.is_empty() {
    out.push_str("(unsupported expression)");
    return;
  }
  let cooked: std::option::Option<std::vec::Vec<&str>> = template
    .quasis
    .iter()
    .map(|part| part.value.cooked.as_ref().and_then(|text| text.as_str()))
    .collect();
  let (std::option::Option::Some(texts), true) = (
    cooked,
    template.quasis.len() == template.expressions.len() + 1,
  ) else {
    out.push_str("(unsupported template-part)");
    return;
  };
  out.push_str("(template ");
  out.push_str(&string(texts[0]));
  for (value, after) in template.expressions.iter().zip(&texts[1..]) {
    out.push(' ');
    expr(value, out);
    out.push(' ');
    out.push_str(&string(after));
  }
  out.push(')');
}

/// `(member EXPR NAME)`, or `(optmember EXPR NAME)` for an optional link `EXPR?.NAME`.
fn member_digest(access: &oxc::ast::ast::StaticMemberExpression, out: &mut Sink<'_>) {
  out.push_str(match access.optional {
    true => "(optmember ",
    false => "(member ",
  });
  expr(&access.object, out);
  out.push(' ');
  out.push_str(access.property.name.as_str());
  out.push(')');
}

/// `(index EXPR KEY)` for `object[key]`: a string or a number literal key (the untyped model's), or a key computed
/// at run time (the typed layer's, `a[i]`), digested as the expression it is. An optional index (`a?.[k]`) is
/// `(optindex EXPR KEY)`, a link of its chain, as `optmember` is.
fn index_digest(access: &oxc::ast::ast::ComputedMemberExpression, out: &mut Sink<'_>) {
  out.push_str(match access.optional {
    true => "(optindex ",
    false => "(index ",
  });
  expr(&access.object, out);
  out.push(' ');
  expr(&access.expression, out);
  out.push(')');
}

/// `(call EXPR EXPR*)`, or `(optcall EXPR EXPR*)` for an optional call `EXPR?.(...)`, a link of its chain.
fn call_digest(call: &oxc::ast::ast::CallExpression, out: &mut Sink<'_>) {
  if call.type_arguments.is_some() {
    out.push_str("(unsupported call-type-arguments)");
    return;
  }
  // `super(…)`, the call that opens a derived class's constructor, is `(super EXPR*)`: `super` alone is no value.
  match &call.callee {
    oxc::ast::ast::Expression::Super(_) => out.push_str("(super"),
    callee => {
      out.push_str(match call.optional {
        true => "(optcall ",
        false => "(call ",
      });
      expr(callee, out);
    }
  }
  for argument in &call.arguments {
    out.push(' ');
    argument_digest(argument, out);
  }
  out.push(')');
}

/// An arrow function with a block body; one whose body is an expression is `value_arrow_digest`'s.
fn arrow_digest(arrow: &oxc::ast::ast::ArrowFunctionExpression, out: &mut Sink<'_>) {
  let oxc::ast::ast::ArrowFunctionBody::FunctionBody(body) = &arrow.body else {
    value_arrow_digest(arrow, out);
    return;
  };
  if arrow.type_parameters.is_some() || arrow.params.rest.is_some() {
    out.push_str("(unsupported arrow-form)");
    return;
  }
  out.push_str(match arrow.r#async {
    true => "(asyncarrow",
    false => "(arrow",
  });
  signature(&arrow.params, arrow.return_type.as_deref(), body, out);
  out.push(')');
}

/// `(valuearrow (params BIND*) [(returns TYPE)] EXPR)`: an arrow whose body is one expression, which the model
/// builds as a value arrow. An async arrow has its own tag. Type and rest parameters remain unsupported.
fn value_arrow_digest(arrow: &oxc::ast::ast::ArrowFunctionExpression, out: &mut Sink<'_>) {
  match arrow.body.as_expression() {
    std::option::Option::Some(value)
      if arrow.type_parameters.is_none() && arrow.params.rest.is_none() =>
    {
      out.push_str(if arrow.r#async {
        "(asyncvaluearrow"
      } else {
        "(valuearrow"
      });
      parameters(&arrow.params, arrow.return_type.as_deref(), out);
      out.push(' ');
      expr(value, out);
      out.push(')');
    }
    _ => out.push_str("(unsupported expression-bodied-arrow)"),
  }
}

/// ` (params BIND*) [(returns TYPE)]`: what every arrow and a function declaration share.
fn parameters(
  params: &oxc::ast::ast::FormalParameters,
  returns: std::option::Option<&oxc::ast::ast::TSTypeAnnotation>,
  out: &mut Sink<'_>,
) {
  out.push_str(" (params");
  for parameter in &params.items {
    out.push(' ');
    if parameter.initializer.is_some() || parameter.optional {
      out.push_str("(unsupported parameter-form)");
    } else {
      binding(
        &parameter.pattern,
        parameter
          .type_annotation
          .as_deref()
          .filter(|_| out.mode == crate::digest_mode::DigestMode::Full),
        out,
      );
    }
  }
  out.push(')');
  let returns = returns.filter(|_| out.mode == crate::digest_mode::DigestMode::Full);
  if let std::option::Option::Some(returns) = returns {
    out.push_str(" (returns ");
    ty(&returns.type_annotation, out);
    out.push(')');
  }
}

/// ` (params BIND*) [(returns TYPE)] (body STMT*)`: what a block-bodied arrow and a function declaration share.
fn signature(
  params: &oxc::ast::ast::FormalParameters,
  returns: std::option::Option<&oxc::ast::ast::TSTypeAnnotation>,
  body: &oxc::ast::ast::FunctionBody,
  out: &mut Sink<'_>,
) {
  parameters(params, returns, out);
  out.push_str(" (body");
  statements(&body.statements, body.span.end, out);
  out.push(')');
}

/// `OPEN [async ]function NAME (params BIND*) [(returns TYPE)] (body STMT*))` for a function declaration, where
/// `OPEN` is `(` for a statement and `(export ` for an export.
fn function_digest(function: &oxc::ast::ast::Function, open: &str, out: &mut Sink<'_>) {
  let plain = !function.generator
    && !function.declare
    && function.type_parameters.is_none()
    && function.this_param.is_none()
    && function.params.rest.is_none();
  match (&function.id, &function.body, plain) {
    (std::option::Option::Some(name), std::option::Option::Some(body), true)
      if body.directives.is_empty() =>
    {
      out.push_str(open);
      if function.r#async {
        out.push_str("async ");
      }
      out.push_str("function ");
      out.push_str(name.name.as_str());
      signature(&function.params, function.return_type.as_deref(), body, out);
      out.push(')');
    }
    _ => out.push_str("(unsupported function-form)"),
  }
}

/// `OPEN class NAME [(extends EXPR)] MEMBER*)` for a class declaration, where `OPEN` is `(` for a statement and
/// `(export ` for an export, in the one form the printer writes: no
/// decorator, type parameter, `implements`, `abstract` or `declare`, and a base without type arguments; any
/// other class is `(unsupported class-form)`. Each member is read in source order (`class_member`).
fn class_digest(class: &oxc::ast::ast::Class, open: &str, out: &mut Sink<'_>) {
  let plain = class.decorators.is_empty()
    && class.type_parameters.is_none()
    && class.implements.is_empty()
    && !class.r#abstract
    && !class.declare
    && class
      .heritage
      .as_ref()
      .is_none_or(|heritage| heritage.type_arguments.is_none());
  let std::option::Option::Some(name) = class.id.as_ref().filter(|_| plain) else {
    out.push_str("(unsupported class-form)");
    return;
  };
  out.push_str(open);
  out.push_str("class ");
  out.push_str(name.name.as_str());
  if let std::option::Option::Some(heritage) = &class.heritage {
    out.push_str(" (extends ");
    expr(&heritage.expression, out);
    out.push(')');
  }
  for member in &class.body.body {
    out.push(' ');
    class_member(member, out);
  }
  out.push(')');
}

/// One class member: `(field [static] NAME [TYPE] [(init EXPR)])`, `(constructor (params BIND*) (body STMT*))`
/// `(method [static] [async] NAME (params BIND*) [(returns TYPE)] (body STMT*))`, or `(static-block STMT*)`. A member with a computed
/// or private name, a decorator, a TypeScript modifier (`declare`, `override`, `readonly`, an accessibility,
/// `?`, `!`, `abstract`), a getter, a setter, a generator or an index signature is
/// `(unsupported class-member)`.
fn class_member(member: &oxc::ast::ast::ClassElement, out: &mut Sink<'_>) {
  match member {
    oxc::ast::ast::ClassElement::PropertyDefinition(field) => {
      let plain = field.r#type == oxc::ast::ast::PropertyDefinitionType::PropertyDefinition
        && field.decorators.is_empty()
        && !field.computed
        && !field.declare
        && !field.r#override
        && !field.optional
        && !field.definite
        && !field.readonly
        && field.accessibility.is_none();
      match (&field.key, plain) {
        (oxc::ast::ast::PropertyKey::StaticIdentifier(name), true) => {
          out.push_str("(field ");
          if field.r#static {
            out.push_str("static ");
          }
          out.push_str(name.name.as_str());
          let typed = out.mode == crate::digest_mode::DigestMode::Full;
          if typed && let Some(annotation) = &field.type_annotation {
            out.push(' ');
            ty(&annotation.type_annotation, out);
          }
          if let std::option::Option::Some(value) = &field.value {
            out.push_str(" (init ");
            expr(value, out);
            out.push(')');
          }
          out.push(')');
        }
        _ => out.push_str("(unsupported class-member)"),
      }
    }
    oxc::ast::ast::ClassElement::MethodDefinition(method) => {
      let function = &method.value;
      let plain = method.r#type == oxc::ast::ast::MethodDefinitionType::MethodDefinition
        && method.decorators.is_empty()
        && !method.computed
        && !method.r#override
        && !method.optional
        && method.accessibility.is_none()
        && !function.generator
        && function.type_parameters.is_none()
        && function.this_param.is_none()
        && function.params.rest.is_none();
      match (&method.key, &function.body, method.kind, plain) {
        (
          oxc::ast::ast::PropertyKey::StaticIdentifier(_),
          std::option::Option::Some(body),
          oxc::ast::ast::MethodDefinitionKind::Constructor,
          true,
        ) if body.directives.is_empty() => {
          out.push_str("(constructor");
          signature(&function.params, function.return_type.as_deref(), body, out);
          out.push(')');
        }
        (
          oxc::ast::ast::PropertyKey::StaticIdentifier(name),
          std::option::Option::Some(body),
          oxc::ast::ast::MethodDefinitionKind::Method,
          true,
        ) if body.directives.is_empty() => {
          out.push_str("(method ");
          if method.r#static {
            out.push_str("static ");
          }
          if function.r#async {
            out.push_str("async ");
          }
          out.push_str(name.name.as_str());
          signature(&function.params, function.return_type.as_deref(), body, out);
          out.push(')');
        }
        _ => out.push_str("(unsupported class-member)"),
      }
    }
    oxc::ast::ast::ClassElement::StaticBlock(block) => {
      out.push_str("(static-block");
      statements(&block.body, block.span.end, out);
      out.push(')');
    }
    _ => out.push_str("(unsupported class-member)"),
  }
}

/// One object-literal entry.
fn entry(property: &oxc::ast::ast::ObjectPropertyKind, out: &mut Sink<'_>) {
  let property = match property {
    oxc::ast::ast::ObjectPropertyKind::ObjectProperty(property) => property,
    oxc::ast::ast::ObjectPropertyKind::SpreadProperty(spread) => {
      spread_digest(spread, out);
      return;
    }
  };
  if property.kind != oxc::ast::ast::PropertyKind::Init || property.method || property.shorthand {
    out.push_str("(unsupported property-form)");
    return;
  }
  match (&property.key, property.computed) {
    (oxc::ast::ast::PropertyKey::StaticIdentifier(name), false) => {
      out.push_str("(entry ");
      out.push_str(&string(name.name.as_str()));
    }
    (oxc::ast::ast::PropertyKey::StringLiteral(text), false) => {
      out.push_str("(entry ");
      out.push_str(&string_literal(text));
    }
    (key, true) if let std::option::Option::Some(key) = key.as_expression() => {
      out.push_str("(computed ");
      expr(key, out);
    }
    _ => {
      out.push_str("(unsupported property-form)");
      return;
    }
  }
  out.push(' ');
  expr(&property.value, out);
  out.push(')');
}

/// One type; a union is flattened through nested unions and parentheses.
fn ty(annotation: &oxc::ast::ast::TSType, out: &mut Sink<'_>) {
  match annotation {
    oxc::ast::ast::TSType::TSVoidKeyword(_) => out.push_str("(ty void)"),
    oxc::ast::ast::TSType::TSNullKeyword(_) => out.push_str("(ty null)"),
    oxc::ast::ast::TSType::TSStringKeyword(_) => out.push_str("(ty string)"),
    oxc::ast::ast::TSType::TSNumberKeyword(_) => out.push_str("(ty number)"),
    oxc::ast::ast::TSType::TSBooleanKeyword(_) => out.push_str("(ty boolean)"),
    oxc::ast::ast::TSType::TSUndefinedKeyword(_) => out.push_str("(ty undefined)"),
    oxc::ast::ast::TSType::TSUnknownKeyword(_) => out.push_str("(ty unknown)"),
    oxc::ast::ast::TSType::TSAnyKeyword(_) => out.push_str("(ty any)"),
    oxc::ast::ast::TSType::TSFunctionType(function) => function_type(function, out),
    oxc::ast::ast::TSType::TSTypeLiteral(literal) => type_literal(literal, out),
    oxc::ast::ast::TSType::TSLiteralType(literal) => match &literal.literal {
      oxc::ast::ast::TSLiteral::StringLiteral(text) => {
        out.push_str("(ty literal ");
        out.push_str(&string_literal(text));
        out.push(')');
      }
      oxc::ast::ast::TSLiteral::BooleanLiteral(value) => {
        out.push_str(if value.value {
          "(ty literal true)"
        } else {
          "(ty literal false)"
        });
      }
      _ => out.push_str("(unsupported literal-type)"),
    },
    oxc::ast::ast::TSType::TSArrayType(array) => {
      out.push_str("(ty array ");
      ty(&array.element_type, out);
      out.push(')');
    }
    oxc::ast::ast::TSType::TSTypeOperatorType(operator)
      if std::matches!(
        operator.operator,
        oxc::ast::ast::TSTypeOperatorOperator::Readonly
      ) =>
    {
      match &operator.type_annotation {
        oxc::ast::ast::TSType::TSArrayType(array) => {
          out.push_str("(ty readonlyarray ");
          ty(&array.element_type, out);
          out.push(')');
        }
        _ => out.push_str("(unsupported readonly-type)"),
      }
    }
    oxc::ast::ast::TSType::TSTypeReference(reference) => match &reference.type_name {
      oxc::ast::ast::TSTypeName::IdentifierReference(name)
        if reference.type_arguments.is_none() =>
      {
        out.push_str("(ty name ");
        out.push_str(name.name.as_str());
        out.push(')');
      }
      oxc::ast::ast::TSTypeName::IdentifierReference(name) => {
        let arguments = reference
          .type_arguments
          .as_ref()
          .map_or(&[][..], |list| list.params.as_slice());
        match (name.name.as_str(), arguments) {
          ("Promise", [value]) => {
            out.push_str("(ty promise ");
            ty(value, out);
            out.push(')');
          }
          ("Record", [oxc::ast::ast::TSType::TSStringKeyword(_), value]) => {
            out.push_str("(ty record ");
            ty(value, out);
            out.push(')');
          }
          ("NodeListOf", [value]) => {
            out.push_str("(ty nodelist ");
            ty(value, out);
            out.push(')');
          }
          // The four the model spells with their own variants (`Array` as `T[]`): any other use of them is
          // outside the grammar, never a generic.
          ("Promise" | "Record" | "NodeListOf" | "Array", _) => {
            out.push_str("(unsupported type-reference)")
          }
          // `ReadonlyArray` is reserved as `Array` is: the model spells it `readonly T[]`.
          ("ReadonlyArray", _) => out.push_str("(unsupported type-reference)"),
          (generic, arguments) => {
            out.push_str("(ty generic ");
            out.push_str(generic);
            for argument in arguments {
              out.push(' ');
              ty(argument, out);
            }
            out.push(')');
          }
        }
      }
      oxc::ast::ast::TSTypeName::QualifiedName(name) if reference.type_arguments.is_none() => {
        out.push_str("(ty qualified");
        qualified_name(name, out);
        out.push(')');
      }
      _ => out.push_str("(unsupported type-reference)"),
    },
    oxc::ast::ast::TSType::TSUnionType(_) | oxc::ast::ast::TSType::TSParenthesizedType(_) => {
      let mut members = std::vec::Vec::new();
      flatten(annotation, &mut members);
      if let [only] = members.as_slice() {
        ty(only, out);
        return;
      }
      out.push_str("(ty union");
      for member in members {
        out.push(' ');
        ty(member, out);
      }
      out.push(')');
    }
    oxc::ast::ast::TSType::TSImportType(imported) => match &imported.qualifier {
      std::option::Option::Some(oxc::ast::ast::TSImportTypeQualifier::Identifier(read))
        if imported.options.is_none() && imported.type_arguments.is_none() =>
      {
        out.push_str("(ty import ");
        out.push_str(&string_literal(&imported.source));
        out.push(' ');
        out.push_str(read.name.as_str());
        out.push(')');
      }
      _ => out.push_str("(unsupported import-type)"),
    },
    oxc::ast::ast::TSType::TSTypeQuery(query) => match &query.expr_name {
      oxc::ast::ast::TSTypeQueryExprName::IdentifierReference(name)
        if query.type_arguments.is_none() =>
      {
        out.push_str("(ty typeof ");
        out.push_str(name.name.as_str());
        out.push(')');
      }
      _ => out.push_str("(unsupported type-query)"),
    },
    _ => out.push_str("(unsupported type)"),
  }
}

/// `(ty fn (params (bind NAME TYPE)*) (returns TYPE))` for a function type whose every parameter is one plain
/// annotated name, with no type parameter, `this` parameter, rest, default or `?`: the one form the printer
/// writes. Anything else is `(unsupported function-type-form)`.
fn function_type(function: &oxc::ast::ast::TSFunctionType, out: &mut Sink<'_>) {
  let plain = function.type_parameters.is_none()
    && function.this_param.is_none()
    && function.params.rest.is_none()
    && function.params.items.iter().all(|parameter| {
      parameter.initializer.is_none() && !parameter.optional && parameter.type_annotation.is_some()
    });
  if !plain {
    out.push_str("(unsupported function-type-form)");
    return;
  }
  out.push_str("(ty fn (params");
  for parameter in &function.params.items {
    out.push(' ');
    binding(
      &parameter.pattern,
      parameter.type_annotation.as_deref(),
      out,
    );
  }
  out.push_str(") (returns ");
  ty(&function.return_type.type_annotation, out);
  out.push_str("))");
}

/// `(ty object ((prop|opt) NAME TYPE)*)` for an object type of plain property signatures: a name a `.` could
/// read, an annotation, no `readonly`, nothing computed. Any other member is `(unsupported type-member)`.
fn type_literal(literal: &oxc::ast::ast::TSTypeLiteral, out: &mut Sink<'_>) {
  out.push_str("(ty object");
  type_members(&literal.members, out);
  out.push(')');
}

/// ` ((prop|opt) NAME TYPE)*`, the members of an object type or of an interface: plain property signatures only.
fn type_members(members: &[oxc::ast::ast::TSSignature], out: &mut Sink<'_>) {
  for member in members {
    out.push(' ');
    let oxc::ast::ast::TSSignature::TSPropertySignature(property) = member else {
      out.push_str("(unsupported type-member)");
      continue;
    };
    match (&property.key, &property.type_annotation) {
      (
        oxc::ast::ast::PropertyKey::StaticIdentifier(name),
        std::option::Option::Some(annotation),
      ) if !property.computed && !property.readonly => {
        out.push_str(match property.optional {
          true => "(opt ",
          false => "(prop ",
        });
        out.push_str(name.name.as_str());
        out.push(' ');
        ty(&annotation.type_annotation, out);
        out.push(')');
      }
      _ => out.push_str("(unsupported type-member)"),
    }
  }
}

/// The non-union, non-parenthesised members of a type, left to right.
fn flatten<'a, 'b>(
  annotation: &'b oxc::ast::ast::TSType<'a>,
  members: &mut std::vec::Vec<&'b oxc::ast::ast::TSType<'a>>,
) {
  match annotation {
    oxc::ast::ast::TSType::TSUnionType(union) => {
      for member in &union.types {
        flatten(member, members);
      }
    }
    oxc::ast::ast::TSType::TSParenthesizedType(inner) => flatten(&inner.type_annotation, members),
    other => members.push(other),
  }
}

/// The text of an import specifier's exported name.
fn export_name(name: &oxc::ast::ast::ModuleExportName) -> std::string::String {
  match name {
    oxc::ast::ast::ModuleExportName::IdentifierName(identifier) => {
      std::string::String::from(identifier.name.as_str())
    }
    oxc::ast::ast::ModuleExportName::IdentifierReference(identifier) => {
      std::string::String::from(identifier.name.as_str())
    }
    oxc::ast::ast::ModuleExportName::StringLiteral(_) => {
      std::string::String::from("(unsupported string-export-name)")
    }
  }
}

/// A string literal's value in the digest's quoting. A JavaScript string may hold a lone surrogate, which
/// is not text and has no digest spelling; the model never produces one, so it is a marker that makes the
/// digests differ.
fn string_literal(literal: &oxc::ast::ast::StringLiteral) -> std::string::String {
  match literal.value.as_str() {
    std::option::Option::Some(text) => string(text),
    std::option::Option::None => std::string::String::from("(unsupported lone-surrogate)"),
  }
}

/// A number: `0x` and the 16 hex digits of its bits. oxc never hands this a NaN (`NaN` is the global read,
/// folded to `(num NaN)` where an expression is read), so unlike the generator's twin it has no NaN case.
fn num(value: f64) -> std::string::String {
  std::format!("{:#018x}", value.to_bits())
}

/// A string in the digest's one quoting: `"` and `\` are backslash-escaped and every char below U+0020 or
/// above U+007E is written `\u{hex}` (lowercase hex, no padding).
pub(crate) fn string(text: &str) -> std::string::String {
  let mut quoted = std::string::String::from("\"");
  for c in text.chars() {
    match c {
      '"' => quoted.push_str("\\\""),
      '\\' => quoted.push_str("\\\\"),
      c if (c as u32) < 0x20 || (c as u32) > 0x7e => {
        quoted.push_str(&std::format!("\\u{{{:x}}}", c as u32));
      }
      c => quoted.push(c),
    }
  }
  quoted.push('"');
  quoted
}

/// ` NAME NAME+` for the qualified type name `a.b.C`: the leftmost name, then each member in order, each after one
/// space. oxc nests it to the left (`(a.b).C`), so the left side is walked first. A `this` at the left is not a name
/// the printer writes: it is `(unsupported this-type)`.
fn qualified_name(name: &oxc::ast::ast::TSQualifiedName, out: &mut Sink<'_>) {
  match &name.left {
    oxc::ast::ast::TSTypeName::IdentifierReference(left) => {
      out.push(' ');
      out.push_str(left.name.as_str());
    }
    oxc::ast::ast::TSTypeName::QualifiedName(left) => qualified_name(left, out),
    oxc::ast::ast::TSTypeName::ThisExpression(_) => out.push_str(" (unsupported this-type)"),
  }
  out.push(' ');
  out.push_str(name.right.name.as_str());
}
