//! Builds the private script element and the per-script Trusted Types policy from model nodes.
//!
//! Revision History
//! - 2026-11-28T21:07:03Z @AI(typewright-v1 CRIT-1, on the owner's ruling "we NEVER hardcord a vendor into typewright"): NEW. HTTPS validation and a closure-held allowlisted policy.
//! - 2026-11-28T22:44:08Z @AI(typewright-v1 CRIT-1 take-in, on the owner's ruling "we NEVER hardcord a vendor into typewright"): the policy's rules object holds its one entry as `ObjectProperty::Named`, the object literal's entry type since L8.
//! - 2026-11-29T01:02:50Z @AI(typewright-v1 CRIT-1 integrity, on the owner's ruling "Optional SHA-384 (Recommended)"): `load` takes the optional digest (a parameter appended last) and sets `integrity` and `crossOrigin` before `src`; `valid_integrity`, appended last, and its boundary test.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-14T07:21:28Z @AI(typewright-v1 0.2.0 Phase C P, on the owner's rulings "Sealed macros (Recommended)" and "Yes, all of Phase C (Recommended)"): `valid` and `valid_integrity` are `const fn`s, byte loops that accept and refuse exactly what the string versions did, so `script_url!` runs them when the consumer's crate is checked and `load_script` asserts them after monomorphization; `valid_pin`, appended, is the optional digest's check. The string versions stay in the tests as the reference, and two tests, appended, hold the `const fn`s to them over a product of schemes, hosts, ports, paths and digests.

/// The model nodes and the admission rule of the constant script loader.
pub(crate) struct ScriptLoader;

impl ScriptLoader {
  /// Accepts a deliberately small HTTPS grammar. No URL normalization is needed at the sink. A `const fn`, so that
  /// `script_url!` refuses a source when its crate is checked, and `Block::load_script` again when it is built.
  pub(crate) const fn valid(url: &str) -> bool {
    let bytes = url.as_bytes();
    let scheme = b"https://";
    let mut at = 0;
    while at < scheme.len() {
      if at == bytes.len() || bytes[at] != scheme[at] {
        return false;
      }
      at += 1;
    }
    // The authority runs to the first `/`, which must be there; its host runs to the authority's first `:`.
    let mut slash = at;
    while slash < bytes.len() && bytes[slash] != b'/' {
      slash += 1;
    }
    if slash == bytes.len() {
      return false;
    }
    let mut colon = at;
    while colon < slash && bytes[colon] != b':' {
      colon += 1;
    }
    // A port is one or more ASCII digits whose value fits a `u16`.
    if colon + 1 == slash {
      return false;
    }
    let mut port: u32 = 0;
    let mut digit = colon + 1;
    while digit < slash {
      if !bytes[digit].is_ascii_digit() {
        return false;
      }
      port = port * 10 + (bytes[digit] - b'0') as u32;
      if port > 65_535 {
        return false;
      }
      digit += 1;
    }
    if colon - at > 253 {
      return false;
    }
    // Each dot-separated label of the host: 1 to 63 letters, digits and hyphens, no hyphen at either end, no IDNA
    // `xn--` prefix in any case; the last label starts with a letter.
    let mut start = at;
    let mut end = at;
    loop {
      if end < colon && bytes[end] != b'.' {
        end += 1;
        continue;
      }
      if end == start {
        return false;
      }
      if end - start > 63 {
        return false;
      }
      if bytes[start] == b'-' {
        return false;
      }
      if bytes[end - 1] == b'-' {
        return false;
      }
      if end - start >= 4
        && bytes[start].eq_ignore_ascii_case(&b'x')
        && bytes[start + 1].eq_ignore_ascii_case(&b'n')
        && bytes[start + 2] == b'-'
        && bytes[start + 3] == b'-'
      {
        return false;
      }
      let mut byte = start;
      while byte < end {
        if !(bytes[byte].is_ascii_alphanumeric() || bytes[byte] == b'-') {
          return false;
        }
        byte += 1;
      }
      if end == colon {
        break;
      }
      end += 1;
      start = end;
    }
    if !bytes[start].is_ascii_alphabetic() {
      return false;
    }
    // The path: letters, digits and `/-._~` only, and no segment `.` or `..`.
    let mut byte = slash + 1;
    while byte < bytes.len() {
      let b = bytes[byte];
      if !(b.is_ascii_alphanumeric()
        || b == b'/'
        || b == b'-'
        || b == b'.'
        || b == b'_'
        || b == b'~')
      {
        return false;
      }
      byte += 1;
    }
    let mut start = slash + 1;
    let mut end = start;
    loop {
      if end < bytes.len() && bytes[end] != b'/' {
        end += 1;
        continue;
      }
      if (end - start == 1 || end - start == 2) && bytes[start] == b'.' && bytes[end - 1] == b'.' {
        return false;
      }
      if end == bytes.len() {
        return true;
      }
      end += 1;
      start = end;
    }
  }

  /// Creates one private policy. Even its callback accepts only URL constants in this script.
  pub(crate) fn policy(urls: &[&str]) -> crate::domain::ts_module::stmt::Stmt {
    type Expr = crate::domain::ts_module::expr::Expr;
    type Stmt = crate::domain::ts_module::stmt::Stmt;
    type Type = crate::domain::ts_module::types::TsType;
    type Member = crate::domain::ts_module::member_name::MemberName;
    type Ident = crate::domain::js_literal::js_ident::JsIdent;
    type Binding = crate::domain::ts_module::binding::Binding;
    let id = Ident::fixed;
    let member = Member::fixed;
    let url = || Expr::ident(id("url"));
    let method = member("createScriptURL");
    let policy_type = Type::ObjectOf(vec![
      crate::domain::ts_module::type_member::TypeMember::required(
        method.clone(),
        Type::FunctionOf {
          params: vec![(id("url"), Type::String)],
          returns: Box::new(Type::String),
        },
      ),
    ]);
    let factory = crate::domain::ts_module::trusted_types_factory_type::factory_type(policy_type);
    let host = Expr::as_type(
      Expr::ident(id("globalThis")),
      Type::ObjectOf(vec![
        crate::domain::ts_module::type_member::TypeMember::optional(
          member("trustedTypes"),
          factory,
        ),
      ]),
    );
    let allowed = Expr::array(urls.iter().map(|url| Expr::string(url)).collect());
    let rule = Expr::arrow(
      vec![Binding::typed(id("url"), Type::String)],
      Some(Type::String),
      vec![
        Stmt::If {
          test: Expr::method_call(allowed, member("includes"), vec![url()]),
          consequent: vec![Stmt::Return(Some(url()))],
          alternate: None,
        },
        Stmt::Throw(Expr::string("Undeclared script URL")),
      ],
    );
    let rules = Expr::Object(vec![
      crate::domain::ts_module::object_property::ObjectProperty::Named(
        crate::domain::ts_module::object_entry::ObjectEntry::checked(method.as_str(), rule),
      ),
    ]);
    Stmt::Const {
      binding: Binding::untyped(Ident::generated(
        crate::domain::js_literal::generator_name::GeneratorName::ScriptPolicy,
      )),
      init: Expr::call(
        Expr::optional_member(
          Expr::member(host, member("trustedTypes")),
          member("createPolicy"),
        ),
        vec![Expr::string("typewright-script-url"), rules],
      ),
    }
  }

  /// Builds a fresh element, assigns its source and only then attaches it to the document.
  /// With an integrity digest, it sets `integrity` and `crossOrigin` before the source.
  pub(crate) fn load(
    url: &str,
    on_load: &crate::domain::ts_module::expr::Expr,
    integrity: std::option::Option<&str>,
  ) -> crate::domain::ts_module::stmt::Stmt {
    type Expr = crate::domain::ts_module::expr::Expr;
    type Stmt = crate::domain::ts_module::stmt::Stmt;
    type Member = crate::domain::ts_module::member_name::MemberName;
    type Ident = crate::domain::js_literal::js_ident::JsIdent;
    type Binding = crate::domain::ts_module::binding::Binding;
    let member = Member::fixed;
    let element = || {
      Expr::ident(Ident::generated(
        crate::domain::js_literal::generator_name::GeneratorName::ScriptElement,
      ))
    };
    let document = || Expr::ident(Ident::fixed("document"));
    let policy = || {
      Expr::ident(Ident::generated(
        crate::domain::js_literal::generator_name::GeneratorName::ScriptPolicy,
      ))
    };
    let source = Expr::conditional(
      Expr::binary(
        crate::domain::ts_module::binary_op::BinaryOp::StrictEquals,
        policy(),
        Expr::undefined(),
      ),
      Expr::string(url),
      Expr::method_call(policy(), member("createScriptURL"), vec![Expr::string(url)]),
    );
    let set = |property, value| {
      Stmt::Expression(Expr::assign(
        crate::domain::ts_module::reference::Reference::member(element(), member(property)),
        value,
      ))
    };
    let mut body = vec![
      Stmt::Const {
        binding: Binding::untyped(Ident::generated(
          crate::domain::js_literal::generator_name::GeneratorName::ScriptElement,
        )),
        init: Expr::method_call(
          document(),
          member("createElement"),
          vec![Expr::string("script")],
        ),
      },
      Stmt::Expression(Expr::method_call(
        element(),
        member("addEventListener"),
        vec![Expr::string("load"), on_load.clone()],
      )),
    ];
    if let Some(digest) = integrity {
      body.push(set("integrity", Expr::string(digest)));
      body.push(set("crossOrigin", Expr::string("anonymous")));
    }
    body.push(set("src", source));
    body.push(Stmt::Expression(Expr::method_call(
      Expr::member(document(), member("documentElement")),
      member("appendChild"),
      vec![element()],
    )));
    Stmt::Block(body)
  }

  /// Accepts exactly one SHA-384 digest: `sha384-` and 64 characters of the standard base64 alphabet, which
  /// decode to 48 bytes with no padding. Other algorithms, options and lists of digests are refused. A `const fn`,
  /// as `valid` is.
  pub(crate) const fn valid_integrity(digest: &str) -> bool {
    let bytes = digest.as_bytes();
    let algorithm = b"sha384-";
    if bytes.len() != algorithm.len() + 64 {
      return false;
    }
    let mut at = 0;
    while at < algorithm.len() {
      if bytes[at] != algorithm[at] {
        return false;
      }
      at += 1;
    }
    while at < bytes.len() {
      let b = bytes[at];
      if !(b.is_ascii_alphanumeric() || b == b'+' || b == b'/') {
        return false;
      }
      at += 1;
    }
    true
  }

  /// Accepts a source's optional digest: none, or one `valid_integrity` accepts.
  pub(crate) const fn valid_pin(integrity: std::option::Option<&str>) -> bool {
    match integrity {
      std::option::Option::Some(digest) => ScriptLoader::valid_integrity(digest),
      std::option::Option::None => true,
    }
  }
}

#[cfg(test)]
mod tests {
  #[test]
  fn only_explicit_https_hosts_and_paths_are_accepted() {
    // Test: pin every boundary of the conservative host, port and path grammar.
    // Justification: userinfo, special-scheme normalization and path traversal must not change the chosen target.
    for url in [
      "https://a/",
      "https://scripts.example:8443/v1/a-b.c_~",
      "https://a-b.example/a/b",
    ] {
      assert!(super::ScriptLoader::valid(url), "{url}");
    }
    for url in [
      "",
      "//scripts.example/a",
      "http://x/a",
      "data:text/plain,x",
      "https://x",
      "https:///a",
      "https://.x/a",
      "https://x./a",
      "https://-x/a",
      "https://-x.example/a",
      "https://xn--a.example/a",
      "https://x-/a",
      "https://a@b/x",
      "https://a\\b/x",
      "https://a:65536/x",
      "https://a:+80/x",
      "https://a:/x",
      "https://a:8:0/x",
      "https://127.0.0.1/a",
      "https://a/../x",
      "https://a/./x",
      "https://a/%2e/x",
      "https://a/x?q",
      "https://a/x#y",
      "https://a/x\ny",
    ] {
      assert!(!super::ScriptLoader::valid(url), "{url:?}");
    }
    assert!(!super::ScriptLoader::valid(&format!(
      "https://{}.example/a",
      "a".repeat(64)
    )));
    assert!(!super::ScriptLoader::valid(&format!(
      "https://{}a/a",
      "abc.".repeat(64)
    )));
  }

  #[test]
  fn an_integrity_digest_is_one_sha384_in_standard_base64() {
    // Test: pin the digest grammar at each boundary: the prefix, the length, the alphabet and extra syntax.
    // Justification: a browser ignores an unknown algorithm or a malformed digest, so a script would then run
    // unpinned; the check refuses those at build time instead.
    let encoded = "xMqDcgxKoz1fxkY03Uz9sBbCgslnQiJhtwpo+tziappGOBe8eZYNkZAqMu07/+Lu";
    std::assert!(super::ScriptLoader::valid_integrity(&format!(
      "sha384-{encoded}"
    )));
    std::assert!(super::ScriptLoader::valid_integrity(&format!(
      "sha384-{}",
      "A".repeat(64)
    )));
    for digest in [
      std::string::String::new(),
      std::string::String::from(encoded),
      format!("sha256-{encoded}"),
      format!("SHA384-{encoded}"),
      format!("sha384{encoded}"),
      format!("sha384-{}", &encoded[..63]),
      format!("sha384-{encoded}A"),
      format!("sha384-{}", "A".repeat(88)),
      format!("sha384-{}=", &encoded[..63]),
      format!("sha384-{}-", &encoded[..63]),
      format!("sha384-{}_", &encoded[..63]),
      format!("sha384-{} ", &encoded[..63]),
      format!("sha384-{encoded}?opt"),
      format!("sha384-{encoded} sha384-{encoded}"),
      format!("sha384-{}é", &encoded[..62]),
    ] {
      std::assert!(!super::ScriptLoader::valid_integrity(&digest), "{digest:?}");
    }
  }

  /// The string check `valid` was before it became a `const fn`: the reference the const check must agree with.
  fn string_valid(url: &str) -> bool {
    let Some((authority, path)) = url
      .strip_prefix("https://")
      .and_then(|rest| rest.split_once('/'))
    else {
      return false;
    };
    let host = match authority.split_once(':') {
      Some((host, port))
        if !port.is_empty()
          && port.bytes().all(|b| b.is_ascii_digit())
          && port.parse::<u16>().is_ok() =>
      {
        host
      }
      Some(_) => return false,
      None => authority,
    };
    host.len() <= 253
      && host.split('.').all(|label| {
        !label.is_empty()
          && label.len() <= 63
          && !label.starts_with('-')
          && !label.ends_with('-')
          && !label
            .get(..4)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("xn--"))
          && label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
      })
      && host
        .rsplit('.')
        .next()
        .is_some_and(|label| label.starts_with(|c: char| c.is_ascii_alphabetic()))
      && path
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b"/-._~".contains(&b))
      && !path.split('/').any(|segment| matches!(segment, "." | ".."))
  }

  /// The string check `valid_integrity` was before it became a `const fn`.
  fn string_valid_integrity(digest: &str) -> bool {
    digest.strip_prefix("sha384-").is_some_and(|encoded| {
      encoded.len() == 64
        && encoded
          .bytes()
          .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/')
    })
  }

  #[test]
  fn the_const_url_check_accepts_and_refuses_what_the_string_check_did() {
    // Test: over every URL built from a scheme, a host, a port and a path drawn from each rule's boundaries, the
    // `const fn` check and the string check it replaced give the same answer; both accept some and refuse some.
    // Justification: `valid` became a `const fn` so that `script_url!` refuses a bad source at `cargo check`; the
    // owner's ruling moved WHERE a source is refused, never WHICH sources are.
    let long_host = format!("{}a", "abc.".repeat(63));
    let label_63 = "a".repeat(63);
    let label_64 = "a".repeat(64);
    let schemes = ["https://", "http://", "HTTPS://", "https:/", ""];
    let hosts = [
      "a",
      "A",
      "z9",
      "scripts.example",
      "a-b.example",
      "-a",
      "a-",
      ".a",
      "a.",
      "a..b",
      "xn--a",
      "XN--a",
      "xN--a.b",
      "a.xn--b",
      "xn-a",
      "xn--",
      "1a",
      "a.1",
      "a.b1",
      "127.0.0.1",
      "a@b",
      "a\\b",
      "\u{e9}",
      "a\u{e9}.b",
      "a_b",
      "a b",
      "",
      &label_63,
      &label_64,
      &long_host,
    ];
    let ports = [
      "",
      ":",
      ":0",
      ":8443",
      ":65535",
      ":65536",
      ":99999",
      ":+80",
      ":8:0",
      ":0000000000080",
      ":-1",
      ": 80",
      ":8a",
    ];
    let paths = [
      "", "/", "/a", "/a/b", "/.", "/..", "/./x", "/x/..", "/x/.", "/.x", "/..x", "/x..", "//",
      "/a?q", "/a#y", "/a%2e", "/a b", "/a\ny", "/a~_-.", "/\u{e9}",
    ];
    let (mut accepted, mut refused) = (0, 0);
    for scheme in schemes {
      for host in hosts {
        for port in ports {
          for path in paths {
            let url = format!("{scheme}{host}{port}{path}");
            let answer = super::ScriptLoader::valid(&url);
            std::assert_eq!(answer, string_valid(&url), "{url:?}");
            if answer {
              accepted += 1;
            } else {
              refused += 1;
            }
          }
        }
      }
    }
    std::assert!(
      accepted > 0 && refused > 0,
      "{accepted} accepted, {refused} refused"
    );
  }

  #[test]
  fn the_const_digest_check_accepts_and_refuses_what_the_string_check_did() {
    // Test: over every digest built from a prefix and a body drawn from the grammar's boundaries, the `const fn`
    // check and the string check it replaced give the same answer; `valid_pin` accepts no digest and otherwise
    // answers as `valid_integrity`.
    // Justification: as for the URL check, the ruling moved where a digest is refused, never which digests are.
    let encoded = "xMqDcgxKoz1fxkY03Uz9sBbCgslnQiJhtwpo+tziappGOBe8eZYNkZAqMu07/+Lu";
    let prefixes = [
      "sha384-", "sha256-", "SHA384-", "sha384", "sha384--", "sha384_", "",
    ];
    let bodies = [
      std::string::String::from(encoded),
      std::string::String::from(&encoded[..63]),
      format!("{encoded}A"),
      "A".repeat(64),
      "a".repeat(64),
      "0".repeat(64),
      "+".repeat(64),
      "/".repeat(64),
      "A".repeat(88),
      format!("{}=", &encoded[..63]),
      format!("{}-", &encoded[..63]),
      format!("{}_", &encoded[..63]),
      format!("{} ", &encoded[..63]),
      format!("{}\u{e9}", &encoded[..62]),
      format!("{encoded} sha384-{encoded}"),
      std::string::String::new(),
    ];
    std::assert!(super::ScriptLoader::valid_pin(std::option::Option::None));
    let (mut accepted, mut refused) = (0, 0);
    for prefix in prefixes {
      for body in &bodies {
        let digest = format!("{prefix}{body}");
        let answer = super::ScriptLoader::valid_integrity(&digest);
        std::assert_eq!(answer, string_valid_integrity(&digest), "{digest:?}");
        std::assert_eq!(
          super::ScriptLoader::valid_pin(std::option::Option::Some(&digest)),
          answer,
          "{digest:?}"
        );
        if answer {
          accepted += 1;
        } else {
          refused += 1;
        }
      }
    }
    std::assert!(
      accepted > 0 && refused > 0,
      "{accepted} accepted, {refused} refused"
    );
  }
}
