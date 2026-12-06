//! `CookieJar`: the document's cookies, as a session seeds them and as a run leaves them.
//!
//! Ordered (typewright-v1 plan D11). A session's seed is applied in list order, as `document.cookie`
//! assignments, so a repeated name holds the LAST value written: a cookie store keeps one cookie
//! per name, domain and path and replaces the old one (RFC 6265 §5.3 step 11), and the host ignores
//! the attributes a script writes but deletion and `Path` scoping (`Cookie`; HOST-A rules those two
//! so that a name stays one cookie), so a cookie's name is its identity here. `get` is that
//! rule for a jar: every executor, whether it replays the seed through `document.cookie` (Chrome,
//! WebKit) or answers from it directly (Boa), sees the same value. Two things make that true. Every
//! cookie is built through `Cookie::new`, which refuses each name and value an attribute-less
//! `document.cookie` assignment would split, trim or drop (a seed `a=x; y` would leave a browser
//! holding `a=x`). And the document's location is http or https: WHATWG HTML §3.1.4 makes any
//! other document cookie-averse (its `document.cookie` reads the empty string and ignores writes),
//! which every executor's host mirrors (HOST-A). It answers through `last_by_key`, the rule
//! `StorageSeed::get` shares.
//!
//! What a script READS from `document.cookie` is the executor's to serialize (HOST-A), in RFC 6265
//! §5.4 step 2's order: a replaced cookie keeps its original creation time (§5.3 step 11.3), so
//! setting a=1, b=2 and then a=3 reads back as `a=3; b=2`. The jar a run leaves is reported in
//! `settled()` form: one cookie per name, the last value written, in ascending name order (byte
//! order), built by `settled_by_key` like `StorageSeed::settled`. Executors report
//! `HostEnv::settled()`, which settles the jar through this function, and a vector's expected host
//! is compared through that same function. The order is the core's, never the executor's, because
//! a host that appends on every set and a browser that replaces in place would otherwise report one
//! run two ways.
//!
//! Revision History
//! - 2026-10-15T02:30:00Z @AI(typewright-v1 W0-A): NEW. `cookies`, `empty`.
//! - 2026-10-15T08:14:00Z @AI(typewright-v1 W0-A review fix, round 2): `get` (last write wins) and
//!   `settled` (one cookie per name, the last value, ascending name order), mirroring
//!   `StorageSeed` through the shared `last_by_key` and `settled_by_key`; the `//!` no longer
//!   compares jars "in the order they were set".
//! - 2026-10-15T08:45:00Z @AI(typewright-v1 W0-A review fix, round 3): the claim that every executor sees
//!   the same value now names what makes it true (`Cookie::new` refuses an unreplayable cookie; an
//!   http(s) document, since HTML makes any other cookie-averse); executors report
//!   `HostEnv::settled()` and expected hosts are compared through it; `get` and `settled` read a
//!   cookie through its accessors, and the test helper builds through `Cookie::new`. No
//!   expectation changed.
//! - 2026-10-15T09:50:00Z @AI(typewright-v1 W0-A review fix, round 3 minor sweep): docs only. The host
//!   ignores the attributes a script writes but deletion and `Path` scoping, which HOST-A rules
//!   (routed) so that a name stays one cookie, matching `Cookie`'s qualified claim. No code or
//!   test changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The document's cookies: in write order as a seed, in `settled` order as a reported jar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CookieJar {
  /// The cookies, in the order they are applied (as a seed) or as `settled` orders them (as a
  /// reported jar).
  pub cookies: std::vec::Vec<crate::domain::vectors::host::cookie::Cookie>,
}

impl CookieJar {
  /// A jar with no cookies.
  pub fn empty() -> CookieJar {
    CookieJar {
      cookies: std::vec::Vec::new(),
    }
  }

  /// The value the jar holds under `name` once the seed is applied in order: the LAST cookie with
  /// that name, as a `document.cookie` assignment leaves it.
  pub fn get(&self, name: &str) -> std::option::Option<&str> {
    crate::domain::vectors::host::last_by_key::last_by_key(&self.cookies, name, |cookie| {
      cookie.name()
    })
    .map(|cookie| cookie.value())
  }

  /// The jar this seed leaves when applied in order: one cookie per name holding the last value
  /// written, in ascending name order. The one comparable form of a jar.
  pub fn settled(&self) -> CookieJar {
    CookieJar {
      cookies: crate::domain::vectors::host::settled_by_key::settled_by_key(
        &self.cookies,
        |cookie| cookie.name(),
      ),
    }
  }
}

#[cfg(test)]
mod tests {
  fn cookie(name: &str, value: &str) -> crate::domain::vectors::host::cookie::Cookie {
    crate::domain::vectors::host::cookie::Cookie::new(name, value)
      .expect("a replayable cookie builds")
  }

  /// b=1, c=2, a=3, then b=4: a repeated name, and names written out of name order.
  fn jar() -> super::CookieJar {
    super::CookieJar {
      cookies: std::vec![
        cookie("b", "1"),
        cookie("c", "2"),
        cookie("a", "3"),
        cookie("b", "4")
      ],
    }
  }

  #[test]
  fn get_finds_the_last_cookie_with_the_name() {
    // Test: a repeated name answers its last value; a single name its value; an absent name none.
    // Justification: a browser replaces a cookie set twice, so every executor must answer the last.
    let jar = jar();
    std::assert_eq!(jar.get("b"), std::option::Option::Some("4"));
    std::assert_eq!(jar.get("c"), std::option::Option::Some("2"));
    std::assert_eq!(jar.get("absent"), std::option::Option::None);
  }

  #[test]
  fn settled_keeps_one_cookie_per_name_in_name_order() {
    // Test: the repeated name collapses to its last value; the result is in ascending name order
    // whatever the write order; an empty jar settles to an empty jar.
    // Justification: two executors are compared on this form; an appending host and a replacing
    // browser must report the same jar.
    std::assert_eq!(
      jar().settled(),
      super::CookieJar {
        cookies: std::vec![cookie("a", "3"), cookie("b", "4"), cookie("c", "2")],
      }
    );
    std::assert_eq!(
      super::CookieJar::empty().settled(),
      super::CookieJar::empty()
    );
  }

  #[test]
  fn an_empty_jar_holds_no_cookie() {
    // Test: `empty` has no cookies.
    // Justification: the default jar of a vector that does not touch cookies.
    std::assert!(super::CookieJar::empty().cookies.is_empty());
  }
}
