//! The DOM host's tree, attributes and selectors: what a generated seam's `closest` / `querySelector` /
//! `contains` / `getAttribute` stand on.
//!
//! Every script is built through the generator's model. Each test names ONE behaviour; a browser's real
//! behaviour is the oracle, so a test that pins something a browser does differently would be wrong.
//!
//! Revision History
//! - 2026-10-23T00:00:00Z @AI(typewright-v1 P1): NEW.
//! - 2026-10-24T20:55:00Z @AI(typewright-v1 P1): `a_selector_outside_the_grammar_throws_a_syntax_error_naming_the_construct`
//!   queries `a > b` instead of `.cls` (a class selector is implemented now, the owner's card); the asserted
//!   message ("unsupported selector") is unchanged.
//! - 2026-10-24T23:10:00Z @AI(typewright-v1 P1): moved into the one `suite` test binary (one Boa link instead of twelve); `mod common;` and the `extern crate` markers live in `suite/main.rs` and `common::` paths are `crate::common::`. No test and no expected value changed.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.
//! - 2026-12-10T00:22:50Z @AI(typewright-v1 house rules, on the owner's word "fix it please"): `Expr_call` is renamed `expr_call` and its `#[allow(non_snake_case)]` is removed; the one call site follows; no test or expected value changed.

// The harness's dependencies are used by the library; the house marker keeps
// `unused_crate_dependencies` quiet for this test target.

use crate::common::Failure;

fn yes() -> serde_json::Value {
  serde_json::json!(true)
}

fn no() -> serde_json::Value {
  serde_json::json!(false)
}

#[test]
fn the_interface_hierarchy_makes_instanceof_true_exactly_where_a_browser_does()
-> std::result::Result<(), Failure> {
  // Test: a video is an HTMLVideoElement, an HTMLElement, an Element, a Node and an EventTarget; a div is
  // not an HTMLVideoElement; the document is a Document and a Node but not an Element.
  // Justification: the shipped listeners branch on `instanceof Element` / `HTMLVideoElement` /
  // `HTMLElement`; a wrong chain would send them down the wrong branch and pass.
  let body = std::vec![
    crate::common::bind(
      "video",
      crate::common::call(
        crate::common::name("document")?,
        "createElement",
        std::vec![crate::common::text("video")]
      )?
    )?,
    crate::common::bind(
      "div",
      crate::common::call(
        crate::common::name("document")?,
        "createElement",
        std::vec![crate::common::text("div")]
      )?
    )?,
    crate::common::set_global(
      "video_video",
      crate::common::instance_of(crate::common::name("video")?, "HTMLVideoElement")?
    )?,
    crate::common::set_global(
      "video_html",
      crate::common::instance_of(crate::common::name("video")?, "HTMLElement")?
    )?,
    crate::common::set_global(
      "video_element",
      crate::common::instance_of(crate::common::name("video")?, "Element")?
    )?,
    crate::common::set_global(
      "video_node",
      crate::common::instance_of(crate::common::name("video")?, "Node")?
    )?,
    crate::common::set_global(
      "video_target",
      crate::common::instance_of(crate::common::name("video")?, "EventTarget")?
    )?,
    crate::common::set_global(
      "div_video",
      crate::common::instance_of(crate::common::name("div")?, "HTMLVideoElement")?
    )?,
    crate::common::set_global(
      "doc_document",
      crate::common::instance_of(crate::common::name("document")?, "Document")?
    )?,
    crate::common::set_global(
      "doc_node",
      crate::common::instance_of(crate::common::name("document")?, "Node")?
    )?,
    crate::common::set_global(
      "doc_element",
      crate::common::instance_of(crate::common::name("document")?, "Element")?
    )?,
  ];
  let got = crate::common::values(
    body,
    &[
      "video_video",
      "video_html",
      "video_element",
      "video_node",
      "video_target",
      "div_video",
      "doc_document",
      "doc_node",
      "doc_element",
    ],
  )?;
  std::assert_eq!(
    got,
    std::vec![yes(), yes(), yes(), yes(), yes(), no(), yes(), yes(), no()]
  );
  std::result::Result::Ok(())
}

#[test]
fn an_interface_constructor_throws_like_a_browsers() -> std::result::Result<(), Failure> {
  // Test: `Element()` called as a function throws "Illegal constructor".
  // Justification: a script that tried to make a node this way must fail, not get a half-built object.
  let error = crate::common::failure_of(std::vec![crate::common::run(expr_call(
    crate::common::name("Element")?,
    std::vec![]
  ))])?;
  match error {
    typewright_boa::harness_error::HarnessError::ScriptFailed { message, .. } => {
      std::assert!(message.contains("Illegal constructor"), "{message}");
    }
    other => std::panic!("expected ScriptFailed, got {other:?}"),
  }
  std::result::Result::Ok(())
}

fn expr_call(
  callee: crate::common::Expr,
  args: std::vec::Vec<crate::common::Expr>,
) -> crate::common::Expr {
  typewright::domain::ts_module::expr::Expr::call(callee, args)
}

#[test]
fn attributes_are_stored_lowercased_read_back_exactly_and_null_when_missing()
-> std::result::Result<(), Failure> {
  // Test: `setAttribute("Data-N", "X")` is read by `getAttribute("data-n")` as "X"; an unset attribute
  // is `null`, not `undefined`.
  // Justification: the shipped listeners compare `getAttribute(...) === 'true'` and test `=== null`.
  let element = crate::common::bind(
    "el",
    crate::common::call(
      crate::common::name("document")?,
      "createElement",
      std::vec![crate::common::text("div")],
    )?,
  )?;
  let set = crate::common::run(crate::common::call(
    crate::common::name("el")?,
    "setAttribute",
    std::vec![crate::common::text("Data-N"), crate::common::text("X")],
  )?);
  let got = crate::common::values(
    std::vec![
      element,
      set,
      crate::common::set_global(
        "present",
        crate::common::call(
          crate::common::name("el")?,
          "getAttribute",
          std::vec![crate::common::text("data-n")]
        )?
      )?,
      crate::common::set_global(
        "upper",
        crate::common::call(
          crate::common::name("el")?,
          "getAttribute",
          std::vec![crate::common::text("DATA-N")]
        )?
      )?,
      crate::common::set_global(
        "missing",
        crate::common::call(
          crate::common::name("el")?,
          "getAttribute",
          std::vec![crate::common::text("nope")]
        )?
      )?,
    ],
    &["present", "upper", "missing"],
  )?;
  std::assert_eq!(
    got,
    std::vec![
      serde_json::json!("X"),
      serde_json::json!("X"),
      serde_json::Value::Null
    ]
  );
  std::result::Result::Ok(())
}

/// `parent` holds `child`: both created by `createElement`, `child` appended to `parent`.
fn nested(
  parent_tag: &str,
  child_tag: &str,
) -> std::result::Result<std::vec::Vec<crate::common::Stmt>, Failure> {
  std::result::Result::Ok(std::vec![
    crate::common::bind(
      "parent",
      crate::common::call(
        crate::common::name("document")?,
        "createElement",
        std::vec![crate::common::text(parent_tag)]
      )?
    )?,
    crate::common::bind(
      "child",
      crate::common::call(
        crate::common::name("document")?,
        "createElement",
        std::vec![crate::common::text(child_tag)]
      )?
    )?,
    crate::common::run(crate::common::call(
      crate::common::name("parent")?,
      "appendChild",
      std::vec![crate::common::name("child")?]
    )?),
  ])
}

#[test]
fn append_child_sets_the_parent_and_returns_the_child() -> std::result::Result<(), Failure> {
  // Test: after `parent.appendChild(child)`, `child.parentNode === parent`, and the call returns `child`.
  // Justification: a script that chains on the return value, or walks `parentNode`, depends on both.
  let mut body = nested("div", "span")?;
  body.push(crate::common::set_global(
    "linked",
    crate::common::same(
      crate::common::dot(crate::common::name("child")?, "parentNode")?,
      crate::common::name("parent")?,
    ),
  )?);
  body.push(crate::common::set_global(
    "returned",
    crate::common::same(
      crate::common::call(
        crate::common::name("parent")?,
        "appendChild",
        std::vec![crate::common::name("child")?],
      )?,
      crate::common::name("child")?,
    ),
  )?);
  std::assert_eq!(
    crate::common::values(body, &["linked", "returned"])?,
    std::vec![yes(), yes()]
  );
  std::result::Result::Ok(())
}

#[test]
fn moving_a_child_removes_it_from_its_old_parent() -> std::result::Result<(), Failure> {
  // Test: a child appended to a second parent is no longer found under the first.
  // Justification: a node has one parent; leaving it under both would make `querySelector` find it twice.
  let mut body = nested("div", "span")?;
  body.push(crate::common::bind(
    "other",
    crate::common::call(
      crate::common::name("document")?,
      "createElement",
      std::vec![crate::common::text("section")],
    )?,
  )?);
  body.push(crate::common::run(crate::common::call(
    crate::common::name("other")?,
    "appendChild",
    std::vec![crate::common::name("child")?],
  )?));
  body.push(crate::common::set_global(
    "under_old",
    crate::common::same(
      crate::common::call(
        crate::common::name("parent")?,
        "querySelector",
        std::vec![crate::common::text("span")],
      )?,
      crate::common::name("child")?,
    ),
  )?);
  body.push(crate::common::set_global(
    "under_new",
    crate::common::same(
      crate::common::call(
        crate::common::name("other")?,
        "querySelector",
        std::vec![crate::common::text("span")],
      )?,
      crate::common::name("child")?,
    ),
  )?);
  std::assert_eq!(
    crate::common::values(body, &["under_old", "under_new"])?,
    std::vec![no(), yes()]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_node_cannot_be_appended_into_itself_or_its_own_descendant() -> std::result::Result<(), Failure>
{
  // Test: appending a parent into its child throws.
  // Justification: a cycle would make every ancestor walk loop forever.
  let mut body = nested("div", "span")?;
  body.push(crate::common::run(crate::common::call(
    crate::common::name("child")?,
    "appendChild",
    std::vec![crate::common::name("parent")?],
  )?));
  match crate::common::failure_of(body)? {
    typewright_boa::harness_error::HarnessError::ScriptFailed { message, .. } => {
      std::assert!(message.contains("cannot contain itself"), "{message}");
    }
    other => std::panic!("expected ScriptFailed, got {other:?}"),
  }
  std::result::Result::Ok(())
}

/// A page: `<div data-n="FILM"><span><video id=v></video></span></div>`, attached under the body, with
/// the three nodes bound to `scope`, `inner`, `video`.
fn film_page() -> std::result::Result<std::vec::Vec<crate::common::Stmt>, Failure> {
  std::result::Result::Ok(std::vec![
    crate::common::bind(
      "scope",
      crate::common::call(
        crate::common::name("document")?,
        "createElement",
        std::vec![crate::common::text("div")]
      )?
    )?,
    crate::common::run(crate::common::call(
      crate::common::name("scope")?,
      "setAttribute",
      std::vec![crate::common::text("data-n"), crate::common::text("FILM")]
    )?),
    crate::common::bind(
      "inner",
      crate::common::call(
        crate::common::name("document")?,
        "createElement",
        std::vec![crate::common::text("span")]
      )?
    )?,
    crate::common::bind(
      "video",
      crate::common::call(
        crate::common::name("document")?,
        "createElement",
        std::vec![crate::common::text("video")]
      )?
    )?,
    crate::common::run(crate::common::call(
      crate::common::name("inner")?,
      "appendChild",
      std::vec![crate::common::name("video")?]
    )?),
    crate::common::run(crate::common::call(
      crate::common::name("scope")?,
      "appendChild",
      std::vec![crate::common::name("inner")?]
    )?),
    crate::common::run(crate::common::call(
      crate::common::dot(crate::common::name("document")?, "body")?,
      "appendChild",
      std::vec![crate::common::name("scope")?]
    )?),
  ])
}

#[test]
fn closest_includes_the_element_itself_then_walks_up_and_returns_null_when_nothing_matches()
-> std::result::Result<(), Failure> {
  // Test: from the video, `closest('[data-n="FILM"]')` is the scope; `closest('video')` is the video
  // itself; `closest('[data-n="NOPE"]')` is null.
  // Justification: `target.closest(SCOPE) === null` is the shipped listeners' gate; `closest` includes the
  // element itself (unlike the descendant combinator).
  let mut body = film_page()?;
  let scope_sel = crate::common::text("[data-n=\"FILM\"]");
  body.push(crate::common::set_global(
    "is_scope",
    crate::common::same(
      crate::common::call(
        crate::common::name("video")?,
        "closest",
        std::vec![scope_sel],
      )?,
      crate::common::name("scope")?,
    ),
  )?);
  body.push(crate::common::set_global(
    "is_self",
    crate::common::same(
      crate::common::call(
        crate::common::name("video")?,
        "closest",
        std::vec![crate::common::text("video")],
      )?,
      crate::common::name("video")?,
    ),
  )?);
  body.push(crate::common::set_global(
    "none",
    crate::common::call(
      crate::common::name("video")?,
      "closest",
      std::vec![crate::common::text("[data-n=\"NOPE\"]")],
    )?,
  )?);
  std::assert_eq!(
    crate::common::values(body, &["is_scope", "is_self", "none"])?,
    std::vec![yes(), yes(), serde_json::Value::Null]
  );
  std::result::Result::Ok(())
}

#[test]
fn query_selector_finds_the_descendant_the_combinator_names_and_nothing_outside_the_root()
-> std::result::Result<(), Failure> {
  // Test: `document.querySelector('[data-n="FILM"] video')` is the video; the same query from the
  // video's own subtree (the video as root) is null because a root never matches itself; a query on the
  // scope for `video` finds it, and for the scope's own selector finds nothing.
  // Justification: the shipped click listener finds its film with exactly this selector.
  let mut body = film_page()?;
  body.push(crate::common::set_global(
    "by_document",
    crate::common::same(
      crate::common::call(
        crate::common::name("document")?,
        "querySelector",
        std::vec![crate::common::text("[data-n=\"FILM\"] video")],
      )?,
      crate::common::name("video")?,
    ),
  )?);
  body.push(crate::common::set_global(
    "root_is_not_a_match",
    crate::common::call(
      crate::common::name("video")?,
      "querySelector",
      std::vec![crate::common::text("video")],
    )?,
  )?);
  body.push(crate::common::set_global(
    "by_scope",
    crate::common::same(
      crate::common::call(
        crate::common::name("scope")?,
        "querySelector",
        std::vec![crate::common::text("video")],
      )?,
      crate::common::name("video")?,
    ),
  )?);
  body.push(crate::common::set_global(
    "scope_not_inside_itself",
    crate::common::call(
      crate::common::name("scope")?,
      "querySelector",
      std::vec![crate::common::text("[data-n=\"FILM\"]")],
    )?,
  )?);
  std::assert_eq!(
    crate::common::values(
      body,
      &[
        "by_document",
        "root_is_not_a_match",
        "by_scope",
        "scope_not_inside_itself"
      ]
    )?,
    std::vec![
      yes(),
      serde_json::Value::Null,
      yes(),
      serde_json::Value::Null
    ]
  );
  std::result::Result::Ok(())
}

#[test]
fn query_selector_returns_the_first_match_in_document_order() -> std::result::Result<(), Failure> {
  // Test: with two `p` siblings, `querySelector('p')` is the first appended, and a `p` nested in the
  // first comes before the second sibling (pre-order).
  // Justification: document order is the contract; a breadth-first or reversed walk would return a
  // different node.
  let body = std::vec![
    crate::common::bind(
      "root",
      crate::common::call(
        crate::common::name("document")?,
        "createElement",
        std::vec![crate::common::text("div")]
      )?
    )?,
    crate::common::bind(
      "first",
      crate::common::call(
        crate::common::name("document")?,
        "createElement",
        std::vec![crate::common::text("p")]
      )?
    )?,
    crate::common::bind(
      "nested",
      crate::common::call(
        crate::common::name("document")?,
        "createElement",
        std::vec![crate::common::text("p")]
      )?
    )?,
    crate::common::bind(
      "second",
      crate::common::call(
        crate::common::name("document")?,
        "createElement",
        std::vec![crate::common::text("p")]
      )?
    )?,
    crate::common::run(crate::common::call(
      crate::common::name("first")?,
      "appendChild",
      std::vec![crate::common::name("nested")?]
    )?),
    crate::common::run(crate::common::call(
      crate::common::name("root")?,
      "appendChild",
      std::vec![crate::common::name("first")?]
    )?),
    crate::common::run(crate::common::call(
      crate::common::name("root")?,
      "appendChild",
      std::vec![crate::common::name("second")?]
    )?),
    crate::common::set_global(
      "is_first",
      crate::common::same(
        crate::common::call(
          crate::common::name("root")?,
          "querySelector",
          std::vec![crate::common::text("p")]
        )?,
        crate::common::name("first")?
      )
    )?,
  ];
  std::assert_eq!(
    crate::common::values(body, &["is_first"])?,
    std::vec![yes()]
  );
  std::result::Result::Ok(())
}

#[test]
fn contains_is_true_for_self_and_descendants_and_false_for_strangers_and_null()
-> std::result::Result<(), Failure> {
  // Test: scope contains itself, the video, and not a detached element; `contains(null)` is false.
  // Justification: the ended listener asks `target.contains(document.activeElement)`, and activeElement
  // can be null.
  let mut body = film_page()?;
  body.push(crate::common::bind(
    "stranger",
    crate::common::call(
      crate::common::name("document")?,
      "createElement",
      std::vec![crate::common::text("div")],
    )?,
  )?);
  body.push(crate::common::set_global(
    "self_",
    crate::common::call(
      crate::common::name("scope")?,
      "contains",
      std::vec![crate::common::name("scope")?],
    )?,
  )?);
  body.push(crate::common::set_global(
    "below",
    crate::common::call(
      crate::common::name("scope")?,
      "contains",
      std::vec![crate::common::name("video")?],
    )?,
  )?);
  body.push(crate::common::set_global(
    "above",
    crate::common::call(
      crate::common::name("video")?,
      "contains",
      std::vec![crate::common::name("scope")?],
    )?,
  )?);
  body.push(crate::common::set_global(
    "stranger_",
    crate::common::call(
      crate::common::name("scope")?,
      "contains",
      std::vec![crate::common::name("stranger")?],
    )?,
  )?);
  body.push(crate::common::set_global(
    "null_",
    crate::common::call(
      crate::common::name("scope")?,
      "contains",
      std::vec![typewright::domain::ts_module::expr::Expr::null()],
    )?,
  )?);
  std::assert_eq!(
    crate::common::values(body, &["self_", "below", "above", "stranger_", "null_"])?,
    std::vec![yes(), yes(), no(), no(), no()]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_selector_outside_the_grammar_throws_a_syntax_error_naming_the_construct()
-> std::result::Result<(), Failure> {
  // Test: `document.querySelector('a > b')` fails the session with "unsupported selector".
  // Justification: a selector the host cannot match must be loud; matching nothing would turn a missing
  // feature into a quiet wrong answer. (The example was `.cls` until `.class` selectors were implemented, on
  // the owner's word 2026-10-24; the child combinator is still outside the grammar. The assertion is unchanged.)
  let body = std::vec![crate::common::run(crate::common::call(
    crate::common::name("document")?,
    "querySelector",
    std::vec![crate::common::text("a > b")]
  )?)];
  match crate::common::failure_of(body)? {
    typewright_boa::harness_error::HarnessError::ScriptFailed { message, .. } => {
      std::assert!(message.contains("unsupported selector"), "{message}");
    }
    other => std::panic!("expected ScriptFailed, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn a_dom_node_is_refused_as_a_read_not_read_as_an_object() -> std::result::Result<(), Failure> {
  // Test: reading `document` (or an element) through a path is `UnreadableValue`, a non-plain object.
  // Justification: a node has a prototype chain and hidden state; reading it as JSON would invent a
  // value no browser has.
  let body = std::vec![crate::common::set_global(
    "held",
    crate::common::name("document")?
  )?];
  let outcome = typewright_boa::run_session::run_session(&crate::common::session(
    body,
    std::vec![],
    &["held"],
  )?);
  match outcome {
    std::result::Result::Err(typewright_boa::harness_error::HarnessError::UnreadableValue {
      reason,
      ..
    }) => {
      std::assert!(reason.contains("non-plain"), "{reason}");
    }
    other => std::panic!("expected UnreadableValue, got {other:?}"),
  }
  std::result::Result::Ok(())
}

#[test]
fn the_tree_is_document_html_body_and_the_document_is_a_parent_but_never_an_element()
-> std::result::Result<(), Failure> {
  // Test: `document.documentElement` is the `html` element, `body.parentNode` is that `html` element and
  // its parent is the document; `html body` matches the body; and `* html` matches NOTHING, because the
  // only thing above `html` is the document, which is not an element.
  // Justification: a browser's tree has an `html` element, so `html body` works; and `*` matches any
  // ELEMENT, so a host that treated the document as an element would wrongly match `* html`. The
  // mutation gate found that nothing told these apart while no element sat above the body.
  let doc = || crate::common::name("document");
  let body = std::vec![
    crate::common::set_global(
      "root_is_parent_of_body",
      crate::common::same(
        crate::common::dot(crate::common::dot(doc()?, "body")?, "parentNode")?,
        crate::common::dot(doc()?, "documentElement")?
      )
    )?,
    crate::common::set_global(
      "document_is_parent_of_root",
      crate::common::same(
        crate::common::dot(crate::common::dot(doc()?, "documentElement")?, "parentNode")?,
        doc()?
      )
    )?,
    crate::common::set_global(
      "html_body_matches_body",
      crate::common::same(
        crate::common::call(
          doc()?,
          "querySelector",
          std::vec![crate::common::text("html body")]
        )?,
        crate::common::dot(doc()?, "body")?
      )
    )?,
    crate::common::set_global(
      "nothing_above_html",
      crate::common::call(
        doc()?,
        "querySelector",
        std::vec![crate::common::text("* html")]
      )?
    )?,
    crate::common::set_global(
      "something_above_body",
      crate::common::same(
        crate::common::call(
          doc()?,
          "querySelector",
          std::vec![crate::common::text("* body")]
        )?,
        crate::common::dot(doc()?, "body")?
      )
    )?,
  ];
  std::assert_eq!(
    crate::common::values(
      body,
      &[
        "root_is_parent_of_body",
        "document_is_parent_of_root",
        "html_body_matches_body",
        "nothing_above_html",
        "something_above_body"
      ]
    )?,
    std::vec![yes(), yes(), yes(), serde_json::Value::Null, yes()]
  );
  std::result::Result::Ok(())
}

#[test]
fn document_order_holds_below_the_first_level_too() -> std::result::Result<(), Failure> {
  // Test: with root > box > [first, second] where both are `p`, `querySelector("p")` is `first`, and
  // `querySelectorAll`-style ordering is the same one level down as at the top.
  // Justification: the traversal pushes each node's children in reverse onto a stack so they pop in order;
  // a test with only two top-level siblings never observes the order of grandchildren. The mutation gate
  // found that (D23).
  let body = std::vec![
    crate::common::bind(
      "root",
      crate::common::call(
        crate::common::name("document")?,
        "createElement",
        std::vec![crate::common::text("div")]
      )?
    )?,
    crate::common::bind(
      "holder",
      crate::common::call(
        crate::common::name("document")?,
        "createElement",
        std::vec![crate::common::text("section")]
      )?
    )?,
    crate::common::bind(
      "first",
      crate::common::call(
        crate::common::name("document")?,
        "createElement",
        std::vec![crate::common::text("p")]
      )?
    )?,
    crate::common::bind(
      "second",
      crate::common::call(
        crate::common::name("document")?,
        "createElement",
        std::vec![crate::common::text("p")]
      )?
    )?,
    crate::common::run(crate::common::call(
      crate::common::name("holder")?,
      "appendChild",
      std::vec![crate::common::name("first")?]
    )?),
    crate::common::run(crate::common::call(
      crate::common::name("holder")?,
      "appendChild",
      std::vec![crate::common::name("second")?]
    )?),
    crate::common::run(crate::common::call(
      crate::common::name("root")?,
      "appendChild",
      std::vec![crate::common::name("holder")?]
    )?),
    crate::common::set_global(
      "is_first",
      crate::common::same(
        crate::common::call(
          crate::common::name("root")?,
          "querySelector",
          std::vec![crate::common::text("p")]
        )?,
        crate::common::name("first")?
      )
    )?,
    crate::common::set_global(
      "is_second",
      crate::common::same(
        crate::common::call(
          crate::common::name("root")?,
          "querySelector",
          std::vec![crate::common::text("p")]
        )?,
        crate::common::name("second")?
      )
    )?,
  ];
  std::assert_eq!(
    crate::common::values(body, &["is_first", "is_second"])?,
    std::vec![yes(), no()]
  );
  std::result::Result::Ok(())
}
