//! `global_members`: the globals of lib.dom.d.ts a script can reach today, each by the interface whose file holds it.
//!
//! Every global is a member of the page's global object, so each `declare var` and `declare function` is homed at
//! the first of `Window` and its ancestors (breadth first) that declares its name; a global none of them declares
//! (`console`, `toString`) has no home, and one whose home has no marker waits for it. A `var` is a read, of its type
//! (an intersection read as its first part, so `self` and `window` are `Window`); a function with one signature is a
//! call (`map_call`). One is generated when every type it names maps and it is none of these: marked `@deprecated`
//! where it is declared; a hand `Block` method's name (`document`), which the hand method answers; a function its
//! home's `call` exclusion keeps out (`open`); a function with an optional or rest parameter (`alert`), which
//! `GlobalMember` does not render yet; a function value (the `on*` handlers), which a script would write, not read
//! (the owner's ruling "Reads and calls"). Two whose Rust names fold together are refused, since both are methods of one
//! `Block`.
//!
//! A global is everywhere when `WindowOrWorkerGlobalScope` is its home and no type it names is a marker, so a
//! worker's global scope has it too (`atob`, `isSecureContext`); every other global asks `Has<Dom>` (the owner's ruling
//! "DOM unless shared"). A type naming a marker's path is judged by its text, which can only err toward asking.
//!
//! Revision History
//! - 2026-11-25T16:58:35Z @AI(typewright-v1 TW-7 (c) gated globals): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The globals of `dom` to generate, by home (its lib name), each home's reads then its calls in name order, given
/// the file's `lines`, the `exclusions`, the marker `places` (as `map_type` takes them) and the names of the hand
/// `Block` methods.
pub fn global_members(
  dom: &crate::declarations::Declarations,
  lines: &[&str],
  exclusions: &crate::exclusion_table::ExclusionTable,
  places: &std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  >,
  hand: &std::collections::BTreeSet<std::string::String>,
) -> std::result::Result<
  std::collections::BTreeMap<
    std::string::String,
    std::vec::Vec<crate::global_member::GlobalMember>,
  >,
  crate::dom_gen_error::DomGenError,
> {
  const WINDOW: &str = "Window";
  const SHARED: &str = "WindowOrWorkerGlobalScope";
  let mut chain = std::vec![std::string::String::from(WINDOW)];
  chain.extend(crate::ancestors::ancestors(dom, WINDOW));
  let home_of = |name: &str| {
    chain
      .iter()
      .find(|interface| {
        dom
          .interfaces
          .get(interface.as_str())
          .is_some_and(|declared| {
            declared.members.iter().any(|member| {
              member.key == crate::member_key::MemberKey::Name(std::string::String::from(name))
            })
          })
      })
      .filter(|interface| places.contains_key(interface.as_str()))
      .cloned()
  };
  let dom_free = |ty: &crate::mapped_type::MappedType| {
    !places
      .values()
      .any(|(path, _)| ty.rust.contains(path.as_str()))
  };
  let mut found: std::vec::Vec<(std::string::String, crate::global_member::GlobalMember)> =
    std::vec::Vec::new();
  for global in dom.globals.values() {
    let rust = crate::fold_member_name::fold_member_name(&global.name);
    let std::option::Option::Some(home) = home_of(global.name.as_str()) else {
      continue;
    };
    if hand.contains(&rust) || crate::is_deprecated::is_deprecated(lines, global.line) {
      continue;
    }
    let read = match &global.ty {
      crate::lib_type::LibType::Intersection(parts) => parts.first(),
      other => std::option::Option::Some(other),
    };
    let std::option::Option::Some(ty) =
      read.and_then(|read| crate::map_type::map_type(dom, places, read))
    else {
      continue;
    };
    if ty.rust.starts_with("crate::rust::fn")
      || ty
        .rust
        .starts_with("crate::rust::nullable::Nullable<crate::rust::fn")
    {
      continue;
    }
    let everywhere = home == SHARED && dom_free(&ty);
    found.push((
      home,
      crate::global_member::GlobalMember::Read {
        rust,
        dom: global.name.clone(),
        ty,
        line: global.line,
        everywhere,
      },
    ));
  }
  for function in dom.functions.values() {
    let rust = crate::fold_member_name::fold_member_name(&function.name);
    let std::option::Option::Some(home) = home_of(function.name.as_str()) else {
      continue;
    };
    let ([signature], [line]) = (function.overloads.as_slice(), function.lines.as_slice()) else {
      continue;
    };
    let excluded = exclusions
      .call
      .iter()
      .any(|entry| entry.owner == home && entry.member == function.name);
    if excluded || hand.contains(&rust) || crate::is_deprecated::is_deprecated(lines, *line) {
      continue;
    }
    let std::option::Option::Some((parameters, returns, trailing)) =
      crate::map_call::map_call(dom, places, signature)
    else {
      continue;
    };
    if trailing != crate::trailing::Trailing::default() {
      continue;
    }
    let everywhere = home == SHARED
      && parameters
        .iter()
        .map(|(_, ty)| ty)
        .chain(std::iter::once(&returns))
        .all(dom_free);
    found.push((
      home,
      crate::global_member::GlobalMember::Call {
        rust,
        dom: function.name.clone(),
        parameters,
        returns,
        line: *line,
        everywhere,
      },
    ));
  }
  let mut seen = std::collections::BTreeMap::new();
  for (_, member) in &found {
    if let std::option::Option::Some(other) = seen.insert(member.rust(), member.dom()) {
      return std::result::Result::Err(crate::dom_gen_error::DomGenError::Members {
        reason: std::format!(
          "the globals `{other}` and `{}` would both be `{}`",
          member.dom(),
          member.rust()
        ),
      });
    }
  }
  let mut homes: std::collections::BTreeMap<
    std::string::String,
    std::vec::Vec<crate::global_member::GlobalMember>,
  > = std::collections::BTreeMap::new();
  for (home, member) in found {
    homes.entry(home).or_default().push(member);
  }
  std::result::Result::Ok(homes)
}

#[cfg(test)]
mod tests {
  const SOURCE: &str = "interface EventTarget {\n    dispatchEvent(event: Event): boolean;\n}\ninterface Event { a: string; }\ninterface Performance { a: string; }\ninterface Storage { a: string; }\ninterface Document { a: string; }\ninterface Unplaced { a: string; }\ninterface GlobalEventHandlers {\n    onclick: ((this: GlobalEventHandlers, ev: Event) => any) | null;\n}\ninterface WindowOrWorkerGlobalScope {\n    readonly origin: string;\n    readonly performance: Performance;\n    atob(data: string): string;\n    measure(entry: Performance): void;\n}\ninterface WindowSessionStorage {\n    readonly sessionStorage: Storage;\n}\ninterface Window extends EventTarget, GlobalEventHandlers, WindowOrWorkerGlobalScope, WindowSessionStorage {\n    readonly innerWidth: number;\n    readonly self: Window & typeof globalThis;\n    readonly document: Document;\n    readonly status: string;\n    readonly unplaced: Unplaced;\n    open(url: string): Window | null;\n    focus(): void; alert(message?: string): void;\n    scroll(x: number, y: number): void;\n    scroll(options: string): void;\n}\ndeclare var innerWidth: number;\ndeclare var self: Window & typeof globalThis;\ndeclare var document: Document;\n/** @deprecated */\ndeclare var status: string;\ndeclare var onclick: ((this: Window, ev: Event) => any) | null;\ndeclare var origin: string;\ndeclare var performance: Performance;\ndeclare var sessionStorage: Storage;\ndeclare var unplaced: Unplaced;\ndeclare var console: Console;\ndeclare function atob(data: string): string;\ndeclare function dispatchEvent(event: Event): boolean;\ndeclare function measure(entry: Performance): void;\ndeclare function open(url: string): Window | null;\ndeclare function focus(): void;\ndeclare function scroll(x: number, y: number): void;\ndeclare function scroll(options: string): void;\ndeclare function toString(): string;\ndeclare function alert(message?: string): void;\n";

  fn homed(
    source: &str,
    exclusions: &str,
  ) -> std::result::Result<
    std::collections::BTreeMap<
      std::string::String,
      std::vec::Vec<crate::global_member::GlobalMember>,
    >,
    crate::dom_gen_error::DomGenError,
  > {
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let table = match crate::read_exclusions::read_exclusions(exclusions, &dom) {
      std::result::Result::Ok(table) => table,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let places: std::collections::BTreeMap<
      std::string::String,
      (
        std::string::String,
        std::option::Option<std::string::String>,
      ),
    > = [
      (
        "EventTarget",
        "crate::rust::event_target::EventTarget",
        std::option::Option::None,
      ),
      (
        "Event",
        "crate::rust::event::Event",
        std::option::Option::None,
      ),
      (
        "Document",
        "crate::rust::document::Document",
        std::option::Option::None,
      ),
      (
        "Performance",
        "crate::rust::dom::performance::Performance",
        std::option::Option::Some("performance"),
      ),
      (
        "Storage",
        "crate::rust::dom::files_storage::storage::Storage",
        std::option::Option::Some("files-storage"),
      ),
      (
        "GlobalEventHandlers",
        "crate::rust::dom::core::global_event_handlers::GlobalEventHandlers",
        std::option::Option::Some("core"),
      ),
      (
        "WindowOrWorkerGlobalScope",
        "crate::rust::dom::window::window_or_worker_global_scope::WindowOrWorkerGlobalScope",
        std::option::Option::Some("window"),
      ),
      (
        "Window",
        "crate::rust::dom::window::Window",
        std::option::Option::Some("window"),
      ),
    ]
    .into_iter()
    .map(|(lib, path, area)| {
      (
        std::string::String::from(lib),
        (
          std::string::String::from(path),
          area.map(std::string::String::from),
        ),
      )
    })
    .collect();
    let hand = ["document", "constant"]
      .map(std::string::String::from)
      .into_iter()
      .collect();
    let lines: std::vec::Vec<&str> = source.lines().collect();
    super::global_members(&dom, &lines, &table, &places, &hand)
  }

  /// Each global of `homes` as its home, Rust name, DOM name, line, whether it is everywhere, and the types it names.
  fn summary(
    homes: &std::collections::BTreeMap<
      std::string::String,
      std::vec::Vec<crate::global_member::GlobalMember>,
    >,
  ) -> std::vec::Vec<(
    std::string::String,
    std::string::String,
    std::string::String,
    u32,
    bool,
    std::string::String,
  )> {
    let mut rows = std::vec::Vec::new();
    for (home, members) in homes {
      for member in members {
        let (line, everywhere, types) = match member {
          crate::global_member::GlobalMember::Read {
            ty,
            line,
            everywhere,
            ..
          } => (*line, *everywhere, ty.rust.clone()),
          crate::global_member::GlobalMember::Call {
            parameters,
            returns,
            line,
            everywhere,
            ..
          } => {
            let mut types: std::vec::Vec<std::string::String> = parameters
              .iter()
              .map(|(name, ty)| std::format!("{name}: {}", ty.rust))
              .collect();
            types.push(std::format!("-> {}", returns.rust));
            (*line, *everywhere, types.join(", "))
          }
        };
        rows.push((
          home.clone(),
          std::string::String::from(member.rust()),
          std::string::String::from(member.dom()),
          line,
          everywhere,
          types,
        ));
      }
    }
    rows
  }

  #[test]
  fn each_global_is_homed_where_window_first_declares_it_and_asks_the_dom_unless_shared_and_dom_free()
   {
    // Test: `dispatchEvent` (line 44) is homed at the hand `EventTarget`; `innerWidth` (32), `self` (33, read as
    // `Window`, the first part of its intersection) and `focus()` (47) at `Window`; `origin` (38), `performance` (39),
    // `atob` (43) and `measure` (45) at `WindowOrWorkerGlobalScope`, where `origin` and `atob` are everywhere and
    // `performance`, a marker, and `measure`, which takes one, are not. `document` (a hand `Block` method), the deprecated `status`, the handler `onclick`, the
    // unmapped `unplaced`, `sessionStorage` (homed at an interface with no marker), `console` and `toString` (no
    // home), the excluded `open`, the overloaded `scroll` and `alert`, whose parameter is optional, are not generated.
    // Justification: a global is generated exactly where a script may read it and in the places that have it; a
    // global everywhere that names a marker would hand a worker a DOM value, and one homed nowhere would land in no
    // file.
    let homes = match homed(
      SOURCE,
      "deprecated = \"old\"\n\n[[call]]\nowner = \"Window\"\nmember = \"open\"\nreason = \"navigation\"\n",
    ) {
      std::result::Result::Ok(homes) => homes,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let row = |home: &str, rust: &str, dom: &str, line: u32, everywhere: bool, types: &str| {
      (
        std::string::String::from(home),
        std::string::String::from(rust),
        std::string::String::from(dom),
        line,
        everywhere,
        std::string::String::from(types),
      )
    };
    std::assert_eq!(
      summary(&homes),
      [
        row(
          "EventTarget",
          "dispatch_event",
          "dispatchEvent",
          44,
          false,
          "event: crate::rust::event::Event, -> crate::rust::ts_boolean::TsBoolean"
        ),
        row(
          "Window",
          "inner_width",
          "innerWidth",
          32,
          false,
          "crate::rust::ts_number::TsNumber"
        ),
        row(
          "Window",
          "self_",
          "self",
          33,
          false,
          "crate::rust::dom::window::Window"
        ),
        row(
          "Window",
          "focus",
          "focus",
          47,
          false,
          "-> crate::rust::ts_void::TsVoid"
        ),
        row(
          "WindowOrWorkerGlobalScope",
          "origin",
          "origin",
          38,
          true,
          "crate::rust::ts_string::TsString"
        ),
        row(
          "WindowOrWorkerGlobalScope",
          "performance",
          "performance",
          39,
          false,
          "crate::rust::dom::performance::Performance"
        ),
        row(
          "WindowOrWorkerGlobalScope",
          "atob",
          "atob",
          43,
          true,
          "data: crate::rust::ts_string::TsString, -> crate::rust::ts_string::TsString"
        ),
        row(
          "WindowOrWorkerGlobalScope",
          "measure",
          "measure",
          45,
          false,
          "entry: crate::rust::dom::performance::Performance, -> crate::rust::ts_void::TsVoid"
        ),
      ]
    );
  }

  #[test]
  fn two_globals_that_fold_to_one_name_are_refused() {
    // Test: `fooBar` and `foo_bar`, both declared by `Window`, are refused, naming both and the Rust name they share.
    // Justification: both would be methods of the one `Block`, and two methods of one name on one type do not
    // compile; dropping one would hide a global the page has.
    std::assert_eq!(
      homed(
        "interface Window {\n    readonly fooBar: number;\n    readonly foo_bar: number;\n}\ndeclare var fooBar: number;\ndeclare var foo_bar: number;\n",
        "deprecated = \"old\"\n",
      ),
      std::result::Result::Err(crate::dom_gen_error::DomGenError::Members {
        reason: std::string::String::from(
          "the globals `fooBar` and `foo_bar` would both be `foo_bar`"
        ),
      })
    );
  }
}
