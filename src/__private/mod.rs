//! `__private`: what typewright's own macros name in a consumer's crate, and nothing a program should name itself.
//!
//! `script_url!`, `hook_contract!` and `hook_entry!` expand in the consumer's crate, so the seals they implement and
//! the `const fn` checks their `const _` items run must be public. They are here, hidden from the documentation, and
//! not part of the API: an impl of a seal written by hand skips the macro's check at `cargo check`, and is still
//! refused when the program is built (`Block::load_script`, `Block::export_hooks` and `HookWrites::set` assert the
//! same checks after monomorphization).
//!
//! `state_record!` implements `StateDeclSeal` here for the same reason. A `StateDecl` whose seal is written by hand
//! is the only one that can give a literal or a field handle its shape does not have; `Block::state` and
//! `StateField::of` still refuse it when the script is built (`StateMismatch`), before anything is printed.
//!
//! `module_contract!`, `module_export!` and `record_keys!` implement their seals here for the same reason, and
//! `module_contract!` implements `Listed`, the mark of an export its contract lists, which `Namespace::export` asks
//! for. A contract whose mark is written by hand still meets the run-time membership check of `export`
//! (`BuildError::UnknownKey`), and a key set whose seal is written by hand still meets `Block::keyed_record`'s checks
//! of its names (`DuplicateKey`, `Ident`, `Print`), before anything is printed; a key is printed only from its key
//! set's own list, so no key outside the record's set can be.
//!
//! `state_record!` and `module_contract!` also implement the carriers of the reach a foreign global's type is
//! admitted by (`AmbientFields`, `AmbientExports`, over an `AmbientList` of the fields or of the exports' signatures).
//! A carrier written by hand can claim a reach the fields or the signatures do not have; `ForeignGlobal`'s audit of
//! the annotation in each place (`BuildError::ForeignAnnotation`) and its refusal of a decoded record
//! (`BuildError::Data`) still refuse such a global when the script is built, before anything is printed.
//!
//! Revision History
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): NEW. The three seals and the three checks the sealed macros name.
//! - 2026-12-14T14:00:32Z @AI(typewright-v1 0.2.0 Phase C F, on the owner's ruling "Seal, keep backstop (Recommended)"): `state_decl_seal`, appended last: the seal of `StateDecl`, implemented by `state_record!` only; the module documentation says that a seal written by hand reaches the generation-time check.
//! - 2026-12-14T15:00:22Z @AI(typewright-v1 0.2.0 Phase C B, on the owner's rulings "Sealed macros (Recommended)" and "Exhaustive closure (Recommended)"): `module_contract_seal`, `module_export_seal`, `listed`, `record_keys_seal`, `valid_export_name`, `valid_record_keys` and `distinct_names`, appended last: the seals and checks `module_contract!`, `module_export!` and `record_keys!` name, and the mark of a listed export; the module documentation says what a seal written by hand still meets.
//! - 2026-12-22T05:24:24Z @AI(typewright-v1 0.2.0 Phase C C, on the owner's ruling "Spell all (Recommended)"): `literal_decl_seal`, appended last: the seal of `LiteralDecl`, implemented by `literal_enum!` only.
//! - 2026-12-23T16:27:40Z @AI(typewright-v1 0.2.0 Phase C C+D, on the owner's rulings "Carry via macros (Recommended)" and "Keep as backstops (Recommended)"): `ambient_list`, `ambient_fields` and `ambient_exports`, appended last: the reach carriers `state_record!` and `module_contract!` write; the module documentation says what a carrier written by hand still meets.
//! - 2026-12-28T04:35:40Z @AI(typewright-v1 0.2.0 overlay publish door, on the owner's ruling "Publish over hooks (Recommended)"): `listed_hook` and `listed_hooks_seal`, appended last: the mark of an entry its contract lists, and the seal of `ListedHooks`.

// `ScriptUrlSeal`: the seal of `ScriptUrl`, implemented by `script_url!` only.
pub mod script_url_seal;
// `HookContractSeal`: the seal of `HookContract`, implemented by `hook_contract!` only.
pub mod hook_contract_seal;
// `HookEntrySeal`: the seal of `HookEntry`, implemented by `hook_entry!` only.
pub mod hook_entry_seal;
// `valid_script_url`: `script_url!`'s check of a source's URL.
pub mod valid_script_url;
// `valid_script_pin`: `script_url!`'s check of a source's optional digest.
pub mod valid_script_pin;
// `valid_hook_name`: `hook_contract!`'s and `hook_entry!`'s check of a name.
pub mod valid_hook_name;
// `StateDeclSeal`: the seal of `StateDecl`, implemented by `state_record!` only.
pub mod state_decl_seal;
// `ModuleContractSeal`: the seal of `ModuleContract`, implemented by `module_contract!` only.
pub mod module_contract_seal;
// `ModuleExportSeal`: the seal of `ModuleExport`, implemented by `module_export!` only.
pub mod module_export_seal;
// `Listed<C>`: the mark of an export the contract `C` lists, implemented by `module_contract!` only.
pub mod listed;
// `RecordKeysSeal`: the seal of `RecordKeys`, implemented by `record_keys!` only.
pub mod record_keys_seal;
// `valid_export_name`: `module_export!`'s check of an export's name.
pub mod valid_export_name;
// `valid_record_keys`: `record_keys!`'s check of its keys' names.
pub mod valid_record_keys;
// `distinct_names`: `module_contract!`'s and `record_keys!`'s check that no two names are the same.
pub mod distinct_names;
// `LiteralDeclSeal`: the seal of `LiteralDecl`, implemented by `literal_enum!` only.
pub mod literal_decl_seal;
// `AmbientList`: a list of `Ambient` types and their reach joined, which the reach carriers are written over.
pub mod ambient_list;
// `AmbientFields`: a state record's reach, implemented by `state_record!` only.
pub mod ambient_fields;
// `AmbientExports`: a module contract's reach, implemented by `module_contract!` only.
pub mod ambient_exports;
// `ListedHook<C>`: an entry the hook contract `C` lists, implemented by `hook_contract!` only.
pub mod listed_hook;
// `ListedHooksSeal`: the seal of `ListedHooks`, implemented by `hook_contract!` only, given `const ENTRIES`.
pub mod listed_hooks_seal;
