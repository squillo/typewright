//! The typed layer: build a script from typed values so an ill-typed one has no constructor.
//!
//! typewright-v1 TW-3 (the spike). A construction FACADE over the one body model (`ts_module`): it adds
//! no node, no printer and no encoder. An expression is an `Ex<'s, T>` whose `T` is a sealed Rust
//! marker for one TypeScript type; a declared name is a `Var<'s, T>`; a function body is a `Block`;
//! a whole module is `Script::iife`. Rust refuses the type errors (adding a string to a number,
//! reading a member through a possibly-null value, a handler whose parameter does not match its
//! event); a build-time `BuildError` refuses what Rust cannot see (a re-declared or out-of-scope
//! name). Every marker is spelled, and annotations are DERIVED from the marker and never supplied, so one
//! cannot lie.
//!
//! What is deliberately not here: `any`, `as`, `!`, a caller-supplied type argument, a mutable
//! binding (so narrowing cannot be invalidated by assignment). The one exception is the sealed timer
//! cell (`timer_cell`), whose value is never an `Ex`, so nothing narrows it. There is no untyped call: foreign code
//! is reached only through a contract the consumer declares (`module_contract`, checked by `Ex<Unknown>::narrow`).
//! See the PRD's sound-subset section.
//!
//! Revision History
//! - 2026-12-04T00:59:32Z @AI(typewright-v1 G10, on the owner's ruling "Also dynamic and ID refs"): Share checked labels with whole-control construction.
//! - 2026-10-22T14:50:00Z @AI(typewright-v1 TW-3): NEW. The spike: the click-listener subset.
//! - 2026-10-23T00:40:00Z @AI(typewright-v1 TW-4): the rest of the shipped hero's listeners: `ended` and
//!   `play` events, `HtmlElement`, `Unknown`, `AnyFunction` + `UntypedArg`, `GlobalThis`.
//! - 2026-11-08T20:43:29Z @AI(typewright-v1 W6 landing): `transition_end` and `transition_cancel` declared, appended LAST: the two transition events.
//! - 2026-11-18T21:50:53Z @AI(typewright-v1 TW-11, typed index): `ts_array` and `or_undefined` declared, appended LAST: an array read by a run-time index, `T | undefined`.
//! - 2026-11-19T00:03:26Z @AI(typewright-v1 TW-11, record read, on the owner's rulings "Own-property guard" and "Annotated const"): `ts_record` declared, appended LAST.
//! - 2026-11-19T02:26:37Z @AI(typewright-v1 TW-11, write contract, on the owner's rulings "All three" and "Annotated const" (the map card)): `ts_map` declared, appended LAST.
//! - 2026-11-19T02:34:36Z @AI(typewright-v1 TW-11, write contract, on the owner's rulings "All three" and "Write only; reads guarded"): `slot` declared, appended LAST.
//! - 2026-11-19T03:11:47Z @AI(typewright-v1 TW-11, keyed record, on the owner's rulings "Typed key, no guard", "Object type" and "Read and write"): `keyed_record` and `record_key` declared, appended LAST.
//! - 2026-11-19T15:56:14Z @AI(typewright-v1, the Rust front end, on the owner's ruling "Trace its serde impl"): `serde_trace` declared behind the `serde-trace` feature, appended LAST: a Rust type's serde impl, traced, as declarations of the data model.
//! - 2026-11-20T06:29:23Z @AI(typewright-v1 TW-10 E3, the typed environment typestate): `place`, `place_seal`, `has`, `dom` and the four place markers declared, appended LAST: a typed script's environment as a type.
//! - 2026-11-21T14:33:06Z @AI(typewright-v1 TW-7 (c)-2, on the owner's ruling "Traits + prelude"): `member_seal` declared, appended LAST: the seal of the generated member traits.
//! - 2026-11-22T00:32:26Z @AI(typewright-v1 TW-7 (c)-3, the plan's "`Assignable` and `T <: T|null`" mechanism): `assignable` declared, appended LAST, with `dom-core`.
//! - 2026-11-22T22:10:42Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's ruling "Fn1 through Fn5 now"): `fn1` to `fn5` declared, appended LAST, with no feature, as `fn0` is.
//! - 2026-11-22T22:25:22Z @AI(typewright-v1 TW-7 (c) FnN, on the owner's ruling "Fn1 through Fn5 now"): `arrow` declared, appended LAST: the result of building one of their arrows.
//! - 2026-11-23T06:51:45Z @AI(typewright-v1 TW-7 (c) dictionaries, piece 2, on the owner's ruling "Plan's builder"): `dictionary` declared, appended LAST, with `dom-core`: a generated dictionary's value being built.
//! - 2026-11-23T14:07:39Z @AI(typewright-v1 TW-7 (c) literal enums, on the owner's ruling "Enum is the marker"): `literal_enum` declared, appended LAST, with `dom-core`: a DOM string-literal type's values.
//! - 2026-11-24T16:05:04Z @AI(typewright-v1 TW-7 (c) constants, on the owner's ruling "Read by name"): `dom_constant` declared, appended LAST, with `dom-core`: a DOM type's constant, read by name from its class or a value.
//! - 2026-11-25T03:53:57Z @AI(typewright-v1 TW-7 (c) optional and rest arguments, on the owner's ruling "Given or None"): `optional_arg` and `optional_parts` declared, appended LAST, with `dom-core`: what a generated member's optional parameter takes (`&value` or `None`), and, sealed, the parts it passes on.
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) class reads, on the owner's ruling "Class handle"): `class_of` declared, appended LAST, with `dom-core`: the class of a DOM type as a value, whose statics its generated class reads offer.
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): `key_seal`, `event_map`, `event_name`, `event_in` and `listen_target` declared, appended LAST, with `dom-core`: the event keys, their maps, and the targets `Block::listen` takes.
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) TagKey, on the owner's rulings "`TagIn<M>` + first-wins TagKey", "Checked ledger" and "Required-parameter shapes"): `tag_map`, `tag_name`, `tag_in` and `tag_key` declared, appended LAST, with `dom-core`: the tag keys and their maps.
//! - 2026-11-26T13:38:59Z @AI(typewright-v1 TW-7 arrays, on the owner's ruling "New `TsReadonlyArray<T>`"): `ts_readonly_array`, appended last, with no feature, as `ts_array` has none.
//! - 2026-11-27T23:05:48Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.
//! - 2026-11-28T20:38:57Z @AI(typewright-v1 iteration landing I3, on the owner's ruling "Full combinator set"): expose the value return and array element bounds.
//! - 2026-11-28T21:05:19Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): Support consumer-declared globals and constant script URLs.
//! - 2026-11-28T22:15:57Z @AI(typewright-v1 TW-7 unions, on the owner's ruling "All of §2, arrays first (Recommended)"): expose the scalar-or-array marker with generated members.
//! - 2026-11-28T22:15:43Z @AI(typewright-v1 TW-11 typed async, on the owner's ruling "Expression body when it can"): expose async bodies and promise resolution types.
//! - 2026-11-28T22:21:00Z @AI(typewright-v1 TW-11 Unicode bindings, on the owner's ruling "A name enum per position"): expose the checked input to a typed declaration.
//! - 2026-11-29T03:00:49Z @AI(typewright-v1 TW-7 general unions, on the owner's ruling "Structural name (Recommended)"): expose the primitive pairs and boolean-or-dictionary markers with dom-core and the CSS numeric union with dom-css.
//! - 2026-11-29T17:50:33Z @AI(typewright-v1 typed fixes, on the owner's ruling "Settled payloads only (Recommended)"): Declare the record entry proof.
//! - 2026-11-29T18:14:02Z @AI(typewright-v1 TW-7 string or URL, on the owner's ruling "Structural name (Recommended)"): expose the union with the URL marker.
//! - 2026-11-29T20:10:57Z @AI(typewright-v1 TW-7 string or Algorithm, on the owner's ruling "Structural name (Recommended)"): expose the union with the Algorithm dictionary.
//! - 2026-11-29T21:30:41Z @AI(typewright-v1 TW-7 string or URLPatternInit, on the owner's ruling "Structural name (Recommended)"): expose the union with the URLPatternInit dictionary, with dom-core.
//! - 2026-11-29T21:45:17Z @AI(typewright-v1 TW-7 overloads slice 2, on the owner's ruling "Checked args to Block::construct (Recommended)"): `ctor_args` and `constructed` declared, appended LAST, with `dom-core`: a constructor overload's checked arguments and the class a constructed value's `new` reads.
//! - 2026-12-01T20:06:51Z @AI(typewright-v1 tour gaps G5 and G6, on the owner's rulings "Arrow-only, sealed id (Recommended)" and "Sealed timer cell (Recommended)"): `timeout_id`, `set_timeout`, `clear_timeout` and `timer_cell` declared, appended LAST, in every build; the timer cell is named as the one mutable binding.
//! - 2026-12-01T18:07:40Z @AI(typewright-v1 tour gap G8, on the owner's ruling "Build all three (Recommended)"): `plain_text` declared, appended LAST, with no feature: the types `Block::string_of` takes, a number and a boolean.
//! - 2026-12-01T18:26:27Z @AI(typewright-v1 tour gap G9, on the owner's rulings "Typed list recursion (Recommended)" and "Arm ends the step (Recommended)"): `iterable`, `in_walk`, `walk_body` and `step` declared, and `walk`, `again`, `stop` and `when` added as private modules of impls, appended LAST, with no feature: the lists `Block::walk` visits, the walk body's block and its brand, the step its body and arms end in, and the four methods.
//! - 2026-12-03T20:29:30Z @AI(typewright-v1 G5/G6, on the owner's ruling "Sealed timer cell (Recommended)"): Integrate the typed timer door and cell on the current scoped builder.
//! - 2026-12-03T20:31:42Z @AI(typewright-v1 G3, on the owner's ruling "Typed content model (Recommended)"): Expose the element content kinds and the typed range.
//! - 2026-12-03T20:47:01Z @AI(typewright-v1 G8, on the owner's ruling "Guard NaN and blank (Recommended)"): Bind the conversion once and return early on blank text or NaN.
//! - 2026-12-03T21:00:47Z @AI(typewright-v1 G7, on the owner's ruling "Decoder from data model (Recommended)"): Keep the JSON value unknown across the promise boundary.
//! - 2026-12-03T20:55:02Z @AI(typewright-v1 tour rebuild, on the owner's ruling "Rebuild on typed layer"): Build and check the typed tour replacement.
//! - 2026-12-03T21:03:33Z @AI(typewright-v1 G10, on the owner's ruling "Right after the model (Recommended)"): Append only text admitted by the receiver.
//! - 2026-12-03T21:35:39Z @AI(typewright-v1 accessible construction, on the owner's ruling "Right after the model (Recommended)"): Require a nonblank label when constructing a native button.
//! - 2026-12-04T03:24:23Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Expose the typed interval operations.
//! - 2026-12-05T01:48:55Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `dynamic_import`, appended last: `Block::dynamic_import`, a promise of `unknown`.
//! - 2026-12-05T02:26:09Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): the extension page's typed builders, each appended last: `try_catch`, `if_else`, `ts_set`, `set_of`, `string_ops`, `math_random`, `radix`, `number_text`, `if_array`, `readonly_length`, `json_value`, `json_text`, `json_parse`, `json_stringify`, `json_field`, `json_decode`, `chrome_call`, `runtime_port`, `chrome_runtime`, `chrome_storage`, `chrome_permissions`, `chrome_scripting`; and `insert_before`, the content-model door for `insertBefore` (and "Typed content model (Recommended)").
//! - 2026-12-05T03:35:33Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): the consumer's JSON gaps, each appended last: `api_permission`, `json_number`, `guard_json_number` (and G8 "Guard NaN and blank (Recommended)"), `json_literal`, `json_entry`, `json_object`, `json_object_of_keys`, `writes_as` and `data_record_build`.
//! - 2026-12-05T04:10:10Z @AI(typewright-v1 15-r3-elements, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for element insertion): `made`, `insertable`, `insertable_elements`, `child_reference`, `build_element`, `admits_child` and `insert_node`, appended last: the node doors for built elements.
//! - 2026-12-05T09:37:26Z @AI(typewright-v1 16-module-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `export_signature`, `module_export`, `module_contract`, `export_spec`, `namespace`, `narrow_namespace`, `async_try`, `export_calls` (`call3`) and `or_null`, appended last: a dynamically imported module checked against a consumer contract.
//! - 2026-12-05T14:54:13Z @AI(typewright-v1 17-r3-tag, on the owner's ruling "Typed content model (Recommended)" and the consumer's request for a found section parent): `flow_tag`, `flow_tags`, `tagged`, `parent_model` and `guard_tag`, appended last: a found plain `HTMLElement` checked by its tag as a flow parent.
//! - 2026-12-05T14:59:41Z @AI(typewright-v1 18-hook-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `hook_contract`, `hook_entry`, `hook_writes` and `export_hooks`, appended last: an opt-in, write-only hook object.
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 19-char-class, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `class_replace`, appended last: replace-all over a closed character class.
//! - 2026-12-05T21:49:13Z @AI(typewright-v1 20-widen, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `widen`, appended last: a zero-cost typed upcast.
//! - 2026-12-05T21:59:19Z @AI(typewright-v1 21-literal-guard, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): `literal_decl`, `literal` and `guard_literal`, appended last: a consumer's literal set and the guard that narrows a string to one.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T13:17:49Z @AI(typewright-v1 G11-G14 for the STC popup, on the owner's word "CODE EVERYTHING WE CAN!"): `unnarrowed`, `guard_boolean` and `json_field_at`, appended last (G15): a run-time-key own-field read of JSON data and its boolean guard.
//! - 2026-12-10T13:33:14Z @AI(typewright-v1 G16-G17 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `whitespace_ops`, appended last: collapse, strip and split white space, each with a pattern the library owns.
//! - 2026-12-10T13:41:20Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): `forward_signature` and `forward`, appended last: forward functions for mutual recursion (`Block::forward`, `Block::define`).
//! - 2026-12-10T13:54:44Z @AI(typewright-v1 G20-G21 for the STC content script, on the owner's word "CODE EVERYTHING WE CAN!"): the state record (G21), appended last: `state_carrier`, `state_mark`, `state_value`, `state_places`, `state_field`, `state_shape`, `state_literal`, `state_decl`, `state` and `state_record`, and `no_timeout`.
//! - 2026-12-10T14:05:45Z @AI(typewright-v1 G22 for the STC content script, on the owner's ruling "Bounded recursion"): `negate_number`, appended last: `-x` of a number.
//! - 2026-12-12T16:58:47Z @AI(typewright-v1 0.2.0 Phase A, on the owner's ruling "Close all four as 0.2.0 (Recommended)"): `contract_declaration`, appended last: the `.d.ts` of a module a consumer's contract describes, which the strict TypeScript check reads beside a program that imports it.
//! - 2026-12-12T18:24:57Z @AI(typewright-v1 0.2.0 Phase B, on the owner's ruling "Contracts only (Recommended)"): `untyped_arg` removed: the untyped escape is retired, and foreign code is reached only through a declared contract.
//! - 2026-12-12T23:18:25Z @AI(typewright-v1 0.2.0 Phase B, on the owner's rulings "Contracts only (Recommended)" and "Non-throwing narrow (Recommended)"): `narrow_or_null`, appended last: the non-throwing contract check, `null` when a value does not meet its contract.
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): `valid_hook_name`, `script_url_macro`, `hook_contract_macro` and `hook_entry_macro`, appended last: the `const fn` check of a hook name, and the three sealed macros, the only implementations of `ScriptUrl`, `HookContract` and `HookEntry`.
//! - 2026-12-14T07:24:47Z @AI(typewright-v1 0.2.0 Phase C E, on the owner's ruling "Yes, all of Phase C (Recommended)"): `forward` is private (it holds `Block::forward` only; `ForwardFn` is gone); `lambda`, `forward_definition`, `gap` and `gap_arrow`, appended last: a forward function's body, what its closure returns, where the body is built and what building its arrow gives.
//! - 2026-12-14T15:02:28Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): `record_keys`, `record_keys_macro`, `module_contract_macro`, `module_export_macro`, `same_text`, `valid_member_name`, `valid_record_keys` and `distinct_names`, appended last: a keyed record's sealed key set and its macro, the two sealed macros of a module contract, and the `const fn` checks they run.
//! - 2026-12-22T02:17:29Z @AI(typewright-v1 0.2.0 Phase C D, on the owner's ruling "Yes, all of Phase C (Recommended)"): `place_environment`, `distinct`, `places_seal`, `places`, `place_index`, `includes_seal` and `includes`, appended last: a foreign global's places as a type, sealed, and the check that they include the place a block reads or calls it in (census mechanism D).
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `any_function` is crate-private (the owner's ruling lets a marker with no public value go private rather than be spelled: `AnyFunction` is only the crate's own read of a global it calls at once, or of `Promise`); `spelling` and `annotation`, appended last: `Ty::spelling`'s value, and the one door every annotation passes; the module doc no longer lists an unspellable annotation among the build-time refusals.
//! - 2026-12-22T16:46:54Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Make it total (Recommended)"): `any_function` removed: `AnyFunction`, the one marker with no spelling, held only the crate's own reads of a global it calls at once and of `Promise`, which now read the ambient name's identifier directly (`Block::global_call`, `Block::reject`), so every marker gives its spelling.
//! - 2026-12-22T04:04:46Z @AI(typewright-v1 0.2.0 Phase C G, on the owner's ruling "Where T | null wanted (Recommended)"): `ts_null`, `declarable`, `given`, `given_parts` (crate-private, the seal of `Given`) and `nullable_init`, appended last: a bare `null`'s own type, the bound `constant` and an array's first element ask for, a value given where a `T` is wanted (a `T`, or a bare `null` where `T` is `P | null`), and what a state record's `P | null` field is given.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's ruling "B: Ambient+Reach (Recommended)"): `reach_seal` (crate-private), `reach`, `everywhere`, `dom_only`, `ambient`, `without_dom`, `places_admit`, `reach_of` (with `dom-core`, its macro used by the next), `dom_reach` (generated) and, in tests, `reach_agreement`, appended last: where a type can be named, the bound a foreign global's type meets in its places, each generated marker's reach, and the test that every reach agrees with the audit.
//! - 2026-12-24T17:45:45Z @AI(typewright-v1 0.2.0 Phase D door, on the owner's ruling "Opaque output (Recommended)"): `program` (`Program`), `script_kind` and `print_style`, appended last.
//! - 2026-12-24T21:26:03Z @AI(typewright-v1 0.2.0 Phase D step (b), on the owner's rulings "Hand-typed, lib-checked (Recommended)" and "Typed throw of an Error (Recommended)"): `es` (the hand-typed ES built-ins: `Error`, and `Block::new_error`) and `throw_error` (`Block::throw_error`), appended last.
//! - 2026-12-27T23:12:15Z @AI(typewright-v1 0.2.0 overlay shadow host, on the owner's rulings "Update typewright" and "Shadow host door (Recommended)"): `closed_shadow_root`, `shadow_host` and `build_shadow_host` appended last.
//! - 2026-12-28T04:35:40Z @AI(typewright-v1 0.2.0 overlay publish door, on the owner's ruling "Publish over hooks (Recommended)"): `listed_hooks` (`ListedHooks`), `global_writes` (`GlobalWrites`) and `publish_global` (`Block::publish_global`), appended last.
//! - 2026-12-28T16:40:39Z @AI(typewright-v1 0.2.0 overlay compare, on the owner's ruling "Two, as named (Recommended)"): `less_than_number` and `greater_than_number`, appended last.
//! - 2026-12-28T17:35:44Z @AI(typewright-v1 0.2.0 overlay animate, on the owner's ruling "Generated, with duration (Recommended)"): `value_or_number` and `number_dictionary`, appended last.
//! - 2026-12-29T00:15:39Z @AI(typewright-v1 0.2.0 value try, on the owner's rulings "Try as a body's tail (Recommended)", "Sibling builders (Recommended)" and "TryGiven (Recommended)"): `try_given`, `try_give`, `async_try_give` and `given_arrows`, appended last.
//! - 2026-12-29T04:19:53Z @AI(typewright-v1 0.2.0 own arguments, on the owner's rulings "Typed, function bodies only (Recommended)" and "Void, 0-5 params (Recommended)"): `function_body` and `gap_function`, appended last.
//! - 2026-12-29T07:10:16Z @AI(typewright-v1 0.2.0 lane M nullish coalescing, on the owner's rulings "Both kinds (Recommended)" and "unwrap_or + or (Recommended)"): `coalesce`, appended last.
//! - 2026-12-30T04:15:00Z @AI(typewright-v1 0.2.0 Phase D step (b), number operators): `minus_number`, `times_number`, `divided_by_number`, `remainder_number`, `at_least_number` and `at_most_number`, appended last.
//! - 2026-12-30T15:10:22Z @AI(typewright-v1 0.2.0 Phase D step (b), WeakSet, on the owner's ruling "Sealed WeakKey trait (Recommended)"): `weak_key`, appended last.
//! - 2026-12-30T16:56:10Z @AI(typewright-v1 0.2.0 Phase D step (b), value guards, on the owner's ruling "Value guards (Recommended)"): `give_if` and `guard_not_null_or`, appended last.
//! - 2026-12-30T19:32:29Z @AI(typewright-v1 0.2.0 Phase D step (b), TsRecord NonNull for the web i18n store, on the owner's ruling "Make it NonNull (Recommended)"): `guard_defined_or`, appended last.
//! - 2026-12-31T16:57:07Z @AI(typewright-v1 0.2.0 Phase D step (b), the typed optional chain, on the owner's ruling "Add it as x.chain(b, |v| ..) (Recommended)"): `chained`, `optional_link`, `chain_root` and `maybe_missing`, appended last.

pub mod block;
pub mod click;
pub mod decl_id;
pub mod decl_ref;
pub mod document;
pub mod element;
pub mod ended;
pub mod event;
pub mod event_key;
pub mod event_target;
pub mod ex;
pub mod extends;
pub mod fn0;
pub(crate) mod frame;
pub mod global_this;
pub mod html_element;
pub mod html_video_element;
pub mod instance_class;
pub mod mouse_event;
pub mod non_null;
pub mod nullable;
pub mod play;
pub mod promise;
pub(crate) mod scope;
pub mod script;
pub(crate) mod seal;
pub mod ts_boolean;
pub mod ts_number;
pub mod ts_string;
pub mod ts_void;
pub mod ty;
pub mod unknown;
pub mod var;

// typewright-v1 W6 landing (2026-11-08): the two transition events, appended LAST.
pub mod transition_cancel;
pub mod transition_end;

// typewright-v1 TW-11 (2026-11-18): the typed index, appended LAST.
pub mod keyed_record;
pub mod or_undefined;
pub mod record_key;
pub mod slot;
pub mod ts_array;
pub mod ts_map;
pub mod ts_record;

// typewright-v1, the Rust front end (2026-11-19), appended LAST, behind its feature.
#[cfg(feature = "serde-trace")]
pub mod serde_trace;

// typewright-v1 TW-10 E3 (2026-11-20), the typed environment typestate, appended LAST.
pub mod dom;
pub mod has;
pub mod in_content_script;
pub mod in_page;
pub mod in_service_worker;
pub mod in_worker;
pub mod place;
pub(crate) mod place_seal;

// typewright-v1 TW-7 (c)-2 (2026-11-21), the seal of the generated member traits, appended LAST; every
// `dom-*` area turns on `dom-core`, so it is present exactly when a member trait is.
#[cfg(feature = "dom-core")]
pub(crate) mod member_seal;
// typewright-v1 TW-7 (c)-3 (2026-11-22), the argument rule of the generated members, appended LAST; like the seal,
// it is present exactly when a member trait is.
#[cfg(feature = "dom-core")]
pub mod assignable;
// typewright-v1 TW-7 (c) FnN (2026-11-22), the function markers of one to five parameters beside `fn0`, appended
// LAST; like `fn0` they need no feature, since a script builds their arrows with or without the DOM areas.
pub mod fn1;
pub mod fn2;
pub mod fn3;
pub mod fn4;
pub mod fn5;
// The result of building one of their arrows.
pub mod arrow;
// typewright-v1 TW-7 (c) dictionaries, piece 2 (2026-11-23), a generated dictionary's value being built, appended
// LAST; like `assignable`, it is present exactly when a generated dictionary is.
#[cfg(feature = "dom-core")]
pub mod dictionary;
// typewright-v1 TW-7 (c) literal enums (2026-11-23), a DOM string-literal type's values, appended LAST; like
// `dictionary`, it is present exactly when a generated literal type is.
#[cfg(feature = "dom-core")]
pub mod literal_enum;
// typewright-v1 TW-7 (c) constants (2026-11-24), a DOM type's constant read by name, appended LAST; like
// `dictionary`, it is present exactly when a generated marker that holds one is (the core's `Node` does).
#[cfg(feature = "dom-core")]
pub mod dom_constant;
// typewright-v1 TW-7 (c) optional and rest arguments (2026-11-23), what a generated member's optional parameter takes
// and, sealed as `member_seal` is, the parts it passes on, appended LAST; like `assignable`, they are present exactly
// when a member trait is.
#[cfg(feature = "dom-core")]
pub mod optional_arg;
#[cfg(feature = "dom-core")]
pub(crate) mod optional_parts;
// typewright-v1 TW-7 (c) class reads (2026-11-23), the class of a DOM type as a value, appended LAST; like
// `literal_enum`, it is present exactly when a generated class read is.
#[cfg(feature = "dom-core")]
pub mod class_of;
// typewright-v1 TW-7 (c) EventIn/listen (2026-11-23), the seal of the keys and maps, the event key traits and the
// targets `Block::listen` takes, appended LAST; like `literal_enum`, present exactly when a generated map is.
#[cfg(feature = "dom-core")]
pub mod event_in;
#[cfg(feature = "dom-core")]
pub mod event_map;
#[cfg(feature = "dom-core")]
pub mod event_name;
#[cfg(feature = "dom-core")]
pub(crate) mod key_seal;
#[cfg(feature = "dom-core")]
pub mod listen_target;
// typewright-v1 TW-7 (c) TagKey (2026-11-23), the tag key traits, appended LAST, with `dom-core`.
#[cfg(feature = "dom-core")]
pub mod tag_in;
#[cfg(feature = "dom-core")]
pub mod tag_key;
#[cfg(feature = "dom-core")]
pub mod tag_map;
#[cfg(feature = "dom-core")]
pub mod tag_name;
// typewright-v1 TW-7 arrays (2026-11-26), the readonly array, appended LAST; like `ts_array` it needs no feature, and a
// generated member that takes or gives one names it with or without the DOM areas' own markers.
pub mod ts_readonly_array;
// The result types of arrows that must return a value.
pub mod value_ty;
// The element type and operations shared by both array markers.
pub mod array_of;
// Consumer-declared typed globals.
pub mod foreign_global;
// The consumer's constant HTTPS script source.
pub mod script_url;
// The script element and its private policy.
pub(crate) mod script_loader;
// The union of a scalar and its mutable array.
#[cfg(feature = "dom-core")]
pub mod value_or_array;
// What an async return or await resolves to.
#[macro_use]
pub mod awaited;
// A body in which an await may be emitted.
pub mod async_block;
// Names accepted at typed binding positions.
pub mod binding_name;
// A string or a number.
#[cfg(feature = "dom-core")]
pub mod string_or_number;
// A string or a boolean.
#[cfg(feature = "dom-core")]
pub mod string_or_boolean;
// A boolean or a named dictionary.
#[cfg(feature = "dom-core")]
pub mod value_or_boolean;
// A number or a CSS numeric value.
#[cfg(feature = "dom-css")]
pub mod number_or_css_numeric_value;
// The dictionaries admitted by the boolean union family.
#[cfg(feature = "dom-core")]
pub mod boolean_dictionary;

// The sealed entry types of a record that promise resolution preserves.
pub(crate) mod non_callable;
// Identity resolution for the generated DOM markers without a class.
mod dom_settled;
// A string or a URL object.
#[cfg(feature = "dom-net")]
pub mod string_or_url;
// A string or an Algorithm dictionary.
#[cfg(feature = "dom-crypto")]
pub mod string_or_algorithm;
// A string or a URLPatternInit dictionary.
#[cfg(feature = "dom-core")]
pub mod string_or_url_pattern_init;
// The checked arguments of one constructor overload, which `Block::construct` takes.
#[cfg(feature = "dom-core")]
pub mod ctor_args;
// The class whose constructor gives a value, read by `Block::construct`.
#[cfg(feature = "dom-core")]
pub mod constructed;
// The types whose `String(value)` is plain data, which `Block::string_of` takes: a number and a boolean.
pub mod plain_text;
// A list `Block::walk` visits, and the type of its items.
pub mod iterable;
// The return type of a walk body's block, which is no function body.
pub mod in_walk;
// The block of a walk body, branded with its walk.
pub mod walk_body;
// How one visit of a walk ends: the tail its body and each `when` arm return.
pub mod step;
// `Block::walk`: `for (const item of list) { … }`.
mod walk;
// `WalkBody::again`: the tail that goes on to the next item.
mod again;
// `WalkBody::stop`: the tail that leaves the list.
mod stop;
// `WalkBody::when`: an `if` whose arm ends in its own tail.
mod when;
// The sealed id `setTimeout` gives, which only `clearTimeout` takes (tour gap G5).
pub mod timeout_id;
// `Block::set_timeout`: a typed void arrow run once after a delay, giving its `TimeoutId` (tour gap G5).
mod set_timeout;
// `Block::clear_timeout`: cancels the timeout a `TimeoutId` names (tour gap G5).
mod clear_timeout;
// The sealed timer cell, the one binding the typed layer reassigns, and its restart and cancel (tour gap G6).
pub mod timer_cell;

// The seal of the content models: a model this crate did not mint cannot be one an element marker names (the owner's
#[cfg(feature = "dom-core")]
pub(crate) mod kind_seal;

// `ModelKind`: one of the five content models an element marker's `ContentModel` names (the owner's ruling "Typed
#[cfg(feature = "dom-core")]
pub mod model_kind;

// `TextContent`: the content model of an element whose children may be text: flow or phrasing content (`body`, `div`,
#[cfg(feature = "dom-core")]
pub mod text_content;

// `NoContent`: the content model of an element that holds nothing: a void element (`area`, `base`, `br`, `col`,
#[cfg(feature = "dom-core")]
pub mod no_content;

// `ChildrenOnly`: the content model of an element whose children are elements only: `html`, `head`, `table`, the row
#[cfg(feature = "dom-core")]
pub mod children_only;

// `RawText`: the content model of an element whose text is not text: `script` and `style`, in HTML and SVG (their text
#[cfg(feature = "dom-core")]
pub mod raw_text;

// `Transparent`: the content model of an element whose content model is its parent's: `a`, `ins` and `del`, `map`,
#[cfg(feature = "dom-core")]
pub mod transparent;

// `ContentModel`: an element marker whose every run-time instance is an element of one content model, and that
#[cfg(feature = "dom-core")]
pub mod content_model;

// `Admits<N>`: a content model that admits a node of type `N` among its children, the bound of
#[cfg(feature = "dom-core")]
pub mod admits;

// The typed text door: `set_text_content`, the one writer of an element's `textContent`, offered only on an element
#[cfg(feature = "dom-core")]
mod text_door;

// `TypedRange<C>`: a DOM `Range` over the contents of an element of content model `C`, made only by
#[cfg(feature = "dom-core")]
pub mod typed_range;

// Checked conversion in a void block.
mod guard_number;

// Fetch returns the host response.
#[cfg(feature = "dom-net")]
pub mod fetch;

// An unvalidated body stays unknown.
#[cfg(feature = "dom-net")]
pub mod response_json;

// Rejected promises.
pub mod reject;

// Promise adoption.
pub mod then_value;

// Typed HTML attribute writes.
#[cfg(feature = "dom-core")]
pub mod html_attribute;

// Tag-keyed collection lookup.
#[cfg(feature = "dom-core")]
mod query_selector_all;

// Construct a child of an unordered list.
#[cfg(feature = "dom-html")]
mod append_list_item;

// Addition of two numeric values.
mod plus_number;

// Append an admitted text child.
#[cfg(feature = "dom-core")]
pub mod append_text;

// Visible label required at native button construction.
pub mod button_label;

// Construction of a labelled button.
#[cfg(feature = "dom-html")]
mod named_button;

// A checked literal or a string expression to validate before attachment.
pub mod control_text;
// Finished, privately assembled accessible controls.
pub mod control;

// The sealed id of a repeating timer.
pub mod interval_id;
// Schedule a repeating void arrow.
mod set_interval;
// Clear an interval by its handle.
mod clear_interval;

// Build a timer call with a checked delay and a typed void arrow.
mod set_timer;

// Emit a timer cancellation after checking its handle.
mod clear_timer;

// A dynamic import, typed as a promise of `unknown`.
mod dynamic_import;
// `try { … } catch { … }`, its catch binding no name.
mod try_catch;
// `if (test) { … } else { … }`.
mod if_else;
// `Set<T>`, a collection of unique values of one checked type.
pub mod ts_set;
// Declares an empty, annotated set.
mod set_of;
// `length`, `slice` and `replace` on a string.
mod string_ops;
// `Math.random()`.
mod math_random;
// The bases 2 to 36 of `Number.prototype.toString`.
pub mod radix;
// `Number.prototype.toString(radix)`.
mod number_text;
// `if (Array.isArray(subject))`, narrowing an unknown to a read-only list.
mod if_array;
// `length` on a read-only array.
mod readonly_length;
// JSON data of an unknown shape, sealed to `JSON.parse` and typed reads of it.
pub mod json_value;
// The types `JSON.stringify` takes back.
pub mod json_text;
// `JSON.parse(text)`.
mod json_parse;
// `JSON.stringify(value)`.
mod json_stringify;
// A typed read of one field of JSON data.
mod json_field;
// The decoder door on JSON data, with `serde-trace`.
#[cfg(feature = "serde-trace")]
mod json_decode;
// The one builder of a call on the `chrome` extension API.
mod chrome_call;
// A `chrome.runtime.Port` and its typed events.
pub mod runtime_port;
// `chrome.runtime`: a packaged file's URL, the manifest, a port, the last error.
mod chrome_runtime;
// `chrome.storage.local`.
mod chrome_storage;
// `chrome.permissions` for host origins.
mod chrome_permissions;
// The registered content scripts of `chrome.scripting`.
mod chrome_scripting;
// `Block::insert_before`, the content-model door for `insertBefore`.
#[cfg(feature = "dom-core")]
mod insert_before;
// `ApiPermission`: the closed set of optional API permissions `chrome.permissions.request` asks for.
pub mod api_permission;
// `JsonNumber`: a finite number, the one number that is `JsonText`.
pub mod json_number;
// `Block::guard_json_number`: text read as a finite number.
mod guard_json_number;
// `Block::json_number`: an integer literal as a `JsonNumber`.
mod json_literal;
// `JsonEntry`: one computed-key entry of a typed JSON object.
pub mod json_entry;
// `Block::json_object`: a JSON object of own properties from typed entries.
mod json_object;
// `Block::json_object_of_keys`: one value under every key of a list.
mod json_object_of_keys;
// `WritesAs<M>`: a value written into a data-model field marked `M`, with `serde-trace`.
#[cfg(feature = "serde-trace")]
pub mod writes_as;
// `Block::record_writes` and `Block::data_record`: a data record from typed field values, with `serde-trace`.
#[cfg(feature = "serde-trace")]
mod data_record_build;
// `Made<E>`: an element this script made with `createElement`, the only element the insertion doors admit.
#[cfg(feature = "dom-core")]
pub mod made;
// `Insertable`: the closed list of element markers a built element of which may be inserted.
#[cfg(feature = "dom-core")]
pub mod insertable;
// The `Insertable` impls, one per admitted element marker, with `dom-html`.
#[cfg(feature = "dom-html")]
mod insertable_elements;
// `ChildReference`: the node `insert_before` inserts before, or a nullable one.
#[cfg(feature = "dom-core")]
pub mod child_reference;
// `Block::build_element`: `document.createElement(tag)` as a `Made` element.
#[cfg(feature = "dom-core")]
mod build_element;
// `AdmitsChild<N>`: what a content model admits through the node doors.
#[cfg(feature = "dom-core")]
pub mod admits_child;
// `Block::insert_node_before` and `Block::insert_node_at_end`, the node doors for text and built elements.
#[cfg(feature = "dom-core")]
mod insert_node;
// `ExportSignature`: the function markers a module export may have, and their function types.
pub mod export_signature;
// `ModuleExport`: one export of a consumer-declared module contract.
pub mod module_export;
// `ModuleContract`: the consumer-declared exports of a dynamically imported module.
pub mod module_contract;
// `ExportSpec`: an export's name and function type.
pub mod export_spec;
// `Namespace<C>`: a module namespace checked against the contract `C`.
pub mod namespace;
// `Ex<Unknown>::narrow`: the run-time check of a namespace against its contract.
mod narrow_namespace;
// `AsyncBlock::try_`: a try whose arms are async bodies.
mod async_try;
// `call3`: a call of a three-parameter function.
mod export_calls;
// `Ex::or_null`: a value as its nullable type.
mod or_null;
// `FlowTag`: the closed list of HTMLElement-only flow-content tags.
#[cfg(feature = "dom-core")]
pub mod flow_tag;
// The `FlowTag` impls, with `dom-html`.
#[cfg(feature = "dom-html")]
mod flow_tags;
// `Tagged<K>`: an HTMLElement checked to be of the tag `K`.
#[cfg(feature = "dom-core")]
pub mod tagged;
// `ParentModel`: a node door's parent and its children's content model.
#[cfg(feature = "dom-core")]
pub mod parent_model;
// `Block::guard_tag`: a found element narrowed to one tag.
#[cfg(feature = "dom-core")]
mod guard_tag;
// `HookContract`: the global of a consumer's opt-in, write-only hook object.
pub mod hook_contract;
// `HookEntry`: one entry of a hook contract.
pub mod hook_entry;
// `HookWrites`: the entries one `export_hooks` writes.
pub mod hook_writes;
// `Block::export_hooks`: typed functions written into a hook object when one is there.
mod export_hooks;
// Replace-all over a closed character class.
mod class_replace;
// `Ex::widen`: a zero-cost typed upcast.
mod widen;
// `LiteralDecl` and `literal_enum!`: a consumer-declared closed set of string literals.
pub mod literal_decl;
// `Literal<L>`: the typed marker and value of a consumer's literal set.
pub mod literal;
// `Block::guard_literal`: a string narrowed to a closed literal set.
#[cfg(feature = "dom-core")]
mod guard_literal;
// `Unnarrowed`: the types spelled `unknown`, which a `typeof` guard narrows.
pub mod unnarrowed;
// `Block::guard_boolean`: an unknown value narrowed to a boolean.
mod guard_boolean;
// `Block::json_field_at`: an own field of JSON data, named by a run-time key.
mod json_field_at;
// Collapse, strip and split white space on a typed string, each with a fixed pattern.
mod whitespace_ops;
// `ForwardSignature`: the function markers a forward function may have.
pub mod forward_signature;
// `Block::forward`: a function declared before its body, its body built in a `Gap` and returned by the closure.
mod forward;
// `StateCarrier`: what a state record's fields hold for one use of its struct.
pub mod state_carrier;
// `StateMark`: the carrier of a state record's declaration.
pub mod state_mark;
// `StateValue<'s>`: the carrier of a state record's object literal.
pub mod state_value;
// `StatePlaces<'s>`: the carrier of a state record's field handles.
pub mod state_places;
// `StateField<'s, F>`: one field of a state record, read and written in place.
pub mod state_field;
// `StateShape`: a state record's fields, their markers and their spelling.
pub mod state_shape;
// `StateLiteral`: the values a state record's object literal gives its fields.
pub mod state_literal;
// `StateDecl`: a consumer's state record, declared by `state_record!`.
pub mod state_decl;
// `State<S>`, `Block::state` and `Block::set_field`: a record of typed fields, read and written in place.
pub mod state;
// `state_record!`: a state record declared in Rust.
pub mod state_record;
// `Block::no_timeout`: the timeout id no timer has.
mod no_timeout;
// `Ex<TsNumber>::negate`: `-x`.
mod negate_number;
// `contract_declaration`: the declaration file of a module a consumer's contract describes.
pub mod contract_declaration;
// `Ex<Unknown>::narrow_or_null`: a contract check that binds `null` instead of throwing.
mod narrow_or_null;
// `valid_hook_name`: the `const fn` check of a hook contract's global and a hook entry's name.
pub(crate) mod valid_hook_name;
// `script_url!`: the only implementation of the sealed `ScriptUrl`.
mod script_url_macro;
// `hook_contract!`: the only implementation of the sealed `HookContract`.
mod hook_contract_macro;
// `hook_entry!`: the only implementation of the sealed `HookEntry`.
mod hook_entry_macro;
// `Lambda<'s, T>`: an arrow a gap built, the only value a forward function's body can be.
pub mod lambda;
// `ForwardDefinition<'s, T>`: what a forward function's closure returns, its body and what it hands out.
pub mod forward_definition;
// `Gap<'s, 'b, At>`: where a forward function's body is built, offering nothing that runs code.
pub mod gap;
// `GapArrow<'s, T>`: the result of building an arrow for a forward function's body.
pub mod gap_arrow;
// `RecordKeys`: a keyed record's closed key set, declared by `record_keys!`.
pub mod record_keys;
// `record_keys!`: the only implementation of the sealed `RecordKeys`.
mod record_keys_macro;
// `module_contract!`: the only implementation of the sealed `ModuleContract`.
mod module_contract_macro;
// `module_export!`: the only implementation of the sealed `ModuleExport`.
mod module_export_macro;
// `same_text`: the `const fn` comparison of two strings the macros' checks use.
pub(crate) mod same_text;
// `valid_member_name`: the `const fn` check of an export's name, `MemberName::new`'s rule.
pub(crate) mod valid_member_name;
// `valid_record_keys`: the `const fn` check of a key set's names, `Block::keyed_record`'s rules.
pub(crate) mod valid_record_keys;
// `distinct_names`: the `const fn` check that no two names of a list are the same.
pub(crate) mod distinct_names;
// `PlaceEnvironment`: the environment a script at a place runs in.
pub(crate) mod place_environment;
// `Distinct<B>`: two different places, so a foreign global's places name each one once.
pub mod distinct;
// The seal behind `Places`, and the environments a foreign global's places give its declaration.
pub(crate) mod places_seal;
// `Places`: the places a foreign global exists in, one place marker or a tuple of different ones.
pub mod places;
// `PlaceIndex<N>`: where a place stands among a foreign global's places.
pub mod place_index;
// The seal behind `Includes`.
pub(crate) mod includes_seal;
// `Includes<At, I>`: a foreign global's places include the place a block runs at.
pub mod includes;
// `Spelling`: a type's annotation with the script-local declarations it names, the value of `Ty::spelling`.
pub mod spelling;
// `Block::annotation`: the one door every annotation passes, registering what a spelling names and holding the classes
// it reads by name.
mod annotation;
// `TsNull`: the type of a bare `null`, which `Block::null` gives; accepted only where a `T | null` is wanted.
pub mod ts_null;
// `Declarable`: a type a declaration can hold, every marker but `TsNull`; `constant` and an array's first element
// ask it.
pub mod declarable;
// `Given<'s, T>`: a value given where a `T` is wanted: a `T`, or a bare `null` where `T` is `P | null`.
pub mod given;
// `GivenParts`: a given value's expression and reads, the crate-private seal of `Given`.
pub(crate) mod given_parts;
// `NullableInit<'s, P>`: what a state record's literal gives its `P | null` field, a value or a bare `null`.
pub mod nullable_init;
// The seal behind `Reach`: `Everywhere` and `DomOnly` are the only reaches.
pub(crate) mod reach_seal;
// `Reach`: where a type can be named, everywhere or only where a script has the DOM.
pub mod reach;
// `Everywhere`: the reach of a type every place has.
pub mod everywhere;
// `DomOnly`: the reach of a type only a place with the DOM has.
pub mod dom_only;
// `Ambient`: a type an ambient declaration can name (every marker but a decoded record and what holds one), and its
// reach.
pub mod ambient;
// `WithoutDom`: an `Ambient` type a service worker and a worker have too.
pub mod without_dom;
// `PlacesAdmit<T>`: a foreign global's places admit its type, which every `ForeignGlobal` constructor asks.
pub mod places_admit;
// `reach_of!`: the `Ambient` implementations of one area's generated markers. Every area needs `dom-core`.
#[cfg(feature = "dom-core")]
#[macro_use]
mod reach_of;
// The reach of every generated DOM marker, written by dom-gen.
mod dom_reach;
// The test that every marker's reach agrees with the audit.
#[cfg(test)]
mod reach_agreement;
// `ClosedShadowRoot`: the closed shadow root of a script's `ShadowHost`, a parent of flow content.
#[cfg(feature = "dom-core")]
pub mod closed_shadow_root;
// `ShadowHost`: a `div` this script built with a closed shadow root attached.
#[cfg(feature = "dom-html")]
pub mod shadow_host;
// `Block::shadow_host` and `Block::mount_on_root`: the overlay's host under `document.documentElement`.
#[cfg(feature = "dom-html")]
mod build_shadow_host;
// `Program`: what a typed script builds, its TypeScript and JavaScript, with nothing of the model behind them.
pub mod program;
// `ScriptKind`: the typed layer's name for a classic script or an ES module.
pub mod script_kind;
// `PrintStyle`: the typed layer's name for single or double quotes.
pub mod print_style;
// The hand-typed ES built-ins, each proved against the vendored ES2022 lib: `Error`, and `Block::new_error`.
pub mod es;
// `Block::throw_error`: `throw new Error(message);`, which ends its block.
mod throw_error;
// `ListedHooks`: a hook contract that lists its entries, the contract `Block::publish_global` publishes.
pub mod listed_hooks;
// `GlobalWrites`: the entries one `Block::publish_global` publishes.
pub mod global_writes;
// `Block::publish_global`: a listed contract's entries published on `globalThis`, once.
mod publish_global;

// `less_than_number`: `a < b` of two numbers, a boolean.
mod less_than_number;
// `greater_than_number`: `a > b` of two numbers, a boolean.
mod greater_than_number;
// `ValueOrNumber<T>`: a number or the value of a listed dictionary, `animate`'s options.
#[cfg(feature = "dom-core")]
pub mod value_or_number;
// `NumberDictionary`: the bound of `ValueOrNumber`'s dictionary arm.
#[cfg(feature = "dom-core")]
pub mod number_dictionary;

// `TryGiven<'s, 'b, U>`: the proof that a value arrow's body ends in a try whose two arms each give its value.
pub mod try_given;

// `Block::try_give`: `try { …; return a; } catch { …; return b; }`, a value arrow's tail.
mod try_give;

// `AsyncBlock::try_give`: the value try whose arms are async bodies.
mod async_try_give;

// `arrow1_given`, `arrow2_given`, `async_arrow1_given` and `async_arrow_given`: arrows whose body ends in a value try.
mod given_arrows;

// `FunctionBody<'s, T>`: a forward function's body that reads its own `arguments`, which only `forward` takes.
pub mod function_body;

// `GapFunction<'s, T>`: what building a function body that reads its own `arguments` gives.
pub mod gap_function;

// `a ?? b` on a value that may be missing, the one expression behind `unwrap_or` and `or`.
mod coalesce;

// `minus_number`: `a - b` of two numbers.
mod minus_number;
// `times_number`: `a * b` of two numbers.
mod times_number;
// `divided_by_number`: `a / b` of two numbers.
mod divided_by_number;
// `remainder_number`: `a % b` of two numbers.
mod remainder_number;
// `at_least_number`: `a >= b` of two numbers, a boolean.
mod at_least_number;
// `at_most_number`: `a <= b` of two numbers, a boolean.
mod at_most_number;
// `WeakKey`: a type whose values are always objects, what a `WeakSet` holds.
pub mod weak_key;
// `Block::give_if`: `if (test) { return value; }`, a value body's early return.
mod give_if;
// `Block::guard_not_null_or`: `if (subject === null) { return fallback; }`, then `subject` as a `P`.
mod guard_not_null_or;
// `Block::guard_defined_or`: `if (subject === undefined) { return fallback; }`, then `subject` as a `P`.
mod guard_defined_or;
// `Chained`: a type a `?.` chain can end in, and the type the chain gives.
pub mod chained;
// `x?.link`: the one builder behind `chain` on a `Nullable` or an `OrUndefined`.
mod optional_link;
// `chain_root`: a link built on a handle, with the link on the handle made optional.
mod chain_root;
// `MaybeMissing`: a type whose value may be missing, which `chain` reads through with `?.`.
pub mod maybe_missing;
