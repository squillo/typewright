//! The structural digest of a program, computed from the generator's MODEL.
//!
//! The digest is a canonical one-line S-expression of the program's tree. Two independent implementations
//! of this one grammar exist on purpose: this one walks the generator's model; the oracle's walks oxc's
//! parse of the PRINTED text (`oracle/src/digest.rs`). If the printer is right, the two are byte-equal. A
//! printer bug that makes the text parse to a different tree (a missing parenthesis, a wrong precedence, an
//! ASI hazard, two tokens run together) makes them differ, which neither the erasure check nor a
//! hand-picked vector can show (the design book ch15 §527: a total, injective projection).
//!
//! GRAMMAR (tokens separated by exactly one space; no other whitespace):
//!
//! ```text
//! program  := (program ITEM*)
//! ITEM     := (iife STMT*) | (import STR) | (import STR (names (NAME NAME)*)) | (export const BIND EXPR)
//!           | (export let BIND) | (export let BIND EXPR) | COMMENT
//! STMT     := (const BIND EXPR) | (let BIND) | (let BIND EXPR) | (expr EXPR) | (return) | (return EXPR)
//!           | (block STMT*) | (if EXPR (then STMT*)) | (if EXPR (then STMT*) (else STMT*)) | COMMENT
//!           | (throw EXPR) | (try (block STMT*) [(catch [NAME] STMT*)] [(finally STMT*)])
//!           | (forof NAME EXPR (body STMT*)) | (while EXPR (body STMT*)) | (break) | (continue)
//!           | (class NAME [(extends EXPR)] (field [static] NAME [TYPE] [(init EXPR)])* [(constructor (params BIND*)
//!             (body [(expr (super EXPR*))] STMT*))] (method [static] [async] NAME (params BIND*) [(returns TYPE)] BODY)* (static-block STMT*)*)
//! Also a STMT: (const (destructure PAT [TYPE]) EXPR) | (let (destructure PAT [TYPE]) EXPR)
//! PAT      := (object (prop KEY TARGET [(default EXPR)])* [(rest NAME)]) | (array ELEM* [(rest NAME)])
//! TARGET   := (bind NAME) | PAT            ELEM := (hole) | (elem TARGET [(default EXPR)])
//! Also an ITEM: (import STR (default NAME)) | (import STR (namespace NAME)) | (export default EXPR)
//!           | (declare var BIND) | (declare global (var BIND)*)   TypeScript only: the ambient forms
//!           | (import type STR (names (NAME NAME)*))   in the TypeScript reading only: the JavaScript erases it
//!           | (export interface NAME ((prop|opt) NAME TYPE)*) | (export type NAME TYPE)   the same: TypeScript only
//! FUNCTION := ([async] function NAME (params BIND*) BODY) | ([async] function NAME (params BIND*) (returns TYPE) BODY)
//!             a STMT; as an ITEM it is (export function NAME ...), and a class (export class NAME ...)
//! COMMENT  := (comment block|doc STR+)                         one STR per line, the text the MODEL holds
//! BIND     := (bind NAME) | (bind NAME TYPE)                    TYPE only in the TypeScript projection
//! EXPR     := (str STR) | (num NUM) | (bool true|false) | (null) | (name NAME) | (member EXPR NAME)
//!           | (index EXPR (str STR)) | (index EXPR (num NUM))
//!           | (call EXPR ARG*) | (arrow (params BIND*) BODY) | (arrow (params BIND*) (returns TYPE) BODY)
//!           | (assign EXPR EXPR) | (unary not|typeof|neg EXPR) | (binary OP EXPR EXPR) | (object PROPERTY*)
//!           | (cond EXPR EXPR EXPR) | (this)
//!           | (new EXPR ARG*) | (array ARG*) | (asyncarrow (params BIND*) [(returns TYPE)] BODY) | (await EXPR)
//!           | (template STR (EXPR STR)+)       the text parts as the MODEL holds them, a hole between each two
//!           | (chain EXPR)   around a member or call that ends an optional chain; a link in it is (optmember EXPR NAME),
//!             (optcall EXPR ARG*) or (optindex EXPR (str STR))
//!           | (dynimport EXPR)   a dynamic import, inside (as ... (ty promise (ty unknown))) in the TypeScript reading
//!             (a sealed specifier and one computed at run time digest alike: EXPR is the specifier expression)
//!           | (regex STR STR)   a regular-expression literal: its body and its flags
//! PROPERTY := (entry STR EXPR) | (spread EXPR) | (computed EXPR EXPR)
//! ARG      := EXPR | (spread EXPR)                           an argument, or an item of an array
//! BODY     := (body STMT*)
//! OP       := eq | ne | and | or | coalesce | pow | in | instanceof | add | gt | sub | mul | div | rem | lt | le | ge
//! TYPE     := (ty name NAME) | (ty void) | (ty null) | (ty string) | (ty number) | (ty boolean)
//!           | (ty union TYPE TYPE+)                               nested unions are FLATTENED
//!           | (ty undefined) | (ty unknown) | (ty any) | (ty array TYPE) | (ty promise TYPE) | (ty record TYPE)
//!           | (ty fn (params (bind NAME TYPE)*) (returns TYPE)) | (ty object ((prop|opt) NAME TYPE)*)
//!           | (ty nodelist (ty name NAME)) | (ty generic NAME TYPE+)
//!           | (ty literal STR) | (ty literal true) | (ty literal false)   a string or a boolean literal type
//!           | (ty readonlyarray TYPE)                             `readonly T[]`
//!           | (ty qualified NAME NAME+)                           `a.b.C`: the namespace, then each member in order
//!           | (ty import STR NAME)                                `import('STR').NAME`: the specifier, then the name read
//!           | (ty typeof NAME)                                    `typeof globalThis`, `typeof C`: the name queried
//! NUM      := NaN | 0x followed by the 16 hex digits of the f64's IEEE-754 bits (so 0 and -0 differ)
//! STR      := " ... " where `"` and `\` are escaped with a backslash and every char below U+0020 or above
//!             U+007E is written \u{hex} (lowercase hex, no padding)
//! NAME     := the identifier text, written raw (a Unicode name included)
//! ```
//!
//! CANONICALISATIONS, because the printer spells some model values with a different tree shape: a
//! negative number prints as a unary minus on a literal, `NaN` and `Infinity` print as global reads, and
//! `Expr::DomClass` prints as a global read; each is folded back to the model's value (`num`, `name`). An
//! assignment target is digested as the expression it is. An empty ES module (no items) is `(program)`:
//! the printer writes `export {};` for it, and the oracle reads that one statement back as the empty
//! program. The house IIFE, whether the whole program or a
//! `ModuleItem::Run`, is `(iife ...)`. A typed HTML sink write (`Stmt::HtmlSink`) is the `(expr ...)` of the
//! assignment or call it prints as, its markup inside the Trusted Types wrapper's call,
//! `(call (name typewright$html) (str STR))`. A program that writes a sink has, as the printer writes it, the
//! wrapper's `const` first in its IIFE or after its leading imports, and in the TypeScript reading the ambient
//! declaration of `trustedTypes` before it: `(declare global (var BIND))` in a module that shows an import or an
//! export, `(declare var BIND)` in a classic script and in a module that shows neither (TypeScript reads that
//! file as a script). Both are spelled by hand here (`trusted_types_prelude`, `trusted_types_bind`), from the shapes the
//! book states, not taken from the printer. Parenthesised expressions have no node. A model that holds two
//! nodes that print to the same text (a `DomClass` and a `Name` of the same word) digests the same: this
//! check catches a printer that changes a program, not a model that cannot tell two programs apart.
//!
//! Revision History
//! - 2026-10-23T21:40:00Z @AI(typewright-v1 P2): NEW.
//! - 2026-10-24T20:05:00Z @AI(typewright-v1 P1): `Stmt::HtmlSink` digests as the expression statement of its
//!   untyped form (no new grammar node, so the oracle's walker is unchanged).
//! - 2026-11-01T15:17:42Z @AI(typewright-v1 P11 step A1): `Expr::Conditional` digests as `(cond TEST CONSEQUENT ALTERNATE)`, a new grammar node the
//!   oracle's walker restates (`oracle/src/digest.rs`); no existing node changed.
//! - 2026-11-08T20:55:55Z @AI(typewright-v1 W6 landing lane E): `Expr::Construct` digests as `(new CALLEE ARG*)`, `Expr::Array` as `(array ITEM*)` and `BinaryOp::GreaterThan` as the OP word
//!   `gt`: three new grammar words the oracle's walker restates (`oracle/src/digest.rs`); no existing node changed.
//! - 2026-11-14T15:05:00Z @AI(a consumer calculator seam, the owner 2026-11-14: "Fold it into rung-6"): `BinaryOp::Subtract`,
//!   `Multiply`, `Divide` and `Remainder` digest as the OP words `sub`, `mul`, `div` and `rem`: four new grammar words the oracle's walker
//!   restates (`oracle/src/digest.rs`); no existing node changed.
//! - 2026-11-15T02:05:00Z @AI(typewright-v1 TW-11 S1, L11): the `COMMENT` word, `(comment block|doc STR+)`, for `Stmt::Comment` and `ModuleItem::Comment`: the lines as the model holds them.
//! - 2026-11-15T03:05:00Z @AI(typewright-v1 TW-11 S1, L6): the OP words `lt`, `le` and `ge` for `BinaryOp::LessThan`, `LessThanOrEqual` and `GreaterThanOrEqual`.
//! - 2026-11-15T03:40:00Z @AI(typewright-v1 TW-11 S1, L1): the `FUNCTION` word for `Stmt::Function` and, as `(export function ...)`, for `ModuleItem::ExportFunction`; `signature` is shared with the arrow, whose digest is unchanged.
//! - 2026-11-15T04:15:00Z @AI(typewright-v1 TW-11 S1, L2): the words `(asyncarrow ...)`, `(await EXPR)` and `(async function NAME ...)`; `function_digest` takes `(` or `(export ` and writes the keyword itself.
//! - 2026-11-15T06:20:00Z @AI(typewright-v1 TW-11 L9): `(import STR (default NAME))`, `(import STR (namespace NAME))` and `(export default EXPR)`.
//! - 2026-11-17T01:00:00Z @AI(typewright-v1 TW-11 L3): `(template STR (EXPR STR)+)` for `Expr::Template`.
//! - 2026-11-17T17:00:00Z @AI(typewright-v1 TW-11 L5): the OP word `coalesce`.
//! - 2026-11-17T18:00:00Z @AI(typewright-v1 TW-11 L5): `(optmember EXPR NAME)` and the `(chain EXPR)` wrapper at the end of an optional chain; `expr` wraps, `node` digests one node, `link` digests an object or callee.
//! - 2026-11-17T19:00:00Z @AI(typewright-v1 TW-11 L7): the words `(throw EXPR)`, `(try (block STMT*) [(catch [NAME] STMT*)] [(finally STMT*)])`, `(forof NAME EXPR (body STMT*))`, `(while EXPR (body STMT*))`, `(break)` and `(continue)`.
//! - 2026-11-17T19:40:00Z @AI(typewright-v1 TW-11 L10): the types `(ty undefined)`, `(ty unknown)`, `(ty array TYPE)`, `(ty promise TYPE)` and `(ty record TYPE)`.
//! - 2026-11-17T21:40:00Z @AI(typewright-v1 TW-11 L4): a computed member is `(index EXPR (str STR))` or `(index EXPR (num N))`; it continues an optional chain as a member does.
//! - 2026-11-17T23:00:00Z @AI(typewright-v1 TW-11 L6): the unary word `neg` and the binary words `pow` and `in`; a minus on a number printed bare digests as the negative number.
//! - 2026-11-18T00:00:00Z @AI(typewright-v1 TW-11 L7): `(switch EXPR (case EXPR (body STMT*))* [(default (body STMT*))])`.
//! - 2026-11-18T01:00:00Z @AI(typewright-v1 TW-11 L10): `(ty any)`, `(ty fn (params (bind NAME TYPE)*) (returns TYPE))` and `(ty object ((prop|opt) NAME TYPE)*)`.
//! - 2026-11-18T02:00:00Z @AI(typewright-v1 TW-11 L10): `(as EXPR TYPE)` in the TypeScript reading; the JavaScript reading is the value alone.
//! - 2026-11-18T02:30:00Z @AI(typewright-v1 TW-11 L8): `(class …)` with its fields, constructor (a derived one's body opens with `(expr (super …))`) and methods, and `(this)`.
//! - 2026-11-18T02:50:00Z @AI(typewright-v1 TW-11 L10): `(ty nodelist (ty dom NAME))`.
//! - 2026-11-18T03:20:00Z @AI(typewright-v1 TW-11 L8): `(export class …)` for `ModuleItem::ExportClass`; `class_digest` takes the opening, as `function_digest` does, and a statement's digest is unchanged.
//! - 2026-11-18T04:40:00Z @AI(typewright-v1 TW-11 L5 follow-up): an optional call is `(optcall EXPR EXPR*)`, a link of the chain; the grammar block lists it, and also the operator words it lacked (`neg`, `coalesce`, `pow`, `in`).
//! - 2026-11-18T05:06:00Z @AI(typewright-v1 TW-11, spread): an argument or array item is `EXPR` or `(spread EXPR)` (`argument`), in a call, a `new`, an optional call and an array.
//! - 2026-11-18T12:55:00Z @AI(typewright-v1 TW-11 L10, on the owner's ruling (2026-11-18, "One neutral word")): a bare type name digests as `(ty name NAME)`, the word the parse can see, in place of `(ty dom NAME)`.
//! - 2026-11-18T13:04:00Z @AI(typewright-v1 TW-11 L10, named types, on the owner's ruling (2026-11-18, "One neutral word")): a named type is `(ty name NAME)`, the word a DOM interface has, and a generic `(ty generic NAME TYPE+)`.
//! - 2026-11-18T13:21:00Z @AI(typewright-v1 TW-11 L9, type imports): `(import type STR (names …))` in the TypeScript reading; the JavaScript reading has no item for a type import. The names list is one function for both imports.
//! - 2026-11-18T13:30:00Z @AI(typewright-v1 TW-11 L8, destructuring): `(const (destructure PAT [TYPE]) EXPR)` and its `let` twin: object and array patterns, nested, with defaults, holes and rests; the annotation in the typed reading only.
//! - 2026-11-18T14:03:00Z @AI(typewright-v1 TW-11 L12, the Svelte oracle): `stmts`, `expr` and `string` are public, so the component digest (`component.rs`) reads a script, a markup expression and a text through this one walker.
//! - 2026-11-18T14:32:00Z @AI(typewright-v1 TW-11, Unicode names, on the owner's ruling "A name enum per position"): the grammar says a NAME is written raw, a Unicode name included.
//! - 2026-11-18T19:53:23Z @AI(typewright-v1 TW-11, Trusted Types, on the owner's rulings "Always", "Per-script, closure-held" and "One ambient declaration"): a sink write's markup digests inside the wrapper's call (`sink_digest`; the assignment arm is `assign_digest`, shared); a program that writes a sink has the wrapper's `const` first in its IIFE or after its leading imports, and in the TypeScript reading the declaration before it, `(declare var BIND)` or `(declare global (var BIND))`. The prelude and the binding are spelled by hand (`trusted_types_prelude`, `trusted_types_bind`); `holds_sink` reads whether a digest holds a sink write.
//! - 2026-11-18T21:50:53Z @AI(typewright-v1 TW-11, typed index): `undefined` digests as oxc reads it, `(name undefined)`; a run-time key (`IndexKeyValue::Computed`) digests as its expression, `(index EXPR EXPR)`.
//! - 2026-11-19T04:00:06Z @AI(typewright-v1, declaration slice, on the owner's rulings "Both" and "Next, after keyed record"): `(export interface NAME ((prop|opt) NAME TYPE)*)` and `(export type NAME TYPE)`, in the TypeScript reading only; the JavaScript reading has no item for either.
//! - 2026-11-19T04:42:12Z @AI(typewright-v1, literal types, for the a consumer lane's ports (a `Result` as a tagged union, a closed refusal set as a union of string literals); the owner's word "work this together" via the a consumer lane): `(ty literal STR)`, `(ty literal true)` and `(ty literal false)`.
//! - 2026-11-19T23:16:55Z @AI(typewright-v1, Svelte imports, on the owner's ruling "Typed imports field"): `item_digest` is public, so the component digest spells a component's imports as a module's.
//! - 2026-11-20T04:37:25Z @AI(typewright-v1 TW-10 E2, the capability audit, on the owner's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): a crossing digests as its value and a crossing function as its declaration, the bytes the printer writes for each; `in_optional_chain` reads through a crossing.
//! - 2026-11-21T01:14:44Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): a `TsType::Lib` type is `(ty name …)`, the digest of any named type the oracle reads (as `Dom`'s).
//! - 2026-11-26T13:34:45Z @AI(typewright-v1 TW-7 arrays, on the owner's ruling "New TsReadonlyArray<T>"): `TsType::ReadonlyArrayOf` is `(ty readonlyarray TYPE)`, a new grammar node the oracle's walker restates; no existing node changes.
//! - 2026-11-28T17:33:07Z @AI(typewright-v1 iteration landing I1, on the owner's ruling "Expression body when it can"): `Expr::ValueArrow` digests as `(valuearrow (params BIND*) [(returns TYPE)] EXPR)`, the oracle's reading of an expression-bodied arrow; `parameters` is `signature`'s head, taken out ahead of it.
//! - 2026-11-28T20:39:28Z @AI(typewright-v1 iteration landing I4, on the owner's ruling "Replace with a match"): digest both switch forms with the same grammar.
//! - 2026-11-28T21:04:25Z @AI(typewright-v1 TW-11 L8, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): digest ordered object properties and static initialization statements.
//! - 2026-11-28T21:06:10Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Support consumer-declared globals and constant script URLs.
//! - 2026-11-28T22:15:43Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): read the expression-bodied async arrow.
//! - 2026-11-29T00:23:23Z @AI(typewright-v1 retiring Switch, on the owner's ruling "Retire it now (Recommended)"): the `Switch` arm is deleted; `switch_digest` reads `Match`.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): digest the checked collection annotation.
//! - 2026-12-03T21:22:06Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Register checked data declarations in the current script.
//! - 2026-12-05T01:48:55Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `Expr::DynamicImport` digests as `(dynimport EXPR)`, inside the `as` assertion of a promise of `unknown` in the TypeScript reading; the grammar line, appended.
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 19-char-class, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `Expr::Regex` digests as `(regex STR STR)`; the grammar line, appended.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-08T14:29:17Z @AI(founder-invite lane, run-time dynamic import): the `DynamicImport` arm's body moves, byte for byte, into `dynamic_import_digest`, and `Expr::DynamicImportComputed`, its arm appended last, digests through it as `(dynimport EXPR)` over its specifier expression; the grammar line gains a note.
//! - 2026-12-10T02:54:35Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): `TsType::Qualified` is `(ty qualified NAME NAME+)`, the namespace then each member, a new grammar node the oracle's walker restates; no existing node changes.
//! - 2026-12-12T16:45:17Z @AI(typewright-v1 G24-G26, for the PRD-824-EXT STC lead): `TsType::Never` is `(ty never)` (G24), and `TsType::FunctionWithRest` is `(ty fn (params (bind NAME TYPE)* (rest (bind NAME (ty array TYPE)))) (returns TYPE))`, the rest last inside the parameters with its array type (G25); new grammar nodes, no existing node changes.
//! - 2026-12-22T03:48:16Z @AI(typewright-v1 0.2.0 Phase C TsRs, on the owner's ruling "Everywhere, bytes kept (Recommended)"): `TsType::Import` is `(ty import STR NAME)`, the specifier then the name read from it, a new grammar node the oracle's walker restates; no existing node changes.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `TsType::TypeofGlobalThis` is `(ty typeof globalThis)` and `TsType::TypeofClass` `(ty typeof NAME)`, the class's name, a new grammar node the oracle's walker restates; no existing node changes.
//! - 2026-12-31T03:17:17Z @AI(typewright-v1 0.2.0 Phase D step (b), the optional index the web i18n store asked for (ICONS ask 2), under TW-11's optional chaining): an optional index is `(optindex EXPR (str STR))` or its position or computed key, a link of its chain; the grammar line names it.

/// The digest of `module` as the TypeScript projection reads (`typed`) or the JavaScript projection
/// reads (`!typed`: no annotations).
pub fn digest(module: &typewright::domain::ts_module::module::TsModule, typed: bool) -> String {
  let mut out = String::from("(program");
  let declarations = |html: bool, in_module: bool| {
    let mut vars = Vec::new();
    if typed {
      if html {
        vars.push(trusted_types_bind());
      }
      for decl in module.foreign_globals() {
        let mut binding = format!("(bind {} ", decl.name().as_str());
        ty(decl.ty(), &mut binding);
        binding.push(')');
        vars.push(binding);
      }
    }
    if in_module && !vars.is_empty() {
      vec![format!(
        "(declare global {})",
        vars
          .iter()
          .map(|var| format!("(var {var})"))
          .collect::<Vec<_>>()
          .join(" ")
      )]
    } else {
      vars
        .iter()
        .map(|var| format!("(declare var {var})"))
        .collect()
    }
  };
  match module.items() {
    Some(items) => {
      // A type import, an interface and a type alias are erased from the JavaScript, so that reading has no item
      // for them.
      let read = |item: &&typewright::domain::ts_module::module_item::ModuleItem| {
        typed
          || !std::matches!(
            item,
            typewright::domain::ts_module::module_item::ModuleItem::ImportType { .. }
              | typewright::domain::ts_module::module_item::ModuleItem::ExportInterface(_)
              | typewright::domain::ts_module::module_item::ModuleItem::ExportTypeAlias(_)
          )
      };
      let shown: Vec<&typewright::domain::ts_module::module_item::ModuleItem> =
        items.iter().filter(read).collect();
      let mut digests: Vec<String> = shown
        .iter()
        .map(|item| {
          let mut one = String::new();
          item_digest(item, typed, &mut one);
          one
        })
        .collect();
      let html = digests.iter().any(|one| holds_sink(one));
      if html || !module.foreign_globals().is_empty() {
        // After the leading imports, as the printer writes it: the declaration, then the wrapper.
        let imports = shown
          .iter()
          .take_while(|item| {
            std::matches!(
              item,
              typewright::domain::ts_module::module_item::ModuleItem::Import { .. }
                | typewright::domain::ts_module::module_item::ModuleItem::ImportType { .. }
            )
          })
          .count();
        // TypeScript reads a file with no import or export as a script, where the printer declares the global
        // with `declare var`; a file that is a module by its syntax gets `declare global`.
        let in_module = shown.is_empty()
          || shown.iter().any(|item| {
            !std::matches!(
              item,
              typewright::domain::ts_module::module_item::ModuleItem::Run(_)
                | typewright::domain::ts_module::module_item::ModuleItem::Comment(_)
            )
          });
        let mut prelude = declarations(html, in_module);
        if html {
          prelude.push(trusted_types_prelude(typed));
        }
        digests.splice(imports..imports, prelude);
      }
      for one in digests {
        out.push(' ');
        out.push_str(&one);
      }
    }
    None => {
      let mut body = String::new();
      stmts(module.body(), typed, &mut body);
      for declaration in declarations(holds_sink(&body), false) {
        out.push(' ');
        out.push_str(&declaration);
      }
      if holds_sink(&body) {
        out.push_str(" (iife ");
        out.push_str(&trusted_types_prelude(typed));
      } else {
        out.push_str(" (iife");
      }
      out.push_str(&body);
      out.push(')');
    }
  }
  out.push(')');
  out
}

/// The digest of a sink write's markup as printed: the call of the Trusted Types wrapper. A NAME can never be
/// `typewright$html` (both identifier checks refuse it) and a STR escapes every `"` it holds, so this text, whose
/// last `"` is bare, is written only where a sink write was digested.
const SINK_CALL: &str = "(call (name typewright$html) (str \"";

/// Whether `digest` holds a sink write's digest (`SINK_CALL`).
pub fn holds_sink(digest: &str) -> bool {
  digest.contains(SINK_CALL)
}

/// `(ty object (prop createHTML (ty fn (params (bind html (ty string))) (returns (ty string)))))`, the type the
/// printer gives a Trusted Types policy (the book's chapter on Trusted Types states it).
fn policy_type() -> String {
  String::from(
    "(ty object (prop createHTML (ty fn (params (bind html (ty string))) (returns (ty string)))))",
  )
}

/// `(bind trustedTypes TYPE)`, the ambient declaration's binding: `{ createPolicy: (name: string, rules: P) => P }
/// | undefined`, P the policy type.
pub fn trusted_types_bind() -> String {
  let policy = policy_type();
  std::format!(
    "(bind trustedTypes (ty union (ty object (prop createPolicy (ty fn (params (bind name (ty string)) (bind rules {policy})) (returns {policy})))) (ty undefined)))"
  )
}

/// The digest of the Trusted Types wrapper's `const`, in the TypeScript reading (`typed`) or the JavaScript one:
///
/// ```text
/// const typewright$html = ((policy: P | null) => { return (html: string): string => {
///   return policy === null ? html : policy.createHTML(html); }; })(typeof trustedTypes === 'undefined' ? null
///   : trustedTypes.createPolicy('typewright', { createHTML: (html: string): string => { return html; } }));
/// ```
pub fn trusted_types_prelude(typed: bool) -> String {
  let (policy, html, returns) = match typed {
    true => (
      std::format!("(bind policy (ty union {} (ty null)))", policy_type()),
      "(bind html (ty string))",
      " (returns (ty string))",
    ),
    false => (String::from("(bind policy)"), "(bind html)", ""),
  };
  let wrap = std::format!(
    "(arrow (params {html}){returns} (body (return (cond (binary eq (name policy) (null)) (name html) (call (member (name policy) createHTML) (name html))))))"
  );
  let make = std::format!("(arrow (params {policy}) (body (return {wrap})))");
  let rules = std::format!(
    "(object (entry \"createHTML\" (arrow (params {html}){returns} (body (return (name html))))))"
  );
  let created = std::format!(
    "(cond (binary eq (unary typeof (name trustedTypes)) (str \"undefined\")) (null) (call (member (name trustedTypes) createPolicy) (str \"typewright\") {rules}))"
  );
  std::format!("(const (bind typewright$html) (call {make} {created}))")
}

/// `(iife STMT*)`.
fn iife(body: &[typewright::domain::ts_module::stmt::Stmt], typed: bool, out: &mut String) {
  out.push_str("(iife");
  for stmt in body {
    if !typed
      && matches!(
        stmt,
        typewright::domain::ts_module::stmt::Stmt::LocalAlias(_)
          | typewright::domain::ts_module::stmt::Stmt::LocalInterface(_)
      )
    {
      continue;
    }
    out.push(' ');
    stmt_digest(stmt, typed, out);
  }
  out.push(')');
}

/// One module item.
pub fn item_digest(
  item: &typewright::domain::ts_module::module_item::ModuleItem,
  typed: bool,
  out: &mut String,
) {
  match item {
    typewright::domain::ts_module::module_item::ModuleItem::Import { specifier, clause } => {
      out.push_str("(import ");
      out.push_str(&string(specifier));
      match clause {
        typewright::domain::ts_module::import_clause::ImportClause::SideEffect => {}
        typewright::domain::ts_module::import_clause::ImportClause::Named(names) => {
          names_digest(names, out);
        }
        typewright::domain::ts_module::import_clause::ImportClause::Default(local) => {
          out.push_str(&std::format!(" (default {})", local.as_str()));
        }
        typewright::domain::ts_module::import_clause::ImportClause::Namespace(local) => {
          out.push_str(&std::format!(" (namespace {})", local.as_str()));
        }
      }
      out.push(')');
    }
    typewright::domain::ts_module::module_item::ModuleItem::ExportConst { binding, init } => {
      out.push_str("(export const ");
      bind(binding, typed, out);
      out.push(' ');
      expr(init, typed, out);
      out.push(')');
    }
    typewright::domain::ts_module::module_item::ModuleItem::ExportLet { binding, init } => {
      out.push_str("(export let ");
      bind(binding, typed, out);
      if let Some(init) = init {
        out.push(' ');
        expr(init, typed, out);
      }
      out.push(')');
    }
    typewright::domain::ts_module::module_item::ModuleItem::Run(body) => iife(body, typed, out),
    typewright::domain::ts_module::module_item::ModuleItem::Comment(comment) => {
      comment_digest(comment, out);
    }
    typewright::domain::ts_module::module_item::ModuleItem::ExportDefault(value) => {
      out.push_str("(export default ");
      expr(value, typed, out);
      out.push(')');
    }
    typewright::domain::ts_module::module_item::ModuleItem::ExportFunction(declared) => {
      function_digest("(export ", declared, typed, out);
    }
    typewright::domain::ts_module::module_item::ModuleItem::ExportClass(declared) => {
      class_digest("(export ", declared, typed, out);
    }
    typewright::domain::ts_module::module_item::ModuleItem::ImportType { specifier, names } => {
      out.push_str("(import type ");
      out.push_str(&string(specifier));
      names_digest(names, out);
      out.push(')');
    }
    typewright::domain::ts_module::module_item::ModuleItem::ExportInterface(declared) => {
      out.push_str("(export interface ");
      out.push_str(declared.name().ident().as_str());
      for member in declared.members() {
        out.push_str(if member.optional { " (opt " } else { " (prop " });
        out.push_str(member.name.as_str());
        out.push(' ');
        ty(&member.ty, out);
        out.push(')');
      }
      out.push(')');
    }
    typewright::domain::ts_module::module_item::ModuleItem::ExportTypeAlias(declared) => {
      out.push_str("(export type ");
      out.push_str(declared.name().ident().as_str());
      out.push(' ');
      ty(declared.aliased(), out);
      out.push(')');
    }
  }
}

/// ` (names (IMPORTED LOCAL)*)`, the list of a named import or a type import.
fn names_digest(
  names: &[typewright::domain::ts_module::import_name::ImportName],
  out: &mut String,
) {
  out.push_str(" (names");
  for name in names {
    out.push_str(&std::format!(
      " ({} {})",
      name.imported().as_str(),
      name.local().as_str()
    ));
  }
  out.push(')');
}

/// One statement.
fn stmt_digest(stmt: &typewright::domain::ts_module::stmt::Stmt, typed: bool, out: &mut String) {
  match stmt {
    typewright::domain::ts_module::stmt::Stmt::LocalInterface(declared) => {
      out.push_str("(interface ");
      out.push_str(declared.name().ident().as_str());
      for member in declared.members() {
        out.push_str(if member.optional { " (opt " } else { " (prop " });
        out.push_str(member.name.as_str());
        out.push(' ');
        ty(&member.ty, out);
        out.push(')');
      }
      out.push(')');
    }
    typewright::domain::ts_module::stmt::Stmt::LocalAlias(declared) => {
      out.push_str("(type ");
      out.push_str(declared.name().ident().as_str());
      out.push(' ');
      ty(declared.aliased(), out);
      out.push(')');
    }
    typewright::domain::ts_module::stmt::Stmt::Const { binding, init } => {
      out.push_str("(const ");
      bind(binding, typed, out);
      out.push(' ');
      expr(init, typed, out);
      out.push(')');
    }
    typewright::domain::ts_module::stmt::Stmt::Let { binding, init } => {
      out.push_str("(let ");
      bind(binding, typed, out);
      if let Some(init) = init {
        out.push(' ');
        expr(init, typed, out);
      }
      out.push(')');
    }
    typewright::domain::ts_module::stmt::Stmt::Expression(value) => {
      out.push_str("(expr ");
      expr(value, typed, out);
      out.push(')');
    }
    typewright::domain::ts_module::stmt::Stmt::If {
      test,
      consequent,
      alternate,
    } => {
      out.push_str("(if ");
      expr(test, typed, out);
      out.push_str(" (then");
      stmts(consequent, typed, out);
      out.push(')');
      if let Some(alternate) = alternate {
        out.push_str(" (else");
        stmts(alternate, typed, out);
        out.push(')');
      }
      out.push(')');
    }
    typewright::domain::ts_module::stmt::Stmt::Return(value) => match value {
      Some(value) => {
        out.push_str("(return ");
        expr(value, typed, out);
        out.push(')');
      }
      None => out.push_str("(return)"),
    },
    typewright::domain::ts_module::stmt::Stmt::Block(body) => {
      out.push_str("(block");
      stmts(body, typed, out);
      out.push(')');
    }
    typewright::domain::ts_module::stmt::Stmt::HtmlSink(write) => {
      // A sink write prints as the ordinary assignment or call, its markup handed through the Trusted Types
      // wrapper, so it digests as that expression statement: the oracle reads the printed text and has no
      // node for "sink".
      out.push_str("(expr ");
      sink_digest(write, typed, out);
      out.push(')');
    }
    typewright::domain::ts_module::stmt::Stmt::Comment(comment) => comment_digest(comment, out),
    typewright::domain::ts_module::stmt::Stmt::Function(declared) => {
      function_digest("(", declared, typed, out);
    }
    // A crossing function prints as its declaration alone, so it digests as the declaration.
    typewright::domain::ts_module::stmt::Stmt::CrossingFunction {
      function: declared, ..
    } => function_digest("(", declared, typed, out),
    typewright::domain::ts_module::stmt::Stmt::Throw(value) => {
      out.push_str("(throw ");
      expr(value, typed, out);
      out.push(')');
    }
    typewright::domain::ts_module::stmt::Stmt::Try { block, rest } => {
      out.push_str("(try (block");
      stmts(block, typed, out);
      out.push(')');
      if let Some(clause) = rest.catch() {
        out.push_str(" (catch");
        if let Some(param) = &clause.param {
          out.push(' ');
          out.push_str(param.as_str());
        }
        stmts(&clause.body, typed, out);
        out.push(')');
      }
      if let Some(body) = rest.finally() {
        out.push_str(" (finally");
        stmts(body, typed, out);
        out.push(')');
      }
      out.push(')');
    }
    typewright::domain::ts_module::stmt::Stmt::ForOf {
      item,
      iterable,
      body,
    } => {
      out.push_str("(forof ");
      out.push_str(item.as_str());
      out.push(' ');
      expr(iterable, typed, out);
      out.push_str(" (body");
      stmts(body, typed, out);
      out.push_str("))");
    }
    typewright::domain::ts_module::stmt::Stmt::While { test, body } => {
      out.push_str("(while ");
      expr(test, typed, out);
      out.push_str(" (body");
      stmts(body, typed, out);
      out.push_str("))");
    }
    typewright::domain::ts_module::stmt::Stmt::Break => out.push_str("(break)"),
    typewright::domain::ts_module::stmt::Stmt::Continue => out.push_str("(continue)"),
    typewright::domain::ts_module::stmt::Stmt::Match { subject, arms } => {
      switch_digest(subject, arms.cases(), arms.otherwise(), typed, out)
    }
    typewright::domain::ts_module::stmt::Stmt::Class(declared) => {
      class_digest("(", declared, typed, out)
    }
    typewright::domain::ts_module::stmt::Stmt::ConstPattern {
      pattern,
      annotation,
      init,
    } => destructure_digest("(const ", pattern, annotation.as_ref(), init, typed, out),
    typewright::domain::ts_module::stmt::Stmt::LetPattern {
      pattern,
      annotation,
      init,
    } => destructure_digest("(let ", pattern, annotation.as_ref(), init, typed, out),
  }
}

/// The switch tree seen by the parser in either projection.
fn switch_digest(
  discriminant: &typewright::domain::ts_module::expr::Expr,
  cases: &[typewright::domain::ts_module::switch_case::SwitchCase],
  default: Option<&[typewright::domain::ts_module::stmt::Stmt]>,
  typed: bool,
  out: &mut String,
) {
  out.push_str("(switch ");
  expr(discriminant, typed, out);
  for case in cases {
    out.push_str(" (case ");
    expr(&case.test, typed, out);
    out.push_str(" (body");
    stmts(&case.body, typed, out);
    out.push_str("))");
  }
  if let Some(body) = default {
    out.push_str(" (default (body");
    stmts(body, typed, out);
    out.push_str("))");
  }
  out.push(')');
}

/// `OPEN(destructure PAT [TYPE]) EXPR)`, the annotation in the typed reading only.
fn destructure_digest(
  open: &str,
  pattern: &typewright::domain::ts_module::destructuring::Destructuring,
  annotation: Option<&typewright::domain::ts_module::types::TsType>,
  init: &typewright::domain::ts_module::expr::Expr,
  typed: bool,
  out: &mut String,
) {
  out.push_str(open);
  out.push_str("(destructure ");
  pattern_digest(pattern.pattern(), typed, out);
  if typed && let Some(annotation) = annotation {
    out.push(' ');
    ty(annotation, out);
  }
  out.push_str(") ");
  expr(init, typed, out);
  out.push(')');
}

/// `(bind NAME)`, `(object PROP* [(rest NAME)])` or `(array ELEM* [(rest NAME)])`.
fn pattern_digest(
  pattern: &typewright::domain::ts_module::pattern::Pattern,
  typed: bool,
  out: &mut String,
) {
  match pattern {
    typewright::domain::ts_module::pattern::Pattern::Name(name) => {
      out.push_str(&std::format!("(bind {})", name.as_str()));
    }
    typewright::domain::ts_module::pattern::Pattern::Object { properties, rest } => {
      out.push_str("(object");
      for property in properties {
        out.push_str(" (prop ");
        out.push_str(property.key.as_str());
        out.push(' ');
        pattern_digest(&property.value, typed, out);
        default_digest(property.default.as_ref(), typed, out);
        out.push(')');
      }
      rest_digest(rest.as_ref(), out);
      out.push(')');
    }
    typewright::domain::ts_module::pattern::Pattern::Array { elements, rest } => {
      out.push_str("(array");
      for element in elements {
        match element {
          Some(element) => {
            out.push_str(" (elem ");
            pattern_digest(&element.value, typed, out);
            default_digest(element.default.as_ref(), typed, out);
            out.push(')');
          }
          None => out.push_str(" (hole)"),
        }
      }
      rest_digest(rest.as_ref(), out);
      out.push(')');
    }
  }
}

/// ` (default EXPR)` when there is a default.
fn default_digest(
  default: Option<&typewright::domain::ts_module::expr::Expr>,
  typed: bool,
  out: &mut String,
) {
  if let Some(value) = default {
    out.push_str(" (default ");
    expr(value, typed, out);
    out.push(')');
  }
}

/// ` (rest NAME)` when there is a rest.
fn rest_digest(rest: Option<&typewright::domain::js_literal::name::Name>, out: &mut String) {
  if let Some(name) = rest {
    out.push_str(&std::format!(" (rest {})", name.as_str()));
  }
}

/// ` (params BIND*) [(returns TYPE)]`: what every arrow and a function declaration share.
fn parameters(
  params: &[typewright::domain::ts_module::binding::Binding],
  returns: Option<&typewright::domain::ts_module::types::TsType>,
  typed: bool,
  out: &mut String,
) {
  out.push_str(" (params");
  for param in params {
    out.push(' ');
    bind(param, typed, out);
  }
  out.push(')');
  if typed && let Some(returns) = returns {
    out.push_str(" (returns ");
    ty(returns, out);
    out.push(')');
  }
}

/// ` (params BIND*) [(returns TYPE)] (body STMT*)`: what an arrow and a function declaration share.
fn signature(
  params: &[typewright::domain::ts_module::binding::Binding],
  returns: Option<&typewright::domain::ts_module::types::TsType>,
  body: &[typewright::domain::ts_module::stmt::Stmt],
  typed: bool,
  out: &mut String,
) {
  parameters(params, returns, typed, out);
  out.push_str(" (body");
  stmts(body, typed, out);
  out.push(')');
}

/// `OPEN class NAME [(extends EXPR)] MEMBER*)`, where `OPEN` is `(` for a statement and `(export ` for a module
/// item, the members in the order the class prints them: each field
/// `(field [static] NAME [TYPE] [(init EXPR)])`, then the constructor `(constructor (params BIND*) (body STMT*))`,
/// whose body opens with `(expr (super EXPR*))` in a derived class, then each method
/// `(method [static] [async] NAME (params BIND*) [(returns TYPE)] (body STMT*))`.
fn class_digest(
  open: &str,
  declared: &typewright::domain::ts_module::class_decl::ClassDecl,
  typed: bool,
  out: &mut String,
) {
  out.push_str(open);
  out.push_str("class ");
  out.push_str(declared.name().as_str());
  if let Some(base) = declared.extends() {
    out.push_str(" (extends ");
    expr(base, typed, out);
    out.push(')');
  }
  for field in declared.fields() {
    out.push_str(" (field ");
    if field.is_static {
      out.push_str("static ");
    }
    out.push_str(field.name.as_str());
    if typed && let Some(annotation) = &field.ty {
      out.push(' ');
      ty(annotation, out);
    }
    if let Some(init) = &field.init {
      out.push_str(" (init ");
      expr(init, typed, out);
      out.push(')');
    }
    out.push(')');
  }
  if let Some(made) = declared.constructor() {
    out.push_str(" (constructor (params");
    for param in &made.params {
      out.push(' ');
      bind(param, typed, out);
    }
    out.push_str(") (body");
    if let Some(args) = &made.super_args {
      out.push_str(" (expr (super");
      for arg in args {
        out.push(' ');
        expr(arg, typed, out);
      }
      out.push_str("))");
    }
    stmts(&made.body, typed, out);
    out.push_str("))");
  }
  for method in declared.methods() {
    out.push_str(" (method ");
    if method.is_static {
      out.push_str("static ");
    }
    if method.is_async {
      out.push_str("async ");
    }
    out.push_str(method.name.as_str());
    signature(
      &method.params,
      method.returns.as_ref(),
      &method.body,
      typed,
      out,
    );
    out.push(')');
  }
  for body in declared.static_blocks() {
    out.push_str(" (static-block");
    stmts(body, typed, out);
    out.push(')');
  }
  out.push(')');
}

/// `OPEN [async ]function NAME (params BIND*) [(returns TYPE)] (body STMT*))`, where `OPEN` is `(` for a
/// statement and `(export ` for a module item.
fn function_digest(
  open: &str,
  declared: &typewright::domain::ts_module::function_decl::FunctionDecl,
  typed: bool,
  out: &mut String,
) {
  out.push_str(open);
  if declared.is_async {
    out.push_str("async ");
  }
  out.push_str("function ");
  out.push_str(declared.name.as_str());
  signature(
    &declared.params,
    declared.returns.as_ref(),
    &declared.body,
    typed,
    out,
  );
  out.push(')');
}

/// `(comment block|doc STR+)`: the comment's style and its lines AS THE MODEL HOLDS THEM, never as printed.
/// The oracle reads the printed comment back and decodes it, so the two agree only when the printer wrote
/// every line, in order, in the right style, through an encoding that decodes to the same text.
fn comment_digest(comment: &typewright::domain::ts_module::comment::Comment, out: &mut String) {
  out.push_str(match comment.style {
    typewright::domain::ts_module::comment::CommentStyle::Block => "(comment block",
    typewright::domain::ts_module::comment::CommentStyle::Doc => "(comment doc",
  });
  for line in comment.lines() {
    out.push(' ');
    out.push_str(&string(line));
  }
  out.push(')');
}

/// ` STMT` for each statement (each preceded by one space).
pub fn stmts(body: &[typewright::domain::ts_module::stmt::Stmt], typed: bool, out: &mut String) {
  for stmt in body {
    if !typed
      && matches!(
        stmt,
        typewright::domain::ts_module::stmt::Stmt::LocalAlias(_)
          | typewright::domain::ts_module::stmt::Stmt::LocalInterface(_)
      )
    {
      continue;
    }
    out.push(' ');
    stmt_digest(stmt, typed, out);
  }
}

/// `(bind NAME)` or `(bind NAME TYPE)`.
fn bind(binding: &typewright::domain::ts_module::binding::Binding, typed: bool, out: &mut String) {
  out.push_str("(bind ");
  out.push_str(binding.name().as_str());
  if typed && let Some(annotation) = binding.annotation() {
    out.push(' ');
    ty(annotation, out);
  }
  out.push(')');
}

/// One expression.
pub fn expr(value: &typewright::domain::ts_module::expr::Expr, typed: bool, out: &mut String) {
  // A member access or call whose object or callee leads down to an optional link is ONE optional chain, and
  // the chain is wrapped where it ends: `a?.b.c` is `(chain (member (optmember ..) c))`.
  if in_optional_chain(value) {
    out.push_str("(chain ");
    node(value, typed, out);
    out.push(')');
  } else {
    node(value, typed, out);
  }
}

/// Whether `value` is an optional link (`?.b` or `?.()`), or a member access or call whose object or callee
/// (recursively) is one.
fn in_optional_chain(value: &typewright::domain::ts_module::expr::Expr) -> bool {
  match value {
    typewright::domain::ts_module::expr::Expr::OptionalMember { .. } => true,
    typewright::domain::ts_module::expr::Expr::Reference(
      typewright::domain::ts_module::reference::Reference::Member { object, .. },
    ) => in_optional_chain(object),
    typewright::domain::ts_module::expr::Expr::Reference(
      typewright::domain::ts_module::reference::Reference::Index { object, .. },
    ) => in_optional_chain(object),
    typewright::domain::ts_module::expr::Expr::Call { callee, .. } => in_optional_chain(callee),
    typewright::domain::ts_module::expr::Expr::OptionalCall { .. } => true,
    typewright::domain::ts_module::expr::Expr::Crossing { value, .. } => in_optional_chain(value),
    typewright::domain::ts_module::expr::Expr::OptionalIndex { .. } => true,
    _ => false,
  }
}

/// The object of a member or the callee of a call: inside a chain it is digested bare, so the chain is wrapped
/// once, at its end.
fn link(value: &typewright::domain::ts_module::expr::Expr, typed: bool, out: &mut String) {
  match in_optional_chain(value) {
    true => node(value, typed, out),
    false => expr(value, typed, out),
  }
}

/// One expression node.
fn node(value: &typewright::domain::ts_module::expr::Expr, typed: bool, out: &mut String) {
  match value {
    typewright::domain::ts_module::expr::Expr::As {
      value,
      ty: asserted,
    } => match typed {
      true => {
        out.push_str("(as ");
        expr(value, typed, out);
        out.push(' ');
        ty(asserted, out);
        out.push(')');
      }
      false => expr(value, typed, out),
    },
    typewright::domain::ts_module::expr::Expr::This => out.push_str("(this)"),
    typewright::domain::ts_module::expr::Expr::Literal(literal) => match literal {
      typewright::domain::ts_module::literal::Literal::String(text) => {
        out.push_str("(str ");
        out.push_str(&string(text));
        out.push(')');
      }
      typewright::domain::ts_module::literal::Literal::Number(number) => {
        out.push_str("(num ");
        out.push_str(&num(*number));
        out.push(')');
      }
      typewright::domain::ts_module::literal::Literal::Boolean(flag) => {
        out.push_str(if *flag { "(bool true)" } else { "(bool false)" });
      }
      typewright::domain::ts_module::literal::Literal::Null => out.push_str("(null)"),
      // `undefined` is a literal in the model and an identifier read to oxc, so it digests as the read.
      typewright::domain::ts_module::literal::Literal::Undefined => {
        out.push_str("(name undefined)")
      }
    },
    typewright::domain::ts_module::expr::Expr::Reference(reference) => {
      reference_digest(reference, typed, out)
    }
    typewright::domain::ts_module::expr::Expr::Call { callee, args } => {
      out.push_str("(call ");
      link(callee, typed, out);
      for arg in args {
        out.push(' ');
        argument(arg, typed, out);
      }
      out.push(')');
    }
    typewright::domain::ts_module::expr::Expr::Arrow {
      params,
      returns,
      body,
    } => {
      out.push_str("(arrow");
      signature(params, returns.as_ref(), body, typed, out);
      out.push(')');
    }
    typewright::domain::ts_module::expr::Expr::Assign { target, value } => {
      assign_digest(target, typed, out, |out| expr(value, typed, out));
    }
    typewright::domain::ts_module::expr::Expr::Unary { op, operand } => {
      // A minus on a number the printer writes bare (`-1`, `-0`, `-Infinity`) is how the language spells the
      // negative number, the same program as `Expr::number(-1.0)`, so it digests as that number. A negative
      // operand keeps its own minus (`- -1`) and NaN prints as a global read, so neither folds.
      if let (
        typewright::domain::ts_module::unary_op::UnaryOp::Negate,
        typewright::domain::ts_module::expr::Expr::Literal(
          typewright::domain::ts_module::literal::Literal::Number(number),
        ),
      ) = (op, operand.as_ref())
        && number.is_sign_positive()
        && !number.is_nan()
      {
        out.push_str("(num ");
        out.push_str(&num(-number));
        out.push(')');
      } else {
        let word = match op {
          typewright::domain::ts_module::unary_op::UnaryOp::Not => "not",
          typewright::domain::ts_module::unary_op::UnaryOp::TypeOf => "typeof",
          typewright::domain::ts_module::unary_op::UnaryOp::Negate => "neg",
        };
        out.push_str(&std::format!("(unary {word} "));
        expr(operand, typed, out);
        out.push(')');
      }
    }
    typewright::domain::ts_module::expr::Expr::Binary { op, left, right } => {
      let word = match op {
        typewright::domain::ts_module::binary_op::BinaryOp::StrictEquals => "eq",
        typewright::domain::ts_module::binary_op::BinaryOp::StrictNotEquals => "ne",
        typewright::domain::ts_module::binary_op::BinaryOp::And => "and",
        typewright::domain::ts_module::binary_op::BinaryOp::Or => "or",
        typewright::domain::ts_module::binary_op::BinaryOp::Coalesce => "coalesce",
        typewright::domain::ts_module::binary_op::BinaryOp::Exponent => "pow",
        typewright::domain::ts_module::binary_op::BinaryOp::In => "in",
        typewright::domain::ts_module::binary_op::BinaryOp::InstanceOf => "instanceof",
        typewright::domain::ts_module::binary_op::BinaryOp::Add => "add",
        typewright::domain::ts_module::binary_op::BinaryOp::GreaterThan => "gt",
        typewright::domain::ts_module::binary_op::BinaryOp::Subtract => "sub",
        typewright::domain::ts_module::binary_op::BinaryOp::Multiply => "mul",
        typewright::domain::ts_module::binary_op::BinaryOp::Divide => "div",
        typewright::domain::ts_module::binary_op::BinaryOp::Remainder => "rem",
        typewright::domain::ts_module::binary_op::BinaryOp::LessThan => "lt",
        typewright::domain::ts_module::binary_op::BinaryOp::LessThanOrEqual => "le",
        typewright::domain::ts_module::binary_op::BinaryOp::GreaterThanOrEqual => "ge",
      };
      out.push_str(&std::format!("(binary {word} "));
      expr(left, typed, out);
      out.push(' ');
      expr(right, typed, out);
      out.push(')');
    }
    typewright::domain::ts_module::expr::Expr::DomClass(interface) => {
      out.push_str(&std::format!("(name {})", interface.text()));
    }
    typewright::domain::ts_module::expr::Expr::Object(entries) => {
      out.push_str("(object");
      for property in entries {
        match property {
          typewright::domain::ts_module::object_property::ObjectProperty::Named(entry) => {
            out.push_str(" (entry ");
            out.push_str(&string(entry.key()));
            out.push(' ');
            expr(entry.value(), typed, out);
          }
          typewright::domain::ts_module::object_property::ObjectProperty::Spread(source) => {
            out.push_str(" (spread ");
            expr(source, typed, out);
          }
          typewright::domain::ts_module::object_property::ObjectProperty::Computed {
            key,
            value,
          } => {
            out.push_str(" (computed ");
            expr(key, typed, out);
            out.push(' ');
            expr(value, typed, out);
          }
        }
        out.push(')');
      }
      out.push(')');
    }
    typewright::domain::ts_module::expr::Expr::Conditional {
      test,
      consequent,
      alternate,
    } => {
      out.push_str("(cond ");
      expr(test, typed, out);
      out.push(' ');
      expr(consequent, typed, out);
      out.push(' ');
      expr(alternate, typed, out);
      out.push(')');
    }
    typewright::domain::ts_module::expr::Expr::Construct { callee, args } => {
      construct_digest(callee, args, typed, out)
    }
    typewright::domain::ts_module::expr::Expr::Array(items) => array_digest(items, typed, out),
    typewright::domain::ts_module::expr::Expr::AsyncArrow {
      params,
      returns,
      body,
    } => {
      out.push_str("(asyncarrow");
      signature(params, returns.as_ref(), body, typed, out);
      out.push(')');
    }
    typewright::domain::ts_module::expr::Expr::Template {
      head,
      first,
      after_first,
      rest,
    } => {
      out.push_str("(template ");
      out.push_str(&string(head));
      for (value, after) in
        std::iter::once((first.as_ref(), after_first)).chain(rest.iter().map(|(v, a)| (v, a)))
      {
        out.push(' ');
        expr(value, typed, out);
        out.push(' ');
        out.push_str(&string(after));
      }
      out.push(')');
    }
    typewright::domain::ts_module::expr::Expr::OptionalMember { object, property } => {
      out.push_str("(optmember ");
      link(object, typed, out);
      out.push(' ');
      out.push_str(property.as_str());
      out.push(')');
    }
    typewright::domain::ts_module::expr::Expr::Await(operand) => {
      out.push_str("(await ");
      expr(operand, typed, out);
      out.push(')');
    }
    typewright::domain::ts_module::expr::Expr::OptionalCall { callee, args } => {
      out.push_str("(optcall ");
      link(callee, typed, out);
      for arg in args {
        out.push(' ');
        argument(arg, typed, out);
      }
      out.push(')');
    }
    // A crossing prints as its value alone, so it digests as the value.
    typewright::domain::ts_module::expr::Expr::Crossing { value, .. } => node(value, typed, out),
    typewright::domain::ts_module::expr::Expr::ValueArrow {
      params,
      returns,
      value: body,
    }
    | typewright::domain::ts_module::expr::Expr::AsyncValueArrow {
      params,
      returns,
      value: body,
    } => {
      out.push_str(
        if matches!(
          value,
          typewright::domain::ts_module::expr::Expr::AsyncValueArrow { .. }
        ) {
          "(asyncvaluearrow"
        } else {
          "(valuearrow"
        },
      );
      parameters(params, returns.as_ref(), typed, out);
      out.push(' ');
      expr(body, typed, out);
      out.push(')');
    }
    typewright::domain::ts_module::expr::Expr::ForeignGlobal(name) => {
      out.push_str(&format!("(name {})", name.as_str()));
    }
    // Printed as `(import(X) as Promise<unknown>)`, the assertion erased in the JavaScript reading.
    typewright::domain::ts_module::expr::Expr::DynamicImport(specifier) => {
      dynamic_import_digest(&specifier.expr(), typed, out)
    }
    // `/body/flags`: `(regex STR STR)`, the body and the flags quoted.
    typewright::domain::ts_module::expr::Expr::Regex(literal) => {
      out.push_str("(regex ");
      out.push_str(&string(literal.body()));
      out.push(' ');
      out.push_str(&string(literal.flags()));
      out.push(')');
    }
    // Printed through the same import call as a sealed specifier, so it digests the same way, over its expression.
    typewright::domain::ts_module::expr::Expr::DynamicImportComputed(specifier) => {
      dynamic_import_digest(specifier, typed, out)
    }
    // A link of an optional chain, as `optmember` is; its key digests as an index's does.
    typewright::domain::ts_module::expr::Expr::OptionalIndex { object, key } => {
      out.push_str("(optindex ");
      link(object, typed, out);
      key_digest(key, typed, out);
    }
  }
}

/// `(dynimport EXPR)` over `specifier`, inside `(as ... (ty promise (ty unknown)))` in the TypeScript reading: the
/// digest of the one import call `Expr::DynamicImport` and `Expr::DynamicImportComputed` both print through.
fn dynamic_import_digest(
  specifier: &typewright::domain::ts_module::expr::Expr,
  typed: bool,
  out: &mut String,
) {
  if typed {
    out.push_str("(as ");
  }
  out.push_str("(dynimport ");
  expr(specifier, typed, out);
  out.push(')');
  if typed {
    out.push(' ');
    ty(
      &typewright::domain::ts_module::types::TsType::promise(
        typewright::domain::ts_module::types::TsType::Unknown,
      ),
      out,
    );
    out.push(')');
  }
}

/// `(new CALLEE ARG*)`.
fn construct_digest(
  callee: &typewright::domain::ts_module::expr::Expr,
  args: &[typewright::domain::ts_module::argument::Argument],
  typed: bool,
  out: &mut String,
) {
  out.push_str("(new ");
  expr(callee, typed, out);
  for arg in args {
    out.push(' ');
    argument(arg, typed, out);
  }
  out.push(')');
}

/// `(array ARG*)`.
fn array_digest(
  items: &[typewright::domain::ts_module::argument::Argument],
  typed: bool,
  out: &mut String,
) {
  out.push_str("(array");
  for item in items {
    out.push(' ');
    argument(item, typed, out);
  }
  out.push(')');
}

/// One argument or array item: `EXPR` for a value, `(spread EXPR)` for a spread.
fn argument(
  item: &typewright::domain::ts_module::argument::Argument,
  typed: bool,
  out: &mut String,
) {
  match item {
    typewright::domain::ts_module::argument::Argument::Value(value) => expr(value, typed, out),
    typewright::domain::ts_module::argument::Argument::Spread(iterable) => {
      out.push_str("(spread ");
      expr(iterable, typed, out);
      out.push(')');
    }
  }
}

/// `(assign TARGET VALUE)`, VALUE written by `value`.
fn assign_digest(
  target: &typewright::domain::ts_module::reference::Reference,
  typed: bool,
  out: &mut String,
  value: impl FnOnce(&mut String),
) {
  out.push_str("(assign ");
  match target {
    // The printer groups a chain that is the object of an assignment target, so there the chain ends at
    // the object and is wrapped like any other.
    typewright::domain::ts_module::reference::Reference::Member { object, property }
      if in_optional_chain(object) =>
    {
      out.push_str("(member ");
      expr(object, typed, out);
      out.push(' ');
      out.push_str(property.as_str());
      out.push(')');
    }
    typewright::domain::ts_module::reference::Reference::Index { object, key }
      if in_optional_chain(object) =>
    {
      out.push_str("(index ");
      expr(object, typed, out);
      key_digest(key, typed, out);
    }
    _ => reference_digest(target, typed, out),
  }
  out.push(' ');
  value(out);
  out.push(')');
}

/// A sink write as printed: its untyped form with the markup, its LAST value, inside the wrapper's call.
fn sink_digest(
  write: &typewright::domain::ts_module::html_sink::HtmlSinkWrite,
  typed: bool,
  out: &mut String,
) {
  let wrapped = |markup: &typewright::domain::ts_module::expr::Expr, out: &mut String| {
    out.push_str("(call (name typewright$html) ");
    expr(markup, typed, out);
    out.push(')');
  };
  match write.as_untyped_expr() {
    typewright::domain::ts_module::expr::Expr::Assign { target, value } => {
      assign_digest(&target, typed, out, |out| wrapped(&value, out));
    }
    typewright::domain::ts_module::expr::Expr::Call { callee, args } => {
      out.push_str("(call ");
      link(&callee, typed, out);
      if let Some((markup, before)) = args.split_last() {
        for arg in before {
          out.push(' ');
          argument(arg, typed, out);
        }
        out.push(' ');
        match markup {
          typewright::domain::ts_module::argument::Argument::Value(value) => wrapped(value, out),
          typewright::domain::ts_module::argument::Argument::Spread(_) => {
            out.push_str("(unsupported sink-spread)");
          }
        }
      }
      out.push(')');
    }
    _ => out.push_str("(unsupported sink-form)"),
  }
}

/// A name or member read, as the expression it is.
fn reference_digest(
  reference: &typewright::domain::ts_module::reference::Reference,
  typed: bool,
  out: &mut String,
) {
  match reference {
    typewright::domain::ts_module::reference::Reference::Name(name) => {
      out.push_str(&std::format!("(name {})", name.as_str()));
    }
    typewright::domain::ts_module::reference::Reference::Member { object, property } => {
      out.push_str("(member ");
      link(object, typed, out);
      out.push(' ');
      out.push_str(property.as_str());
      out.push(')');
    }
    typewright::domain::ts_module::reference::Reference::Index { object, key } => {
      out.push_str("(index ");
      link(object, typed, out);
      key_digest(key, typed, out);
    }
  }
}

/// ` KEY)`: a string key as `(str STR)`, an integer key as `(num N)`, a run-time key as its expression, then the
/// close of the `(index` node.
fn key_digest(
  key: &typewright::domain::ts_module::index_key::IndexKey,
  typed: bool,
  out: &mut String,
) {
  match key.value() {
    typewright::domain::ts_module::index_key::IndexKeyValue::String(text) => {
      out.push_str(" (str ");
      out.push_str(&string(text));
      out.push(')');
    }
    typewright::domain::ts_module::index_key::IndexKeyValue::Position(position) => {
      out.push_str(" (num ");
      out.push_str(&num(f64::from(position)));
      out.push(')');
    }
    typewright::domain::ts_module::index_key::IndexKeyValue::Computed(key) => {
      out.push(' ');
      expr(key, typed, out);
    }
  }
  out.push(')');
}

/// One type; a nested union is flattened.
fn ty(annotation: &typewright::domain::ts_module::types::TsType, out: &mut String) {
  match annotation {
    typewright::domain::ts_module::types::TsType::Dom(interface) => {
      out.push_str(&std::format!("(ty name {})", interface.text()));
    }
    typewright::domain::ts_module::types::TsType::Lib(lib) => {
      out.push_str(&std::format!("(ty name {})", lib.text()));
    }
    typewright::domain::ts_module::types::TsType::Void => out.push_str("(ty void)"),
    typewright::domain::ts_module::types::TsType::Null => out.push_str("(ty null)"),
    typewright::domain::ts_module::types::TsType::String => out.push_str("(ty string)"),
    typewright::domain::ts_module::types::TsType::Number => out.push_str("(ty number)"),
    typewright::domain::ts_module::types::TsType::Boolean => out.push_str("(ty boolean)"),
    typewright::domain::ts_module::types::TsType::Undefined => out.push_str("(ty undefined)"),
    typewright::domain::ts_module::types::TsType::Unknown => out.push_str("(ty unknown)"),
    typewright::domain::ts_module::types::TsType::ArrayOf(of) => wrapped("(ty array ", of, out),
    typewright::domain::ts_module::types::TsType::PromiseOf(of) => wrapped("(ty promise ", of, out),
    typewright::domain::ts_module::types::TsType::RecordOf(of) => wrapped("(ty record ", of, out),
    typewright::domain::ts_module::types::TsType::Any => out.push_str("(ty any)"),
    typewright::domain::ts_module::types::TsType::FunctionOf { params, returns } => {
      out.push_str("(ty fn (params");
      for (name, param) in params {
        out.push_str(" (bind ");
        out.push_str(name.as_str());
        out.push(' ');
        ty(param, out);
        out.push(')');
      }
      out.push_str(") (returns ");
      ty(returns, out);
      out.push_str("))");
    }
    typewright::domain::ts_module::types::TsType::NodeListOf(of) => wrapped(
      "(ty nodelist ",
      &typewright::domain::ts_module::types::TsType::Dom(of.interface()),
      out,
    ),
    typewright::domain::ts_module::types::TsType::ObjectOf(members) => {
      out.push_str("(ty object");
      for member in members {
        out.push_str(if member.optional { " (opt " } else { " (prop " });
        out.push_str(member.name.as_str());
        out.push(' ');
        ty(&member.ty, out);
        out.push(')');
      }
      out.push(')');
    }
    typewright::domain::ts_module::types::TsType::StringLiteral(text) => {
      out.push_str("(ty literal ");
      out.push_str(&string(text));
      out.push(')');
    }
    typewright::domain::ts_module::types::TsType::BooleanLiteral(value) => {
      out.push_str(if *value {
        "(ty literal true)"
      } else {
        "(ty literal false)"
      });
    }
    typewright::domain::ts_module::types::TsType::Named(name) => {
      out.push_str(&std::format!("(ty name {})", name.ident()));
    }
    typewright::domain::ts_module::types::TsType::Generic(generic) => {
      out.push_str("(ty generic ");
      out.push_str(generic.name().ident().as_str());
      for argument in generic.arguments() {
        out.push(' ');
        ty(argument, out);
      }
      out.push(')');
    }
    typewright::domain::ts_module::types::TsType::ReadonlyArrayOf(of) => {
      wrapped("(ty readonlyarray ", of, out)
    }
    typewright::domain::ts_module::types::TsType::Union(_, _) => {
      let mut members = Vec::new();
      flatten(annotation, &mut members);
      out.push_str("(ty union");
      for member in members {
        out.push(' ');
        ty(member, out);
      }
      out.push(')');
    }
    typewright::domain::ts_module::types::TsType::Qualified(name) => {
      out.push_str("(ty qualified ");
      out.push_str(name.namespace().ident().as_str());
      for member in name.members() {
        out.push(' ');
        out.push_str(member.as_str());
      }
      out.push(')');
    }
    typewright::domain::ts_module::types::TsType::DomOf(of) => {
      if *of.name() == typewright::domain::ts_module::lib_generic::LibGeneric::NodeListOf {
        out.push_str("(ty nodelist");
      } else {
        out.push_str("(ty generic ");
        out.push_str(of.name().text());
      }
      for argument in of.arguments() {
        out.push(' ');
        ty(argument, out);
      }
      out.push(')');
    }
    typewright::domain::ts_module::types::TsType::Never => out.push_str("(ty never)"),
    typewright::domain::ts_module::types::TsType::FunctionWithRest {
      params,
      rest,
      returns,
    } => {
      out.push_str("(ty fn (params");
      for (name, param) in params {
        out.push_str(" (bind ");
        out.push_str(name.as_str());
        out.push(' ');
        ty(param, out);
        out.push(')');
      }
      out.push_str(" (rest (bind ");
      out.push_str(rest.0.as_str());
      out.push(' ');
      wrapped("(ty array ", &rest.1, out);
      out.push_str("))) (returns ");
      ty(returns, out);
      out.push_str("))");
    }
    typewright::domain::ts_module::types::TsType::Import {
      specifier: from,
      name: imported,
    } => {
      out.push_str("(ty import ");
      out.push_str(&string(from));
      out.push(' ');
      out.push_str(imported.as_str());
      out.push(')');
    }
    typewright::domain::ts_module::types::TsType::TypeofGlobalThis => {
      out.push_str("(ty typeof globalThis)");
    }
    typewright::domain::ts_module::types::TsType::TypeofClass(interface) => {
      out.push_str(&std::format!("(ty typeof {})", interface.text()));
    }
  }
}

/// `OPEN TYPE)`: a type that holds exactly one other.
fn wrapped(open: &str, inner: &typewright::domain::ts_module::types::TsType, out: &mut String) {
  out.push_str(open);
  ty(inner, out);
  out.push(')');
}

/// The non-union members of a (possibly nested) union, left to right.
fn flatten<'a>(
  annotation: &'a typewright::domain::ts_module::types::TsType,
  members: &mut Vec<&'a typewright::domain::ts_module::types::TsType>,
) {
  match annotation {
    typewright::domain::ts_module::types::TsType::Union(left, right) => {
      flatten(left, members);
      flatten(right, members);
    }
    other => members.push(other),
  }
}

/// A number: `NaN`, or `0x` and the 16 hex digits of its bits.
fn num(value: f64) -> String {
  if value.is_nan() {
    String::from("NaN")
  } else {
    std::format!("{:#018x}", value.to_bits())
  }
}

/// A string in the digest's one quoting.
pub fn string(text: &str) -> String {
  let mut quoted = String::from("\"");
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
