//! `SvelteError`: why a Svelte component could not be built.
//!
//! Revision History
//! - 2026-11-17T16:00:00Z @AI(PRD-875-EXT TW-11 L12): NEW.

/// A refusal from the Svelte model's constructors. Every one names its candidate.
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
    "attribute {name:?} is refused here: an event handler is `Attribute::On`, a URL is `Attribute::Url`, and `srcdoc` is raw HTML"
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
}
