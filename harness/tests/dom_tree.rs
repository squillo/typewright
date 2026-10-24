//! The DOM host's tree, attributes and selectors: what a generated seam's `closest` / `querySelector` /
//! `contains` / `getAttribute` stand on.
//!
//! Every script is built through the generator's model. Each test names ONE behaviour; a browser's real
//! behaviour is the oracle, so a test that pins something a browser does differently would be wrong.
//!
//! Revision History
//! - 2026-10-23T00:00:00Z @AI(PRD-875-EXT P1): NEW.

// The harness's dependencies are used by the library; the house marker keeps
// `unused_crate_dependencies` quiet for this test target.
extern crate boa_engine as _;
extern crate thiserror as _;
extern crate url as _;

mod common;

use common::Failure;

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
    common::bind(
      "video",
      common::call(
        common::name("document")?,
        "createElement",
        std::vec![common::text("video")]
      )?
    )?,
    common::bind(
      "div",
      common::call(
        common::name("document")?,
        "createElement",
        std::vec![common::text("div")]
      )?
    )?,
    common::set_global(
      "video_video",
      common::instance_of(common::name("video")?, "HTMLVideoElement")?
    )?,
    common::set_global(
      "video_html",
      common::instance_of(common::name("video")?, "HTMLElement")?
    )?,
    common::set_global(
      "video_element",
      common::instance_of(common::name("video")?, "Element")?
    )?,
    common::set_global(
      "video_node",
      common::instance_of(common::name("video")?, "Node")?
    )?,
    common::set_global(
      "video_target",
      common::instance_of(common::name("video")?, "EventTarget")?
    )?,
    common::set_global(
      "div_video",
      common::instance_of(common::name("div")?, "HTMLVideoElement")?
    )?,
    common::set_global(
      "doc_document",
      common::instance_of(common::name("document")?, "Document")?
    )?,
    common::set_global(
      "doc_node",
      common::instance_of(common::name("document")?, "Node")?
    )?,
    common::set_global(
      "doc_element",
      common::instance_of(common::name("document")?, "Element")?
    )?,
  ];
  let got = common::values(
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
  let error = common::failure_of(std::vec![common::run(Expr_call(
    common::name("Element")?,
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

#[allow(non_snake_case)]
fn Expr_call(callee: common::Expr, args: std::vec::Vec<common::Expr>) -> common::Expr {
  typewright::domain::ts_module::expr::Expr::call(callee, args)
}

#[test]
fn attributes_are_stored_lowercased_read_back_exactly_and_null_when_missing()
-> std::result::Result<(), Failure> {
  // Test: `setAttribute("Data-N", "X")` is read by `getAttribute("data-n")` as "X"; an unset attribute
  // is `null`, not `undefined`.
  // Justification: the shipped listeners compare `getAttribute(...) === 'true'` and test `=== null`.
  let element = common::bind(
    "el",
    common::call(
      common::name("document")?,
      "createElement",
      std::vec![common::text("div")],
    )?,
  )?;
  let set = common::run(common::call(
    common::name("el")?,
    "setAttribute",
    std::vec![common::text("Data-N"), common::text("X")],
  )?);
  let got = common::values(
    std::vec![
      element,
      set,
      common::set_global(
        "present",
        common::call(
          common::name("el")?,
          "getAttribute",
          std::vec![common::text("data-n")]
        )?
      )?,
      common::set_global(
        "upper",
        common::call(
          common::name("el")?,
          "getAttribute",
          std::vec![common::text("DATA-N")]
        )?
      )?,
      common::set_global(
        "missing",
        common::call(
          common::name("el")?,
          "getAttribute",
          std::vec![common::text("nope")]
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
) -> std::result::Result<std::vec::Vec<common::Stmt>, Failure> {
  std::result::Result::Ok(std::vec![
    common::bind(
      "parent",
      common::call(
        common::name("document")?,
        "createElement",
        std::vec![common::text(parent_tag)]
      )?
    )?,
    common::bind(
      "child",
      common::call(
        common::name("document")?,
        "createElement",
        std::vec![common::text(child_tag)]
      )?
    )?,
    common::run(common::call(
      common::name("parent")?,
      "appendChild",
      std::vec![common::name("child")?]
    )?),
  ])
}

#[test]
fn append_child_sets_the_parent_and_returns_the_child() -> std::result::Result<(), Failure> {
  // Test: after `parent.appendChild(child)`, `child.parentNode === parent`, and the call returns `child`.
  // Justification: a script that chains on the return value, or walks `parentNode`, depends on both.
  let mut body = nested("div", "span")?;
  body.push(common::set_global(
    "linked",
    common::same(
      common::dot(common::name("child")?, "parentNode")?,
      common::name("parent")?,
    ),
  )?);
  body.push(common::set_global(
    "returned",
    common::same(
      common::call(
        common::name("parent")?,
        "appendChild",
        std::vec![common::name("child")?],
      )?,
      common::name("child")?,
    ),
  )?);
  std::assert_eq!(
    common::values(body, &["linked", "returned"])?,
    std::vec![yes(), yes()]
  );
  std::result::Result::Ok(())
}

#[test]
fn moving_a_child_removes_it_from_its_old_parent() -> std::result::Result<(), Failure> {
  // Test: a child appended to a second parent is no longer found under the first.
  // Justification: a node has one parent; leaving it under both would make `querySelector` find it twice.
  let mut body = nested("div", "span")?;
  body.push(common::bind(
    "other",
    common::call(
      common::name("document")?,
      "createElement",
      std::vec![common::text("section")],
    )?,
  )?);
  body.push(common::run(common::call(
    common::name("other")?,
    "appendChild",
    std::vec![common::name("child")?],
  )?));
  body.push(common::set_global(
    "under_old",
    common::same(
      common::call(
        common::name("parent")?,
        "querySelector",
        std::vec![common::text("span")],
      )?,
      common::name("child")?,
    ),
  )?);
  body.push(common::set_global(
    "under_new",
    common::same(
      common::call(
        common::name("other")?,
        "querySelector",
        std::vec![common::text("span")],
      )?,
      common::name("child")?,
    ),
  )?);
  std::assert_eq!(
    common::values(body, &["under_old", "under_new"])?,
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
  body.push(common::run(common::call(
    common::name("child")?,
    "appendChild",
    std::vec![common::name("parent")?],
  )?));
  match common::failure_of(body)? {
    typewright_boa::harness_error::HarnessError::ScriptFailed { message, .. } => {
      std::assert!(message.contains("cannot contain itself"), "{message}");
    }
    other => std::panic!("expected ScriptFailed, got {other:?}"),
  }
  std::result::Result::Ok(())
}

/// A page: `<div data-n="FILM"><span><video id=v></video></span></div>`, attached under the body, with
/// the three nodes bound to `scope`, `inner`, `video`.
fn film_page() -> std::result::Result<std::vec::Vec<common::Stmt>, Failure> {
  std::result::Result::Ok(std::vec![
    common::bind(
      "scope",
      common::call(
        common::name("document")?,
        "createElement",
        std::vec![common::text("div")]
      )?
    )?,
    common::run(common::call(
      common::name("scope")?,
      "setAttribute",
      std::vec![common::text("data-n"), common::text("FILM")]
    )?),
    common::bind(
      "inner",
      common::call(
        common::name("document")?,
        "createElement",
        std::vec![common::text("span")]
      )?
    )?,
    common::bind(
      "video",
      common::call(
        common::name("document")?,
        "createElement",
        std::vec![common::text("video")]
      )?
    )?,
    common::run(common::call(
      common::name("inner")?,
      "appendChild",
      std::vec![common::name("video")?]
    )?),
    common::run(common::call(
      common::name("scope")?,
      "appendChild",
      std::vec![common::name("inner")?]
    )?),
    common::run(common::call(
      common::dot(common::name("document")?, "body")?,
      "appendChild",
      std::vec![common::name("scope")?]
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
  let scope_sel = common::text("[data-n=\"FILM\"]");
  body.push(common::set_global(
    "is_scope",
    common::same(
      common::call(common::name("video")?, "closest", std::vec![scope_sel])?,
      common::name("scope")?,
    ),
  )?);
  body.push(common::set_global(
    "is_self",
    common::same(
      common::call(
        common::name("video")?,
        "closest",
        std::vec![common::text("video")],
      )?,
      common::name("video")?,
    ),
  )?);
  body.push(common::set_global(
    "none",
    common::call(
      common::name("video")?,
      "closest",
      std::vec![common::text("[data-n=\"NOPE\"]")],
    )?,
  )?);
  std::assert_eq!(
    common::values(body, &["is_scope", "is_self", "none"])?,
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
  body.push(common::set_global(
    "by_document",
    common::same(
      common::call(
        common::name("document")?,
        "querySelector",
        std::vec![common::text("[data-n=\"FILM\"] video")],
      )?,
      common::name("video")?,
    ),
  )?);
  body.push(common::set_global(
    "root_is_not_a_match",
    common::call(
      common::name("video")?,
      "querySelector",
      std::vec![common::text("video")],
    )?,
  )?);
  body.push(common::set_global(
    "by_scope",
    common::same(
      common::call(
        common::name("scope")?,
        "querySelector",
        std::vec![common::text("video")],
      )?,
      common::name("video")?,
    ),
  )?);
  body.push(common::set_global(
    "scope_not_inside_itself",
    common::call(
      common::name("scope")?,
      "querySelector",
      std::vec![common::text("[data-n=\"FILM\"]")],
    )?,
  )?);
  std::assert_eq!(
    common::values(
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
    common::bind(
      "root",
      common::call(
        common::name("document")?,
        "createElement",
        std::vec![common::text("div")]
      )?
    )?,
    common::bind(
      "first",
      common::call(
        common::name("document")?,
        "createElement",
        std::vec![common::text("p")]
      )?
    )?,
    common::bind(
      "nested",
      common::call(
        common::name("document")?,
        "createElement",
        std::vec![common::text("p")]
      )?
    )?,
    common::bind(
      "second",
      common::call(
        common::name("document")?,
        "createElement",
        std::vec![common::text("p")]
      )?
    )?,
    common::run(common::call(
      common::name("first")?,
      "appendChild",
      std::vec![common::name("nested")?]
    )?),
    common::run(common::call(
      common::name("root")?,
      "appendChild",
      std::vec![common::name("first")?]
    )?),
    common::run(common::call(
      common::name("root")?,
      "appendChild",
      std::vec![common::name("second")?]
    )?),
    common::set_global(
      "is_first",
      common::same(
        common::call(
          common::name("root")?,
          "querySelector",
          std::vec![common::text("p")]
        )?,
        common::name("first")?
      )
    )?,
  ];
  std::assert_eq!(common::values(body, &["is_first"])?, std::vec![yes()]);
  std::result::Result::Ok(())
}

#[test]
fn contains_is_true_for_self_and_descendants_and_false_for_strangers_and_null()
-> std::result::Result<(), Failure> {
  // Test: scope contains itself, the video, and not a detached element; `contains(null)` is false.
  // Justification: the ended listener asks `target.contains(document.activeElement)`, and activeElement
  // can be null.
  let mut body = film_page()?;
  body.push(common::bind(
    "stranger",
    common::call(
      common::name("document")?,
      "createElement",
      std::vec![common::text("div")],
    )?,
  )?);
  body.push(common::set_global(
    "self_",
    common::call(
      common::name("scope")?,
      "contains",
      std::vec![common::name("scope")?],
    )?,
  )?);
  body.push(common::set_global(
    "below",
    common::call(
      common::name("scope")?,
      "contains",
      std::vec![common::name("video")?],
    )?,
  )?);
  body.push(common::set_global(
    "above",
    common::call(
      common::name("video")?,
      "contains",
      std::vec![common::name("scope")?],
    )?,
  )?);
  body.push(common::set_global(
    "stranger_",
    common::call(
      common::name("scope")?,
      "contains",
      std::vec![common::name("stranger")?],
    )?,
  )?);
  body.push(common::set_global(
    "null_",
    common::call(
      common::name("scope")?,
      "contains",
      std::vec![typewright::domain::ts_module::expr::Expr::null()],
    )?,
  )?);
  std::assert_eq!(
    common::values(body, &["self_", "below", "above", "stranger_", "null_"])?,
    std::vec![yes(), yes(), no(), no(), no()]
  );
  std::result::Result::Ok(())
}

#[test]
fn a_selector_outside_the_grammar_throws_a_syntax_error_naming_the_construct()
-> std::result::Result<(), Failure> {
  // Test: `document.querySelector('.cls')` fails the session with "unsupported selector".
  // Justification: a selector the host cannot match must be loud; matching nothing would turn a missing
  // feature into a quiet wrong answer.
  let body = std::vec![common::run(common::call(
    common::name("document")?,
    "querySelector",
    std::vec![common::text(".cls")]
  )?)];
  match common::failure_of(body)? {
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
  let body = std::vec![common::set_global("held", common::name("document")?)?];
  let outcome =
    typewright_boa::run_session::run_session(&common::session(body, std::vec![], &["held"])?);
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
  let doc = || common::name("document");
  let body = std::vec![
    common::set_global(
      "root_is_parent_of_body",
      common::same(
        common::dot(common::dot(doc()?, "body")?, "parentNode")?,
        common::dot(doc()?, "documentElement")?
      )
    )?,
    common::set_global(
      "document_is_parent_of_root",
      common::same(
        common::dot(common::dot(doc()?, "documentElement")?, "parentNode")?,
        doc()?
      )
    )?,
    common::set_global(
      "html_body_matches_body",
      common::same(
        common::call(
          doc()?,
          "querySelector",
          std::vec![common::text("html body")]
        )?,
        common::dot(doc()?, "body")?
      )
    )?,
    common::set_global(
      "nothing_above_html",
      common::call(doc()?, "querySelector", std::vec![common::text("* html")])?
    )?,
    common::set_global(
      "something_above_body",
      common::same(
        common::call(doc()?, "querySelector", std::vec![common::text("* body")])?,
        common::dot(doc()?, "body")?
      )
    )?,
  ];
  std::assert_eq!(
    common::values(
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
    common::bind(
      "root",
      common::call(
        common::name("document")?,
        "createElement",
        std::vec![common::text("div")]
      )?
    )?,
    common::bind(
      "holder",
      common::call(
        common::name("document")?,
        "createElement",
        std::vec![common::text("section")]
      )?
    )?,
    common::bind(
      "first",
      common::call(
        common::name("document")?,
        "createElement",
        std::vec![common::text("p")]
      )?
    )?,
    common::bind(
      "second",
      common::call(
        common::name("document")?,
        "createElement",
        std::vec![common::text("p")]
      )?
    )?,
    common::run(common::call(
      common::name("holder")?,
      "appendChild",
      std::vec![common::name("first")?]
    )?),
    common::run(common::call(
      common::name("holder")?,
      "appendChild",
      std::vec![common::name("second")?]
    )?),
    common::run(common::call(
      common::name("root")?,
      "appendChild",
      std::vec![common::name("holder")?]
    )?),
    common::set_global(
      "is_first",
      common::same(
        common::call(
          common::name("root")?,
          "querySelector",
          std::vec![common::text("p")]
        )?,
        common::name("first")?
      )
    )?,
    common::set_global(
      "is_second",
      common::same(
        common::call(
          common::name("root")?,
          "querySelector",
          std::vec![common::text("p")]
        )?,
        common::name("second")?
      )
    )?,
  ];
  std::assert_eq!(
    common::values(body, &["is_first", "is_second"])?,
    std::vec![yes(), no()]
  );
  std::result::Result::Ok(())
}
