//! `listen_target_impl`: a marker's `ListenTarget` impl, naming the event map its `addEventListener` is keyed by.
//!
//! The map is the one `event_map_of` finds on the marker's nearest `addEventListener`; a marker whose nearest one is
//! not keyed (`Node`, through `EventTarget`'s untyped form) gets none, and neither does a map that is not placed. The
//! impl is gated on the map's area when the marker's closure lacks it (no marker of the vendored file needs that).
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The `ListenTarget` impl of `marker`, given the `places` (event maps among them) and the marker's closure `owned`.
pub fn listen_target_impl(
  dom: &crate::declarations::Declarations,
  places: &std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  >,
  marker: &str,
  owned: &std::collections::BTreeSet<std::string::String>,
) -> std::option::Option<std::string::String> {
  let map = crate::event_map_of::event_map_of(dom, marker)?;
  let (map_path, map_area) = places.get(&map)?;
  let (path, _) = places.get(marker)?;
  let gate: std::collections::BTreeSet<std::string::String> = map_area
    .iter()
    .filter(|area| !owned.contains(*area))
    .cloned()
    .collect();
  std::option::Option::Some(std::format!(
    "\n{}impl crate::rust::listen_target::ListenTarget for {path} {{\n  type Map = {map_path};\n}}\n",
    crate::render_cfg::render_cfg(&gate)
  ))
}

#[cfg(test)]
mod tests {
  #[test]
  fn a_keyed_target_names_its_map_gated_beyond_its_closure_and_others_get_none() {
    // Test: `T`, keyed by `TMap` (core), gets an ungated impl naming it; `U`, which inherits `T`'s listener, gets one
    // too; `W`, keyed by `WMap` in `window`, gets one gated on `dom-window` when its closure is core alone; `N`, with
    // an untyped listener, and `T` with `TMap` unplaced, get none.
    // Justification: `Block::listen` takes exactly the types with an impl, and checks each key against the map it
    // names; a wrong map would admit another target's events.
    let source = "interface TMap { \"a\": E; }\ninterface WMap { \"b\": E; }\ninterface T { addEventListener<K extends keyof TMap>(type: K): void; }\ninterface U extends T {}\ninterface W { addEventListener<K extends keyof WMap>(type: K): void; }\ninterface N { addEventListener(type: string): void; }\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let s = std::string::String::from;
    let core = || std::option::Option::Some(s("core"));
    let mut places: std::collections::BTreeMap<
      std::string::String,
      (
        std::string::String,
        std::option::Option<std::string::String>,
      ),
    > = [
      (s("TMap"), (s("m::TMap"), core())),
      (
        s("WMap"),
        (s("m::WMap"), std::option::Option::Some(s("window"))),
      ),
      (s("T"), (s("m::T"), core())),
      (s("U"), (s("m::U"), core())),
      (s("W"), (s("m::W"), core())),
      (s("N"), (s("m::N"), core())),
    ]
    .into_iter()
    .collect();
    let owned = [s("core")].into_iter().collect();
    std::assert_eq!(
      super::listen_target_impl(&dom, &places, "T", &owned).as_deref(),
      std::option::Option::Some(
        "\nimpl crate::rust::listen_target::ListenTarget for m::T {\n  type Map = m::TMap;\n}\n"
      )
    );
    std::assert_eq!(
      super::listen_target_impl(&dom, &places, "U", &owned).as_deref(),
      std::option::Option::Some(
        "\nimpl crate::rust::listen_target::ListenTarget for m::U {\n  type Map = m::TMap;\n}\n"
      )
    );
    std::assert_eq!(
      super::listen_target_impl(&dom, &places, "W", &owned).as_deref(),
      std::option::Option::Some(
        "\n#[cfg(feature = \"dom-window\")]\nimpl crate::rust::listen_target::ListenTarget for m::W {\n  type Map = m::WMap;\n}\n"
      )
    );
    std::assert_eq!(
      super::listen_target_impl(&dom, &places, "N", &owned),
      std::option::Option::None
    );
    places.remove("TMap");
    std::assert_eq!(
      super::listen_target_impl(&dom, &places, "T", &owned),
      std::option::Option::None
    );
  }
}
