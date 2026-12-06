//! `ARIA_REFLECTED`: the `string | null` properties of lib.dom's `ARIAMixin`, each a view of one content attribute.
//!
//! The list is lib.dom.d.ts's (TypeScript 6.0.3, `interface ARIAMixin`, lines 3240 to 3345), in its order: the 43
//! `aria*` properties typed `string | null`, then `role`. Each reflects the attribute `aria_attribute` names for it,
//! as ARIA's reflection rules define it, and is read and written through the attribute table, so `getAttribute`,
//! `setAttribute`, `removeAttribute` and the selector engine all see it. The eight element-reference properties
//! (`ariaActiveDescendantElement`, typed `Element | null`, and the seven `aria*Elements`, typed
//! `ReadonlyArray<Element> | null`) are not strings and are left out: such a property names elements, not an
//! attribute's text, and the host does not bind it. `className` and `id` are `REFLECTED`'s, which read `""` for an
//! absent attribute; these read `null`.
//!
//! Revision History
//! - 2026-12-01T01:48:46Z @AI(typewright-v1 G4 ARIA state, on the owner's ruling "Generated ARIA properties (Recommended)"): NEW.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// Every `string | null` property of `ARIAMixin`, in lib.dom.d.ts's order.
pub const ARIA_REFLECTED: [&str; 44] = [
  "ariaAtomic",
  "ariaAutoComplete",
  "ariaBrailleLabel",
  "ariaBrailleRoleDescription",
  "ariaBusy",
  "ariaChecked",
  "ariaColCount",
  "ariaColIndex",
  "ariaColIndexText",
  "ariaColSpan",
  "ariaCurrent",
  "ariaDescription",
  "ariaDisabled",
  "ariaExpanded",
  "ariaHasPopup",
  "ariaHidden",
  "ariaInvalid",
  "ariaKeyShortcuts",
  "ariaLabel",
  "ariaLevel",
  "ariaLive",
  "ariaModal",
  "ariaMultiLine",
  "ariaMultiSelectable",
  "ariaOrientation",
  "ariaPlaceholder",
  "ariaPosInSet",
  "ariaPressed",
  "ariaReadOnly",
  "ariaRelevant",
  "ariaRequired",
  "ariaRoleDescription",
  "ariaRowCount",
  "ariaRowIndex",
  "ariaRowIndexText",
  "ariaRowSpan",
  "ariaSelected",
  "ariaSetSize",
  "ariaSort",
  "ariaValueMax",
  "ariaValueMin",
  "ariaValueNow",
  "ariaValueText",
  "role",
];
