//! `host_member`: the names of the host members that example pages and the typed layer call.
//!
//! Each spelling lives HERE, once, as a `const`. A builder or an example that needs the member
//! writes the const and never the string, so the typed layer's `addEventListener` call and the
//! kit's `listen` read the same value and cannot drift apart. Event names are not here: each event
//! type owns its name (`typed::event_key::EventKey::NAME`, e.g. `Click`).
//!
//! The members are grouped: the page and its elements, the window, CSS and observers, geometry and
//! animation, the `chrome` extension API, the language built-ins and the array methods. A spelling
//! that several owners share (`get`, `set`, `hidden`, `documentId`) is ONE const named by the
//! operation; the owner is named by the receiver (for the DOM, `DomInterface`), never by a second
//! const. `eval` is withheld on purpose: a code-execution member is not production API.
//!
//! Revision History
//! - 2026-11-06T01:05:04Z @AI(typewright-v1 D0): NEW. The string literals `"addEventListener"`, `"getElementById"`, `"fetch"`, `"setTimeout"` and `"clearTimeout"` were spelled at call sites in the examples and the typed layer; they are consts now.
//! - 2026-11-08T20:48:07Z @AI(typewright-v1 W6 landing lane A): 85 new member consts (90 in all) in six groups: page and elements, window/CSS/observers, geometry and animation, chrome extension, language built-ins, array methods. Shared spellings are one const each; `eval` is withheld; tests pin every spelling, the model's acceptance, the identifier subset, uniqueness, group coverage and the HTML sink list.
//! - 2026-11-08T22:55:00Z @AI(typewright-v1 W6 addendum to 207189): 4 member consts appended LAST (`getOwnPropertyDescriptor`, `value`, `WeakMap`, `getPrototypeOf`), 94 in all, into the language built-ins group; `WeakMap` joins the identifier subset (15). One const per spelling: none of the four existed.
//! - 2026-11-09T01:26:41Z @AI(typewright-v1 W6 verify L3): comment only. A section comment before the four consts appended LAST says they are language built-ins (the test group that lists them), not array methods.
//! - 2026-11-20T05:03:01Z @AI(typewright-v1 TW-10 E2, the capability audit, on the owner's rulings "Root and chain", "Typed crossing marker", "Stmt marker too" and "Port + two adapters"): `BROWSER`, the WebExtensions namespace, appended LAST (95 in all), in the extension group beside `CHROME`.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 TW-7 security landing, on the owner's ruling "One reductive landing first"): `no_member_is_an_html_sink_name` reads `html_sink_names::HTML_SINK_NAMES` (eleven names) in place of the deleted `HtmlSinkApi::member_names` (five); its assertion is unchanged.
//! - 2026-11-27T21:17:15Z @AI(typewright-v1 security landing SEC-8, on the owner's ruling "One reductive landing first"): `SELF` and `WINDOW`, the global object's own names, appended LAST (97 in all), in the window group; both join the identifier subset (18).
//! - 2026-11-27T21:59:08Z @AI(typewright-v1 security landing SEC-8, on the owner's ruling "Add all three"): `FRAMES`, `PARENT` and `OPENER`, the names of a window's frames, the window that holds it and the window that opened it, appended LAST (100 in all), in the window group; all three join the identifier subset (21).
//! - 2026-11-28T22:17:00Z @AI(typewright-v1 TW-10 E1, on the owner's ruling "Four environments"): the capability table supplies the test population. Independent spelling pins cover it, and every member must resolve to its listed capability.
//! - 2026-12-04T03:24:23Z @AI(typewright-v1 12-interval, on the owner's ruling "Later slice, IntervalId (Recommended)"): Name the two interval globals.
//! - 2026-12-05T01:48:55Z @AI(typewright-v1 14-stc-consumer, on the owner's rulings "write all ts and js with typewright via rust" and "Full migration, popup first"): 24 member consts appended LAST (126 in all): the `chrome` extension API an extension page calls (R1, 14, reusing `GET`, `SET` and `REMOVE`; `local` is kept out, since a free `local` is an ordinary name), `insertBefore` (R3) and nine language built-ins (R4); spelling pins and an identifier test for the three new class globals.
//! - 2026-12-06T19:05:55Z @AI(typewright-v1 PROD scrub, on the owner's ruling "Neutralize, keep history (Recommended)"): internal names and references in this file neutralized for the public release; no code changed.

/// `target.addEventListener(event, listener, capture)`: registers a listener on an event target.
pub const ADD_EVENT_LISTENER: &str = "addEventListener";

/// `document.getElementById(id)`: the element with that id, or `null`.
pub const GET_ELEMENT_BY_ID: &str = "getElementById";

/// The global `fetch(url)`: starts a network request and returns a promise of the response.
pub const FETCH: &str = "fetch";

/// The global `setTimeout(callback, milliseconds)`: schedules a callback and returns its timer.
pub const SET_TIMEOUT: &str = "setTimeout";

/// The global `clearTimeout(timer)`: cancels a scheduled callback.
pub const CLEAR_TIMEOUT: &str = "clearTimeout";

// The page and its elements.

/// `document.activeElement`: the element that has focus, or `null`.
pub const ACTIVE_ELEMENT: &str = "activeElement";

/// `parent.appendChild(node)`: adds a node as the last child of a parent and returns it.
pub const APPEND_CHILD: &str = "appendChild";

/// `element.attachShadow(init)`: attaches a shadow root to an element and returns it.
pub const ATTACH_SHADOW: &str = "attachShadow";

/// `document.body`: the document's `<body>` element.
pub const BODY: &str = "body";

/// `element.click()`: the METHOD that simulates a click on an element.
/// It is not the event: event names live on the event types (`EventKey::NAME`, e.g. `Click`).
pub const CLICK: &str = "click";

/// `document.createElement(tag)`: makes a new element with that tag name.
pub const CREATE_ELEMENT: &str = "createElement";

/// The global `document`: the page's `Document`.
pub const DOCUMENT: &str = "document";

/// `document.documentElement`: the root `<html>` element.
pub const DOCUMENT_ELEMENT: &str = "documentElement";

/// `element.focus()`: moves keyboard focus to an element.
pub const FOCUS: &str = "focus";

/// `element.getAttribute(name)`: the attribute's value, or `null`.
pub const GET_ATTRIBUTE: &str = "getAttribute";

/// `hidden`: the `Document.hidden` property (is the page hidden) and the `HTMLElement.hidden`
/// property (is the element hidden). One spelling, one const: the owner is carried by
/// `DomInterface`, not by the const.
pub const HIDDEN: &str = "hidden";

/// `element.hidePopover()`: closes an element that is shown as a popover.
pub const HIDE_POPOVER: &str = "hidePopover";

/// `element.innerText`: the element's rendered text, plain text and so not an HTML sink.
pub const INNER_TEXT: &str = "innerText";

/// `node.isConnected`: whether the node is in a document.
pub const IS_CONNECTED: &str = "isConnected";

/// `element.lang`: the element's language code, e.g. `en`.
pub const LANG: &str = "lang";

/// `element.remove()`: takes an element out of its parent.
pub const REMOVE: &str = "remove";

/// `parent.replaceChildren(...nodes)`: replaces all of a parent's children with the given nodes.
pub const REPLACE_CHILDREN: &str = "replaceChildren";

/// `element.setAttribute(name, value)`: sets an attribute on an element.
pub const SET_ATTRIBUTE: &str = "setAttribute";

/// `element.showPopover()`: shows an element as a popover.
pub const SHOW_POPOVER: &str = "showPopover";

/// `element.style`: the element's inline style declaration.
pub const STYLE: &str = "style";

/// `node.textContent`: the node's text, read or set as plain text.
pub const TEXT_CONTENT: &str = "textContent";

/// `mode`: the `ShadowRootInit` key (`open` or `closed`) that `attachShadow` takes.
pub const SHADOW_INIT_MODE: &str = "mode";

// The window, CSS and observers.

/// `style.getPropertyValue(name)`: the value of a CSS property on a style declaration.
pub const GET_PROPERTY_VALUE: &str = "getPropertyValue";

/// `style.setProperty(name, value)`: sets a CSS property on a style declaration.
pub const SET_PROPERTY: &str = "setProperty";

/// The global `globalThis`: the global object.
pub const GLOBAL_THIS: &str = "globalThis";

/// The global `location`: the page's `Location` object.
pub const LOCATION: &str = "location";

/// `location.origin`: the page's origin (scheme, host and port).
pub const LOCATION_ORIGIN: &str = "origin";

/// The global `matchMedia(query)`: evaluates a media query and returns a `MediaQueryList`.
pub const MATCH_MEDIA: &str = "matchMedia";

/// `mediaQueryList.matches`: whether the media query currently matches.
pub const MEDIA_MATCHES: &str = "matches";

/// The global `MutationObserver`: the class that reports changes to a DOM tree.
pub const MUTATION_OBSERVER: &str = "MutationObserver";

/// `observer.observe(target, options)`: starts a `MutationObserver` on a target.
pub const OBSERVE: &str = "observe";

/// `childList`: the `MutationObserver` option that reports children added or removed.
pub const OBSERVER_CHILD_LIST: &str = "childList";

/// `subtree`: the `MutationObserver` option that extends the watch to every descendant.
pub const OBSERVER_SUBTREE: &str = "subtree";

/// The global `requestAnimationFrame(callback)`: runs a callback before the next repaint.
pub const REQUEST_ANIMATION_FRAME: &str = "requestAnimationFrame";

/// `target.postMessage(message)`: sends a message to a window, a worker or an extension port.
pub const POST_MESSAGE: &str = "postMessage";

// Geometry, scrolling and animation.

/// `element.animate(keyframes, options)`: starts a Web Animation and returns its `Animation`.
pub const ANIMATE: &str = "animate";

/// `animation.finished`: the promise that settles when an animation ends.
pub const ANIMATION_FINISHED: &str = "finished";

/// `offset`: the keyframe key (0 to 1) that places a keyframe along the animation.
pub const KEYFRAME_OFFSET: &str = "offset";

/// `element.getBoundingClientRect()`: the element's box in viewport coordinates.
pub const GET_BOUNDING_CLIENT_RECT: &str = "getBoundingClientRect";

/// `rect.bottom`: the bottom edge of a `DOMRect`.
pub const RECT_BOTTOM: &str = "bottom";

/// `rect.height`: the height of a `DOMRect`.
pub const RECT_HEIGHT: &str = "height";

/// `rect.top`: the top edge of a `DOMRect`.
pub const RECT_TOP: &str = "top";

/// `rect.width`: the width of a `DOMRect`.
pub const RECT_WIDTH: &str = "width";

/// `rect.x`: the left coordinate of a `DOMRect`.
pub const RECT_X: &str = "x";

/// `rect.y`: the top coordinate of a `DOMRect`.
pub const RECT_Y: &str = "y";

/// `behavior`: the `scrollIntoView` option that picks smooth or instant scrolling.
pub const SCROLL_BEHAVIOR: &str = "behavior";

/// `block`: the `scrollIntoView` option that picks the vertical alignment.
pub const SCROLL_BLOCK: &str = "block";

/// `element.scrollIntoView(options)`: scrolls an element into the visible area.
pub const SCROLL_INTO_VIEW: &str = "scrollIntoView";

// The `chrome` extension API (`chrome.scripting` and `chrome.runtime`).

/// The global `chrome`: the extension API namespace inside a browser extension.
pub const CHROME: &str = "chrome";

/// `chrome.scripting.executeScript(injection)`: runs a function in a tab and resolves to results.
pub const EXECUTE_SCRIPT: &str = "executeScript";

/// `chrome.scripting`: the extension API namespace that injects scripts into pages.
pub const SCRIPTING: &str = "scripting";

/// `args`: the `ScriptInjection` key that holds the arguments passed to the injected function.
pub const INJECTION_ARGS: &str = "args";

/// `documentId`: the id of a document. ONE spelling, two owners, ONE const named by the operation:
/// `chrome.scripting` `InjectionResult.documentId` and `chrome.runtime` `MessageSender.documentId`.
pub const DOCUMENT_ID: &str = "documentId";

/// `documentIds`: the `InjectionTarget` key that lists the documents to inject into.
pub const INJECTION_DOCUMENT_IDS: &str = "documentIds";

/// `func`: the `ScriptInjection` key that holds the function to inject.
pub const INJECTION_FUNC: &str = "func";

/// `result`: the `InjectionResult` key that holds the value the injected function returned.
pub const INJECTION_RESULT: &str = "result";

/// `tabId`: the `InjectionTarget` key that names the tab to inject into.
pub const INJECTION_TAB_ID: &str = "tabId";

/// `target`: the `ScriptInjection` key that says where to inject.
pub const INJECTION_TARGET: &str = "target";

/// `port.sender`: the `MessageSender` of the other end of a `chrome.runtime.Port`.
pub const PORT_SENDER: &str = "sender";

// Language built-ins: JSON, collections, reflection, promises and strings.

/// The global `JSON`: the JSON namespace object.
pub const JSON: &str = "JSON";

/// `JSON.parse(text)`: turns JSON text into a value.
pub const JSON_PARSE: &str = "parse";

/// `JSON.stringify(value)`: turns a value into JSON text.
pub const JSON_STRINGIFY: &str = "stringify";

/// The global `Map`: the key-value collection class.
pub const MAP: &str = "Map";

/// `map.delete(key)`: removes a key from a `Map`. `delete` is a reserved word, so this is a member
/// name only and never an identifier.
pub const MAP_DELETE: &str = "delete";

/// `get`: ONE spelling, three owners, ONE const named by the operation: `Map.prototype.get(key)`,
/// `Reflect.get(target, key)` and the `get` trap of a `Proxy` handler.
pub const GET: &str = "get";

/// `set`: ONE spelling, two owners, ONE const named by the operation:
/// `Map.prototype.set(key, value)` and `Reflect.set(target, key, value)`.
pub const SET: &str = "set";

/// The global `Object`: the base object class and its static helpers.
pub const OBJECT: &str = "Object";

/// `Object.create(prototype)`: makes an object with that prototype.
pub const OBJECT_CREATE: &str = "create";

/// `Object.keys(object)`: the object's own enumerable property names.
pub const OBJECT_KEYS: &str = "keys";

/// The global `Promise`: the class of asynchronous results.
pub const PROMISE: &str = "Promise";

/// `Promise.reject(reason)`: a promise already rejected with that reason.
pub const PROMISE_REJECT: &str = "reject";

/// `Promise.resolve(value)`: a promise already resolved with that value.
pub const PROMISE_RESOLVE: &str = "resolve";

/// `promise.then(onFulfilled, onRejected)`: registers handlers on a promise.
pub const PROMISE_THEN: &str = "then";

/// The global `Proxy`: the class that wraps an object with handler traps.
pub const PROXY: &str = "Proxy";

/// `construct`: the `Proxy` handler trap that intercepts `new` on the wrapped target.
pub const PROXY_CONSTRUCT: &str = "construct";

/// The global `Reflect`: the namespace of the object-operation functions.
pub const REFLECT: &str = "Reflect";

/// `Reflect.apply(function, this, args)`: calls a function with a given receiver and arguments.
pub const REFLECT_APPLY: &str = "apply";

/// `Reflect.deleteProperty(target, key)`: deletes a property and reports whether it was deleted.
pub const REFLECT_DELETE_PROPERTY: &str = "deleteProperty";

/// `Reflect.has(target, key)`: the `in` operator as a function.
pub const REFLECT_HAS: &str = "has";

/// The global `String`: the string class and its static helpers.
pub const STRING: &str = "String";

// Array methods.

/// `array.indexOf(item)`: the index of the first match, or `-1`.
pub const ARRAY_INDEX_OF: &str = "indexOf";

/// `array.map(callback)`: a new array of the callback's results.
pub const ARRAY_MAP: &str = "map";

/// `array.push(item)`: appends an item and returns the new length.
pub const ARRAY_PUSH: &str = "push";

/// `array.splice(start, deleteCount)`: removes elements in place and returns them.
pub const ARRAY_SPLICE: &str = "splice";

/// `collection.forEach(callback)`: calls a callback once per element.
pub const FOR_EACH: &str = "forEach";

// Language built-ins appended LAST (the `language_built_ins` group of the test tables): the next four consts are not array methods; they follow the array methods only because they were appended after them, so no earlier const moved.

/// `Reflect.getOwnPropertyDescriptor(target, key)`: reads a property's descriptor object.
pub const REFLECT_GET_OWN_PROPERTY_DESCRIPTOR: &str = "getOwnPropertyDescriptor";

/// `descriptor.value`: the value field of a property descriptor.
pub const DESCRIPTOR_VALUE: &str = "value";

/// The global `WeakMap`: a map whose keys are held weakly.
pub const WEAK_MAP: &str = "WeakMap";

/// `Reflect.getPrototypeOf(target)`: reads an object's prototype.
pub const REFLECT_GET_PROTOTYPE_OF: &str = "getPrototypeOf";

/// The global `browser`: the WebExtensions API namespace (Firefox, Safari) inside a browser extension, where a
/// Chromium browser spells it `chrome`. Appended last.
pub const BROWSER: &str = "browser";

/// The global `self`: the global object by the name every environment gives it, the window in a page and the
/// worker's global scope in a worker. Appended last.
pub const SELF: &str = "self";

/// The global `window`: the global object of a page or a content script; a worker has none. Appended last.
pub const WINDOW: &str = "window";

/// The global `frames`: the window itself, read as the list of its frames, so `frames[0]` is the first frame's
/// window; a worker has none. Appended last.
pub const FRAMES: &str = "frames";

/// The global `parent`: the window of the frame that holds this one, or this window where none does; a worker has
/// none. Appended last.
pub const PARENT: &str = "parent";

/// The global `opener`: the window that opened this one, or `null`; a worker has none. Appended last.
pub const OPENER: &str = "opener";

/// The repeating timer global.
pub const SET_INTERVAL: &str = "setInterval";

/// The global that cancels a repeating timer.
pub const CLEAR_INTERVAL: &str = "clearInterval";

// The `chrome` extension API an extension page calls, appended LAST: `chrome.runtime`, a port's events,
// `chrome.storage.local`, `chrome.permissions` and the registered content scripts of `chrome.scripting`. A spelling
// another owner shares (`get`, `set`, `remove`, `contains`) is the one const of that spelling, as `get` is.

/// `chrome.runtime`: the extension API namespace for the extension's own package, its manifest and its ports.
pub const RUNTIME: &str = "runtime";

/// `chrome.runtime.getURL(path)`: the full URL of a file inside the extension's package.
pub const GET_URL: &str = "getURL";

/// `chrome.runtime.getManifest()`: the extension's parsed manifest.
pub const GET_MANIFEST: &str = "getManifest";

/// `chrome.runtime.connect(info)`: opens a long-lived `Port` to another part of the extension.
pub const CONNECT: &str = "connect";

/// `chrome.runtime.lastError`: the error of the last extension API callback, or `undefined`.
pub const LAST_ERROR: &str = "lastError";

/// `port.onMessage`: the event a `chrome.runtime.Port` fires for each message from the other end.
pub const ON_MESSAGE: &str = "onMessage";

/// `port.onDisconnect`: the event a `chrome.runtime.Port` fires when the other end goes away.
pub const ON_DISCONNECT: &str = "onDisconnect";

/// `event.addListener(callback)`: registers a callback on an extension event (`port.onMessage`).
pub const ADD_LISTENER: &str = "addListener";

/// `chrome.storage`: the extension API namespace of the extension's own storage areas.
pub const STORAGE: &str = "storage";

/// `chrome.permissions`: the extension API namespace that asks for, checks and gives up optional permissions.
pub const PERMISSIONS: &str = "permissions";

/// `chrome.permissions.request(permissions)`: asks the user for optional permissions; resolves to whether granted.
pub const PERMISSIONS_REQUEST: &str = "request";

/// `contains`: ONE spelling, two owners, ONE const named by the operation: `Node.prototype.contains(node)` (is the
/// node an inclusive descendant) and `chrome.permissions.contains(permissions)` (are they all granted). It is filed
/// with the DOM, its first owner, so a page's `document.body.contains(node)` keeps its answer.
pub const CONTAINS: &str = "contains";

/// `chrome.scripting.registerContentScripts(scripts)`: registers content scripts the browser injects by itself.
pub const REGISTER_CONTENT_SCRIPTS: &str = "registerContentScripts";

/// `chrome.scripting.unregisterContentScripts(filter)`: removes registered content scripts.
pub const UNREGISTER_CONTENT_SCRIPTS: &str = "unregisterContentScripts";

/// `parent.insertBefore(node, child)`: puts a node into a parent before a child and returns it. Appended last. The
/// generated surface withholds it as it withholds `appendChild` (`dom-gen/exclusions.toml`): it puts any node into any
/// parent, a script element included. The typed door is `Block::insert_before`, bound on the parent's content model.
pub const INSERT_BEFORE: &str = "insertBefore";

// Language built-ins appended LAST: `Set`, `Array`, strings, `Math` and the one `length` and `toString` every
// owner shares.

/// The global `Set`: the collection class of unique values.
pub const SET_CLASS: &str = "Set";

/// `set.add(value)`: puts a value into a `Set` and returns the set.
pub const SET_ADD: &str = "add";

/// The global `Array`: the array class and its static helpers.
pub const ARRAY: &str = "Array";

/// `Array.isArray(value)`: whether the value is an array.
pub const ARRAY_IS_ARRAY: &str = "isArray";

/// `slice(start, end)`: ONE spelling, ONE const: `String.prototype.slice` and `Array.prototype.slice`, a copy of a
/// part.
pub const SLICE: &str = "slice";

/// `length`: ONE spelling, ONE const: a string's, an array's or a function's length.
pub const LENGTH: &str = "length";

/// The global `Math`: the namespace of the number functions.
pub const MATH: &str = "Math";

/// `Math.random()`: a number in `[0, 1)`, NOT from a cryptographic source.
pub const MATH_RANDOM: &str = "random";

/// `value.toString()`: ONE spelling, ONE const: the string form every object has.
pub const TO_STRING: &str = "toString";

#[cfg(test)]
mod tests {
  type Outcome = std::result::Result<(), std::boxed::Box<dyn std::error::Error>>;

  #[test]
  fn each_member_is_spelled_as_the_platform_spells_it() {
    // Test: the five names equal the DOM and timer spellings, character for character.
    // Justification: a wrong letter prints a page that calls a member that does not exist; no
    // other test names which constant is wrong.
    std::assert_eq!(super::ADD_EVENT_LISTENER, "addEventListener");
    std::assert_eq!(super::GET_ELEMENT_BY_ID, "getElementById");
    std::assert_eq!(super::FETCH, "fetch");
    std::assert_eq!(super::SET_TIMEOUT, "setTimeout");
    std::assert_eq!(super::CLEAR_TIMEOUT, "clearTimeout");
  }

  #[test]
  fn each_member_is_a_name_the_model_accepts() -> Outcome {
    // Test: the model takes all five as member names and the three globals as identifiers.
    // Justification: the consts are the only place the spellings live, so each must build.
    for name in [
      super::ADD_EVENT_LISTENER,
      super::GET_ELEMENT_BY_ID,
      super::FETCH,
      super::SET_TIMEOUT,
      super::CLEAR_TIMEOUT,
    ] {
      crate::domain::ts_module::member_name::MemberName::new(name)?;
    }
    for name in [super::FETCH, super::SET_TIMEOUT, super::CLEAR_TIMEOUT] {
      crate::domain::js_literal::js_ident::JsIdent::new(name)?;
    }
    std::result::Result::Ok(())
  }

  /// Independent platform spellings for the members added after the first five.
  const ADDED_SPELLINGS: &[(&str, &str)] = &[
    (super::ACTIVE_ELEMENT, "activeElement"),
    (super::APPEND_CHILD, "appendChild"),
    (super::ATTACH_SHADOW, "attachShadow"),
    (super::BODY, "body"),
    (super::CLICK, "click"),
    (super::CREATE_ELEMENT, "createElement"),
    (super::DOCUMENT, "document"),
    (super::DOCUMENT_ELEMENT, "documentElement"),
    (super::FOCUS, "focus"),
    (super::GET_ATTRIBUTE, "getAttribute"),
    (super::HIDDEN, "hidden"),
    (super::HIDE_POPOVER, "hidePopover"),
    (super::INNER_TEXT, "innerText"),
    (super::IS_CONNECTED, "isConnected"),
    (super::LANG, "lang"),
    (super::REMOVE, "remove"),
    (super::REPLACE_CHILDREN, "replaceChildren"),
    (super::SET_ATTRIBUTE, "setAttribute"),
    (super::SHOW_POPOVER, "showPopover"),
    (super::STYLE, "style"),
    (super::TEXT_CONTENT, "textContent"),
    (super::SHADOW_INIT_MODE, "mode"),
    (super::GET_PROPERTY_VALUE, "getPropertyValue"),
    (super::SET_PROPERTY, "setProperty"),
    (super::GLOBAL_THIS, "globalThis"),
    (super::LOCATION, "location"),
    (super::LOCATION_ORIGIN, "origin"),
    (super::MATCH_MEDIA, "matchMedia"),
    (super::MEDIA_MATCHES, "matches"),
    (super::MUTATION_OBSERVER, "MutationObserver"),
    (super::OBSERVE, "observe"),
    (super::OBSERVER_CHILD_LIST, "childList"),
    (super::OBSERVER_SUBTREE, "subtree"),
    (super::REQUEST_ANIMATION_FRAME, "requestAnimationFrame"),
    (super::POST_MESSAGE, "postMessage"),
    (super::SELF, "self"),
    (super::WINDOW, "window"),
    (super::FRAMES, "frames"),
    (super::PARENT, "parent"),
    (super::OPENER, "opener"),
    (super::ANIMATE, "animate"),
    (super::ANIMATION_FINISHED, "finished"),
    (super::KEYFRAME_OFFSET, "offset"),
    (super::GET_BOUNDING_CLIENT_RECT, "getBoundingClientRect"),
    (super::RECT_BOTTOM, "bottom"),
    (super::RECT_HEIGHT, "height"),
    (super::RECT_TOP, "top"),
    (super::RECT_WIDTH, "width"),
    (super::RECT_X, "x"),
    (super::RECT_Y, "y"),
    (super::SCROLL_BEHAVIOR, "behavior"),
    (super::SCROLL_BLOCK, "block"),
    (super::SCROLL_INTO_VIEW, "scrollIntoView"),
    (super::CHROME, "chrome"),
    (super::BROWSER, "browser"),
    (super::EXECUTE_SCRIPT, "executeScript"),
    (super::SCRIPTING, "scripting"),
    (super::INJECTION_ARGS, "args"),
    (super::DOCUMENT_ID, "documentId"),
    (super::INJECTION_DOCUMENT_IDS, "documentIds"),
    (super::INJECTION_FUNC, "func"),
    (super::INJECTION_RESULT, "result"),
    (super::INJECTION_TAB_ID, "tabId"),
    (super::INJECTION_TARGET, "target"),
    (super::PORT_SENDER, "sender"),
    (super::JSON, "JSON"),
    (super::JSON_PARSE, "parse"),
    (super::JSON_STRINGIFY, "stringify"),
    (super::MAP, "Map"),
    (super::MAP_DELETE, "delete"),
    (super::GET, "get"),
    (super::SET, "set"),
    (super::OBJECT, "Object"),
    (super::OBJECT_CREATE, "create"),
    (super::OBJECT_KEYS, "keys"),
    (super::PROMISE, "Promise"),
    (super::PROMISE_REJECT, "reject"),
    (super::PROMISE_RESOLVE, "resolve"),
    (super::PROMISE_THEN, "then"),
    (super::PROXY, "Proxy"),
    (super::PROXY_CONSTRUCT, "construct"),
    (super::REFLECT, "Reflect"),
    (super::REFLECT_APPLY, "apply"),
    (super::REFLECT_DELETE_PROPERTY, "deleteProperty"),
    (super::REFLECT_HAS, "has"),
    (super::STRING, "String"),
    (
      super::REFLECT_GET_OWN_PROPERTY_DESCRIPTOR,
      "getOwnPropertyDescriptor",
    ),
    (super::DESCRIPTOR_VALUE, "value"),
    (super::WEAK_MAP, "WeakMap"),
    (super::REFLECT_GET_PROTOTYPE_OF, "getPrototypeOf"),
    (super::ARRAY_INDEX_OF, "indexOf"),
    (super::ARRAY_MAP, "map"),
    (super::ARRAY_PUSH, "push"),
    (super::ARRAY_SPLICE, "splice"),
    (super::FOR_EACH, "forEach"),
    (super::SET_INTERVAL, "setInterval"),
    (super::CLEAR_INTERVAL, "clearInterval"),
    (super::RUNTIME, "runtime"),
    (super::GET_URL, "getURL"),
    (super::GET_MANIFEST, "getManifest"),
    (super::CONNECT, "connect"),
    (super::LAST_ERROR, "lastError"),
    (super::ON_MESSAGE, "onMessage"),
    (super::ON_DISCONNECT, "onDisconnect"),
    (super::ADD_LISTENER, "addListener"),
    (super::STORAGE, "storage"),
    (super::PERMISSIONS, "permissions"),
    (super::PERMISSIONS_REQUEST, "request"),
    (super::CONTAINS, "contains"),
    (super::REGISTER_CONTENT_SCRIPTS, "registerContentScripts"),
    (
      super::UNREGISTER_CONTENT_SCRIPTS,
      "unregisterContentScripts",
    ),
    (super::INSERT_BEFORE, "insertBefore"),
    (super::SET_CLASS, "Set"),
    (super::SET_ADD, "add"),
    (super::ARRAY, "Array"),
    (super::ARRAY_IS_ARRAY, "isArray"),
    (super::SLICE, "slice"),
    (super::LENGTH, "length"),
    (super::MATH, "Math"),
    (super::MATH_RANDOM, "random"),
    (super::TO_STRING, "toString"),
  ];

  /// Every spelling in the production capability table.
  fn every_spelling() -> std::vec::Vec<&'static str> {
    crate::domain::environment::capability::Capability::ALL
      .into_iter()
      .flat_map(|capability| {
        crate::domain::environment::capability_members::capability_members(capability)
          .iter()
          .copied()
      })
      .collect()
  }

  #[test]
  fn each_new_member_is_spelled_as_the_platform_spells_it() {
    // Test: each added const equals the platform spelling written beside it.
    // Justification: a typo in a const would send the printed program to a different member.
    for (name, platform) in ADDED_SPELLINGS {
      std::assert_eq!(name, platform);
    }
  }

  #[test]
  fn every_spelling_is_a_name_the_model_accepts() -> Outcome {
    // Test: the model takes all 100 spellings as member names, the reserved word `delete` included.
    // Justification: the consts are the only place the spellings live, so each must build; a
    // spelling that is an HTML sink name would be refused here too.
    for name in every_spelling() {
      crate::domain::ts_module::member_name::MemberName::new(name)?;
    }
    std::result::Result::Ok(())
  }

  #[test]
  fn every_global_member_is_also_an_identifier_and_delete_is_only_a_member() -> Outcome {
    // Test: the 21 members that are also JavaScript identifiers pass the identifier check, and the
    // reserved word `delete` does not.
    // Justification: these 21 are read as plain globals, so each must be a valid binding name; the
    // `delete` row pins why `MAP_DELETE` is left out of the loop (a member name only).
    for name in [
      super::CHROME,
      super::BROWSER,
      super::DOCUMENT,
      super::GLOBAL_THIS,
      super::JSON,
      super::LOCATION,
      super::MAP,
      super::MATCH_MEDIA,
      super::MUTATION_OBSERVER,
      super::OBJECT,
      super::PROMISE,
      super::REFLECT,
      super::REQUEST_ANIMATION_FRAME,
      super::PROXY,
      super::STRING,
      super::WEAK_MAP,
      super::SELF,
      super::WINDOW,
      super::FRAMES,
      super::PARENT,
      super::OPENER,
    ] {
      crate::domain::js_literal::js_ident::JsIdent::new(name)?;
    }
    std::assert!(crate::domain::js_literal::js_ident::JsIdent::new(super::MAP_DELETE).is_err());
    std::result::Result::Ok(())
  }

  #[test]
  fn no_two_members_share_a_spelling() {
    // Test: across all the consts no spelling appears twice, compared pairwise.
    // Justification: this is the one-const-per-spelling rule enforced in the file that owns it; a
    // second const for `get`, `set`, `hidden` or `documentId` would let two call sites drift.
    let all = every_spelling();
    for (index, left) in all.iter().enumerate() {
      for right in &all[index + 1..] {
        std::assert_ne!(left, right, "two consts spell {left:?}");
      }
    }
  }

  #[test]
  fn the_groups_cover_every_const_in_this_file() {
    // Test: every declaration contributes one table entry, and the independent pins cover exactly those entries.
    // Justification: an omitted pin or a duplicate in place of a missing spelling must fail even if the counts agree.
    let declared = include_str!("host_member.rs")
      .lines()
      .filter(|line| line.starts_with("pub const "))
      .count();
    let mut all = every_spelling();
    std::assert_eq!(declared, all.len());
    let mut pinned = std::vec![
      super::ADD_EVENT_LISTENER,
      super::GET_ELEMENT_BY_ID,
      super::FETCH,
      super::SET_TIMEOUT,
      super::CLEAR_TIMEOUT,
    ];
    pinned.extend(ADDED_SPELLINGS.iter().map(|&(name, _)| name));
    pinned.sort_unstable();
    all.sort_unstable();
    std::assert_eq!(all, pinned);
  }

  #[test]
  fn no_member_is_an_html_sink_name() {
    // Test: no spelling is a member name of an HTML-parsing DOM API (`HTML_SINK_NAMES`) or the script
    // spelling of a typed sink (`HtmlSinkApi::from_js_name`).
    // Justification: an HTML parser is written only through the typed `HtmlSinkWrite` node, or not at all,
    // so a member const that spelled one would hand the untyped door back; the lists are `HTML_SINK_NAMES`
    // and `HtmlSinkApi`, read, not copied.
    for name in every_spelling() {
      std::assert!(
        !crate::domain::ts_module::html_sink_names::HTML_SINK_NAMES.contains(&name),
        "{name:?} is an HTML sink name"
      );
      std::assert!(
        crate::domain::vectors::host::html_sink_api::HtmlSinkApi::from_js_name(name).is_none(),
        "{name:?} is the spelling of an HTML sink"
      );
    }
  }

  #[test]
  fn the_code_execution_member_eval_is_withheld() {
    // Test: none of the spellings is `eval`.
    // Justification: a code-execution member is not production API and is withheld on purpose; this
    // keeps a later edit from adding it as one more member const.
    std::assert!(!every_spelling().contains(&"eval"));
  }

  #[test]
  fn every_host_member_resolves_to_its_listed_capability() {
    // Test: look up every name in each capability's list and require that capability back.
    // Justification: the audit uses the reverse lookup. A missing entry would skip the profile check for that name.
    for capability in crate::domain::environment::capability::Capability::ALL {
      for name in crate::domain::environment::capability_members::capability_members(capability) {
        std::assert_eq!(
          crate::domain::environment::capability_members::capability_of(name),
          std::option::Option::Some(capability),
          "{name}",
        );
      }
    }
  }

  #[test]
  fn the_set_array_and_math_classes_are_identifiers() -> Outcome {
    // Test: `Set`, `Array` and `Math`, read as plain globals, pass the identifier check.
    // Justification: a consumer reads the three classes as free names (`new Set()`, `Array.isArray(v)`,
    // `Math.random()`), so each must be a valid binding name, or the program it builds would not compile.
    for name in [super::SET_CLASS, super::ARRAY, super::MATH] {
      crate::domain::js_literal::js_ident::JsIdent::new(name)?;
    }
    std::result::Result::Ok(())
  }
}
