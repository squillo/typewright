//! typewright-dom-gen: the vendored TypeScript DOM library, modelled, and the crate's hand markers checked against it.
//!
//! Revision History
//! - 2026-11-20T19:13:55Z @AI(typewright-v1 TW-7 step (a), on the owner's rulings "New dom-gen/ root", "Whole file, by area" and "Agreement check"): NEW.
//! - 2026-11-21T01:08:15Z @AI(typewright-v1 TW-7 step (b), on the owner's rulings "Refuse every lib name" and "Two tables"): the generator of the two lib tables, appended last.
//! - 2026-11-21T08:21:34Z @AI(typewright-v1 TW-7 (c)-1, on the owner's rulings "Whole file, by area" and "Markers first"): the areas and the generated markers, appended last.
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's rulings "Traits + prelude", "Exclude them too" and "Generated pub use file"): the member traits, the exclusions and the prelude, appended last.
//! - 2026-11-22T00:32:26Z @AI(typewright-v1 TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism): `assignable_line` declared, appended LAST.
//! - 2026-11-22T22:19:00Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's rulings "Fn1 through Fn5 now", "Void returns only" and "Map structurally"): `map_function` and `function_line` declared, appended LAST.
//! - 2026-11-23T00:41:38Z @AI(typewright-v1 TW-7 (c) dictionaries, on the owner's rulings "Plan's builder", "Read trait", "Extends edges" and "Skip unmapped"): `buildable_dictionaries`, `dictionary_areas`, `dictionary_line`, `dictionary_members`, `dictionary_reads`, `mentions` and `render_dictionary_doc`, appended LAST.
//! - 2026-11-23T06:54:45Z @AI(typewright-v1 TW-7 (c) dictionaries, piece 2, on the owner's ruling "Plan's builder"): `dictionary_builder`, appended LAST.
//! - 2026-11-23T14:07:39Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's rulings "Enum is the marker" and "N prefix, Empty"): `literal_aliases`, `literal_enum_line`, `literal_variant`, `render_literal_enum` and `render_literal_enum_doc`, appended LAST.
//! - 2026-11-23T17:45:01Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's ruling "Annotate the const"): `widening_dictionaries`, appended LAST.
//! - 2026-11-24T16:05:04Z @AI(typewright-v1 TW-7 (c) constants, on the owner's rulings "Read by name" and "Upper-case it"): `constant_line`, `generated_constant`, `owner_constants` and `render_constants`, appended LAST.
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) optional and rest arguments and index reads, on the owner's rulings "Given or None", "Stop at first unmapped" and "Plain Ex, like TsArray"): `trailing`, `trailing_line`, `trailing_parameters` and `index_line` declared, appended LAST.
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) Promise spelling and `then`, class reads and gated globals): `class_members`, `class_read_line`, `global_line`, `global_member`, `global_members`, `map_call`, `promise_line`, `render_class_reads` and `render_globals`, appended LAST.
//! - 2026-11-25T18:23:38Z @AI(typewright-v1 TW-7 (c) class reads): `mapped_call`, in the block appended LAST for this mechanism: `map_call`'s result type.
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): `area_closure`, `hand_key_path`, `key_code`, `key_impl`, `key_impls`, `key_ledger`, `key_map_line`, `key_name`, `key_names`, `listen_line`, `listen_target_impl`, `map_entries`, `read_key_ledger`, `render_event_map`, `render_key_code`, `render_keys`, `render_map_doc`, `reserved_names` and `tables`, appended LAST.
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) TagKey, on the owner's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): `keyed_member`, `render_tag_map`, `tag_line` and `tag_lookup`, appended LAST.
//! - 2026-11-26T14:54:44Z @AI(typewright-v1 TW-7 arrays, on the owner's rulings "Make it NonNull", "New `TsReadonlyArray<T>`" and "Exact element only"): `array_born_dictionaries`, `array_line`, `map_array` and `names_array`, appended LAST.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 TW-7 security landing, on the owner's ruling "One reductive landing first"): `check_sink_names`, appended LAST: the exclusion table's HTML-sink entries against the core's `HTML_SINK_NAMES`.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-2, on the owner's ruling "One reductive landing first"): `refused_tag_line` and `refused_tags`, appended LAST.
//! - 2026-11-27T23:05:48Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.
//! - 2026-11-27T23:08:51Z @AI(typewright-v1 security landing SEC-9, on the owner's ruling "Exclude in dom-gen"): `html_sink_members` and `sink_member_line`, appended LAST.
//! - 2026-11-28T01:06:53Z @AI(typewright-v1 gate speed SPD-2, on the owner's ruling "dom-gen to lane A"): `crate_root`, appended LAST.
//! - 2026-11-28T21:20:00Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Declare the extra global name table generator.
//! - 2026-11-29T03:00:49Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): share the boolean dictionary arms, union history and finite alias expansion.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): register the collection generator modules.
//! - 2026-11-29T20:11:12Z @AI(typewright-v1 TW-7 overloads, on the owner's ruling "Supplied JS arguments (Recommended)"): expose the finite overload selector and its checks.
//! - 2026-11-29T21:39:44Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Checked args to Block::construct (Recommended)"): `constructor_selection`, `zero_constructors`, `render_constructors` and `constructor_line`, appended LAST.
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 tour gap G3, on the owner's rulings "Typed content model (Recommended)" and "Type Range now"): `element_model`, `content_models`, `element_models`, `content_model_impl`, `content_model_line`, and on "Type Range now" `node_writers` and `node_writer_line`, appended LAST; they replace the text door's earlier four modules.
//! - 2026-12-01T17:10:04Z @AI(typewright-v1 SPD-1 step R10, the receipt-test race of the VM verify): `checkout_temp_dir`, the folder in the system temp dir for this checkout's unit-test scratch, appended last, test builds only.
//! - 2026-12-03T20:38:38Z @AI(typewright-v1 G3, on the owner's ruling "Typed content model (Recommended)"): Integrate content-model checks.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `spelling_line`, appended last: the revision line of a generated file whose marker gives `spelling`.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `worker_has`, `render_reach` and `check_reach`, appended last: whether lib.webworker declares a name too, the generated `dom_reach.rs`, and the reach fact of each hand marker.
//! - 2026-12-24T21:19:32Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's ruling "Hand-typed, lib-checked (Recommended)"): the vendored ES2022 lib's pins, its model and the agreement check of the hand ES markers against it, appended last.
//! - 2026-12-28T14:59:17Z @AI(typewright-v1 0.2.0 overlay constructors, on the owner's rulings "Generate single ctors (Recommended)" and "Parameterized only (Recommended)"): `single_constructor_line`, appended last.
//! - 2026-12-28T15:54:43Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's ruling "Keep what lowers (Recommended)"): `lower_interface_header` and `lower_kept_interface`, appended last, so the ES model keeps each member of an interface that lowers.
//! - 2026-12-28T18:55:12Z @AI(typewright-v1 0.2.0 overlay promise, on the owner's ruling "resolve + Error reject (Recommended)"): `expand_hand_alias`, appended last.
//! - 2026-12-28T17:35:44Z @AI(typewright-v1 0.2.0 overlay animate, on the owner's rulings "Generated, with duration (Recommended)" and "Drop no-op keys, 438 (Recommended)"): `number_dictionary`, `narrowed_signature`, `narrowed_member`, `keyed_dictionary`, `no_op_keyframe_key` and `keyframe_animation_line`, appended last.
//! - 2026-12-30T06:00:13Z @AI(typewright-v1 0.2.0 Phase D step (b), Map and Set under the ES check, on the owner's ruling "Check in place (Recommended)"): `es_language_markers`, `generic_owner` and `hand_generic_spelling`, appended last.
//! - 2026-12-30T15:10:22Z @AI(typewright-v1 0.2.0 Phase D step (b), WeakSet, on the owner's ruling "Sealed WeakKey trait (Recommended)"): `es_bound_traits`, appended last.
//! - 2026-12-30T16:02:33Z @AI(typewright-v1 0.2.0 Phase D step (b), .hidden, on the owner's ruling "Generated, with duration (Recommended)"): `narrowed_write` and `narrowed_write_line`, appended last.
//! - 2026-12-31T04:14:43Z @AI(typewright-v1 0.2.0 no scratch trees, on the owner's rulings "Data in, port at the edge (Recommended)" and "Read fixtures + gate (Recommended)"): `checkout_temp_dir` is removed: no test writes a scratch tree any more.

#![forbid(unsafe_code)]

pub mod agreement;
pub mod ancestors;
pub mod check_agreement;
pub mod check_dom_interfaces;
pub mod check_event_keys;
pub mod check_markers;
pub mod check_members;
pub mod classify_interface;
pub mod constructor_object;
pub mod declarations;
pub mod deviation_kind;
pub mod disagreement;
pub mod dom_gen_error;
pub mod dom_interface_tables;
pub mod event_map_of;
pub mod event_type;
pub mod find_member;
pub mod finding;
pub mod fold_member_name;
pub mod fold_type_name;
pub mod function;
pub mod global_binding;
pub mod global_value;
pub mod hand_access;
pub mod hand_dom_interface;
pub mod hand_event_key;
pub mod hand_lib_type;
pub mod hand_marker;
pub mod hand_member;
pub mod hand_spelling;
pub mod hand_surface;
pub mod hand_type;
pub mod hand_type_text;
pub mod heritage;
pub mod interface;
pub mod interface_class;
pub mod is_subtype;
pub mod keyword;
pub mod ledger_entry;
pub mod ledger_file;
pub mod lib_names;
pub mod lib_type;
pub mod literal;
pub mod lower_annotation;
pub mod lower_function;
pub mod lower_interface;
pub mod lower_literal;
pub mod lower_member;
pub mod lower_member_key;
pub mod lower_namespace;
pub mod lower_parameters;
pub mod lower_signature;
pub mod lower_statements;
pub mod lower_type;
pub mod lower_type_alias;
pub mod lower_type_name;
pub mod lower_type_parameters;
pub mod lower_variable;
pub mod member;
pub mod member_key;
pub mod member_kind;
pub mod merge_interface;
pub mod namespace;
pub mod normalize_type;
pub mod parameter;
pub mod parse_declarations;
pub mod parse_ledger;
pub mod read_dom_interface_fn;
pub mod read_ex_owner;
pub mod read_hand_sources;
pub mod read_hand_surface;
pub mod read_match_arms;
pub mod read_member_fn;
pub mod read_spelling;
pub mod read_vendored;
pub mod reconcile_ledger;
pub mod render_type;
pub mod rust_keywords;
pub mod sha256_hex;
pub mod signature;
pub mod source_text;
pub mod split_words;
pub mod substitute_defaults;
pub mod syn_hand_type;
pub mod syn_path_end;
pub mod syn_segment_type;
pub mod syn_string_literal;
pub mod syn_trailing_expr;
pub mod type_alias;
pub mod type_names;
pub mod type_parameter;
pub mod typeof_alias;
pub mod vendor_directory;
pub mod vendored_file;
pub mod vendored_files;
pub mod worker_shared;

// TW-7 step (b): the generator of `LibClass` and `LibType` (the owner's ruling "Two tables"), appended last.
pub mod build_lib_tables;
pub mod declared_lib_names;
pub mod generated_files;
pub mod lib_entry;
pub mod lib_name_order;
pub mod lib_tables;
pub mod render_lib_enum;
pub mod render_lib_names;

// TW-7 (c)-1: the areas and the generated markers (the owner's rulings "Whole file, by area" and "Markers first"),
// appended last.
pub mod area_dependencies;
pub mod area_files;
pub mod area_module;
pub mod area_rule;
pub mod area_table;
pub mod assign_areas;
pub mod files_under;
pub mod format_rust;
pub mod generated;
pub mod hand_marker_path;
pub mod marker_names;
pub mod marker_spelling;
pub mod read_area_table;
pub mod render_area_module;
pub mod render_dom_module;
pub mod render_marker;
pub mod render_marker_doc;

// TW-7 (c)-2: the generated member traits and the prelude (the owner's rulings "Traits + prelude", "Exclude them too" and
// "Generated pub use file"), appended last.
pub mod exclusion;
pub mod exclusion_table;
pub mod generated_member;
pub mod is_deprecated;
pub mod map_type;
pub mod mapped_type;
pub mod member_code;
pub mod member_files;
pub mod owner_members;
pub mod read_exclusions;
pub mod render_cfg;
pub mod render_member_trait;
pub mod render_members_doc;
pub mod render_prelude;
pub mod render_shared_members;
// TW-7 (c)-3, appended LAST: the revision line of a generated file whose members take `Assignable` arguments.
pub mod assignable_line;
// TW-7 (c) FnN, appended LAST: a function signature as its `FnN` marker, and the revision line of a generated file
// whose members name one.
pub mod function_line;
pub mod map_function;
// TW-7 (c) dictionaries, appended LAST: a dictionary's members, which dictionaries can be built, their areas, their
// reads, their files' doc and the revision line of a file that names one.
pub mod buildable_dictionaries;
pub mod dictionary_areas;
pub mod dictionary_line;
pub mod dictionary_members;
pub mod dictionary_reads;
pub mod mentions;
pub mod render_dictionary_doc;
// TW-7 (c) dictionaries, piece 2, appended LAST: a dictionary's builder.
pub mod dictionary_builder;
// TW-7 (c) literal enums, appended LAST: the string-literal types, their variants, their files and the revision line
// of a file that names one.
pub mod literal_aliases;
pub mod literal_enum_line;
pub mod literal_variant;
pub mod render_literal_enum;
pub mod render_literal_enum_doc;
// TW-7 (c) literal enums, appended LAST on the owner's ruling "Annotate the const": the dictionaries that hold a
// literal type.
pub mod widening_dictionaries;
// TW-7 (c) constants, appended LAST: a marker's constants, each one's item, the impl that holds them and the
// revision line of a file that holds one.
pub mod constant_line;
pub mod generated_constant;
pub mod owner_constants;
pub mod render_constants;
// TW-7 (c) optional and rest arguments, appended LAST: the optional and rest parameters a method's call takes, and
// the revision line of a generated file whose members take them or leave them out.
pub mod trailing;
pub mod trailing_line;
pub mod trailing_parameters;
// TW-7 (c) index reads, appended LAST: the revision line of a generated file whose member is an index read.
pub mod index_line;
// TW-7 (c) Promise spelling and `then`, class reads and gated globals, appended LAST: the shared call mapping, a
// class's statics, the globals, and the revision lines of a file that names a promise, a class or a global.
pub mod class_members;
pub mod class_read_line;
pub mod global_line;
pub mod global_member;
pub mod global_members;
pub mod map_call;
pub mod mapped_call;
pub mod promise_line;
pub mod render_class_reads;
pub mod render_globals;
// TW-7 (c) EventIn/listen, appended LAST: the key ledger and its check, the keys' names, each map's entries and impls,
// their files, the listen targets, the revision lines of the files that hold them, and the three tables as one.
pub mod area_closure;
pub mod hand_key_path;
pub mod key_code;
pub mod key_impl;
pub mod key_impls;
pub mod key_ledger;
pub mod key_map_line;
pub mod key_name;
pub mod key_names;
pub mod listen_line;
pub mod listen_target_impl;
pub mod map_entries;
pub mod read_key_ledger;
pub mod render_event_map;
pub mod render_key_code;
pub mod render_keys;
pub mod render_map_doc;
pub mod reserved_names;
pub mod tables;
// TW-7 (c) TagKey, appended LAST: the tag maps' lookup order, their files, the keyed members and their revision line.
pub mod keyed_member;
pub mod render_tag_map;
pub mod tag_line;
pub mod tag_lookup;
// TW-7 (c) arrays, appended LAST: an array as its marker, whether a text names one, the dictionaries only arrays made
// buildable, and the revision line of a generated file the arrays mechanism changed.
pub mod array_born_dictionaries;
pub mod array_line;
pub mod map_array;
pub mod names_array;
// TW-7 security landing (the owner's ruling "One reductive landing first"), appended LAST: the exclusion table's HTML sinks
// against the core's one table of HTML-sink names.
pub mod check_sink_names;
// The security landing (SEC-2), appended LAST: the tags that get no key (`script`), and the revision line of a tag
// map that declares one.
pub mod refused_tag_line;
pub mod refused_tags;
// The security landing (SEC-9, the owner's ruling "Exclude in dom-gen"), appended LAST: the HTML-sink members no generated
// member may be named, and the revision line of a file that lost one.
pub mod html_sink_members;
pub mod sink_member_line;
// Gate speed SPD-2, appended LAST: the one path every read of the typewright checkout starts from.
pub mod crate_root;

// Additional occupied names in the two platform value namespaces.
mod web_global_names;
// The named dictionary arms of boolean unions.
mod boolean_dictionary;
// The generated revision for unions of a primitive and a DOM type.
mod named_union_line;
// Expand finite alias chains in structural union arms.
mod expand_union;

/// The checked declarations of the two generic collection markers.
pub mod collection;

/// Generic interfaces for which the model checks the element bound.
pub mod generic_marker_names;

/// Map a generic collection only when the element satisfies its bound.
pub mod map_collection;

/// A collection marker and its declared members.
pub mod render_generic_marker;

/// Revision history of generic collection members.
pub mod collection_line;

/// Overload selection for finite instance calls.
pub mod overload_selection;

/// Overload disjoint for finite instance calls.
pub mod overload_disjoint;

/// Overload label for finite instance calls.
pub mod overload_label;

/// The history of generated overloads.
pub mod overload_line;

/// The supplied widths of an overloaded class constructor.
pub mod constructor_selection;

/// The classes whose constructor may take no argument: the WebIDL-cited allowlist.
pub mod zero_constructors;

/// A class's checked constructor arguments, one function per supplied width.
pub mod render_constructors;

/// The history of generated constructors.
pub mod constructor_line;

/// One of the five content models dom-gen gives a concrete element marker.
pub mod element_model;

/// The pinned content model of every concrete element interface, each with its reason.
pub mod content_models;

/// The concrete element interfaces and the content model each has.
pub mod element_models;

/// A concrete element marker's `ContentModel` impl.
pub mod content_model_impl;

/// The history of the generated `ContentModel` impls.
pub mod content_model_line;

/// The generated node writers the typed content model leaves out.
pub mod node_writers;

/// The history of the files whose owner lost a node writer.
pub mod node_writer_line;

/// The history of the files whose marker gives its spelling.
pub mod spelling_line;

/// Whether lib.webworker.d.ts declares a lib.dom name too: a generated marker's reach, and the lib tables' `in_worker`.
pub mod worker_has;

/// `src/rust/dom_reach.rs`: the reach of every generated marker.
pub mod render_reach;

/// Each hand marker's reach against whether lib.webworker.d.ts declares its class.
pub mod check_reach;

// 0.2.0 Phase D step (b), appended LAST (the owner's ruling "Hand-typed, lib-checked (Recommended)"): the vendored
// ES2022 lib, modelled for the agreement check only, and the hand ES markers checked against it.
/// The vendored ES2022 lib's files and their SHA-256 pins.
pub mod es_lib_files;

/// The ES lib's model: what it represents, and what it leaves out with why.
pub mod es_lib;

/// The names a top-level statement declares.
pub mod statement_names;

/// The ES lib's files, modelled declaration by declaration.
pub mod model_es_lib;

/// A hand `Block` method that constructs an ES built-in.
pub mod hand_constructor;

/// The hand ES markers' spellings and constructors.
pub mod es_surface;

/// The hand ES markers' spellings and constructors, read with syn.
pub mod read_es_surface;

/// Each hand ES marker's spelling, ancestry and reach.
pub mod check_es_markers;

/// Each hand ES constructor against its class's construct signatures.
pub mod check_es_constructors;

/// The hand ES markers against the ES lib's model.
pub mod check_es_agreement;

/// The revision line of a generated file that offers a single-signature constructor.
pub mod single_constructor_line;

/// One interface declaration's name, type parameters, heritage and line, without its members.
pub mod lower_interface_header;

/// One interface declaration with every member that lowers, and why each other one does not.
pub mod lower_kept_interface;

/// A hand type with each type alias it names replaced by the type the alias stands for.
pub mod expand_hand_alias;

// The named dictionary arms of number unions.
mod number_dictionary;

/// A lib.dom signature with each listed parameter narrowed to one arm of its union.
pub mod narrowed_signature;

/// The type a listed dictionary member's setter takes in place of a union no rule maps.
pub mod narrowed_member;

/// The interface whose properties key a listed dictionary's index signature.
pub mod keyed_dictionary;

/// A CSS property that does nothing as a keyframe's key.
pub mod no_op_keyframe_key;

// The generated revision for `Animatable.animate`'s listed narrowings.
mod keyframe_animation_line;

/// The language markers the ES check reads where they live.
pub mod es_language_markers;

/// The type arguments a generic owner is given by its `impl Ex` blocks.
pub mod generic_owner;

/// What a generic marker's `spelling` gives.
pub mod hand_generic_spelling;

/// The sealed traits that stand for an ES lib type a generic interface is constrained by.
pub mod es_bound_traits;

/// The type a listed property's write takes in place of a union no rule maps.
pub mod narrowed_write;

/// The revision line of a generated file that offers a narrowed write.
pub mod narrowed_write_line;
