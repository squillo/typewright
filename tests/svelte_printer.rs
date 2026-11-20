//! The Svelte printer's security cells (PRD-875-EXT TW-11 L12; the security lane's five-point floor).
//!
//! Each test builds a component through the PUBLIC model only and pins the printed bytes, or pins the
//! refusal. The cells:
//! - a label holding a script close tag is inert in text, in an attribute and in the instance script;
//! - an attribute value holding a quote cannot open a new attribute;
//! - an `href` of `javascript:alert(1)` is refused;
//! - there is no way to build `{@html ...}`: the model has no raw-HTML node, and text that spells it is
//!   encoded.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(PRD-875-EXT TW-11 L12): NEW.
//! - 2026-11-18T16:48:00Z @AI(PRD-875-EXT TW-11, Svelte URL attributes, on Scott's ruling "Type single, refuse
//!   lists"): `every_single_url_attribute_prints_its_checked_value_and_none_is_plain_text`.
//! - 2026-11-19T15:56:14Z @AI(PRD-875-EXT, the Rust front end, on Scott's ruling "Trace its serde impl"): the `serde-trace` feature's two crates marked, present only on an `--all-features` leg.
//! - 2026-11-19T23:16:55Z @AI(PRD-875-EXT, Svelte imports, on Scott's ruling "Typed imports field"): the component built here gains `imports: Vec::new()`. No expected value changed.
//! - 2026-11-19T23:40:58Z @AI(PRD-875-EXT, Svelte blocks for Nimble's Layout-by-route): `Node::If` read into the variant match of `there_is_no_node_that_prints_raw_html` (a block prints `{#if`, `{:else`, `{/if}` and never `@`; its own cell is in `printer_digest`). No expected value changed.
//! - 2026-11-20T02:45:46Z @AI(PRD-875-EXT, Svelte component and render tags for Nimble's Layout-by-route): `Node::Component` and `Node::Render` read into the same match. A render tag prints `{@render`, which is not `{@html`: it renders a snippet built from the model, never a string as markup. The nodes this test prints are unchanged, so its `@` check still holds for them. No expected value changed.

// The crate's other dependencies are not exercised here; the house marker keeps
// `unused_crate_dependencies` (workspace `warn`) quiet for this test target.
extern crate hexser as _;
extern crate proptest as _;
extern crate serde_json as _;
extern crate squillo_neutrality_guard as _;
extern crate thiserror as _;
extern crate trybuild as _;
extern crate unicode_ident as _;
extern crate unicode_normalization as _;
// Present only when the optional parse-only `syntax` feature is on (an `--all-features` leg).
#[cfg(feature = "syntax")]
extern crate boa_ast as _;
#[cfg(feature = "syntax")]
extern crate boa_interner as _;
#[cfg(feature = "syntax")]
extern crate boa_parser as _;
// Present only when the optional `serde-trace` feature is on (an `--all-features` leg).
#[cfg(feature = "serde-trace")]
extern crate serde as _;
#[cfg(feature = "serde-trace")]
extern crate serde_reflection as _;

type Failure = std::boxed::Box<dyn std::error::Error>;
type Expr = typewright::domain::ts_module::expr::Expr;
type Stmt = typewright::domain::ts_module::stmt::Stmt;
type Node = typewright::domain::svelte::node::Node;
type Attribute = typewright::domain::svelte::attribute::Attribute;
type Refusal = typewright::domain::svelte::svelte_error::SvelteError;

/// The text a script close tag, a quote, an expression and a raw-HTML tag would need to break out.
const HOSTILE: &str = "</script><img src=x onerror=alert(1)>\" onclick=\"x {@html y}";

/// A checked name as an expression.
fn name(text: &str) -> Result<Expr, Failure> {
  Ok(Expr::ident(
    typewright::domain::js_literal::js_ident::JsIdent::new(text)?,
  ))
}

/// `<tag attributes>children</tag>`.
fn element(tag: &str, attributes: Vec<Attribute>, children: Vec<Node>) -> Result<Node, Failure> {
  Ok(Node::Element(
    typewright::domain::svelte::element::Element::new(
      typewright::domain::svelte::tag_name::TagName::new(tag)?,
      attributes,
      children,
    )?,
  ))
}

/// The component printed with its script in `projection`.
fn printed(
  script: Vec<Stmt>,
  markup: Vec<Node>,
  projection: typewright::domain::ts_module::projection::Projection,
) -> String {
  typewright::domain::svelte::print_component::print_component(
    &typewright::domain::svelte::component::SvelteComponent {
      script,
      markup,
      imports: Vec::new(),
    },
    projection,
  )
}

const JS: typewright::domain::ts_module::projection::Projection =
  typewright::domain::ts_module::projection::Projection::JavaScript;
const TS: typewright::domain::ts_module::projection::Projection =
  typewright::domain::ts_module::projection::Projection::TypeScript;

#[test]
fn a_component_prints_its_script_then_its_markup_byte_for_byte() -> Result<(), Failure> {
  // Test: a typed `const`, a paragraph with a class, text, an expression, a link and a button with a
  // handler print the pinned bytes; the annotation appears in the TypeScript script only, and the markup is
  // the same in both.
  // Justification: the printer is deterministic and the script is the TypeScript printer's own output, so
  // the only difference between the projections is the erased annotation and the `lang` attribute.
  let script = || -> Result<Vec<Stmt>, Failure> {
    Ok(vec![Stmt::Const {
      binding: typewright::domain::ts_module::binding::Binding::typed(
        typewright::domain::js_literal::js_ident::JsIdent::new("count")?,
        typewright::domain::ts_module::types::TsType::Number,
      ),
      init: Expr::number(1.0),
    }])
  };
  let markup = || -> Result<Vec<Node>, Failure> {
    Ok(vec![element(
      "p",
      vec![Attribute::Text {
        name: typewright::domain::svelte::attribute_name::AttributeName::new("class")?,
        value: "note".to_string(),
      }],
      vec![
        Node::Text("Count: ".to_string()),
        Node::Expression(name("count")?),
        element(
          "a",
          vec![Attribute::Url {
            name: typewright::domain::svelte::url_attribute::UrlAttribute::Href,
            value: typewright::domain::svelte::url_value::UrlValue::new("/docs?a=1&b=2")?,
          }],
          vec![Node::Text("docs".to_string())],
        )?,
        element("br", vec![], vec![])?,
        element(
          "button",
          vec![
            Attribute::On {
              event: typewright::domain::svelte::event_name::EventName::new("click")?,
              handler: typewright::domain::ts_module::reference::Reference::name(
                typewright::domain::js_literal::js_ident::JsIdent::new("save")?,
              ),
            },
            Attribute::Dynamic {
              name: typewright::domain::svelte::attribute_name::AttributeName::new("disabled")?,
              value: Expr::logical_not(name("ready")?),
            },
          ],
          vec![Node::Text("Save".to_string())],
        )?,
      ],
    )?])
  };
  let body = "<p class=\"note\">Count: {count}<a href=\"/docs?a=1&amp;b=2\">docs</a><br><button onclick={save} disabled={!ready}>Save</button></p>\n";
  std::assert_eq!(
    printed(script()?, markup()?, TS),
    [
      "<script lang=\"ts\">\n  const count: number = 1;\n</script>\n",
      body
    ]
    .concat()
  );
  std::assert_eq!(
    printed(script()?, markup()?, JS),
    ["<script>\n  const count = 1;\n</script>\n", body].concat()
  );
  std::assert_eq!(printed(vec![], markup()?, JS), body);
  Ok(())
}

#[test]
fn a_hostile_label_is_inert_in_text_in_an_attribute_and_in_the_script() -> Result<(), Failure> {
  // Test: the same hostile label as a text node, as an attribute value and as a string in the instance
  // script prints the pinned bytes; the markup holds no `<`, `>`, quote or brace from the label, the printed
  // file holds exactly one `</script>` (the script element's own), and the attribute's value stays ONE value.
  // Justification: security's first two cells. A raw `</script>` in the script would end the element early; a
  // raw quote in the attribute would open a second attribute; a raw `{@html` would be executed by Svelte.
  let script = vec![Stmt::Const {
    binding: typewright::domain::ts_module::binding::Binding::untyped(
      typewright::domain::js_literal::js_ident::JsIdent::new("label")?,
    ),
    init: Expr::string(HOSTILE),
  }];
  let markup = vec![element(
    "p",
    vec![Attribute::Text {
      name: typewright::domain::svelte::attribute_name::AttributeName::new("title")?,
      value: HOSTILE.to_string(),
    }],
    vec![Node::Text(HOSTILE.to_string())],
  )?];
  let encoded =
    "&lt;/script&gt;&lt;img src=x onerror=alert(1)&gt;&quot; onclick=&quot;x &#123;@html y&#125;";
  let file = printed(script, markup, JS);
  std::assert_eq!(
    file,
    [
      "<script>\n  const label = '\\u003c/script><img src=x onerror=alert(1)>\" onclick=\"x {@html y}';\n</script>\n",
      "<p title=\"",
      encoded,
      "\">",
      encoded,
      "</p>\n",
    ]
    .concat()
  );
  std::assert_eq!(
    file.to_ascii_lowercase().matches("</script").count(),
    1,
    "{file}"
  );
  let markup_only = file.split("</script>\n").nth(1).unwrap_or("");
  std::assert_eq!(markup_only.matches('"').count(), 2, "{markup_only}");
  std::assert!(!markup_only.contains("{@html"), "{markup_only}");
  std::assert!(!markup_only.contains("onclick=\""), "{markup_only}");
  Ok(())
}

#[test]
fn a_url_that_could_run_script_is_refused_and_a_url_cannot_be_written_as_plain_text() {
  // Test: `javascript:alert(1)` and `data:` URLs are refused by `UrlValue`; `href`, `src`, `action`,
  // `formaction`, `srcdoc` and every `on...` name are refused as plain attribute names.
  // Justification: security's third cell, and its other half: if `href` could be a text or computed
  // attribute, the URL check could be walked around.
  for url in [
    "javascript:alert(1)",
    " JavaScript:alert(1)",
    "data:text/html,<script>x</script>",
  ] {
    std::assert!(
      std::matches!(
        typewright::domain::svelte::url_value::UrlValue::new(url),
        Err(Refusal::RefusedUrlScheme { .. })
      ),
      "{url}"
    );
  }
  for reserved in [
    "href",
    "src",
    "action",
    "formaction",
    "srcdoc",
    "onclick",
    "onerror",
  ] {
    std::assert_eq!(
      typewright::domain::svelte::attribute_name::AttributeName::new(reserved),
      Err(Refusal::ReservedAttributeName {
        name: reserved.to_string()
      })
    );
  }
}

#[test]
fn names_outside_the_grammar_and_dangerous_tags_are_refused() {
  // Test: a tag, attribute or event name holding a space, a quote, `>`, `=` or `:` is refused, and so are the
  // tags `script`, `style`, `svg` and `math`.
  // Justification: a name is printed bare, so one bad character would let it end the tag or carry a second
  // attribute; and inside those four elements the markup encoder's escapes do not hold.
  for bad in ["a b", "a\"", "a>", "a=b", "x:y", ""] {
    std::assert!(
      typewright::domain::svelte::tag_name::TagName::new(bad).is_err(),
      "tag {bad:?}"
    );
    std::assert!(
      typewright::domain::svelte::attribute_name::AttributeName::new(bad).is_err(),
      "attribute {bad:?}"
    );
    std::assert!(
      typewright::domain::svelte::event_name::EventName::new(bad).is_err(),
      "event {bad:?}"
    );
  }
  for tag in ["script", "style", "svg", "math"] {
    std::assert_eq!(
      typewright::domain::svelte::tag_name::TagName::new(tag),
      Err(Refusal::RefusedTag {
        name: tag.to_string()
      })
    );
  }
}

#[test]
fn there_is_no_node_that_prints_raw_html() -> Result<(), Failure> {
  // Test: every `Node` variant is matched here by name, so adding one breaks this test until it is read; and
  // an expression node whose value is markup text prints as a JavaScript string inside `{ }`, never as `{@html`.
  // Justification: security's fourth cell. Svelte inserts `{expr}` as text; only `{@html expr}` inserts markup,
  // and the printer writes `@` only in a render tag's `{@render`, which renders a snippet, never a string.
  let nodes = vec![
    Node::Text("<b>x</b>".to_string()),
    Node::Expression(Expr::string("<b>x</b>")),
    element("span", vec![], vec![])?,
  ];
  for node in &nodes {
    match node {
      Node::Element(_)
      | Node::Text(_)
      | Node::Expression(_)
      | Node::If(_)
      | Node::Component(_)
      | Node::Render(_) => {}
    }
  }
  let file = printed(vec![], nodes, JS);
  std::assert_eq!(file, "&lt;b&gt;x&lt;/b&gt;{'<b>x</b>'}<span></span>\n");
  std::assert!(!file.contains('@'), "{file}");
  Ok(())
}

#[test]
fn every_single_url_attribute_prints_its_checked_value_and_none_is_plain_text()
-> Result<(), Failure> {
  // Test: a `video` with a `poster` and a `blockquote` with a `cite`, each a `UrlValue`, print as `poster="..."`
  // and `cite="..."` with the value markup-encoded; `javascript:` is refused for either; and every one of the
  // eleven URL names, and the URL-list names `ping`, `srcset` and `archive`, is refused as a plain attribute name.
  // Justification: the seven names added to the floor's four each carry a URL a browser fetches or follows;
  // written as text they would skip the scheme check, and a URL list has no check yet.
  let markup = vec![
    element(
      "video",
      vec![Attribute::Url {
        name: typewright::domain::svelte::url_attribute::UrlAttribute::Poster,
        value: typewright::domain::svelte::url_value::UrlValue::new("/a.png?w=1&h=2")?,
      }],
      vec![],
    )?,
    element(
      "blockquote",
      vec![Attribute::Url {
        name: typewright::domain::svelte::url_attribute::UrlAttribute::Cite,
        value: typewright::domain::svelte::url_value::UrlValue::new("https://example.com/q")?,
      }],
      vec![Node::Text("q".to_string())],
    )?,
  ];
  std::assert_eq!(
    printed(vec![], markup, JS),
    "<video poster=\"/a.png?w=1&amp;h=2\"></video><blockquote cite=\"https://example.com/q\">q</blockquote>\n"
  );
  std::assert!(std::matches!(
    typewright::domain::svelte::url_value::UrlValue::new("javascript:alert(1)"),
    Err(Refusal::RefusedUrlScheme { .. })
  ));
  let url_names = typewright::domain::svelte::url_attribute::UrlAttribute::all()
    .map(typewright::domain::svelte::url_attribute::UrlAttribute::as_str);
  std::assert_eq!(url_names.len(), 11);
  for reserved in url_names.iter().chain(["ping", "srcset", "archive"].iter()) {
    std::assert_eq!(
      typewright::domain::svelte::attribute_name::AttributeName::new(reserved),
      Err(Refusal::ReservedAttributeName {
        name: reserved.to_string()
      }),
      "{reserved}"
    );
  }
  Ok(())
}
