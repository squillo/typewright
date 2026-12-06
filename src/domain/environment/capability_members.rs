//! `capability_members`: which host member names each capability covers. The table is DATA.
//!
//! Every name is cited by its const in `domain::ts_module::host_member`, the one home of each spelling;
//! no name is written here. Every const of that file belongs to exactly ONE capability: a test counts the
//! file's `pub const` lines against this table, so a member added there without a capability here fails.
//!
//! A name is a spelling, not a receiver: `get` is `Map.prototype.get` and nothing here says whose `get` a
//! program called. The audit that uses this table (TW-10 E2) decides by global and by receiver; this table
//! answers only "which capability does this spelling belong to".
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-10 E1): NEW.
//! - 2026-11-20T05:03:01Z @AI(typewright-v1 TW-10 E2, the capability audit, on the owner's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): `BROWSER` joins ExtensionRuntime, beside `CHROME`.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-8, on the owner's ruling "One reductive landing first"): `WINDOW` joins Dom and `SELF` joins GlobalScope, each appended last in its list, so the audit roots a chain at either as it does at `globalThis`.
//! - 2026-11-27T21:59:08Z @AI(typewright-v1 security landing SEC-8, on the owner's ruling "Add all three"): `FRAMES`, `PARENT` and `OPENER` join Dom, appended last after `WINDOW`, so the audit roots a chain at each where there is a DOM and refuses each where there is none, as it does `window`.
//! - 2026-12-04T03:24:23Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Include interval scheduling and cancellation in Timers.
//! - 2026-12-05T01:48:55Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): the 24 new member consts, each appended last in its list: `chrome.runtime`, a port's events and `chrome.storage` join ExtensionRuntime (every extension context has them); `chrome.permissions` and the registered content scripts join ExtensionScripting (a content script has neither); `contains` and `insertBefore` join Dom; the nine built-ins join Language. A test, appended last.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The host member names `capability` covers, in a fixed order.
pub const fn capability_members(
  capability: crate::domain::environment::capability::Capability,
) -> &'static [&'static str] {
  match capability {
    crate::domain::environment::capability::Capability::Dom => &[
      crate::domain::ts_module::host_member::GET_ELEMENT_BY_ID,
      crate::domain::ts_module::host_member::ACTIVE_ELEMENT,
      crate::domain::ts_module::host_member::APPEND_CHILD,
      crate::domain::ts_module::host_member::ATTACH_SHADOW,
      crate::domain::ts_module::host_member::BODY,
      crate::domain::ts_module::host_member::CLICK,
      crate::domain::ts_module::host_member::CREATE_ELEMENT,
      crate::domain::ts_module::host_member::DOCUMENT,
      crate::domain::ts_module::host_member::DOCUMENT_ELEMENT,
      crate::domain::ts_module::host_member::FOCUS,
      crate::domain::ts_module::host_member::GET_ATTRIBUTE,
      crate::domain::ts_module::host_member::HIDDEN,
      crate::domain::ts_module::host_member::HIDE_POPOVER,
      crate::domain::ts_module::host_member::INNER_TEXT,
      crate::domain::ts_module::host_member::IS_CONNECTED,
      crate::domain::ts_module::host_member::LANG,
      crate::domain::ts_module::host_member::REMOVE,
      crate::domain::ts_module::host_member::REPLACE_CHILDREN,
      crate::domain::ts_module::host_member::SET_ATTRIBUTE,
      crate::domain::ts_module::host_member::SHOW_POPOVER,
      crate::domain::ts_module::host_member::STYLE,
      crate::domain::ts_module::host_member::TEXT_CONTENT,
      crate::domain::ts_module::host_member::SHADOW_INIT_MODE,
      crate::domain::ts_module::host_member::GET_PROPERTY_VALUE,
      crate::domain::ts_module::host_member::SET_PROPERTY,
      crate::domain::ts_module::host_member::MATCH_MEDIA,
      crate::domain::ts_module::host_member::MEDIA_MATCHES,
      crate::domain::ts_module::host_member::MUTATION_OBSERVER,
      crate::domain::ts_module::host_member::OBSERVE,
      crate::domain::ts_module::host_member::OBSERVER_CHILD_LIST,
      crate::domain::ts_module::host_member::OBSERVER_SUBTREE,
      crate::domain::ts_module::host_member::REQUEST_ANIMATION_FRAME,
      crate::domain::ts_module::host_member::ANIMATE,
      crate::domain::ts_module::host_member::ANIMATION_FINISHED,
      crate::domain::ts_module::host_member::KEYFRAME_OFFSET,
      crate::domain::ts_module::host_member::GET_BOUNDING_CLIENT_RECT,
      crate::domain::ts_module::host_member::RECT_BOTTOM,
      crate::domain::ts_module::host_member::RECT_HEIGHT,
      crate::domain::ts_module::host_member::RECT_TOP,
      crate::domain::ts_module::host_member::RECT_WIDTH,
      crate::domain::ts_module::host_member::RECT_X,
      crate::domain::ts_module::host_member::RECT_Y,
      crate::domain::ts_module::host_member::SCROLL_BEHAVIOR,
      crate::domain::ts_module::host_member::SCROLL_BLOCK,
      crate::domain::ts_module::host_member::SCROLL_INTO_VIEW,
      crate::domain::ts_module::host_member::WINDOW,
      crate::domain::ts_module::host_member::FRAMES,
      crate::domain::ts_module::host_member::PARENT,
      crate::domain::ts_module::host_member::OPENER,
      crate::domain::ts_module::host_member::CONTAINS,
      crate::domain::ts_module::host_member::INSERT_BEFORE,
    ],
    crate::domain::environment::capability::Capability::Events => {
      &[crate::domain::ts_module::host_member::ADD_EVENT_LISTENER]
    }
    crate::domain::environment::capability::Capability::Network => {
      &[crate::domain::ts_module::host_member::FETCH]
    }
    crate::domain::environment::capability::Capability::Timers => &[
      crate::domain::ts_module::host_member::SET_TIMEOUT,
      crate::domain::ts_module::host_member::CLEAR_TIMEOUT,
      crate::domain::ts_module::host_member::SET_INTERVAL,
      crate::domain::ts_module::host_member::CLEAR_INTERVAL,
    ],
    crate::domain::environment::capability::Capability::GlobalScope => &[
      crate::domain::ts_module::host_member::GLOBAL_THIS,
      crate::domain::ts_module::host_member::LOCATION,
      crate::domain::ts_module::host_member::LOCATION_ORIGIN,
      crate::domain::ts_module::host_member::POST_MESSAGE,
      crate::domain::ts_module::host_member::SELF,
    ],
    crate::domain::environment::capability::Capability::Language => &[
      crate::domain::ts_module::host_member::JSON,
      crate::domain::ts_module::host_member::JSON_PARSE,
      crate::domain::ts_module::host_member::JSON_STRINGIFY,
      crate::domain::ts_module::host_member::MAP,
      crate::domain::ts_module::host_member::MAP_DELETE,
      crate::domain::ts_module::host_member::GET,
      crate::domain::ts_module::host_member::SET,
      crate::domain::ts_module::host_member::OBJECT,
      crate::domain::ts_module::host_member::OBJECT_CREATE,
      crate::domain::ts_module::host_member::OBJECT_KEYS,
      crate::domain::ts_module::host_member::PROMISE,
      crate::domain::ts_module::host_member::PROMISE_REJECT,
      crate::domain::ts_module::host_member::PROMISE_RESOLVE,
      crate::domain::ts_module::host_member::PROMISE_THEN,
      crate::domain::ts_module::host_member::PROXY,
      crate::domain::ts_module::host_member::PROXY_CONSTRUCT,
      crate::domain::ts_module::host_member::REFLECT,
      crate::domain::ts_module::host_member::REFLECT_APPLY,
      crate::domain::ts_module::host_member::REFLECT_DELETE_PROPERTY,
      crate::domain::ts_module::host_member::REFLECT_HAS,
      crate::domain::ts_module::host_member::STRING,
      crate::domain::ts_module::host_member::REFLECT_GET_OWN_PROPERTY_DESCRIPTOR,
      crate::domain::ts_module::host_member::DESCRIPTOR_VALUE,
      crate::domain::ts_module::host_member::WEAK_MAP,
      crate::domain::ts_module::host_member::REFLECT_GET_PROTOTYPE_OF,
      crate::domain::ts_module::host_member::ARRAY_INDEX_OF,
      crate::domain::ts_module::host_member::ARRAY_MAP,
      crate::domain::ts_module::host_member::ARRAY_PUSH,
      crate::domain::ts_module::host_member::ARRAY_SPLICE,
      crate::domain::ts_module::host_member::FOR_EACH,
      crate::domain::ts_module::host_member::SET_CLASS,
      crate::domain::ts_module::host_member::SET_ADD,
      crate::domain::ts_module::host_member::ARRAY,
      crate::domain::ts_module::host_member::ARRAY_IS_ARRAY,
      crate::domain::ts_module::host_member::SLICE,
      crate::domain::ts_module::host_member::LENGTH,
      crate::domain::ts_module::host_member::MATH,
      crate::domain::ts_module::host_member::MATH_RANDOM,
      crate::domain::ts_module::host_member::TO_STRING,
    ],
    crate::domain::environment::capability::Capability::ExtensionRuntime => &[
      crate::domain::ts_module::host_member::CHROME,
      crate::domain::ts_module::host_member::DOCUMENT_ID,
      crate::domain::ts_module::host_member::PORT_SENDER,
      crate::domain::ts_module::host_member::BROWSER,
      crate::domain::ts_module::host_member::RUNTIME,
      crate::domain::ts_module::host_member::GET_URL,
      crate::domain::ts_module::host_member::GET_MANIFEST,
      crate::domain::ts_module::host_member::CONNECT,
      crate::domain::ts_module::host_member::LAST_ERROR,
      crate::domain::ts_module::host_member::ON_MESSAGE,
      crate::domain::ts_module::host_member::ON_DISCONNECT,
      crate::domain::ts_module::host_member::ADD_LISTENER,
      crate::domain::ts_module::host_member::STORAGE,
    ],
    crate::domain::environment::capability::Capability::ExtensionScripting => &[
      crate::domain::ts_module::host_member::SCRIPTING,
      crate::domain::ts_module::host_member::EXECUTE_SCRIPT,
      crate::domain::ts_module::host_member::INJECTION_ARGS,
      crate::domain::ts_module::host_member::INJECTION_DOCUMENT_IDS,
      crate::domain::ts_module::host_member::INJECTION_FUNC,
      crate::domain::ts_module::host_member::INJECTION_RESULT,
      crate::domain::ts_module::host_member::INJECTION_TAB_ID,
      crate::domain::ts_module::host_member::INJECTION_TARGET,
      crate::domain::ts_module::host_member::PERMISSIONS,
      crate::domain::ts_module::host_member::PERMISSIONS_REQUEST,
      crate::domain::ts_module::host_member::REGISTER_CONTENT_SCRIPTS,
      crate::domain::ts_module::host_member::UNREGISTER_CONTENT_SCRIPTS,
    ],
  }
}

/// The capability the spelling `name` belongs to, or `None` when no host member is spelled that way.
pub fn capability_of(
  name: &str,
) -> std::option::Option<crate::domain::environment::capability::Capability> {
  crate::domain::environment::capability::Capability::ALL
    .into_iter()
    .find(|capability| capability_members(*capability).contains(&name))
}

#[cfg(test)]
mod tests {
  /// Every name in the table, capability by capability.
  fn every_name() -> std::vec::Vec<&'static str> {
    crate::domain::environment::capability::Capability::ALL
      .into_iter()
      .flat_map(|capability| super::capability_members(capability).iter().copied())
      .collect()
  }

  #[test]
  fn every_host_member_const_belongs_to_exactly_one_capability() {
    // Test: the table holds as many names as `host_member.rs` declares consts, and no name appears twice.
    // Justification: totality and disjointness. That file pins that no two consts share a spelling, so
    // equal counts with no repeat means each const is in exactly one capability; a const added there
    // and forgotten here makes the counts differ.
    let declared = include_str!("../ts_module/host_member.rs")
      .lines()
      .filter(|line| line.starts_with("pub const "))
      .count();
    let all = every_name();
    std::assert_eq!(all.len(), declared);
    for (index, left) in all.iter().enumerate() {
      for right in &all[index + 1..] {
        std::assert_ne!(left, right, "{left:?} is in two capabilities");
      }
    }
  }

  #[test]
  fn a_spelling_finds_its_capability_and_an_unknown_one_finds_none() {
    // Test: `document`, `fetch`, `executeScript`, `chrome` and `map` each resolve to the capability the
    // table lists them under, read through the consts; `require` and the empty string resolve to none.
    // Justification: the lookup is the table read backwards; the audit will refuse on its answer.
    type Capability = crate::domain::environment::capability::Capability;
    for (name, expected) in [
      (
        crate::domain::ts_module::host_member::DOCUMENT,
        Capability::Dom,
      ),
      (
        crate::domain::ts_module::host_member::FETCH,
        Capability::Network,
      ),
      (
        crate::domain::ts_module::host_member::EXECUTE_SCRIPT,
        Capability::ExtensionScripting,
      ),
      (
        crate::domain::ts_module::host_member::CHROME,
        Capability::ExtensionRuntime,
      ),
      (
        crate::domain::ts_module::host_member::ARRAY_MAP,
        Capability::Language,
      ),
      (
        crate::domain::ts_module::host_member::ADD_EVENT_LISTENER,
        Capability::Events,
      ),
      (
        crate::domain::ts_module::host_member::SET_TIMEOUT,
        Capability::Timers,
      ),
      (
        crate::domain::ts_module::host_member::GLOBAL_THIS,
        Capability::GlobalScope,
      ),
    ] {
      std::assert_eq!(
        super::capability_of(name),
        std::option::Option::Some(expected),
        "{name}"
      );
    }
    std::assert_eq!(super::capability_of("require"), std::option::Option::None);
    std::assert_eq!(super::capability_of(""), std::option::Option::None);
  }

  #[test]
  fn no_host_member_is_a_node_or_filesystem_name() {
    // Test: none of the names is `require`, `process`, `fs`, `__dirname`, `__filename`, `Buffer`, `module`
    // or `exports`.
    // Justification: the negative pin. No environment this crate targets has those, so a const that
    // spelled one would be a member no profile could ever grant.
    let all = every_name();
    for forbidden in [
      "require",
      "process",
      "fs",
      "__dirname",
      "__filename",
      "Buffer",
      "module",
      "exports",
    ] {
      std::assert!(!all.contains(&forbidden), "{forbidden}");
    }
  }

  #[test]
  fn every_capability_covers_at_least_one_name() {
    // Test: no capability's list is empty.
    // Justification: a capability that covers nothing could be granted or withheld with no effect.
    for capability in crate::domain::environment::capability::Capability::ALL {
      std::assert!(
        !super::capability_members(capability).is_empty(),
        "{capability}"
      );
    }
  }

  #[test]
  fn each_extension_page_name_is_filed_where_its_api_exists() {
    // Test: each of the 24 names the consumer's extension page asked for resolves to the capability it is filed
    // under, read through the consts: the runtime, port and storage names to ExtensionRuntime, the permissions and
    // registered-content-script names to ExtensionScripting, `contains` and `insertBefore` to Dom, and the nine
    // built-ins to Language.
    // Justification: the audit refuses by this answer, so a name filed one capability over would admit
    // `chrome.permissions` in a content script, where it does not exist, or refuse `Math.random()` somewhere.
    type Capability = crate::domain::environment::capability::Capability;
    let filed: [(&[&str], Capability); 4] = [
      (
        &[
          crate::domain::ts_module::host_member::RUNTIME,
          crate::domain::ts_module::host_member::GET_URL,
          crate::domain::ts_module::host_member::GET_MANIFEST,
          crate::domain::ts_module::host_member::CONNECT,
          crate::domain::ts_module::host_member::LAST_ERROR,
          crate::domain::ts_module::host_member::ON_MESSAGE,
          crate::domain::ts_module::host_member::ON_DISCONNECT,
          crate::domain::ts_module::host_member::ADD_LISTENER,
          crate::domain::ts_module::host_member::STORAGE,
        ],
        Capability::ExtensionRuntime,
      ),
      (
        &[
          crate::domain::ts_module::host_member::PERMISSIONS,
          crate::domain::ts_module::host_member::PERMISSIONS_REQUEST,
          crate::domain::ts_module::host_member::REGISTER_CONTENT_SCRIPTS,
          crate::domain::ts_module::host_member::UNREGISTER_CONTENT_SCRIPTS,
        ],
        Capability::ExtensionScripting,
      ),
      (
        &[
          crate::domain::ts_module::host_member::CONTAINS,
          crate::domain::ts_module::host_member::INSERT_BEFORE,
        ],
        Capability::Dom,
      ),
      (
        &[
          crate::domain::ts_module::host_member::SET_CLASS,
          crate::domain::ts_module::host_member::SET_ADD,
          crate::domain::ts_module::host_member::ARRAY,
          crate::domain::ts_module::host_member::ARRAY_IS_ARRAY,
          crate::domain::ts_module::host_member::SLICE,
          crate::domain::ts_module::host_member::LENGTH,
          crate::domain::ts_module::host_member::MATH,
          crate::domain::ts_module::host_member::MATH_RANDOM,
          crate::domain::ts_module::host_member::TO_STRING,
        ],
        Capability::Language,
      ),
    ];
    let mut count = 0;
    for (names, expected) in filed {
      for name in names {
        count += 1;
        std::assert_eq!(
          super::capability_of(name),
          std::option::Option::Some(expected),
          "{name}"
        );
      }
    }
    std::assert_eq!(count, 24);
  }
}
