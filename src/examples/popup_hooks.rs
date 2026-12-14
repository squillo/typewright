//! The popup's test hook contract: the global a test harness may set, and the five entries the popup writes into it,
//! declared by the consumer (here, the example), never by typewright. One contract table.
//!
//! Revision History
//! - 2026-12-05T14:59:41Z @AI(typewright-v1 18-hook-contract, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T06:34:08Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): the contract and the five entries are declared with `hook_contract!` and `hook_entry!`, the only implementations of the now sealed traits; the global, the names and the markers are unchanged.

type Text = crate::rust::ts_string::TsString;
type Void = crate::rust::ts_void::TsVoid;

/// The popup's test hook, read from `globalThis.__STC_TEST_HOOK__`.
pub struct PopupHook;

crate::hook_contract! {
  impl HookContract for PopupHook {
    const GLOBAL = "__STC_TEST_HOOK__";
  }
}

/// `onGrantGranted(origin)`.
pub struct OnGrantGranted;

crate::hook_entry! {
  impl HookEntry for OnGrantGranted {
    type Contract = PopupHook;
    type Signature = crate::rust::fn1::Fn1<Text, Void>;
    const NAME = "onGrantGranted";
  }
}

/// `onGrantDenied(origin)`.
pub struct OnGrantDenied;

crate::hook_entry! {
  impl HookEntry for OnGrantDenied {
    type Contract = PopupHook;
    type Signature = crate::rust::fn1::Fn1<Text, Void>;
    const NAME = "onGrantDenied";
  }
}

/// `onReady()`.
pub struct OnReady;

crate::hook_entry! {
  impl HookEntry for OnReady {
    type Contract = PopupHook;
    type Signature = crate::rust::fn0::Fn0<Void>;
    const NAME = "onReady";
  }
}

/// `describeSite(origin): string`.
pub struct DescribeSite;

crate::hook_entry! {
  impl HookEntry for DescribeSite {
    type Contract = PopupHook;
    type Signature = crate::rust::fn1::Fn1<Text, Text>;
    const NAME = "describeSite";
  }
}

/// `onRow(origin, workflow, state)`.
pub struct OnRow;

crate::hook_entry! {
  impl HookEntry for OnRow {
    type Contract = PopupHook;
    type Signature = crate::rust::fn3::Fn3<Text, Text, Text, Void>;
    const NAME = "onRow";
  }
}
