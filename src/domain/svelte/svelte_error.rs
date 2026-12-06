//! `SvelteError`: why a Svelte component could not be built.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(typewright-v1 TW-11 L12): NEW.
//! - 2026-11-18T18:05:00Z @AI(typewright-v1 TW-11, the Svelte content model, on the owner's ruling "Refuse both, Svelte's
//!   rules"): `ElementInTextOnlyElement` and `InvalidPlacement` appended, last; `ReservedAttributeName`'s message
//!   names the URL-list attributes reserved by 8e7fc67.
//! - 2026-11-19T23:40:58Z @AI(typewright-v1, Svelte blocks for a consumer's Layout-by-route): `BlockInTextOnlyElement`,
//!   appended last.
//! - 2026-11-20T02:45:46Z @AI(typewright-v1, Svelte component and render tags for a consumer's Layout-by-route): `InvalidComponentName`,
//!   `RenderOfNonCall`, `SpreadInRender` and `TagInTextOnlyElement`, appended last. The enum's doc says the render tag's two do not name
//!   their candidate.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// A refusal from the Svelte model's constructors. Every one names its candidate, but a render tag's two, whose
/// candidate is an expression the message describes.
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
pub enum SvelteError {
  /// A tag name is not a lowercase HTML element name.
  #[error(
    "tag name {name:?} is not a lowercase HTML element name (a letter, then letters, digits or `-`)"
  )]
  InvalidTagName {
    /// The candidate as given.
    name: std::string::String,
  },
  /// A tag whose content is not ordinary text, or that enters foreign content; not built in this slice.
  #[error(
    "tag {name:?} is refused: its content is not ordinary text (script, style, raw text) or it enters foreign content (svg, math)"
  )]
  RefusedTag {
    /// The tag as given.
    name: std::string::String,
  },
  /// An attribute name is outside the grammar.
  #[error(
    "attribute name {name:?} is not a lowercase HTML attribute name (a letter, then letters, digits or `-`)"
  )]
  InvalidAttributeName {
    /// The candidate as given.
    name: std::string::String,
  },
  /// An attribute name that must be written through a typed variant, or not at all.
  #[error(
    "attribute {name:?} is refused here: an event handler is `Attribute::On`, a URL is `Attribute::Url`, `srcdoc` is raw HTML, and `ping`, `srcset` and `archive` hold a list of URLs, which has no checked type yet"
  )]
  ReservedAttributeName {
    /// The name as given.
    name: std::string::String,
  },
  /// An event name is outside the grammar.
  #[error("event name {name:?} is not a lowercase event name (letters only)")]
  InvalidEventName {
    /// The candidate as given.
    name: std::string::String,
  },
  /// A URL's scheme is not one a link may carry.
  #[error(
    "URL {url:?} has the scheme {scheme:?}: only http, https, mailto, tel and scheme-less URLs are accepted"
  )]
  RefusedUrlScheme {
    /// The URL as given.
    url: std::string::String,
    /// The scheme found, lowercase.
    scheme: std::string::String,
  },
  /// A URL holds a control character.
  #[error("URL {url:?} holds a control character")]
  ControlInUrl {
    /// The URL as given.
    url: std::string::String,
  },
  /// A void element was given children.
  #[error("element `{tag}` is void and cannot have children")]
  ChildrenOfVoidElement {
    /// The tag.
    tag: std::string::String,
  },
  /// An element names the same attribute twice.
  #[error("element `{tag}` names the attribute `{name}` twice")]
  DuplicateAttribute {
    /// The tag.
    tag: std::string::String,
    /// The repeated attribute, as printed.
    name: std::string::String,
  },
  /// A text-only element was given an element child.
  #[error(
    "element `{tag}` holds text and expressions only: a browser reads its content as text, so the child `<{child}>` would not be an element"
  )]
  ElementInTextOnlyElement {
    /// The text-only element's tag.
    tag: std::string::String,
    /// The child element's tag.
    child: std::string::String,
  },
  /// An element stands where the HTML parser would close or move it (Svelte's `node_invalid_placement`).
  #[error(
    "`<{child}>` cannot stand inside `<{container}>`: the HTML parser would repair the nesting, so the printed tree would not be the model's"
  )]
  InvalidPlacement {
    /// The misplaced element's tag.
    child: std::string::String,
    /// The parent or ancestor whose rule refuses it.
    container: std::string::String,
  },
  /// A text-only element was given a block (Svelte's `block_invalid_placement`). Appended last.
  #[error(
    "element `{tag}` holds text and expressions only: Svelte reads its content as text with `{{expr}}` tags and refuses an `{{#if}}` block there"
  )]
  BlockInTextOnlyElement {
    /// The text-only element's tag.
    tag: std::string::String,
  },
  /// A component tag's name does not begin with an ASCII capital letter, so Svelte would read it as an element.
  /// Appended last.
  #[error(
    "component name {name:?} does not begin with an ASCII capital letter: Svelte reads a lowercase tag as an element"
  )]
  InvalidComponentName {
    /// The name as given.
    name: std::string::String,
  },
  /// A render tag's expression is not a call (Svelte's `render_tag_invalid_expression`). Appended last.
  #[error(
    "a render tag renders a call, `{{@render snippet()}}` or `{{@render snippet?.()}}`, and nothing else"
  )]
  RenderOfNonCall,
  /// A render tag's call spreads an argument (Svelte's `render_tag_invalid_spread_argument`). Appended last.
  #[error("a render tag's call cannot spread an argument")]
  SpreadInRender,
  /// A text-only element was given a component tag or a render tag (Svelte's `tag_invalid_placement`). Appended
  /// last.
  #[error(
    "element `{tag}` holds text and expressions only: Svelte reads its content as text with `{{expr}}` tags and refuses a component or `{{@render}}` tag there"
  )]
  TagInTextOnlyElement {
    /// The text-only element's tag.
    tag: std::string::String,
  },
}
