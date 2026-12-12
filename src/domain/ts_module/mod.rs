//! The typed script model and its one printer — filled by M1A, M1B and W1B-MODEL, each the sole
//! editor of its own leaf files (typewright-v1 plan §5.3).
//!
//! The program IS this typed value; its TypeScript rendering is for review and the type verdict, and
//! its JavaScript is the type-erased projection (`compile_native`, plan D4; the owner's R-Q). Per the owner's
//! F3 ruling the body nodes are LANGUAGE-NEUTRAL: `expr` and `stmt` carry no TypeScript-only
//! syntax, so the Python printer (`domain::py_module`, W5-HERMES) prints the same nodes; the
//! TypeScript-only nodes (`types`, `decl`, and the `export` forms in `module`) stay here. There is
//! no node that prints caller text verbatim except the counted `LegacyHtmlSink` (plan D10), and no
//! map is iterated anywhere in the printer (plan D11). the design book ch15 §527.
//!
//! PARTLY FILLED (2026-10-15, the subset the first generated seam needs): `literal`, `expr`,
//! `stmt`, `types`, `module` (the house IIFE), `projection`, `print_style`, `printer`, and the
//! leaves of the two later groups below: the model leaves `binary_op`, `unary_op`, `member_name`,
//! `reference`, `binding`, `dom_interface`, and the crate-private printer parts `token`,
//! `script_writer`, `precedence`, `expr_printer`, `type_printer`, `annotation_printer`,
//! `binding_printer`, `block_printer`, `stmt_printer`. STILL PLACEHOLDERS: `decl`,
//! `html_sink`, `ident`, `layout`, `param_slot`, `regex_literal`, `trailing_comment`.
//!
//! Revision History
//! - 2026-10-15T02:40:00Z @AI(typewright-v1 W0-A): NEW. Sixteen placeholder leaves declared; no items.
//! - 2026-10-15T19:50:00Z @AI(typewright-v1 M1A + M1B partial, the subset the first generated seam needs):
//!   nine leaves appended LAST-POSITION as a second group after a blank line (four public model
//!   leaves, five crate-private printer parts; alphabetical inside the group, so rustfmt's module
//!   reordering moves nothing); the sixteen charter lines are unchanged.
//! - 2026-10-15T20:30:00Z @AI(typewright-v1 M1A + M1B partial, review fix): W0-A's F3 sentence restored
//!   verbatim (the 19:50 rewording is withdrawn). In the second group `writer` is renamed
//!   `script_writer` (a file is named for its item; that group was never shipped). Six leaves are
//!   appended LAST-POSITION as a third group after a blank line, alphabetical inside it: the model
//!   leaves `binding` (moved out of `ident`, which is W0-A's placeholder again) and `dom_interface`,
//!   and the printer parts `annotation_printer`, `binding_printer`, `block_printer`, `stmt_printer`
//!   (one crate-visible function per file). The sixteen charter lines are unchanged.
//! - 2026-10-23T18:41:00Z @AI(typewright-v1 P1): five leaves appended LAST-POSITION as a fourth group
//!   after a blank line: the ES module form (`import_clause`, `import_name`, `module_item`) and its
//!   printer parts (`iife_printer`, `module_item_printer`). No earlier line moved.
//! - 2026-11-06T01:05:04Z @AI(typewright-v1 D0): `host_member` declared, appended LAST: the host member names as consts.
//! - 2026-11-08T20:43:29Z @AI(typewright-v1 W6 landing): `css_property` and `html_attribute` declared, appended LAST: the CSS property and HTML attribute names, one home each.
//! - 2026-11-09T21:09:25Z @AI(typewright-v1 /loop, the STC lane request for EB-4 Firefox): `fragment` is filled (no longer a placeholder) and `fragment_printer` declared beside it (the public print entry for a `Fragment`); inserted in the first block in rustfmt order, so no existing line moved.
//! - 2026-11-15T02:05:00Z @AI(typewright-v1 TW-11 S1, L11): `comment` and `comment_printer` declared, appended last.
//! - 2026-11-15T03:40:00Z @AI(typewright-v1 TW-11 S1, L1): `function_decl` and `function_decl_printer` declared, appended last.
//! - 2026-11-18T00:00:00Z @AI(typewright-v1 TW-11 L7): `try_rest` (L7) and `index_key` (L4) were declared without a line here; `switch_case` declared, appended last.
//! - 2026-11-18T01:00:00Z @AI(typewright-v1 TW-11 L10): `type_member` and `return_annotation_printer` declared, appended last.
//! - 2026-11-18T02:30:00Z @AI(typewright-v1 TW-11 L8): `class_field`, `class_constructor`, `class_method`, `class_decl` and `class_printer` declared, appended last.
//! - 2026-11-18T02:50:00Z @AI(typewright-v1 TW-11 L10): `node_interface` declared, appended last.
//! - 2026-11-18T05:06:00Z @AI(typewright-v1 TW-11, spread): `argument` declared, appended last.
//! - 2026-11-15T04:55:00Z @AI(typewright-v1 TW-11 S1, L13): `json_expr` declared, appended last.
//! - 2026-11-18T13:04:00Z @AI(typewright-v1 TW-11 L10, named types): `type_name` and `generic_type` declared, appended last.
//! - 2026-11-18T13:30:00Z @AI(typewright-v1 TW-11 L8, destructuring): `pattern`, `pattern_property`, `pattern_element`, `destructuring` and `pattern_printer` declared, appended last.
//! - 2026-11-18T19:46:00Z @AI(typewright-v1 TW-11, Trusted Types): `trusted_types_declaration_printer`, `trusted_types_policy_type`, `trusted_types_prelude` and `trusted_types_printer` declared.
//! - 2026-11-19T03:57:44Z @AI(typewright-v1, declaration slice, on the owner's rulings "Both" and "Next, after keyed record"): `interface_decl`, `interface_printer` and `type_alias_decl`, appended LAST.
//! - 2026-11-20T03:37:20Z @AI(typewright-v1 TW-10 E8, the vocabulary parameter, on the owner's ruling "Generic now, Page in core"): `vocabulary` and `page` declared, appended last.
//! - 2026-11-21T01:11:43Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): `lib_class`, `lib_generic` and `lib_type`, the generated tables of lib.dom names, appended last.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 TW-7 security landing, on the owner's ruling "One reductive landing first"): `html_sink_names`, the one table of HTML-sink member names, appended last.
//! - 2026-11-28T20:39:28Z @AI(typewright-v1 iteration landing I4, on the owner's ruling "Replace with a match"): declare the arms of a match.
//! - 2026-11-28T21:04:24Z @AI(typewright-v1 TW-11 L8, on the owner's ruling "Object spread, Nested rest, Class static blocks, Run-time computed key"): expose the object property model.
//! - 2026-11-28T21:27:42Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Declare the shared factory type constructor.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): expose checked DOM generic annotations.
//! - 2026-12-05T01:48:55Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `extension_url`, `import_specifier` and `static_path`, appended last, for the dynamic import.
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 19-char-class, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `char_class`, appended last.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T02:53:08Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): `qualified_type_name`, appended last.
//! - 2026-12-12T16:45:17Z @AI(typewright-v1 G24-G26, for the PRD-824-EXT STC lead): `ambient_interface_printer`, appended last: the public door that prints an interface with no `export` (G26).

pub mod decl;
pub mod expr;
pub mod fragment;
pub mod fragment_printer;
pub mod html_sink;
pub mod ident;
pub mod layout;
pub mod literal;
pub mod module;
pub mod param_slot;
pub mod print_style;
pub mod printer;
pub mod projection;
pub mod regex_literal;
pub mod stmt;
pub mod trailing_comment;
pub mod types;

pub mod binary_op;
pub(crate) mod expr_printer;
pub mod member_name;
pub(crate) mod precedence;
pub mod reference;
pub(crate) mod script_writer;
pub(crate) mod token;
pub(crate) mod type_printer;
pub mod unary_op;

pub(crate) mod annotation_printer;
pub mod binding;
pub(crate) mod binding_printer;
pub(crate) mod block_printer;
pub mod dom_interface;

// PRD-608-EXT ONS-6 (2026-10-20): the object-literal entry, appended LAST.
pub mod object_entry;
pub(crate) mod stmt_printer;

// typewright-v1 P1 (2026-10-23): the ES module form, appended LAST after a blank line, alphabetical
// inside the group: the model leaves `import_clause`, `import_name`, `module_item` and the printer
// parts `iife_printer`, `module_item_printer`.
pub(crate) mod iife_printer;
pub mod import_clause;
pub mod import_name;
pub mod module_item;
pub(crate) mod module_item_printer;

// typewright-v1 D0 (2026-11-06): the host member names, one home, appended LAST.
pub mod host_member;

// typewright-v1 W6 landing (2026-11-08): the CSS property names and the HTML attribute names, one home each, appended LAST.
pub mod css_property;
pub mod html_attribute;
// typewright-v1 TW-11 S1 (L11): the comment node and its printer, appended last.
pub mod comment;
pub(crate) mod comment_printer;
// typewright-v1 TW-11 S1 (L1): the function declaration and its printer, appended last.
pub mod function_decl;
pub(crate) mod function_decl_printer;
// typewright-v1 TW-11 S1 (L13): a JSON value as a model expression, appended last.
pub mod json_expr;
// typewright-v1 TW-11 L7: what follows a `try` block, appended last.
pub mod try_rest;
// typewright-v1 TW-11 L4: the literal key of a computed member access, appended last.
pub mod index_key;
// typewright-v1 TW-11 L7: one case of a `switch`, appended last.
pub mod switch_case;
// typewright-v1 TW-11 L10: one property of an object type, appended last.
pub mod type_member;
// typewright-v1 TW-11 L10: a return annotation, which groups a function type, appended last.
pub(crate) mod return_annotation_printer;
// typewright-v1 TW-11 L8: a class declaration, its members and its printer, appended last.
pub mod class_constructor;
pub mod class_decl;
pub mod class_field;
pub mod class_method;
pub(crate) mod class_printer;
// typewright-v1 TW-11 L10: a DOM interface that is a node, what a `NodeListOf<T>` holds, appended last.
pub mod node_interface;

pub mod argument;

// typewright-v1 TW-11 L10: a type the model has no variant for, by name, bare or with type arguments.
pub mod generic_type;
pub mod type_name;

// typewright-v1 TW-11 L8: destructuring declarations, the pattern model and its printer.
pub mod destructuring;
pub mod interface_decl;
pub(crate) mod interface_printer;
pub mod pattern;
pub mod pattern_element;
pub(crate) mod pattern_printer;
pub mod pattern_property;
pub(crate) mod trusted_types_declaration_printer;
pub(crate) mod trusted_types_policy_type;
pub(crate) mod trusted_types_prelude;
pub(crate) mod trusted_types_printer;
pub mod type_alias_decl;

// typewright-v1 TW-10 E8, the vocabulary parameter (2026-11-20), appended last.
pub mod page;
pub mod vocabulary;

// typewright-v1 TW-7 step (b), the generated lib tables (the owner's ruling "Two tables", 2026-11-21), appended last.
pub mod lib_class;
pub mod lib_generic;
pub mod lib_type;

// typewright-v1 TW-7 security landing, the one table of HTML-sink member names (the owner's ruling "One reductive landing first"), appended last.
pub mod html_sink_names;

// The arms of a match, each with its exit.
pub mod match_arms;
// Ordered properties of an object literal.
pub mod object_property;
// The factory type built from the policy method in use.
pub(crate) mod trusted_types_factory_type;

/// Checked generic DOM annotations.
pub mod dom_generic;

// The URL of a file inside the extension's package, as `chrome.runtime.getURL` makes it.
pub mod extension_url;
// What a dynamic `import(specifier)` loads: a constant path or an extension URL.
pub mod import_specifier;
// A path fixed when the Rust program is compiled.
pub mod static_path;
// `CharClass`: the closed regular-expression character classes.
pub mod char_class;
// `QualifiedTypeName`: a type reached through a namespace the program does not declare, `chrome.runtime.Port`.
pub mod qualified_type_name;
// An interface printed alone with no `export`, for a script's declaration file (G26).
pub mod ambient_interface_printer;
