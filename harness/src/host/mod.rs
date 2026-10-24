//! The host state bound into Boa: Web Storage, cookies, location, and the effects they record.
//!
//! Everything lives in the engine heap, in non-enumerable own properties of ordinary objects (the same
//! idiom as `dom`): no Rust state is shared across the engine boundary and no lock exists. A session's
//! `HostEnv` seeds it before any script loads, and `read_host` reads it back as the run left it, in the
//! core's `settled()` form, so a vector asserts what a script stored by comparing two values.
//!
//! WHAT IS BOUND, by what the shipped seams use (the P1 census, PRD-875-EXT): `localStorage` and
//! `sessionStorage` with `getItem`, `setItem`, `removeItem`, `clear`, `key` and `length`;
//! `document.cookie` read and write; `location`'s parts (`href`, `origin`, `protocol`, `host`,
//! `hostname`, `port`, `pathname`, `search`, `hash`) read from the session's location, and `assign`,
//! `replace` and an assignment to `href`, which are RECORDED as navigation effects and never performed.
//!
//! WHAT IS NOT, and fails loudly instead of being ignored: a named storage property (`localStorage.x =
//! 1`, which real browsers treat as `setItem`), an assignment to `location.hash`, `search` or `pathname`,
//! `location.reload`, and the cookie `Expires` attribute (use `Max-Age`). Storage has no quota.
//!
//! Revision History
//! - 2026-10-24T03:00:00Z @AI(PRD-875-EXT P1): NEW.

pub mod advance_time;
pub mod clear_timer;
pub mod cookie_assignment;
pub mod cookie_get;
pub mod cookie_set;
pub mod create_timer;
pub mod install_cookies;
pub mod install_host;
pub mod install_location;
pub mod install_storage;
pub mod install_timers;
pub mod location_assign;
pub mod location_part;
pub mod location_replace;
pub mod location_to_string;
pub mod location_url;
pub mod make_storage;
pub mod navigate;
pub mod next_counter;
pub mod next_due;
pub mod part_getter;
pub mod part_setter;
pub mod read_cookies;
pub mod read_effects;
pub mod read_entries;
pub mod read_env;
pub mod read_timers;
pub mod record_navigation;
pub mod registry;
pub mod required_string;
pub mod set_interval;
pub mod set_timeout;
pub mod storage_clear;
pub mod storage_get_item;
pub mod storage_guard;
pub mod storage_holder;
pub mod storage_key;
pub mod storage_length;
pub mod storage_remove_item;
pub mod storage_set_item;
pub mod timer;
pub mod type_error;
pub mod write_cookies;
pub mod write_entries;
pub mod write_timers;
