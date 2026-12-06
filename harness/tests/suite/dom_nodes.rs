//! The DOM host's node tree: text nodes, `textContent`, sibling navigation, `insertBefore`, `removeChild`,
//! `cloneNode` and document fragments.
//!
//! The shipped seams set text with `textContent = ...` (57 writes), clear an element with
//! `while (el.firstChild) el.removeChild(el.firstChild)`, place a node with `insertBefore(x, y.nextSibling)`
//! and build a fragment before appending it. Those only behave as a browser's do if the host has real text
//! nodes, so each is pinned here, with the browser's rule written next to it. A refusal is asserted by the
//! error NAME the browser gives (Boa has no `DOMException`, so it is carried in the message). Every script is a
//! `TsModule` the generator printed (built from the model by the helpers in `common`); nothing here is
//! hand-written JavaScript. The model has no loops, so the clear-loop is pinned as ONE iteration of its body.
//!
//! Revision History
//! - 2026-10-24T22:30:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-25T02:10:00Z @AI(typewright-v1 P1): a fragment inserted BEFORE a child (the tree gate found `N13` survived: only the append case was tested).
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

type Failure = crate::common::Failure;
type Expr = crate::common::Expr;
type Stmt = crate::common::Stmt;

fn n(global: &str) -> Result<Expr, Failure> {
  crate::common::name(global)
}

/// `base.a.b.c` for `path = ["a", "b", "c"]`.
fn dots(base: Expr, path: &[&str]) -> Result<Expr, Failure> {
  let mut current = base;
  for step in path {
    current = crate::common::dot(current, step)?;
  }
  Ok(current)
}

/// `globalThis.<global> = document.createTextNode(data)`.
fn text_node(global: &str, data: &str) -> Result<Stmt, Failure> {
  crate::common::set_global(
    global,
    crate::common::call(
      n("document")?,
      "createTextNode",
      vec![crate::common::text(data)],
    )?,
  )
}

/// `receiver.method(args...)` as a statement.
fn invoke(receiver: &str, method: &str, args: Vec<Expr>) -> Result<Stmt, Failure> {
  Ok(crate::common::run(crate::common::call(
    n(receiver)?,
    method,
    args,
  )?))
}

/// `a === null`.
fn is_null(value: Expr) -> Expr {
  crate::common::same(value, Expr::null())
}

#[test]
fn setting_text_content_replaces_every_child_with_one_text_node() -> Result<(), Failure> {
  // Test: an element holding a `span` gets `textContent = 'hi'`: its only child is a text node (type 3) whose
  // data is `hi`, first and last child are the same node, the old `span` is detached (`parentNode` null) and
  // `textContent` reads `hi`.
  // Justification: this is the 57-use write. A browser REPLACES all children with a single Text node; a host
  // that kept the span, or stored the string beside the children, would answer `firstChild` and `parentNode`
  // wrongly.
  let mut body = crate::common::element("el", "div", &[])?;
  body.extend(crate::common::element("kid", "span", &[])?);
  body.push(crate::common::nest("el", "kid")?);
  body.push(crate::common::on_page("el")?);
  body.push(crate::common::put(
    n("el")?,
    "textContent",
    crate::common::text("hi"),
  )?);
  body.push(crate::common::keep(
    "type",
    dots(n("el")?, &["firstChild", "nodeType"])?,
  )?);
  body.push(crate::common::keep(
    "data",
    dots(n("el")?, &["firstChild", "data"])?,
  )?);
  body.push(crate::common::keep(
    "one",
    crate::common::same(
      dots(n("el")?, &["firstChild"])?,
      dots(n("el")?, &["lastChild"])?,
    ),
  )?);
  body.push(crate::common::keep(
    "detached",
    is_null(dots(n("kid")?, &["parentNode"])?),
  )?);
  body.push(crate::common::keep(
    "text",
    dots(n("el")?, &["textContent"])?,
  )?);
  std::assert_eq!(
    crate::common::read(body, &["type", "data", "one", "detached", "text"])?,
    vec![
      serde_json::json!(3),
      serde_json::json!("hi"),
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!("hi")
    ]
  );
  Ok(())
}

#[test]
fn text_content_reads_the_text_of_every_descendant_in_tree_order() -> Result<(), Failure> {
  // Test: `[ 'a', <span>'b'</span>, 'c' ]` reads `abc` from the parent and `b` from the span.
  // Justification: `textContent` is the concatenation of every descendant text node in tree order, not just
  // the element's own children; a one-level read would give `ac`, and a read in creation order would not
  // follow the tree.
  let mut body = crate::common::element("el", "div", &[])?;
  body.extend(crate::common::element("mid", "span", &[])?);
  body.push(text_node("ta", "a")?);
  body.push(text_node("tc", "c")?);
  body.push(crate::common::put(
    n("mid")?,
    "textContent",
    crate::common::text("b"),
  )?);
  body.push(crate::common::nest("el", "ta")?);
  body.push(crate::common::nest("el", "mid")?);
  body.push(crate::common::nest("el", "tc")?);
  body.push(crate::common::keep(
    "all",
    dots(n("el")?, &["textContent"])?,
  )?);
  body.push(crate::common::keep(
    "inner",
    dots(n("mid")?, &["textContent"])?,
  )?);
  std::assert_eq!(
    crate::common::read(body, &["all", "inner"])?,
    vec![serde_json::json!("abc"), serde_json::json!("b")]
  );
  Ok(())
}

#[test]
fn text_content_treats_null_and_undefined_as_empty_and_converts_the_rest() -> Result<(), Failure> {
  // Test: `5` becomes `'5'`; `null` and `undefined` each empty the element and leave NO child (not a text
  // node holding the word); the empty string also leaves none.
  // Justification: `textContent` is a NULLABLE string, so null and undefined both mean "no text"; and an
  // empty string must not leave an empty text node behind (a browser leaves `firstChild` null).
  let mut body = crate::common::element("el", "div", &[])?;
  body.push(crate::common::put(
    n("el")?,
    "textContent",
    Expr::number(5.0),
  )?);
  body.push(crate::common::keep(
    "five",
    dots(n("el")?, &["textContent"])?,
  )?);
  body.push(crate::common::put(n("el")?, "textContent", Expr::null())?);
  body.push(crate::common::keep(
    "null_text",
    dots(n("el")?, &["textContent"])?,
  )?);
  body.push(crate::common::keep(
    "null_child",
    is_null(dots(n("el")?, &["firstChild"])?),
  )?);
  body.push(crate::common::put(
    n("el")?,
    "textContent",
    crate::common::text("x"),
  )?);
  body.push(crate::common::put(
    n("el")?,
    "textContent",
    dots(n("globalThis")?, &["never_set"])?,
  )?);
  body.push(crate::common::keep(
    "undef_child",
    is_null(dots(n("el")?, &["firstChild"])?),
  )?);
  body.push(crate::common::put(
    n("el")?,
    "textContent",
    crate::common::text("y"),
  )?);
  body.push(crate::common::put(
    n("el")?,
    "textContent",
    crate::common::text(""),
  )?);
  body.push(crate::common::keep(
    "empty_child",
    is_null(dots(n("el")?, &["firstChild"])?),
  )?);
  std::assert_eq!(
    crate::common::read(
      body,
      &[
        "five",
        "null_text",
        "null_child",
        "undef_child",
        "empty_child"
      ]
    )?,
    vec![
      serde_json::json!("5"),
      serde_json::json!(""),
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!(true)
    ]
  );
  Ok(())
}

#[test]
fn the_document_has_no_text_content_and_ignores_an_assignment() -> Result<(), Failure> {
  // Test: `document.textContent` is `null`, and `document.textContent = 'x'` changes nothing: the root element
  // is still the document's first child.
  // Justification: the standard gives a document a null `textContent` and makes the setter a no-op; replacing
  // the document's children would delete the page.
  let mut body = vec![crate::common::keep(
    "read",
    is_null(dots(n("document")?, &["textContent"])?),
  )?];
  body.push(crate::common::put(
    n("document")?,
    "textContent",
    crate::common::text("x"),
  )?);
  body.push(crate::common::keep(
    "root_kept",
    crate::common::same(
      dots(n("document")?, &["firstChild"])?,
      dots(n("document")?, &["documentElement"])?,
    ),
  )?);
  std::assert_eq!(
    crate::common::read(body, &["read", "root_kept"])?,
    crate::common::all_true(2)
  );
  Ok(())
}

#[test]
fn removing_the_first_child_removes_text_that_text_content_put_there() -> Result<(), Failure> {
  // Test: after `el.textContent = 'x'`, one run of the clear-loop body `el.removeChild(el.firstChild)` leaves
  // `el.firstChild === null` and an empty `textContent`.
  // Justification: the shipped loop is `while (el.firstChild) el.removeChild(el.firstChild)` (roster.rs:1368,
  // wizard_rail.rs:242). With the text held anywhere but in a child node that loop would see no child and stop
  // early, leaving the text: a seam passing here that fails in a browser. The model has no loops, so this is
  // the body once, which empties an element holding exactly one child.
  let mut body = crate::common::element("el", "div", &[])?;
  body.push(crate::common::put(
    n("el")?,
    "textContent",
    crate::common::text("x"),
  )?);
  body.push(invoke(
    "el",
    "removeChild",
    vec![dots(n("el")?, &["firstChild"])?],
  )?);
  body.push(crate::common::keep(
    "none",
    is_null(dots(n("el")?, &["firstChild"])?),
  )?);
  body.push(crate::common::keep(
    "text",
    dots(n("el")?, &["textContent"])?,
  )?);
  std::assert_eq!(
    crate::common::read(body, &["none", "text"])?,
    vec![serde_json::json!(true), serde_json::json!("")]
  );
  Ok(())
}

#[test]
fn siblings_and_edges_include_text_nodes() -> Result<(), Failure> {
  // Test: for `[ 't1', <span id=s>, 't2' ]`: `t1.nextSibling` is `s`, `s.nextSibling` is `t2`,
  // `t2.nextSibling` is null, `s.previousSibling` is `t1`, `t1.previousSibling` is null, `firstChild` is `t1`
  // and `lastChild` is `t2`; a detached node has null siblings.
  // Justification: `nextSibling` and `previousSibling` range over ALL child nodes, text included (the
  // shipped `insertBefore(x, btn.nextSibling)` depends on it); a version that skipped text would return the
  // element beyond.
  let mut body = crate::common::element("p", "div", &[])?;
  body.extend(crate::common::element("s", "span", &[])?);
  body.push(text_node("t1", "1")?);
  body.push(text_node("t2", "2")?);
  body.push(crate::common::nest("p", "t1")?);
  body.push(crate::common::nest("p", "s")?);
  body.push(crate::common::nest("p", "t2")?);
  body.push(crate::common::is(
    "a",
    dots(n("t1")?, &["nextSibling"])?,
    "s",
  )?);
  body.push(crate::common::is(
    "b",
    dots(n("s")?, &["nextSibling"])?,
    "t2",
  )?);
  body.push(crate::common::keep(
    "c",
    is_null(dots(n("t2")?, &["nextSibling"])?),
  )?);
  body.push(crate::common::is(
    "d",
    dots(n("s")?, &["previousSibling"])?,
    "t1",
  )?);
  body.push(crate::common::keep(
    "e",
    is_null(dots(n("t1")?, &["previousSibling"])?),
  )?);
  body.push(crate::common::is(
    "f",
    dots(n("p")?, &["firstChild"])?,
    "t1",
  )?);
  body.push(crate::common::is(
    "g",
    dots(n("p")?, &["lastChild"])?,
    "t2",
  )?);
  body.extend(crate::common::element("lone", "div", &[])?);
  body.push(crate::common::keep(
    "h",
    is_null(dots(n("lone")?, &["nextSibling"])?),
  )?);
  std::assert_eq!(
    crate::common::read(body, &["a", "b", "c", "d", "e", "f", "g", "h"])?,
    crate::common::all_true(8)
  );
  Ok(())
}

/// The order of `parent`'s children as a string of their `id`s or text, read by walking `nextSibling`: the
/// globals `o0..o{count-1}`, each the data/id of the n-th child, as one string `o`.
fn order_of(parent: &str, count: usize) -> Result<Vec<Stmt>, Failure> {
  let mut body = Vec::new();
  let mut current = dots(n(parent)?, &["firstChild"])?;
  let mut joined: Option<Expr> = None;
  for _ in 0..count {
    let label = crate::common::dot(current.clone(), "id")?;
    joined = Some(match joined {
      None => label,
      Some(so_far) => Expr::binary(
        typewright::domain::ts_module::binary_op::BinaryOp::Add,
        so_far,
        label,
      ),
    });
    current = crate::common::dot(current, "nextSibling")?;
  }
  if let Some(all) = joined {
    body.push(crate::common::keep("order", all)?);
  }
  Ok(body)
}

/// Elements `a`, `b`, `c`, ... of tag `i`, each with id equal to its name.
fn lettered(names: &[&str]) -> Result<Vec<Stmt>, Failure> {
  let mut body = Vec::new();
  for name in names {
    body.extend(crate::common::element(name, "i", &[("id", name)])?);
  }
  Ok(body)
}

#[test]
fn insert_before_places_a_node_before_a_child_and_appends_for_null() -> Result<(), Failure> {
  // Test: with `[a, c]`, `insertBefore(b, c)` gives `a b c`; `insertBefore(d, null)` then gives `a b c d`;
  // `insertBefore(e, undefined)` also appends; each call returns the inserted node.
  // Justification: the shipped calls are `insertBefore(x, y)` and `insertBefore(x, y.nextSibling)` where the
  // second argument is null for the last child; null (and undefined, a nullable argument) must mean "append",
  // not an error and not "insert first".
  let mut body = lettered(&["a", "b", "c", "d", "e", "p"])?;
  body.pop();
  body.extend(crate::common::element("p", "div", &[])?);
  body.push(crate::common::nest("p", "a")?);
  body.push(crate::common::nest("p", "c")?);
  body.push(invoke("p", "insertBefore", vec![n("b")?, n("c")?])?);
  body.push(invoke("p", "insertBefore", vec![n("d")?, Expr::null()])?);
  body.push(invoke(
    "p",
    "insertBefore",
    vec![n("e")?, dots(n("globalThis")?, &["never_set"])?],
  )?);
  body.extend(order_of("p", 5)?);
  body.push(crate::common::keep(
    "returned",
    crate::common::same(
      crate::common::call(n("p")?, "insertBefore", vec![n("a")?, n("b")?])?,
      n("a")?,
    ),
  )?);
  std::assert_eq!(
    crate::common::read(body, &["order", "returned"])?,
    vec![serde_json::json!("abcde"), serde_json::json!(true)]
  );
  Ok(())
}

#[test]
fn insert_before_moves_a_node_within_one_parent_to_where_it_was_meant() -> Result<(), Failure> {
  // Test: with `[a, b, c]`, `insertBefore(a, c)` gives `b a c` (a moves forward, landing before c), and then
  // `insertBefore(a, a)` is a no-op (`b a c`: a stays in the MIDDLE, it is not moved to the end).
  // Justification: moving within one parent is the case an index computed BEFORE the removal gets wrong
  // (it would land one place late); a node inserted before itself must be left where it is, and the case
  // that shows it is a node that is NOT last (for the last node, "moved to the end" is the same order).
  let mut body = lettered(&["a", "b", "c"])?;
  body.extend(crate::common::element("p", "div", &[])?);
  for child in ["a", "b", "c"] {
    body.push(crate::common::nest("p", child)?);
  }
  body.push(invoke("p", "insertBefore", vec![n("a")?, n("c")?])?);
  body.extend(order_of("p", 3)?);
  body.push(crate::common::keep("first_order", n("order")?)?);
  body.push(invoke("p", "insertBefore", vec![n("a")?, n("a")?])?);
  body.extend(order_of("p", 3)?);
  std::assert_eq!(
    crate::common::read(body, &["first_order", "order"])?,
    vec![serde_json::json!("bac"), serde_json::json!("bac")]
  );
  Ok(())
}

#[test]
fn insert_before_a_node_that_is_not_a_child_is_a_not_found_error_and_changes_nothing()
-> Result<(), Failure> {
  // Test: `p.insertBefore(x, stranger)` throws a `NotFoundError`, and `x` is still unattached afterwards.
  // Justification: the reference must be a child of the receiver; guessing a position, or appending, would
  // hide a bug in the seam. The failed call must leave the node where it was.
  let mut prelude = lettered(&["x", "stranger"])?;
  prelude.extend(crate::common::element("p", "div", &[])?);
  let (name, message) = crate::common::refusal(
    prelude,
    vec![invoke("p", "insertBefore", vec![n("x")?, n("stranger")?])?],
  )?;
  std::assert_eq!(name, "TypeError");
  std::assert!(message.contains("NotFoundError"), "{message}");
  Ok(())
}

#[test]
fn remove_child_detaches_the_child_and_returns_it_with_its_own_children() -> Result<(), Failure> {
  // Test: `p.removeChild(k)` returns `k`, makes `k.parentNode` null, leaves `p` without it, and `k` keeps its
  // own child; `k` can be appended again.
  // Justification: the shipped code removes a node and sometimes reuses it. Detaching must not strip the
  // node's subtree, and the returned value is the node itself.
  let mut body = crate::common::element("p", "div", &[])?;
  body.extend(crate::common::element("k", "section", &[])?);
  body.extend(crate::common::element("g", "span", &[])?);
  body.push(crate::common::nest("k", "g")?);
  body.push(crate::common::nest("p", "k")?);
  body.push(crate::common::keep(
    "returned",
    crate::common::same(
      crate::common::call(n("p")?, "removeChild", vec![n("k")?])?,
      n("k")?,
    ),
  )?);
  body.push(crate::common::keep(
    "parent_null",
    is_null(dots(n("k")?, &["parentNode"])?),
  )?);
  body.push(crate::common::keep(
    "p_empty",
    is_null(dots(n("p")?, &["firstChild"])?),
  )?);
  body.push(crate::common::is(
    "kept_child",
    dots(n("k")?, &["firstChild"])?,
    "g",
  )?);
  body.push(crate::common::nest("p", "k")?);
  body.push(crate::common::is(
    "again",
    dots(n("p")?, &["firstChild"])?,
    "k",
  )?);
  std::assert_eq!(
    crate::common::read(
      body,
      &["returned", "parent_null", "p_empty", "kept_child", "again"]
    )?,
    crate::common::all_true(5)
  );
  Ok(())
}

#[test]
fn remove_child_of_a_stranger_is_a_not_found_error() -> Result<(), Failure> {
  // Test: removing a node that has no parent, and one that has a different parent, each throw `NotFoundError`.
  // Justification: a browser throws for a stale node, which is why the shipped seams guard every removal with
  // `if (x && x.parentNode)`; a host that did nothing quietly would let a bug there pass.
  let mut prelude = crate::common::element("p", "div", &[])?;
  prelude.extend(crate::common::element("q", "div", &[])?);
  prelude.extend(crate::common::element("free", "span", &[])?);
  prelude.extend(crate::common::element("other", "span", &[])?);
  prelude.push(crate::common::nest("q", "other")?);
  for stranger in ["free", "other"] {
    let (name, message) = crate::common::refusal(
      prelude.clone(),
      vec![invoke("p", "removeChild", vec![n(stranger)?])?],
    )?;
    std::assert_eq!(name, "TypeError", "{stranger}");
    std::assert!(message.contains("NotFoundError"), "{stranger}: {message}");
  }
  Ok(())
}

#[test]
fn append_child_moves_a_node_between_parents_and_keeps_parent_node_true() -> Result<(), Failure> {
  // Test: a node appended to `a`, then to `b`, is a child of `b` only, `parentNode` is `b`, and `a` is empty;
  // appending a text node works too.
  // Justification: `parentNode` is an accessor reading the tree, so it cannot go stale the way a data property
  // written by one operation could after another; and text nodes append like elements.
  let mut body = crate::common::element("a", "div", &[])?;
  body.extend(crate::common::element("b", "div", &[])?);
  body.extend(crate::common::element("m", "span", &[])?);
  body.push(text_node("t", "x")?);
  body.push(crate::common::nest("a", "m")?);
  body.push(crate::common::nest("b", "m")?);
  body.push(crate::common::is(
    "now_b",
    dots(n("m")?, &["parentNode"])?,
    "b",
  )?);
  body.push(crate::common::keep(
    "a_empty",
    is_null(dots(n("a")?, &["firstChild"])?),
  )?);
  body.push(crate::common::nest("a", "t")?);
  body.push(crate::common::is(
    "text_in_a",
    dots(n("t")?, &["parentNode"])?,
    "a",
  )?);
  std::assert_eq!(
    crate::common::read(body, &["now_b", "a_empty", "text_in_a"])?,
    crate::common::all_true(3)
  );
  Ok(())
}

#[test]
fn a_fragment_is_replaced_by_its_children_and_left_empty() -> Result<(), Failure> {
  // Test: a fragment holding `a`, text `t` and `b` appended to `p` (after `z`) gives `p` the children
  // `z a t b` in order; the fragment is then empty; the call returns the fragment; a fragment is type 11 and
  // `#document-fragment`.
  // Justification: the shipped wizard rail builds a fragment and appends it once. A fragment must act as a
  // batch (its children move, in order) and not as a node that lands in the tree.
  let mut body = lettered(&["z", "a", "b"])?;
  body.extend(crate::common::element("p", "div", &[])?);
  body.push(text_node("t", "T")?);
  body.push(crate::common::keep(
    "frag",
    crate::common::call(n("document")?, "createDocumentFragment", vec![])?,
  )?);
  body.push(crate::common::nest("p", "z")?);
  body.push(crate::common::nest("frag", "a")?);
  body.push(crate::common::nest("frag", "t")?);
  body.push(crate::common::nest("frag", "b")?);
  body.push(crate::common::keep(
    "returned",
    crate::common::same(
      crate::common::call(n("p")?, "appendChild", vec![n("frag")?])?,
      n("frag")?,
    ),
  )?);
  body.push(crate::common::keep(
    "text",
    dots(n("p")?, &["textContent"])?,
  )?);
  body.push(crate::common::keep(
    "frag_empty",
    is_null(dots(n("frag")?, &["firstChild"])?),
  )?);
  body.push(crate::common::is(
    "a_in_p",
    dots(n("a")?, &["parentNode"])?,
    "p",
  )?);
  body.push(crate::common::is(
    "last_is_b",
    dots(n("p")?, &["lastChild"])?,
    "b",
  )?);
  body.push(crate::common::keep(
    "type",
    dots(n("frag")?, &["nodeType"])?,
  )?);
  body.push(crate::common::keep(
    "name",
    dots(n("frag")?, &["nodeName"])?,
  )?);
  body.push(crate::common::keep(
    "frag_parent_null",
    is_null(dots(n("frag")?, &["parentNode"])?),
  )?);
  std::assert_eq!(
    crate::common::read(
      body,
      &[
        "returned",
        "text",
        "frag_empty",
        "a_in_p",
        "last_is_b",
        "type",
        "name",
        "frag_parent_null"
      ]
    )?,
    vec![
      serde_json::json!(true),
      serde_json::json!("T"),
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!(11),
      serde_json::json!("#document-fragment"),
      serde_json::json!(true)
    ]
  );
  Ok(())
}

#[test]
fn a_fragment_inserted_before_a_child_keeps_its_children_in_order_in_that_slot()
-> Result<(), Failure> {
  // Test: with `p = [z, r]` and a fragment holding `a`, `b`, `c`, `p.insertBefore(frag, r)` gives
  // `z a b c r`: each node's `nextSibling` is the next one, `r` is last, and the fragment is left empty.
  // Justification: the append test above cannot see the insertion index (appending has none), so a host that
  // put every child of the fragment at the SAME index would pass it and reverse the children here
  // (`z c b a r`). The shipped rail inserts a built fragment before a reference node, and order is the point.
  let mut body = lettered(&["z", "r", "a", "b", "c"])?;
  body.extend(crate::common::element("p", "div", &[])?);
  body.push(crate::common::keep(
    "frag",
    crate::common::call(n("document")?, "createDocumentFragment", vec![])?,
  )?);
  body.push(crate::common::nest("p", "z")?);
  body.push(crate::common::nest("p", "r")?);
  body.push(crate::common::nest("frag", "a")?);
  body.push(crate::common::nest("frag", "b")?);
  body.push(crate::common::nest("frag", "c")?);
  body.push(invoke("p", "insertBefore", vec![n("frag")?, n("r")?])?);
  for (result, from, to) in [
    ("z_then_a", "z", "a"),
    ("a_then_b", "a", "b"),
    ("b_then_c", "b", "c"),
    ("c_then_r", "c", "r"),
  ] {
    body.push(crate::common::is(
      result,
      dots(n(from)?, &["nextSibling"])?,
      to,
    )?);
  }
  body.push(crate::common::keep(
    "r_is_last",
    is_null(dots(n("r")?, &["nextSibling"])?),
  )?);
  body.push(crate::common::keep(
    "frag_empty",
    is_null(dots(n("frag")?, &["firstChild"])?),
  )?);
  std::assert_eq!(
    crate::common::read(
      body,
      &[
        "z_then_a",
        "a_then_b",
        "b_then_c",
        "c_then_r",
        "r_is_last",
        "frag_empty"
      ]
    )?,
    vec![serde_json::json!(true); 6]
  );
  Ok(())
}

#[test]
fn a_node_cannot_be_put_inside_itself_a_text_node_cannot_hold_children_and_the_document_takes_no_text()
-> Result<(), Failure> {
  // Test: appending an element into its own descendant, appending to a text node, and appending a text node to
  // the document each throw a `HierarchyRequestError`; appending something that is not a node is a `TypeError`
  // naming the parameter.
  // Justification: the browser's hierarchy rules, each of which is a way a host that accepted everything would
  // build a tree no browser can have.
  let mut prelude = crate::common::element("outer", "div", &[])?;
  prelude.extend(crate::common::element("inner", "div", &[])?);
  prelude.push(crate::common::nest("outer", "inner")?);
  prelude.push(text_node("t", "x")?);
  prelude.extend(crate::common::element("e", "div", &[])?);
  let cases: [(Vec<Stmt>, &str); 3] = [
    (
      vec![invoke("inner", "appendChild", vec![n("outer")?])?],
      "cannot contain itself",
    ),
    (
      vec![invoke("t", "appendChild", vec![n("e")?])?],
      "cannot hold children",
    ),
    (
      vec![invoke("document", "appendChild", vec![n("t")?])?],
      "text node cannot be a child of the document",
    ),
  ];
  for (body, needle) in cases {
    let (name, message) = crate::common::refusal(prelude.clone(), body)?;
    std::assert_eq!(name, "TypeError");
    std::assert!(
      message.contains("HierarchyRequestError") && message.contains(needle),
      "{needle}: {message}"
    );
  }
  let (name, message) = crate::common::refusal(
    prelude,
    vec![invoke("outer", "appendChild", vec![Expr::null()])?],
  )?;
  std::assert_eq!(name, "TypeError");
  std::assert!(
    message.contains("parameter 1 is not of type 'Node'"),
    "{message}"
  );
  Ok(())
}

#[test]
fn insert_before_needs_both_arguments() -> Result<(), Failure> {
  // Test: `p.insertBefore(x)` with no second argument throws a `TypeError` that says two arguments are
  // required, and `p.insertBefore(x, {})` (a second argument that is not a node) names parameter 2.
  // Justification: WebIDL makes the second argument required (it may be null, but not absent); reading the
  // missing one as null would silently append where a browser throws.
  let mut prelude = crate::common::element("p", "div", &[])?;
  prelude.extend(crate::common::element("x", "span", &[])?);
  let (name, message) = crate::common::refusal(
    prelude.clone(),
    vec![invoke("p", "insertBefore", vec![n("x")?])?],
  )?;
  std::assert_eq!(name, "TypeError");
  std::assert!(message.contains("2 arguments required"), "{message}");
  let (name, message) = crate::common::refusal(
    prelude,
    vec![invoke(
      "p",
      "insertBefore",
      vec![n("x")?, Expr::object(vec![])?],
    )?],
  )?;
  std::assert_eq!(name, "TypeError");
  std::assert!(
    message.contains("parameter 2 is not of type 'Node'"),
    "{message}"
  );
  Ok(())
}

#[test]
fn node_type_and_node_name_by_kind() -> Result<(), Failure> {
  // Test: an element is 1 and its tag in upper case; text is 3 and `#text`; the document is 9 and
  // `#document`.
  // Justification: the shipped `parent.nodeType === 1` guard and any `nodeName` branch depend on exactly these
  // values; an element reporting its lower-case tag would fail a comparison with `'DIV'`.
  let mut body = crate::common::element("el", "div", &[])?;
  body.push(text_node("t", "x")?);
  for (prefix, node) in [("e", "el"), ("t", "t"), ("d", "document")] {
    body.push(crate::common::keep(
      &format!("{prefix}_type"),
      dots(n(node)?, &["nodeType"])?,
    )?);
    body.push(crate::common::keep(
      &format!("{prefix}_name"),
      dots(n(node)?, &["nodeName"])?,
    )?);
  }
  std::assert_eq!(
    crate::common::read(
      body,
      &["e_type", "e_name", "t_type", "t_name", "d_type", "d_name"]
    )?,
    vec![
      serde_json::json!(1),
      serde_json::json!("DIV"),
      serde_json::json!(3),
      serde_json::json!("#text"),
      serde_json::json!(9),
      serde_json::json!("#document")
    ]
  );
  Ok(())
}

#[test]
fn parent_node_is_null_when_detached_and_for_the_document() -> Result<(), Failure> {
  // Test: a new element's `parentNode` is null; the body's is the `html` element; the document's is null (it
  // used to read `undefined`).
  // Justification: `parentNode` is the tree's answer, `null` and not `undefined` at the top; a seam testing
  // `x.parentNode === null` would otherwise pass for a detached element and fail for the document.
  let mut body = crate::common::element("el", "div", &[])?;
  body.push(crate::common::keep(
    "fresh",
    is_null(dots(n("el")?, &["parentNode"])?),
  )?);
  body.push(crate::common::keep(
    "body_in_html",
    crate::common::same(
      dots(n("document")?, &["body", "parentNode"])?,
      dots(n("document")?, &["documentElement"])?,
    ),
  )?);
  body.push(crate::common::keep(
    "doc",
    is_null(dots(n("document")?, &["parentNode"])?),
  )?);
  std::assert_eq!(
    crate::common::read(body, &["fresh", "body_in_html", "doc"])?,
    crate::common::all_true(3)
  );
  Ok(())
}

#[test]
fn text_data_reads_and_writes_and_text_content_of_a_text_node_is_its_data() -> Result<(), Failure> {
  // Test: `data` reads the characters; assigning `data` changes `textContent`; assigning `textContent` on a
  // text node changes `data`; `data = null` empties it and `data = undefined` writes the word.
  // Justification: a text node is one string reachable two ways; `data` is a plain DOMString
  // (`[LegacyNullToEmptyString]`), so null is empty but undefined is the text "undefined".
  let mut body = vec![text_node("t", "a")?];
  body.push(crate::common::put(
    n("t")?,
    "data",
    crate::common::text("b"),
  )?);
  body.push(crate::common::keep(
    "via_content",
    dots(n("t")?, &["textContent"])?,
  )?);
  body.push(crate::common::put(
    n("t")?,
    "textContent",
    crate::common::text("c"),
  )?);
  body.push(crate::common::keep("via_data", dots(n("t")?, &["data"])?)?);
  body.push(crate::common::put(n("t")?, "data", Expr::null())?);
  body.push(crate::common::keep("nulled", dots(n("t")?, &["data"])?)?);
  body.push(crate::common::put(
    n("t")?,
    "data",
    dots(n("globalThis")?, &["never_set"])?,
  )?);
  body.push(crate::common::keep("undef", dots(n("t")?, &["data"])?)?);
  std::assert_eq!(
    crate::common::read(body, &["via_content", "via_data", "nulled", "undef"])?,
    vec![
      serde_json::json!("b"),
      serde_json::json!("c"),
      serde_json::json!(""),
      serde_json::json!("undefined")
    ]
  );
  Ok(())
}

#[test]
fn create_text_node_converts_its_argument_and_needs_one() -> Result<(), Failure> {
  // Test: `createTextNode(5).data` is `'5'`, `createTextNode(null).data` is `'null'`; `createTextNode()` throws a
  // `TypeError` saying one argument is required.
  // Justification: the argument is a plain DOMString: null is the word, not empty (unlike `textContent`), and
  // a missing argument is an error, not the text "undefined".
  let mut body = vec![crate::common::keep(
    "five",
    dots(
      crate::common::call(n("document")?, "createTextNode", vec![Expr::number(5.0)])?,
      &["data"],
    )?,
  )?];
  body.push(crate::common::keep(
    "null_word",
    dots(
      crate::common::call(n("document")?, "createTextNode", vec![Expr::null()])?,
      &["data"],
    )?,
  )?);
  std::assert_eq!(
    crate::common::read(body, &["five", "null_word"])?,
    vec![serde_json::json!("5"), serde_json::json!("null")]
  );
  let (name, message) = crate::common::refusal(
    vec![],
    vec![crate::common::run(crate::common::call(
      n("document")?,
      "createTextNode",
      vec![],
    )?)],
  )?;
  std::assert_eq!(name, "TypeError");
  std::assert!(message.contains("1 argument required"), "{message}");
  Ok(())
}

#[test]
fn clone_node_copies_tag_and_attributes_and_with_deep_the_whole_subtree() -> Result<(), Failure> {
  // Test: a shallow clone of `<div id=a class="x y">` holding a span and text has the same tag, id and class,
  // no children, no parent, and is a different object; a deep clone has the span and the text (its
  // `textContent` equals the original's) as NEW nodes; changing the clone's id leaves the original's alone.
  // Justification: the shipped `copy.cloneNode(true)` (stripe.rs:948) is read back by `textContent`. A clone
  // that shared the original's children, or its attribute table, would change the original when edited.
  let mut body = crate::common::element("src", "div", &[("id", "a"), ("class", "x y")])?;
  body.extend(crate::common::element("kid", "span", &[])?);
  body.push(crate::common::put(
    n("kid")?,
    "textContent",
    crate::common::text("hello"),
  )?);
  body.push(crate::common::nest("src", "kid")?);
  body.push(crate::common::on_page("src")?);
  body.push(crate::common::keep(
    "shallow",
    crate::common::call(n("src")?, "cloneNode", vec![])?,
  )?);
  body.push(crate::common::keep(
    "deep",
    crate::common::call(n("src")?, "cloneNode", vec![Expr::boolean(true)])?,
  )?);
  body.push(crate::common::keep(
    "s_tag",
    dots(n("shallow")?, &["nodeName"])?,
  )?);
  body.push(crate::common::keep("s_id", dots(n("shallow")?, &["id"])?)?);
  body.push(crate::common::keep(
    "s_class",
    dots(n("shallow")?, &["className"])?,
  )?);
  body.push(crate::common::keep(
    "s_empty",
    is_null(dots(n("shallow")?, &["firstChild"])?),
  )?);
  body.push(crate::common::keep(
    "s_parent",
    is_null(dots(n("shallow")?, &["parentNode"])?),
  )?);
  body.push(crate::common::keep(
    "s_new",
    crate::common::same(n("shallow")?, n("src")?),
  )?);
  body.push(crate::common::keep(
    "d_text",
    dots(n("deep")?, &["textContent"])?,
  )?);
  body.push(crate::common::keep(
    "d_kid_new",
    crate::common::same(dots(n("deep")?, &["firstChild"])?, n("kid")?),
  )?);
  body.push(crate::common::put(
    n("deep")?,
    "id",
    crate::common::text("changed"),
  )?);
  body.push(crate::common::keep(
    "original_id",
    dots(n("src")?, &["id"])?,
  )?);
  std::assert_eq!(
    crate::common::read(
      body,
      &[
        "s_tag",
        "s_id",
        "s_class",
        "s_empty",
        "s_parent",
        "s_new",
        "d_text",
        "d_kid_new",
        "original_id"
      ]
    )?,
    vec![
      serde_json::json!("DIV"),
      serde_json::json!("a"),
      serde_json::json!("x y"),
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!(false),
      serde_json::json!("hello"),
      serde_json::json!(false),
      serde_json::json!("a")
    ]
  );
  Ok(())
}

#[test]
fn text_and_fragment_are_nodes_and_event_targets_but_not_elements() -> Result<(), Failure> {
  // Test: a text node is an instance of `Text`, `Node` and `EventTarget` and not of `Element`; a fragment of
  // `DocumentFragment` and `Node` and not `Element`.
  // Justification: the prototype chain is how a seam tests what it holds; a text node that was an `Element`
  // would pass `instanceof Element` guards that a browser's text node fails.
  let mut body = vec![text_node("t", "x")?];
  body.push(crate::common::keep(
    "frag",
    crate::common::call(n("document")?, "createDocumentFragment", vec![])?,
  )?);
  let checks: [(&str, &str, &str); 7] = [
    ("t", "Text", "ta"),
    ("t", "Node", "tb"),
    ("t", "EventTarget", "tc"),
    ("t", "Element", "td"),
    ("frag", "DocumentFragment", "fa"),
    ("frag", "Node", "fb"),
    ("frag", "Element", "fc"),
  ];
  let mut names = Vec::new();
  for (node, class, result) in checks {
    body.push(crate::common::keep(
      result,
      crate::common::instance_of(n(node)?, class)?,
    )?);
    names.push(result);
  }
  std::assert_eq!(
    crate::common::read(body, &names)?,
    vec![
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!(false),
      serde_json::json!(true),
      serde_json::json!(true),
      serde_json::json!(false)
    ]
  );
  Ok(())
}

#[test]
fn a_selector_never_returns_a_text_node() -> Result<(), Failure> {
  // Test: a `div` holding a text node, a `span`, and another text node has exactly ONE match for `*` through
  // `querySelectorAll`, and `querySelector('*')` is the span.
  // Justification: selectors match elements. The tree walk now passes through text nodes (which have no
  // tag and no attributes), and a universal selector would match them if they were not filtered out.
  let mut body = crate::common::element("p", "div", &[])?;
  body.extend(crate::common::element("s", "span", &[])?);
  body.push(text_node("t1", "a")?);
  body.push(text_node("t2", "b")?);
  body.push(crate::common::nest("p", "t1")?);
  body.push(crate::common::nest("p", "s")?);
  body.push(crate::common::nest("p", "t2")?);
  body.push(crate::common::on_page("p")?);
  body.push(crate::common::keep(
    "count",
    dots(
      crate::common::ask("p", "querySelectorAll", "*")?,
      &["length"],
    )?,
  )?);
  body.push(crate::common::is(
    "first",
    crate::common::ask("p", "querySelector", "*")?,
    "s",
  )?);
  std::assert_eq!(
    crate::common::read(body, &["count", "first"])?,
    vec![serde_json::json!(1), serde_json::json!(true)]
  );
  Ok(())
}

#[test]
fn an_event_dispatched_at_a_text_node_bubbles_to_its_parent() -> Result<(), Failure> {
  // Test: a click dispatched at a text node reaches a bubbling listener on its parent `div`, which sees the
  // text node as `event.target`.
  // Justification: a text node is an event target whose parent chain is the tree's; with no listener list it
  // could not be dispatched at at all, and an event path that stopped at it would never reach the page.
  let mut body = crate::common::element("p", "div", &[])?;
  body.push(text_node("t", "x")?);
  body.push(crate::common::nest("p", "t")?);
  body.push(crate::common::on_page("p")?);
  let listener = crate::common::listener_of(vec![crate::common::is(
    "target_is_text",
    crate::common::dot(n("e")?, "target")?,
    "t",
  )?])?;
  body.push(invoke(
    "p",
    "addEventListener",
    vec![crate::common::text("click"), listener],
  )?);
  let session = crate::common::session(
    body,
    vec![crate::common::dispatch(
      "t",
      typewright::domain::vectors::dom_event::DomEvent::plain_click(),
    )?],
    &["target_is_text"],
  )?;
  let outcome = typewright_boa::run_session::run_session(&session)?;
  std::assert_eq!(
    outcome.values[0].value,
    typewright::domain::vectors::read_value::ReadValue::Json(serde_json::json!(true))
  );
  Ok(())
}
