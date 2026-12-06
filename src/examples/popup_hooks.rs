//! The popup's test hook contract: the global a test harness may set, and the five entries the popup writes into it,
//! declared by the consumer (here, the example), never by typewright. One contract table.
//!
//! Revision History
//! - 2026-12-05T14:59:41Z @AI(typewright-v1 18-hook-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

type Text = crate::rust::ts_string::TsString;
type Void = crate::rust::ts_void::TsVoid;

/// The popup's test hook, read from `globalThis.__STC_TEST_HOOK__`.
pub struct PopupHook;

impl crate::rust::hook_contract::HookContract for PopupHook {
  const GLOBAL: &'static str = "__STC_TEST_HOOK__";
}

/// `onGrantGranted(origin)`.
pub struct OnGrantGranted;

impl crate::rust::hook_entry::HookEntry for OnGrantGranted {
  type Contract = PopupHook;
  type Signature = crate::rust::fn1::Fn1<Text, Void>;
  const NAME: &'static str = "onGrantGranted";
}

/// `onGrantDenied(origin)`.
pub struct OnGrantDenied;

impl crate::rust::hook_entry::HookEntry for OnGrantDenied {
  type Contract = PopupHook;
  type Signature = crate::rust::fn1::Fn1<Text, Void>;
  const NAME: &'static str = "onGrantDenied";
}

/// `onReady()`.
pub struct OnReady;

impl crate::rust::hook_entry::HookEntry for OnReady {
  type Contract = PopupHook;
  type Signature = crate::rust::fn0::Fn0<Void>;
  const NAME: &'static str = "onReady";
}

/// `describeSite(origin): string`.
pub struct DescribeSite;

impl crate::rust::hook_entry::HookEntry for DescribeSite {
  type Contract = PopupHook;
  type Signature = crate::rust::fn1::Fn1<Text, Text>;
  const NAME: &'static str = "describeSite";
}

/// `onRow(origin, workflow, state)`.
pub struct OnRow;

impl crate::rust::hook_entry::HookEntry for OnRow {
  type Contract = PopupHook;
  type Signature = crate::rust::fn3::Fn3<Text, Text, Text, Void>;
  const NAME: &'static str = "onRow";
}
