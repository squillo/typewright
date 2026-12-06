//! Selectors through the DOM host: `.class`, `#id` and comma lists, in `querySelector`, `closest` and
//! `matches`.
//!
//! The grammar and its refusals are pinned in the parser's and matcher's own unit tests; this file pins what a
//! SCRIPT sees: the selectors the shipped seams pass (`'.' + CLASS`, `'input, textarea'`, `[data-n="X"]`),
//! document order for `querySelector`, `closest` including the element itself, and that `matches` tests the
//! element alone. Every script is a `TsModule` the generator printed (built from the model by the helpers in
//! `common`); nothing here is hand-written JavaScript.
//!
//! Revision History
//! - 2026-10-24T20:50:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T21:40:00Z @AI(typewright-v1 P1): `querySelectorAll` and its static `NodeList` (8 tests), and the
//!   every-entry-point error test covers both `querySelectorAll`s.
//! - 2026-10-24T22:20:00Z @AI(typewright-v1 P1): the local `refusal` delegates to `common::refusal` (same behaviour).
//! - 2026-10-24T22:10:00Z @AI(typewright-v1 P1): the helpers (`element`, `nest`, `on_page`, `ask`, `keep`, `is`, `read`, `all_true`) moved to `common` (the tree tests share them), bodies unchanged; no test and no expected value changed.
//! - 2026-11-29T19:27:07Z @AI(typewright-v1 TW-7 collections, on the owner's ruling "One tree, checked"): distinguish a missing item from a missing indexed read in Boa.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

type Failure = crate::common::Failure;
type Expr = crate::common::Expr;
type Stmt = crate::common::Stmt;

#[test]
fn matches_tests_the_element_itself_by_tag_class_id_and_attribute() -> Result<(), Failure> {
  // Test: a `div` with class `a b`, id `i` and `data-x="1"` matches `.a`, `.b`, `.a.b`, `#i`, `div`,
  // `div.a#i[data-x="1"]`, and does not match `.c`, `.a.c`, `#j`, `span`, `[data-x="2"]` or `.i`.
  // Justification: 112 call sites use `matches`. A compound is a conjunction, a class is a whole token, an id is
  // exact, and `.i` (the class) is not `#i` (the id): each is a place a loose matcher gives the wrong answer.
  let mut body = crate::common::element(
    "el",
    "div",
    &[("class", "a b"), ("id", "i"), ("data-x", "1")],
  )?;
  let yes = [".a", ".b", ".a.b", "#i", "div", "div.a#i[data-x=\"1\"]"];
  let no = [".c", ".a.c", "#j", "span", "[data-x=\"2\"]", ".i"];
  let mut names = Vec::new();
  for (index, selector) in yes.iter().chain(no.iter()).enumerate() {
    let name = format!("r{index}");
    body.push(crate::common::keep(
      &name,
      crate::common::ask("el", "matches", selector)?,
    )?);
    names.push(name);
  }
  let reads: Vec<&str> = names.iter().map(String::as_str).collect();
  let mut expected = crate::common::all_true(yes.len());
  expected.extend(vec![serde_json::json!(false); no.len()]);
  std::assert_eq!(crate::common::read(body, &reads)?, expected);
  Ok(())
}

#[test]
fn matches_takes_a_comma_list_and_is_true_if_any_part_matches() -> Result<(), Failure> {
  // Test: `p, .a` and `.z, #i` match the element; `p, span` and `.z, #j` do not.
  // Justification: a list is a union. This is `input, textarea`, the shape the shipped seams use.
  let mut body = crate::common::element("el", "div", &[("class", "a"), ("id", "i")])?;
  body.push(crate::common::keep(
    "a",
    crate::common::ask("el", "matches", "p, .a")?,
  )?);
  body.push(crate::common::keep(
    "b",
    crate::common::ask("el", "matches", ".z, #i")?,
  )?);
  body.push(crate::common::keep(
    "c",
    crate::common::ask("el", "matches", "p, span")?,
  )?);
  body.push(crate::common::keep(
    "d",
    crate::common::ask("el", "matches", ".z, #j")?,
  )?);
  std::assert_eq!(
    crate::common::read(body, &["a", "b", "c", "d"])?,
    vec![
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!(false),
      serde_json::json!(false)
    ]
  );
  Ok(())
}

#[test]
fn matches_looks_up_for_a_descendant_selector_and_never_down() -> Result<(), Failure> {
  // Test: a `span.child` inside a `div.parent` matches `.parent .child`, `div span` and `.parent span`, and not
  // `.other .child`; and the PARENT does not match `.child`, nor `.parent .child`.
  // Justification: `matches` tests the element against the whole selector, so its ancestors are consulted for
  // the earlier compounds; it must not search its own subtree (that is `querySelector`).
  let mut body = crate::common::element("parent", "div", &[("class", "parent")])?;
  body.extend(crate::common::element(
    "child",
    "span",
    &[("class", "child")],
  )?);
  body.push(crate::common::nest("parent", "child")?);
  body.push(crate::common::on_page("parent")?);
  body.push(crate::common::keep(
    "a",
    crate::common::ask("child", "matches", ".parent .child")?,
  )?);
  body.push(crate::common::keep(
    "b",
    crate::common::ask("child", "matches", "div span")?,
  )?);
  body.push(crate::common::keep(
    "c",
    crate::common::ask("child", "matches", ".parent span")?,
  )?);
  body.push(crate::common::keep(
    "d",
    crate::common::ask("child", "matches", ".other .child")?,
  )?);
  body.push(crate::common::keep(
    "e",
    crate::common::ask("parent", "matches", ".child")?,
  )?);
  body.push(crate::common::keep(
    "f",
    crate::common::ask("parent", "matches", ".parent .child")?,
  )?);
  std::assert_eq!(
    crate::common::read(body, &["a", "b", "c", "d", "e", "f"])?,
    vec![
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!(false),
      serde_json::json!(false),
      serde_json::json!(false)
    ]
  );
  Ok(())
}

#[test]
fn query_selector_finds_by_class_and_id_and_answers_in_document_order() -> Result<(), Failure> {
  // Test: with `first.x` before `second.x#t` in the body, `querySelector('.x')` is `first`, `'#t'` is `second`,
  // and `'#t, .x'` is `first`, NOT `second`, though `#t` is written first in the list.
  // Justification: a list is a union, and `querySelector` returns the first match in DOCUMENT order; a
  // matcher that tried the list parts in order would return `second` here.
  let mut body = crate::common::element("first", "div", &[("class", "x")])?;
  body.extend(crate::common::element(
    "second",
    "div",
    &[("class", "x"), ("id", "t")],
  )?);
  body.push(crate::common::on_page("first")?);
  body.push(crate::common::on_page("second")?);
  let document = |selector| crate::common::ask("document", "querySelector", selector);
  body.push(crate::common::is("a", document(".x")?, "first")?);
  body.push(crate::common::is("b", document("#t")?, "second")?);
  body.push(crate::common::is("c", document("#t, .x")?, "first")?);
  body.push(crate::common::keep(
    "d",
    crate::common::same(document(".missing, #missing")?, Expr::null()),
  )?);
  std::assert_eq!(
    crate::common::read(body, &["a", "b", "c", "d"])?,
    crate::common::all_true(4)
  );
  Ok(())
}

#[test]
fn query_selector_on_an_element_searches_only_below_it() -> Result<(), Failure> {
  // Test: `outer.querySelector('.hit')` finds the `.hit` nested in `outer` and not the `.hit` beside it; a
  // selector with an ancestor compound still matches against ancestors ABOVE `outer`.
  // Justification: the scope is the element's subtree, but the selector is tested against the whole tree, so
  // `.page .hit` can find a node whose `.page` is outside the scope.
  let mut body = crate::common::element("page", "main", &[("class", "page")])?;
  body.extend(crate::common::element("outer", "div", &[])?);
  body.extend(crate::common::element("inside", "p", &[("class", "hit")])?);
  body.extend(crate::common::element("beside", "p", &[("class", "hit")])?);
  body.push(crate::common::nest("outer", "inside")?);
  body.push(crate::common::nest("page", "outer")?);
  body.push(crate::common::nest("page", "beside")?);
  body.push(crate::common::on_page("page")?);
  body.push(crate::common::is(
    "a",
    crate::common::ask("outer", "querySelector", ".hit")?,
    "inside",
  )?);
  body.push(crate::common::is(
    "b",
    crate::common::ask("outer", "querySelector", ".page .hit")?,
    "inside",
  )?);
  std::assert_eq!(
    crate::common::read(body, &["a", "b"])?,
    crate::common::all_true(2)
  );
  Ok(())
}

#[test]
fn closest_walks_up_including_the_element_and_takes_a_list() -> Result<(), Failure> {
  // Test: for `inner` in `mid.card` in `outer.card.wide`, `closest('.card')` is `mid` (the nearest, not the
  // outermost), `closest('.wide')` is `outer`, `closest('.none, .card')` is `mid`, `mid.closest('.card')` is
  // itself, and `closest('.none')` is null.
  // Justification: `closest` starts at the element itself and goes up; the first match wins, and a list is a
  // union, so the nearest ancestor satisfying ANY part is returned.
  let mut body = crate::common::element("outer", "section", &[("class", "card wide")])?;
  body.extend(crate::common::element("mid", "div", &[("class", "card")])?);
  body.extend(crate::common::element("inner", "span", &[])?);
  body.push(crate::common::nest("mid", "inner")?);
  body.push(crate::common::nest("outer", "mid")?);
  body.push(crate::common::on_page("outer")?);
  body.push(crate::common::is(
    "a",
    crate::common::ask("inner", "closest", ".card")?,
    "mid",
  )?);
  body.push(crate::common::is(
    "b",
    crate::common::ask("inner", "closest", ".wide")?,
    "outer",
  )?);
  body.push(crate::common::is(
    "c",
    crate::common::ask("inner", "closest", ".none, .card")?,
    "mid",
  )?);
  body.push(crate::common::is(
    "d",
    crate::common::ask("mid", "closest", ".card")?,
    "mid",
  )?);
  body.push(crate::common::keep(
    "e",
    crate::common::same(
      crate::common::ask("inner", "closest", ".none")?,
      Expr::null(),
    ),
  )?);
  std::assert_eq!(
    crate::common::read(body, &["a", "b", "c", "d", "e"])?,
    crate::common::all_true(5)
  );
  Ok(())
}

/// `el.classList.<method>('hot');`
fn class_list(method: &str) -> Result<Stmt, Failure> {
  Ok(crate::common::run(crate::common::call(
    crate::common::dot(crate::common::name("el")?, "classList")?,
    method,
    vec![crate::common::text("hot")],
  )?))
}

#[test]
fn a_class_change_is_seen_by_the_next_query() -> Result<(), Failure> {
  // Test: after `classList.add('hot')`, `querySelector('.hot')` finds the element and `matches('.hot')` is true;
  // after `classList.remove('hot')` both are gone.
  // Justification: the selector engine and the token list read the same `class` attribute; this is the seam
  // between the two features built today, from the script's side.
  let mut body = crate::common::element("el", "div", &[])?;
  body.push(crate::common::on_page("el")?);
  body.push(crate::common::keep(
    "before",
    crate::common::ask("el", "matches", ".hot")?,
  )?);
  body.push(class_list("add")?);
  body.push(crate::common::keep(
    "added",
    crate::common::ask("el", "matches", ".hot")?,
  )?);
  body.push(crate::common::is(
    "found",
    crate::common::ask("document", "querySelector", ".hot")?,
    "el",
  )?);
  body.push(class_list("remove")?);
  body.push(crate::common::keep(
    "removed",
    crate::common::ask("el", "matches", ".hot")?,
  )?);
  body.push(crate::common::keep(
    "gone",
    crate::common::same(
      crate::common::ask("document", "querySelector", ".hot")?,
      Expr::null(),
    ),
  )?);
  std::assert_eq!(
    crate::common::read(body, &["before", "added", "found", "removed", "gone"])?,
    vec![
      serde_json::json!(false),
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!(false),
      serde_json::json!(true)
    ]
  );
  Ok(())
}

/// The error name and message of `body` (which must throw), kept by a promise handler.
fn refusal(body: Vec<Stmt>) -> Result<(String, String), Failure> {
  crate::common::refusal(crate::common::element("el", "div", &[])?, body)
}

#[test]
fn a_selector_outside_the_grammar_is_a_syntax_error_from_every_entry_point() -> Result<(), Failure>
{
  // Test: `a > b` through `matches`, `closest`, `querySelector`, `document.querySelector` and both
  // `querySelectorAll`s, each throws a
  // `SyntaxError` that names the byte offset; an empty list part (`a,`) is a `SyntaxError` too.
  // Justification: a selector the host does not implement must be an error, never a quiet `false` or `null`,
  // which would turn a missing feature into a wrong answer.
  for (receiver, method) in [
    ("el", "matches"),
    ("el", "closest"),
    ("el", "querySelector"),
    ("document", "querySelector"),
    ("el", "querySelectorAll"),
    ("document", "querySelectorAll"),
  ] {
    for selector in ["a > b", "a,"] {
      let (name, message) = refusal(vec![crate::common::run(crate::common::ask(
        receiver, method, selector,
      )?)])?;
      std::assert_eq!(name, "SyntaxError", "{receiver}.{method}({selector:?})");
      std::assert!(
        message.contains("byte"),
        "{receiver}.{method}({selector:?}): {message}"
      );
    }
  }
  Ok(())
}

#[test]
fn matches_without_an_argument_is_a_type_error() -> Result<(), Failure> {
  // Test: `el.matches()` throws a `TypeError` that says one argument is required.
  // Justification: WebIDL requires it; reading a missing selector as the text "undefined" would match a
  // `<undefined>` tag selector and answer a quiet `false`.
  let (name, message) = refusal(vec![crate::common::run(crate::common::call(
    crate::common::name("el")?,
    "matches",
    vec![],
  )?)])?;
  std::assert_eq!(name, "TypeError");
  std::assert!(message.contains("1 argument required"), "{message}");
  Ok(())
}

/// `globalThis.<global> = <selector run through method on receiver>`: a node list kept in a global.
fn all(global: &str, receiver: &str, selector: &str) -> Result<Stmt, Failure> {
  crate::common::keep(
    global,
    crate::common::ask(receiver, "querySelectorAll", selector)?,
  )
}

/// `Array.from(list).indexOf(node)`: the position of `node` in the list, -1 when absent. The model has no
/// computed member access, and this reads the list the way a script can: through the iterator protocol.
fn position(list: &str, node: &str) -> Result<Expr, Failure> {
  crate::common::call(
    crate::common::call(
      crate::common::name("Array")?,
      "from",
      vec![crate::common::name(list)?],
    )?,
    "indexOf",
    vec![crate::common::name(node)?],
  )
}

/// `list.length`.
fn length(list: &str) -> Result<Expr, Failure> {
  crate::common::dot(crate::common::name(list)?, "length")
}

#[test]
fn query_selector_all_returns_every_match_in_document_order() -> Result<(), Failure> {
  // Test: with `first.x`, then `mid` (no class) holding `deep.x`, then `last.x` in the body, `.x` gives a list
  // of 3 holding first, deep, last in THAT order (document order, which nests `deep` between the siblings).
  // Justification: the shipped seams loop over the result by index and act on each node, so both the count and
  // the order are observable; an order by creation or by depth-first-last would act on the wrong node.
  let mut body = crate::common::element("first", "div", &[("class", "x")])?;
  body.extend(crate::common::element("mid", "div", &[])?);
  body.extend(crate::common::element("deep", "p", &[("class", "x")])?);
  body.extend(crate::common::element("last", "div", &[("class", "x")])?);
  body.push(crate::common::nest("mid", "deep")?);
  body.push(crate::common::on_page("first")?);
  body.push(crate::common::on_page("mid")?);
  body.push(crate::common::on_page("last")?);
  body.push(all("list", "document", ".x")?);
  body.push(crate::common::keep("n", length("list")?)?);
  body.push(crate::common::keep("p0", position("list", "first")?)?);
  body.push(crate::common::keep("p1", position("list", "deep")?)?);
  body.push(crate::common::keep("p2", position("list", "last")?)?);
  std::assert_eq!(
    crate::common::read(body, &["n", "p0", "p1", "p2"])?,
    vec![
      serde_json::json!(3),
      serde_json::json!(0),
      serde_json::json!(1),
      serde_json::json!(2)
    ]
  );
  Ok(())
}

#[test]
fn a_comma_list_gives_the_union_in_document_order_not_in_list_order() -> Result<(), Failure> {
  // Test: with `one.b` before `two.a` in the body, `.a, .b` is [one, two]: document order, though `.a` is
  // written first. A node matching both parts appears once.
  // Justification: a list is a union and a snapshot is in tree order; concatenating each part's matches
  // would put `two` first and list a double match twice.
  let mut body = crate::common::element("one", "div", &[("class", "b")])?;
  body.extend(crate::common::element("two", "div", &[("class", "a")])?);
  body.extend(crate::common::element("both", "div", &[("class", "a b")])?);
  body.push(crate::common::on_page("one")?);
  body.push(crate::common::on_page("two")?);
  body.push(crate::common::on_page("both")?);
  body.push(all("list", "document", ".a, .b")?);
  body.push(crate::common::keep("n", length("list")?)?);
  body.push(crate::common::keep("p0", position("list", "one")?)?);
  body.push(crate::common::keep("p1", position("list", "two")?)?);
  body.push(crate::common::keep("p2", position("list", "both")?)?);
  std::assert_eq!(
    crate::common::read(body, &["n", "p0", "p1", "p2"])?,
    vec![
      serde_json::json!(3),
      serde_json::json!(0),
      serde_json::json!(1),
      serde_json::json!(2)
    ]
  );
  Ok(())
}

#[test]
fn the_list_is_a_snapshot_a_later_match_does_not_join_it() -> Result<(), Failure> {
  // Test: a list of one `.x`; after another `.x` is appended its length is still 1, and a fresh query is 2.
  // Justification: `querySelectorAll` is static (unlike `getElementsByClassName`). A seam that removes nodes
  // while looping relies on the list not shifting under it.
  let mut body = crate::common::element("a", "div", &[("class", "x")])?;
  body.extend(crate::common::element("b", "div", &[("class", "x")])?);
  body.push(crate::common::on_page("a")?);
  body.push(all("list", "document", ".x")?);
  body.push(crate::common::keep("before", length("list")?)?);
  body.push(crate::common::on_page("b")?);
  body.push(crate::common::keep("after", length("list")?)?);
  body.push(all("fresh", "document", ".x")?);
  body.push(crate::common::keep("fresh_n", length("fresh")?)?);
  std::assert_eq!(
    crate::common::read(body, &["before", "after", "fresh_n"])?,
    vec![
      serde_json::json!(1),
      serde_json::json!(1),
      serde_json::json!(2)
    ]
  );
  Ok(())
}

#[test]
fn an_empty_result_is_an_empty_list_and_never_null() -> Result<(), Failure> {
  // Test: a selector that matches nothing gives a NodeList of length 0 (not null), `item(0)` is null, and the
  // list is still an instance of `NodeList`.
  // Justification: the shipped code does `if (!boards.length) { return; }`; a `null` would throw on `.length`.
  let mut body = crate::common::element("el", "div", &[])?;
  body.push(crate::common::on_page("el")?);
  body.push(all("list", "document", ".nothing")?);
  body.push(crate::common::keep("n", length("list")?)?);
  body.push(crate::common::keep(
    "not_null",
    crate::common::same(crate::common::name("list")?, Expr::null()),
  )?);
  body.push(crate::common::keep(
    "item_null",
    crate::common::same(
      crate::common::call(
        crate::common::name("list")?,
        "item",
        vec![Expr::number(0.0)],
      )?,
      Expr::null(),
    ),
  )?);
  body.push(crate::common::keep(
    "is_list",
    crate::common::instance_of(crate::common::name("list")?, "NodeList")?,
  )?);
  std::assert_eq!(
    crate::common::read(body, &["n", "not_null", "item_null", "is_list"])?,
    vec![
      serde_json::json!(0),
      serde_json::json!(false),
      serde_json::json!(true),
      serde_json::json!(true)
    ]
  );
  Ok(())
}

#[test]
fn a_node_list_is_not_an_array_and_has_exactly_the_standard_members() -> Result<(), Failure> {
  // Test: the list is a `NodeList` and not an `Array`, a `Node` or an `EventTarget`; `forEach`, `entries`, `keys`, `values` and `item` are
  // functions, `forEach` being the very function of `Array.prototype`; `map`, `filter`, `slice`, `indexOf` and
  // `push` are absent.
  // Justification: a stand-in that was a real array would let a seam call `.map` here and fail in a browser:
  // exactly the green-on-a-lie the host must not give.
  let mut body = crate::common::element("el", "div", &[("class", "x")])?;
  body.push(crate::common::on_page("el")?);
  body.push(all("list", "document", ".x")?);
  let kind = |member: &str| -> Result<Expr, Failure> {
    Ok(Expr::type_of(crate::common::dot(
      crate::common::name("list")?,
      member,
    )?))
  };
  body.push(crate::common::keep(
    "is_array",
    crate::common::call(
      crate::common::name("Array")?,
      "isArray",
      vec![crate::common::name("list")?],
    )?,
  )?);
  body.push(crate::common::keep(
    "same_for_each",
    crate::common::same(
      crate::common::dot(crate::common::name("list")?, "forEach")?,
      crate::common::dot(
        crate::common::dot(crate::common::name("Array")?, "prototype")?,
        "forEach",
      )?,
    ),
  )?);
  body.push(crate::common::keep(
    "is_node",
    crate::common::instance_of(crate::common::name("list")?, "Node")?,
  )?);
  body.push(crate::common::keep(
    "is_target",
    crate::common::instance_of(crate::common::name("list")?, "EventTarget")?,
  )?);
  let present = ["forEach", "entries", "keys", "values", "item"];
  let absent = ["map", "filter", "slice", "indexOf", "push", "join"];
  let mut names = vec![
    "is_array".to_string(),
    "same_for_each".to_string(),
    "is_node".to_string(),
    "is_target".to_string(),
  ];
  for member in present.iter().chain(absent.iter()) {
    let name = format!("t_{member}");
    body.push(crate::common::keep(&name, kind(member)?)?);
    names.push(name);
  }
  let reads: Vec<&str> = names.iter().map(String::as_str).collect();
  let mut expected = vec![
    serde_json::json!(false),
    serde_json::json!(true),
    serde_json::json!(false),
    serde_json::json!(false),
  ];
  expected.extend(vec![serde_json::json!("function"); present.len()]);
  expected.extend(vec![serde_json::json!("undefined"); absent.len()]);
  std::assert_eq!(crate::common::read(body, &reads)?, expected);
  Ok(())
}

#[test]
fn for_each_visits_each_node_with_its_index_and_the_list() -> Result<(), Failure> {
  // Test: `forEach((node, index, list) => ...)` runs twice for two matches, the last index is 1, and the
  // third argument is the list itself.
  // Justification: the callback's arguments are the standard's (value, index, collection); a host that passed
  // only the node, or an array copy, would break a seam that reads the index or the collection.
  let mut body = crate::common::element("a", "div", &[("class", "x")])?;
  body.extend(crate::common::element("b", "div", &[("class", "x")])?);
  body.push(crate::common::on_page("a")?);
  body.push(crate::common::on_page("b")?);
  body.push(all("list", "document", ".x")?);
  body.push(crate::common::keep("count", Expr::number(0.0))?);
  let bind = |name: &str| -> Result<_, Failure> {
    Ok(typewright::domain::ts_module::binding::Binding::untyped(
      crate::common::ident(name)?,
    ))
  };
  let global = |property: &str| crate::common::dot(crate::common::name("globalThis")?, property);
  let callback = Expr::arrow(
    vec![bind("n")?, bind("i")?, bind("l")?],
    None,
    vec![
      crate::common::keep(
        "count",
        Expr::binary(
          typewright::domain::ts_module::binary_op::BinaryOp::Add,
          global("count")?,
          Expr::number(1.0),
        ),
      )?,
      crate::common::keep("last_index", crate::common::name("i")?)?,
      crate::common::keep(
        "list_is_arg",
        crate::common::same(crate::common::name("l")?, crate::common::name("list")?),
      )?,
    ],
  );
  body.push(crate::common::run(crate::common::call(
    crate::common::name("list")?,
    "forEach",
    vec![callback],
  )?));
  std::assert_eq!(
    crate::common::read(body, &["count", "last_index", "list_is_arg"])?,
    vec![
      serde_json::json!(2),
      serde_json::json!(1),
      serde_json::json!(true)
    ]
  );
  Ok(())
}

#[test]
fn item_answers_by_position_converts_its_argument_and_is_null_out_of_range() -> Result<(), Failure>
{
  // Test: `item(0)` and `item(1)` are the two nodes, `item('1')` coerces to 1, `item(2)` and `item(-1)` are
  // null, and `item(4294967296)` wraps to `item(0)`.
  // Justification: `item` takes an `unsigned long`: a string coerces, a negative wraps to a huge index
  // (out of range), and 2^32 wraps to 0; each is a way a lenient implementation answers differently.
  let mut body = crate::common::element("a", "div", &[("class", "x")])?;
  body.extend(crate::common::element("b", "div", &[("class", "x")])?);
  body.push(crate::common::on_page("a")?);
  body.push(crate::common::on_page("b")?);
  body.push(all("list", "document", ".x")?);
  let item =
    |argument: Expr| crate::common::call(crate::common::name("list")?, "item", vec![argument]);
  body.push(crate::common::is("i0", item(Expr::number(0.0))?, "a")?);
  body.push(crate::common::is("i1", item(Expr::number(1.0))?, "b")?);
  body.push(crate::common::is(
    "istr",
    item(crate::common::text("1"))?,
    "b",
  )?);
  body.push(crate::common::is(
    "iwrap",
    item(Expr::number(4_294_967_296.0))?,
    "a",
  )?);
  body.push(crate::common::keep(
    "iover",
    crate::common::same(item(Expr::number(2.0))?, Expr::null()),
  )?);
  body.push(crate::common::keep(
    "ineg",
    crate::common::same(item(Expr::number(-1.0))?, Expr::null()),
  )?);
  std::assert_eq!(
    crate::common::read(body, &["i0", "i1", "istr", "iwrap", "iover", "ineg"])?,
    crate::common::all_true(6)
  );
  Ok(())
}

#[test]
fn query_selector_all_on_an_element_searches_only_below_it() -> Result<(), Failure> {
  // Test: `outer.querySelectorAll('.hit')` holds the `.hit` nested in `outer` and not the one beside it; the
  // selector `.page .hit` still matches against ancestors ABOVE `outer`.
  // Justification: the scope is the subtree, the match is against the whole tree: the same rule as
  // `querySelector`, now for every match.
  let mut body = crate::common::element("page", "main", &[("class", "page")])?;
  body.extend(crate::common::element("outer", "div", &[])?);
  body.extend(crate::common::element("inside", "p", &[("class", "hit")])?);
  body.extend(crate::common::element("beside", "p", &[("class", "hit")])?);
  body.push(crate::common::nest("outer", "inside")?);
  body.push(crate::common::nest("page", "outer")?);
  body.push(crate::common::nest("page", "beside")?);
  body.push(crate::common::on_page("page")?);
  body.push(all("list", "outer", ".page .hit")?);
  body.push(crate::common::keep("n", length("list")?)?);
  body.push(crate::common::keep(
    "p_inside",
    position("list", "inside")?,
  )?);
  body.push(crate::common::keep(
    "p_beside",
    position("list", "beside")?,
  )?);
  std::assert_eq!(
    crate::common::read(body, &["n", "p_inside", "p_beside"])?,
    vec![
      serde_json::json!(1),
      serde_json::json!(0),
      serde_json::json!(-1)
    ]
  );
  Ok(())
}

#[test]
fn a_missing_collection_element_distinguishes_item_from_index() -> Result<(), Failure> {
  // Test: compare both reads beyond the same list's end to their precise sentinels inside Boa.
  // Justification: JSON alone would erase the difference between missing and null.
  let list = crate::common::name("list")?;
  let body = vec![
    all("list", "document", ".missing")?,
    crate::common::keep(
      "itemNull",
      crate::common::same(
        crate::common::call(list.clone(), "item", vec![Expr::number(99.0)])?,
        Expr::null(),
      ),
    )?,
    crate::common::keep(
      "indexUndefined",
      crate::common::same(
        Expr::index(
          list,
          typewright::domain::ts_module::index_key::IndexKey::position(99),
        ),
        Expr::undefined(),
      ),
    )?,
  ];
  assert_eq!(
    crate::common::read(body, &["itemNull", "indexUndefined"])?,
    vec![serde_json::json!(true), serde_json::json!(true)]
  );
  Ok(())
}
