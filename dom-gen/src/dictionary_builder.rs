//! `dictionary_builder`: the builder of a generated dictionary (the owner's ruling "Plan's builder").
//!
//! `new`, on the marker, takes the dictionary's required members, its ancestors' first, each as any value
//! `Assignable` to the member's type, and gives a `Dictionary` holding them. On that `Dictionary`, each optional
//! member, its ancestors' too, has a setter that sets it and gives the `Dictionary` back, and `build` gives the value.
//! Each member keeps its place in the flattened declaration order (`dictionary_members`), which is the order the
//! object literal prints, and its doc names the line of its nearest declaration. An optional member whose type does
//! not map, or that is deprecated, gets no setter (the owner's ruling "Skip unmapped"). A required member always maps, or
//! the dictionary would not be buildable. `new` and each setter are gated on the areas their types need beyond the
//! owner's (`owned`).
//!
//! Given the paths of the dictionaries only arrays made buildable (`before_arrays`), it is the builder as the
//! mechanisms before arrays left it: no setter whose type names an array marker (`names_array`) or one of those
//! dictionaries. Its `new` is as it was, since a dictionary that needs either is itself born of arrays and has no
//! builder before them.
//!
//! Revision History
//! - 2026-11-23T06:54:45Z @AI(typewright-v1 TW-7 (c) dictionaries, piece 2, on the owner's ruling "Plan's builder"): NEW.
//! - 2026-11-26T14:28:36Z @AI(typewright-v1 TW-7 arrays, on the owner's rulings "Make it NonNull", "New `TsReadonlyArray<T>`", "Exact element only" and "Swap to Missing[]"): `before_arrays`, a parameter appended LAST: given the paths born of arrays, no setter whose type names an array marker or one of them; the tests pass none, their fixture's `list` is `Missing[]` where it was `string[]`, a type that does not map, and no expected value changed; the before-arrays test, appended LAST.
//! - 2026-11-27T23:05:48Z @AI(typewright-v1, the arrays ruling name in rustdoc): docs only: `TsReadonlyArray<T>` is in backticks wherever a doc comment names it, as in the ruling name "New `TsReadonlyArray<T>`", since rustdoc reads a bare `<T>` as an unclosed HTML tag and step 5 of verify.sh denies that warning; no other word changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// The builder of the dictionary `owner` of `dom`, whose marker is at `path`, given the file's `lines`, the marker
/// `places` (as `map_type` takes them) and the areas `owned` that the owner's feature turns on; as it was before
/// arrays when `before_arrays` gives the paths of the dictionaries only arrays made buildable.
pub fn dictionary_builder(
  dom: &crate::declarations::Declarations,
  lines: &[&str],
  places: &std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  >,
  owner: &str,
  path: &str,
  owned: &std::collections::BTreeSet<std::string::String>,
  before_arrays: std::option::Option<&[std::string::String]>,
) -> std::string::String {
  let mut chain = std::vec![std::string::String::from(owner)];
  chain.extend(crate::ancestors::ancestors(dom, owner));
  let declared = |key: &str| {
    chain
      .iter()
      .filter_map(|link| dom.interfaces.get(link))
      .flat_map(|interface| interface.members.iter())
      .find(|member| std::matches!(&member.key, crate::member_key::MemberKey::Name(name) if name == key))
      .map(|member| member.line)
      .unwrap_or_default()
  };
  let mut required = std::vec::Vec::new();
  let mut setters = std::string::String::new();
  for (place, (key, ty, optional)) in crate::dictionary_members::dictionary_members(dom, owner)
    .into_iter()
    .enumerate()
  {
    let line = declared(&key);
    let std::option::Option::Some(mapped) = crate::map_type::map_type(dom, places, &ty) else {
      continue;
    };
    if optional
      && before_arrays.is_some_and(|born| {
        crate::names_array::names_array(&mapped.rust)
          || born.iter().any(|path| mapped.rust.contains(path.as_str()))
      })
    {
      continue;
    }
    let rust = crate::fold_member_name::fold_member_name(&key);
    if !optional {
      required.push((place, key, rust, mapped));
    } else if !crate::is_deprecated::is_deprecated(lines, line) {
      setters.push_str(&std::format!(
        "  /// Sets `{key}` (lib.dom.d.ts line {line}).\n{}  pub fn {rust}<V: crate::rust::assignable::Assignable<{}>>(self, value: &crate::rust::ex::Ex<'s, V>) -> Self {{\n    self.member({place}, \"{key}\", value)\n  }}\n",
        crate::render_cfg::render_cfg(&mapped.areas.difference(owned).cloned().collect()),
        mapped.rust
      ));
    }
  }
  let bounds: std::string::String = required
    .iter()
    .enumerate()
    .map(|(index, (_, _, _, mapped))| {
      std::format!(
        ", A{index}: crate::rust::assignable::Assignable<{}>",
        mapped.rust
      )
    })
    .collect();
  let parameters: std::vec::Vec<std::string::String> = required
    .iter()
    .enumerate()
    .map(|(index, (_, _, rust, _))| std::format!("{rust}: &crate::rust::ex::Ex<'s, A{index}>"))
    .collect();
  let members: std::string::String = required
    .iter()
    .map(|(place, key, rust, _)| std::format!(".member({place}, \"{key}\", {rust})"))
    .collect();
  let areas: std::collections::BTreeSet<std::string::String> = required
    .iter()
    .flat_map(|(_, _, _, mapped)| mapped.areas.difference(owned))
    .cloned()
    .collect();
  let line = dom
    .interfaces
    .get(owner)
    .and_then(|interface| interface.lines.first().copied())
    .unwrap_or_default();
  let new = std::format!(
    "\nimpl {path} {{\n  /// A new `{owner}` from its required members, the parameters in declaration order (lib.dom.d.ts line {line}). Each setter adds an optional member, and `build` gives the value.\n{}  pub fn new<'s{bounds}>({}) -> crate::rust::dictionary::Dictionary<'s, Self> {{\n    crate::rust::dictionary::Dictionary::empty(){members}\n  }}\n}}\n",
    crate::render_cfg::render_cfg(&areas),
    parameters.join(", ")
  );
  if setters.is_empty() {
    new
  } else {
    new
      + &std::format!(
        "\nimpl<'s> crate::rust::dictionary::Dictionary<'s, {path}> {{\n{setters}}}\n"
      )
  }
}

#[cfg(test)]
mod tests {
  const SOURCE: &str = "interface Base {\n    id: string;\n    label?: string;\n    tag?: string;\n}\ninterface Init extends Base {\n    count: number;\n    /** @deprecated */\n    old?: string;\n    list?: Missing[];\n    node?: Node | null;\n    parent?: Base;\n    tag?: number;\n}\ninterface Node { a: string; }\ninterface Bare {\n    size?: number;\n}\ninterface Needy {\n    base: Base;\n    node: Node;\n}\n";

  fn places() -> std::collections::BTreeMap<
    std::string::String,
    (
      std::string::String,
      std::option::Option<std::string::String>,
    ),
  > {
    [
      ("Base", "crate::rust::dom::core::base::Base", "core"),
      ("Init", "crate::rust::dom::core::init::Init", "core"),
      ("Node", "crate::rust::dom::html::node::Node", "html"),
    ]
    .iter()
    .map(|(lib, path, area)| {
      (
        std::string::String::from(*lib),
        (
          std::string::String::from(*path),
          std::option::Option::Some(std::string::String::from(*area)),
        ),
      )
    })
    .collect()
  }

  fn dom() -> crate::declarations::Declarations {
    match crate::parse_declarations::parse_declarations(SOURCE) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    }
  }

  #[test]
  fn new_takes_the_required_members_in_place_order_and_each_optional_one_has_a_setter() {
    // Test: `Init` (line 6) extends `Base`. Its flattened members are `id` (0), `label` (1, declared only by `Base`, on
    // line 3), `tag` (2, redeclared on line 13 as `number`), `count` (3), `old` (4, deprecated), `list` (5,
    // `Missing[]`, unmapped), `node` (6, `Node | null`, of `html`) and `parent` (7, `Base`, of the core). `new` takes
    // `id` then `count`, at places 0 and 3. The setters are `label`, documented by its line in `Base`; `tag`, typed
    // and documented by its nearer declaration; `node`, gated on `dom-html`; and `parent`, not gated, since the
    // owner's feature turns the core on. `old` and `list` get none.
    // Justification: the places are the order the literal prints, so a member at the wrong place prints out of
    // declaration order; a member's doc names the declaration whose type it takes; a deprecated or unmapped member's
    // setter would offer what the generator refuses elsewhere; and a setter naming a type of an area its owner does
    // not turn on must compile only with that area on, while one its owner turns on needs no gate.
    let core = std::collections::BTreeSet::from([std::string::String::from("core")]);
    let lines: std::vec::Vec<&str> = SOURCE.lines().collect();
    std::assert_eq!(
      super::dictionary_builder(
        &dom(),
        &lines,
        &places(),
        "Init",
        "crate::rust::dom::core::init::Init",
        &core,
        std::option::Option::None
      ),
      "\nimpl crate::rust::dom::core::init::Init {\n  /// A new `Init` from its required members, the parameters in declaration order (lib.dom.d.ts line 6). Each setter adds an optional member, and `build` gives the value.\n  pub fn new<'s, A0: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>, A1: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>>(id: &crate::rust::ex::Ex<'s, A0>, count: &crate::rust::ex::Ex<'s, A1>) -> crate::rust::dictionary::Dictionary<'s, Self> {\n    crate::rust::dictionary::Dictionary::empty().member(0, \"id\", id).member(3, \"count\", count)\n  }\n}\n\nimpl<'s> crate::rust::dictionary::Dictionary<'s, crate::rust::dom::core::init::Init> {\n  /// Sets `label` (lib.dom.d.ts line 3).\n  pub fn label<V: crate::rust::assignable::Assignable<crate::rust::ts_string::TsString>>(self, value: &crate::rust::ex::Ex<'s, V>) -> Self {\n    self.member(1, \"label\", value)\n  }\n  /// Sets `tag` (lib.dom.d.ts line 13).\n  pub fn tag<V: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>>(self, value: &crate::rust::ex::Ex<'s, V>) -> Self {\n    self.member(2, \"tag\", value)\n  }\n  /// Sets `node` (lib.dom.d.ts line 11).\n#[cfg(feature = \"dom-html\")]\n  pub fn node<V: crate::rust::assignable::Assignable<crate::rust::nullable::Nullable<crate::rust::dom::html::node::Node>>>(self, value: &crate::rust::ex::Ex<'s, V>) -> Self {\n    self.member(6, \"node\", value)\n  }\n  /// Sets `parent` (lib.dom.d.ts line 12).\n  pub fn parent<V: crate::rust::assignable::Assignable<crate::rust::dom::core::base::Base>>(self, value: &crate::rust::ex::Ex<'s, V>) -> Self {\n    self.member(7, \"parent\", value)\n  }\n}\n"
    );
  }

  #[test]
  fn a_dictionary_with_no_required_member_has_a_bare_new_and_one_with_no_setter_has_no_setter_impl()
  {
    // Test: `Bare` has only the optional `size`: `new` takes nothing and starts empty, and `size` has a setter.
    // `Needy` has only the required `base`, of the core, and `node`, of `html`: `new` takes both and is gated on
    // `dom-html` alone, and no setter impl follows.
    // Justification: a dictionary whose members are all optional is built from nothing; an empty setter impl is
    // noise in every such file; and `new` naming a type of an area its owner does not turn on must compile only
    // with that area on, while the owner's own areas need no gate.
    let core = std::collections::BTreeSet::from([std::string::String::from("core")]);
    let lines: std::vec::Vec<&str> = SOURCE.lines().collect();
    std::assert_eq!(
      super::dictionary_builder(
        &dom(),
        &lines,
        &places(),
        "Bare",
        "crate::rust::dom::core::bare::Bare",
        &core,
        std::option::Option::None
      ),
      "\nimpl crate::rust::dom::core::bare::Bare {\n  /// A new `Bare` from its required members, the parameters in declaration order (lib.dom.d.ts line 16). Each setter adds an optional member, and `build` gives the value.\n  pub fn new<'s>() -> crate::rust::dictionary::Dictionary<'s, Self> {\n    crate::rust::dictionary::Dictionary::empty()\n  }\n}\n\nimpl<'s> crate::rust::dictionary::Dictionary<'s, crate::rust::dom::core::bare::Bare> {\n  /// Sets `size` (lib.dom.d.ts line 17).\n  pub fn size<V: crate::rust::assignable::Assignable<crate::rust::ts_number::TsNumber>>(self, value: &crate::rust::ex::Ex<'s, V>) -> Self {\n    self.member(0, \"size\", value)\n  }\n}\n"
    );
    std::assert_eq!(
      super::dictionary_builder(
        &dom(),
        &lines,
        &places(),
        "Needy",
        "crate::rust::dom::core::needy::Needy",
        &core,
        std::option::Option::None
      ),
      "\nimpl crate::rust::dom::core::needy::Needy {\n  /// A new `Needy` from its required members, the parameters in declaration order (lib.dom.d.ts line 19). Each setter adds an optional member, and `build` gives the value.\n#[cfg(feature = \"dom-html\")]\n  pub fn new<'s, A0: crate::rust::assignable::Assignable<crate::rust::dom::core::base::Base>, A1: crate::rust::assignable::Assignable<crate::rust::dom::html::node::Node>>(base: &crate::rust::ex::Ex<'s, A0>, node: &crate::rust::ex::Ex<'s, A1>) -> crate::rust::dictionary::Dictionary<'s, Self> {\n    crate::rust::dictionary::Dictionary::empty().member(0, \"base\", base).member(1, \"node\", node)\n  }\n}\n"
    );
  }

  #[test]
  fn before_arrays_a_builder_has_no_setter_that_names_an_array_or_a_born_dictionary() {
    // Test: `Later` requires a `string`, and has the optional `names` (`string[]`), `born` (the dictionary `Born`,
    // given as born of arrays), `older` (the dictionary `Base`) and `size` (`number`). Its builder has all four
    // setters; given `Born`'s path as born of arrays, the same `new` and only the setters of `older` and `size`.
    // Justification: a dictionary file's earlier lines are derived from the builder as the mechanisms before arrays
    // left it, so a setter only arrays made mappable, by the array it takes or by a dictionary only arrays made
    // buildable, must not be in it, and every setter an earlier mechanism generated must.
    let source = "interface Later {\n    id: string;\n    names?: string[];\n    born?: Born;\n    older?: Base;\n    size?: number;\n}\ninterface Born { list: string[]; }\ninterface Base { id: string; }\n";
    let dom = match crate::parse_declarations::parse_declarations(source) {
      std::result::Result::Ok(dom) => dom,
      std::result::Result::Err(error) => std::panic!("{error}"),
    };
    let places = [
      ("Later", "crate::rust::dom::core::later::Later"),
      ("Born", "crate::rust::dom::core::born::Born"),
      ("Base", "crate::rust::dom::core::base::Base"),
    ]
    .iter()
    .map(|(lib, path)| {
      (
        std::string::String::from(*lib),
        (
          std::string::String::from(*path),
          std::option::Option::Some(std::string::String::from("core")),
        ),
      )
    })
    .collect();
    let core = std::collections::BTreeSet::from([std::string::String::from("core")]);
    let lines: std::vec::Vec<&str> = source.lines().collect();
    let builder = |before_arrays: std::option::Option<&[std::string::String]>| {
      super::dictionary_builder(
        &dom,
        &lines,
        &places,
        "Later",
        "crate::rust::dom::core::later::Later",
        &core,
        before_arrays,
      )
    };
    let setters = |text: &str| {
      ["names", "born", "older", "size"]
        .into_iter()
        .filter(|name| text.contains(&std::format!("pub fn {name}<")))
        .collect::<std::vec::Vec<_>>()
    };
    let all = builder(std::option::Option::None);
    let born = [std::string::String::from(
      "crate::rust::dom::core::born::Born",
    )];
    let before = builder(std::option::Option::Some(born.as_slice()));
    std::assert_eq!(setters(&all), ["names", "born", "older", "size"], "{all}");
    std::assert_eq!(setters(&before), ["older", "size"], "{before}");
    let new = |text: &str| {
      text
        .split("\nimpl<'s>")
        .next()
        .map(std::string::String::from)
    };
    std::assert_eq!(new(&before), new(&all));
  }
}
