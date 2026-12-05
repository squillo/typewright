//! `Insertable`: a concrete element marker whose built element may be inserted into a parent that admits elements
//! (Scott's ruling "Typed content model (Recommended)"). A closed list (`insertable_elements`), compiled with
//! `dom-html`.
//!
//! Admitted: `div`, `span`, `p`, `h1`–`h6`, `label`, `li`, `ul`, `ol`, `input`, `br`, `hr`, `fieldset`,
//! `legend`, `meter`, `progress`, `time`, `data`, `option`, `select`, `textarea`, `table`, `caption`, `tr`,
//! `td`, `th`, `thead`, `tbody`, `tfoot`. None of them runs code, loads a document or navigates by being
//! inserted. Every other element is refused: `script`, `style` and `pre` (`RawText`), `iframe`, `object`,
//! `embed`, `frame`, `frameset`, `base`, `link`, `meta`, `template`, `a`, `area`, `form`, `button`, `img`,
//! `audio`, `canvas`, `map`, `ins`, `del`, `slot`, `source`, `track`, `param`, `picture`, `head`, `html`,
//! `body`, `title`, `dialog`, `details`, `marquee`, `font`, `menu`, `dir`, `dl`, `optgroup`, `output`,
//! `blockquote`, `q`, `col`, `colgroup`, `datalist`, every SVG and MathML element, and every tag whose marker has
//! no content model (`HTMLElement`, `HTMLUnknownElement`).
//!
//! Sealed: its supertrait `ContentModel` is sealed.
//!
//! Revision History
//! - 2026-12-05T04:10:10Z @AI(PRD-875-EXT 15-r3-elements, on Scott's ruling "Typed content model (Recommended)" and the consumer's request for element insertion): NEW.

/// A concrete element marker whose built element a parent that admits elements may hold.
pub trait Insertable: crate::rust::content_model::ContentModel {}
