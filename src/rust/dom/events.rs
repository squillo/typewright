//! The event keys of lib.dom.d.ts: one unit struct per event name a generated event map declares, named by
//! `dom-gen/keys.toml`.
//!
//! A key is the name `addEventListener` takes (`NAME`); which event it delivers is its `EventIn` impl in each map that
//! declares it, so `Block::listen` takes a key only on a target whose map has it. The five hand keys (`Click`, `Ended`,
//! `Play`, `TransitionEnd`, `TransitionCancel`) keep their own files and get their `EventName` impls here. A name a lib
//! type or the prelude already has gains the suffix `Key` (`CopyKey`, `FormDataKey`).
//!
//! Do not edit: change dom-gen or `dom-gen/keys.toml`, then run `cargo run --locked` in `dom-gen/`.
//!
//! Revision History
//! - 2026-11-25T20:09:15Z @AI(typewright-v1 TW-7 (c) EventIn/listen, on the owner's rulings "Two new traits", "Block::listen + ListenTarget", "capture: bool now", "Checked ledger" and "Skip them"): NEW, generated.

/// The `DOMContentLoaded` event.
#[derive(Debug, Clone, Copy)]
pub struct DomContentLoaded;

impl crate::rust::key_seal::KeySeal for DomContentLoaded {}

impl crate::rust::event_name::EventName for DomContentLoaded {
  const NAME: &'static str = "DOMContentLoaded";
}

/// The `abort` event.
#[derive(Debug, Clone, Copy)]
pub struct Abort;

impl crate::rust::key_seal::KeySeal for Abort {}

impl crate::rust::event_name::EventName for Abort {
  const NAME: &'static str = "abort";
}

/// The `addsourcebuffer` event.
#[derive(Debug, Clone, Copy)]
pub struct AddSourceBuffer;

impl crate::rust::key_seal::KeySeal for AddSourceBuffer {}

impl crate::rust::event_name::EventName for AddSourceBuffer {
  const NAME: &'static str = "addsourcebuffer";
}

/// The `addtrack` event.
#[derive(Debug, Clone, Copy)]
pub struct AddTrack;

impl crate::rust::key_seal::KeySeal for AddTrack {}

impl crate::rust::event_name::EventName for AddTrack {
  const NAME: &'static str = "addtrack";
}

/// The `afterprint` event.
#[derive(Debug, Clone, Copy)]
pub struct AfterPrint;

impl crate::rust::key_seal::KeySeal for AfterPrint {}

impl crate::rust::event_name::EventName for AfterPrint {
  const NAME: &'static str = "afterprint";
}

/// The `animationcancel` event.
#[derive(Debug, Clone, Copy)]
pub struct AnimationCancel;

impl crate::rust::key_seal::KeySeal for AnimationCancel {}

impl crate::rust::event_name::EventName for AnimationCancel {
  const NAME: &'static str = "animationcancel";
}

/// The `animationend` event.
#[derive(Debug, Clone, Copy)]
pub struct AnimationEnd;

impl crate::rust::key_seal::KeySeal for AnimationEnd {}

impl crate::rust::event_name::EventName for AnimationEnd {
  const NAME: &'static str = "animationend";
}

/// The `animationiteration` event.
#[derive(Debug, Clone, Copy)]
pub struct AnimationIteration;

impl crate::rust::key_seal::KeySeal for AnimationIteration {}

impl crate::rust::event_name::EventName for AnimationIteration {
  const NAME: &'static str = "animationiteration";
}

/// The `animationstart` event.
#[derive(Debug, Clone, Copy)]
pub struct AnimationStart;

impl crate::rust::key_seal::KeySeal for AnimationStart {}

impl crate::rust::event_name::EventName for AnimationStart {
  const NAME: &'static str = "animationstart";
}

/// The `audioprocess` event.
#[derive(Debug, Clone, Copy)]
pub struct AudioProcess;

impl crate::rust::key_seal::KeySeal for AudioProcess {}

impl crate::rust::event_name::EventName for AudioProcess {
  const NAME: &'static str = "audioprocess";
}

/// The `auxclick` event.
#[derive(Debug, Clone, Copy)]
pub struct AuxClick;

impl crate::rust::key_seal::KeySeal for AuxClick {}

impl crate::rust::event_name::EventName for AuxClick {
  const NAME: &'static str = "auxclick";
}

/// The `beforeinput` event.
#[derive(Debug, Clone, Copy)]
pub struct BeforeInput;

impl crate::rust::key_seal::KeySeal for BeforeInput {}

impl crate::rust::event_name::EventName for BeforeInput {
  const NAME: &'static str = "beforeinput";
}

/// The `beforematch` event.
#[derive(Debug, Clone, Copy)]
pub struct BeforeMatch;

impl crate::rust::key_seal::KeySeal for BeforeMatch {}

impl crate::rust::event_name::EventName for BeforeMatch {
  const NAME: &'static str = "beforematch";
}

/// The `beforeprint` event.
#[derive(Debug, Clone, Copy)]
pub struct BeforePrint;

impl crate::rust::key_seal::KeySeal for BeforePrint {}

impl crate::rust::event_name::EventName for BeforePrint {
  const NAME: &'static str = "beforeprint";
}

/// The `beforetoggle` event.
#[derive(Debug, Clone, Copy)]
pub struct BeforeToggle;

impl crate::rust::key_seal::KeySeal for BeforeToggle {}

impl crate::rust::event_name::EventName for BeforeToggle {
  const NAME: &'static str = "beforetoggle";
}

/// The `beforeunload` event.
#[derive(Debug, Clone, Copy)]
pub struct BeforeUnload;

impl crate::rust::key_seal::KeySeal for BeforeUnload {}

impl crate::rust::event_name::EventName for BeforeUnload {
  const NAME: &'static str = "beforeunload";
}

/// The `blocked` event.
#[derive(Debug, Clone, Copy)]
pub struct Blocked;

impl crate::rust::key_seal::KeySeal for Blocked {}

impl crate::rust::event_name::EventName for Blocked {
  const NAME: &'static str = "blocked";
}

/// The `blur` event.
#[derive(Debug, Clone, Copy)]
pub struct Blur;

impl crate::rust::key_seal::KeySeal for Blur {}

impl crate::rust::event_name::EventName for Blur {
  const NAME: &'static str = "blur";
}

/// The `boundary` event.
#[derive(Debug, Clone, Copy)]
pub struct Boundary;

impl crate::rust::key_seal::KeySeal for Boundary {}

impl crate::rust::event_name::EventName for Boundary {
  const NAME: &'static str = "boundary";
}

/// The `bufferedamountlow` event.
#[derive(Debug, Clone, Copy)]
pub struct BufferedAmountLow;

impl crate::rust::key_seal::KeySeal for BufferedAmountLow {}

impl crate::rust::event_name::EventName for BufferedAmountLow {
  const NAME: &'static str = "bufferedamountlow";
}

/// The `cancel` event.
#[derive(Debug, Clone, Copy)]
pub struct Cancel;

impl crate::rust::key_seal::KeySeal for Cancel {}

impl crate::rust::event_name::EventName for Cancel {
  const NAME: &'static str = "cancel";
}

/// The `canplay` event.
#[derive(Debug, Clone, Copy)]
pub struct CanPlay;

impl crate::rust::key_seal::KeySeal for CanPlay {}

impl crate::rust::event_name::EventName for CanPlay {
  const NAME: &'static str = "canplay";
}

/// The `canplaythrough` event.
#[derive(Debug, Clone, Copy)]
pub struct CanPlayThrough;

impl crate::rust::key_seal::KeySeal for CanPlayThrough {}

impl crate::rust::event_name::EventName for CanPlayThrough {
  const NAME: &'static str = "canplaythrough";
}

/// The `change` event.
#[derive(Debug, Clone, Copy)]
pub struct Change;

impl crate::rust::key_seal::KeySeal for Change {}

impl crate::rust::event_name::EventName for Change {
  const NAME: &'static str = "change";
}

impl crate::rust::key_seal::KeySeal for crate::rust::click::Click {}

impl crate::rust::event_name::EventName for crate::rust::click::Click {
  const NAME: &'static str = <crate::rust::click::Click as crate::rust::event_key::EventKey>::NAME;
}

/// The `close` event.
#[derive(Debug, Clone, Copy)]
pub struct Close;

impl crate::rust::key_seal::KeySeal for Close {}

impl crate::rust::event_name::EventName for Close {
  const NAME: &'static str = "close";
}

/// The `closing` event.
#[derive(Debug, Clone, Copy)]
pub struct Closing;

impl crate::rust::key_seal::KeySeal for Closing {}

impl crate::rust::event_name::EventName for Closing {
  const NAME: &'static str = "closing";
}

/// The `command` event.
#[derive(Debug, Clone, Copy)]
pub struct Command;

impl crate::rust::key_seal::KeySeal for Command {}

impl crate::rust::event_name::EventName for Command {
  const NAME: &'static str = "command";
}

/// The `complete` event.
#[derive(Debug, Clone, Copy)]
pub struct Complete;

impl crate::rust::key_seal::KeySeal for Complete {}

impl crate::rust::event_name::EventName for Complete {
  const NAME: &'static str = "complete";
}

/// The `compositionend` event.
#[derive(Debug, Clone, Copy)]
pub struct CompositionEnd;

impl crate::rust::key_seal::KeySeal for CompositionEnd {}

impl crate::rust::event_name::EventName for CompositionEnd {
  const NAME: &'static str = "compositionend";
}

/// The `compositionstart` event.
#[derive(Debug, Clone, Copy)]
pub struct CompositionStart;

impl crate::rust::key_seal::KeySeal for CompositionStart {}

impl crate::rust::event_name::EventName for CompositionStart {
  const NAME: &'static str = "compositionstart";
}

/// The `compositionupdate` event.
#[derive(Debug, Clone, Copy)]
pub struct CompositionUpdate;

impl crate::rust::key_seal::KeySeal for CompositionUpdate {}

impl crate::rust::event_name::EventName for CompositionUpdate {
  const NAME: &'static str = "compositionupdate";
}

/// The `connect` event.
#[derive(Debug, Clone, Copy)]
pub struct Connect;

impl crate::rust::key_seal::KeySeal for Connect {}

impl crate::rust::event_name::EventName for Connect {
  const NAME: &'static str = "connect";
}

/// The `connecting` event.
#[derive(Debug, Clone, Copy)]
pub struct Connecting;

impl crate::rust::key_seal::KeySeal for Connecting {}

impl crate::rust::event_name::EventName for Connecting {
  const NAME: &'static str = "connecting";
}

/// The `connectionstatechange` event.
#[derive(Debug, Clone, Copy)]
pub struct ConnectionStateChange;

impl crate::rust::key_seal::KeySeal for ConnectionStateChange {}

impl crate::rust::event_name::EventName for ConnectionStateChange {
  const NAME: &'static str = "connectionstatechange";
}

/// The `contextlost` event.
#[derive(Debug, Clone, Copy)]
pub struct ContextLost;

impl crate::rust::key_seal::KeySeal for ContextLost {}

impl crate::rust::event_name::EventName for ContextLost {
  const NAME: &'static str = "contextlost";
}

/// The `contextmenu` event.
#[derive(Debug, Clone, Copy)]
pub struct ContextMenu;

impl crate::rust::key_seal::KeySeal for ContextMenu {}

impl crate::rust::event_name::EventName for ContextMenu {
  const NAME: &'static str = "contextmenu";
}

/// The `contextrestored` event.
#[derive(Debug, Clone, Copy)]
pub struct ContextRestored;

impl crate::rust::key_seal::KeySeal for ContextRestored {}

impl crate::rust::event_name::EventName for ContextRestored {
  const NAME: &'static str = "contextrestored";
}

/// The `controllerchange` event.
#[derive(Debug, Clone, Copy)]
pub struct ControllerChange;

impl crate::rust::key_seal::KeySeal for ControllerChange {}

impl crate::rust::event_name::EventName for ControllerChange {
  const NAME: &'static str = "controllerchange";
}

/// The `copy` event.
#[derive(Debug, Clone, Copy)]
pub struct CopyKey;

impl crate::rust::key_seal::KeySeal for CopyKey {}

impl crate::rust::event_name::EventName for CopyKey {
  const NAME: &'static str = "copy";
}

/// The `cuechange` event.
#[derive(Debug, Clone, Copy)]
pub struct CueChange;

impl crate::rust::key_seal::KeySeal for CueChange {}

impl crate::rust::event_name::EventName for CueChange {
  const NAME: &'static str = "cuechange";
}

/// The `currententrychange` event.
#[derive(Debug, Clone, Copy)]
pub struct CurrentEntryChange;

impl crate::rust::key_seal::KeySeal for CurrentEntryChange {}

impl crate::rust::event_name::EventName for CurrentEntryChange {
  const NAME: &'static str = "currententrychange";
}

/// The `cut` event.
#[derive(Debug, Clone, Copy)]
pub struct Cut;

impl crate::rust::key_seal::KeySeal for Cut {}

impl crate::rust::event_name::EventName for Cut {
  const NAME: &'static str = "cut";
}

/// The `dataavailable` event.
#[derive(Debug, Clone, Copy)]
pub struct DataAvailable;

impl crate::rust::key_seal::KeySeal for DataAvailable {}

impl crate::rust::event_name::EventName for DataAvailable {
  const NAME: &'static str = "dataavailable";
}

/// The `datachannel` event.
#[derive(Debug, Clone, Copy)]
pub struct DataChannel;

impl crate::rust::key_seal::KeySeal for DataChannel {}

impl crate::rust::event_name::EventName for DataChannel {
  const NAME: &'static str = "datachannel";
}

/// The `dblclick` event.
#[derive(Debug, Clone, Copy)]
pub struct DblClick;

impl crate::rust::key_seal::KeySeal for DblClick {}

impl crate::rust::event_name::EventName for DblClick {
  const NAME: &'static str = "dblclick";
}

/// The `dequeue` event.
#[derive(Debug, Clone, Copy)]
pub struct Dequeue;

impl crate::rust::key_seal::KeySeal for Dequeue {}

impl crate::rust::event_name::EventName for Dequeue {
  const NAME: &'static str = "dequeue";
}

/// The `devicechange` event.
#[derive(Debug, Clone, Copy)]
pub struct DeviceChange;

impl crate::rust::key_seal::KeySeal for DeviceChange {}

impl crate::rust::event_name::EventName for DeviceChange {
  const NAME: &'static str = "devicechange";
}

/// The `devicemotion` event.
#[derive(Debug, Clone, Copy)]
pub struct DeviceMotion;

impl crate::rust::key_seal::KeySeal for DeviceMotion {}

impl crate::rust::event_name::EventName for DeviceMotion {
  const NAME: &'static str = "devicemotion";
}

/// The `deviceorientation` event.
#[derive(Debug, Clone, Copy)]
pub struct DeviceOrientation;

impl crate::rust::key_seal::KeySeal for DeviceOrientation {}

impl crate::rust::event_name::EventName for DeviceOrientation {
  const NAME: &'static str = "deviceorientation";
}

/// The `deviceorientationabsolute` event.
#[derive(Debug, Clone, Copy)]
pub struct DeviceOrientationAbsolute;

impl crate::rust::key_seal::KeySeal for DeviceOrientationAbsolute {}

impl crate::rust::event_name::EventName for DeviceOrientationAbsolute {
  const NAME: &'static str = "deviceorientationabsolute";
}

/// The `disconnect` event.
#[derive(Debug, Clone, Copy)]
pub struct Disconnect;

impl crate::rust::key_seal::KeySeal for Disconnect {}

impl crate::rust::event_name::EventName for Disconnect {
  const NAME: &'static str = "disconnect";
}

/// The `dispose` event.
#[derive(Debug, Clone, Copy)]
pub struct Dispose;

impl crate::rust::key_seal::KeySeal for Dispose {}

impl crate::rust::event_name::EventName for Dispose {
  const NAME: &'static str = "dispose";
}

/// The `drag` event.
#[derive(Debug, Clone, Copy)]
pub struct Drag;

impl crate::rust::key_seal::KeySeal for Drag {}

impl crate::rust::event_name::EventName for Drag {
  const NAME: &'static str = "drag";
}

/// The `dragend` event.
#[derive(Debug, Clone, Copy)]
pub struct DragEnd;

impl crate::rust::key_seal::KeySeal for DragEnd {}

impl crate::rust::event_name::EventName for DragEnd {
  const NAME: &'static str = "dragend";
}

/// The `dragenter` event.
#[derive(Debug, Clone, Copy)]
pub struct DragEnter;

impl crate::rust::key_seal::KeySeal for DragEnter {}

impl crate::rust::event_name::EventName for DragEnter {
  const NAME: &'static str = "dragenter";
}

/// The `dragleave` event.
#[derive(Debug, Clone, Copy)]
pub struct DragLeave;

impl crate::rust::key_seal::KeySeal for DragLeave {}

impl crate::rust::event_name::EventName for DragLeave {
  const NAME: &'static str = "dragleave";
}

/// The `dragover` event.
#[derive(Debug, Clone, Copy)]
pub struct DragOver;

impl crate::rust::key_seal::KeySeal for DragOver {}

impl crate::rust::event_name::EventName for DragOver {
  const NAME: &'static str = "dragover";
}

/// The `dragstart` event.
#[derive(Debug, Clone, Copy)]
pub struct DragStart;

impl crate::rust::key_seal::KeySeal for DragStart {}

impl crate::rust::event_name::EventName for DragStart {
  const NAME: &'static str = "dragstart";
}

/// The `drop` event.
#[derive(Debug, Clone, Copy)]
pub struct DropKey;

impl crate::rust::key_seal::KeySeal for DropKey {}

impl crate::rust::event_name::EventName for DropKey {
  const NAME: &'static str = "drop";
}

/// The `durationchange` event.
#[derive(Debug, Clone, Copy)]
pub struct DurationChange;

impl crate::rust::key_seal::KeySeal for DurationChange {}

impl crate::rust::event_name::EventName for DurationChange {
  const NAME: &'static str = "durationchange";
}

/// The `emptied` event.
#[derive(Debug, Clone, Copy)]
pub struct Emptied;

impl crate::rust::key_seal::KeySeal for Emptied {}

impl crate::rust::event_name::EventName for Emptied {
  const NAME: &'static str = "emptied";
}

/// The `encrypted` event.
#[derive(Debug, Clone, Copy)]
pub struct Encrypted;

impl crate::rust::key_seal::KeySeal for Encrypted {}

impl crate::rust::event_name::EventName for Encrypted {
  const NAME: &'static str = "encrypted";
}

/// The `end` event.
#[derive(Debug, Clone, Copy)]
pub struct End;

impl crate::rust::key_seal::KeySeal for End {}

impl crate::rust::event_name::EventName for End {
  const NAME: &'static str = "end";
}

impl crate::rust::key_seal::KeySeal for crate::rust::ended::Ended {}

impl crate::rust::event_name::EventName for crate::rust::ended::Ended {
  const NAME: &'static str = <crate::rust::ended::Ended as crate::rust::event_key::EventKey>::NAME;
}

/// The `enter` event.
#[derive(Debug, Clone, Copy)]
pub struct Enter;

impl crate::rust::key_seal::KeySeal for Enter {}

impl crate::rust::event_name::EventName for Enter {
  const NAME: &'static str = "enter";
}

/// The `enterpictureinpicture` event.
#[derive(Debug, Clone, Copy)]
pub struct EnterPictureInPicture;

impl crate::rust::key_seal::KeySeal for EnterPictureInPicture {}

impl crate::rust::event_name::EventName for EnterPictureInPicture {
  const NAME: &'static str = "enterpictureinpicture";
}

/// The `error` event.
#[derive(Debug, Clone, Copy)]
pub struct Error;

impl crate::rust::key_seal::KeySeal for Error {}

impl crate::rust::event_name::EventName for Error {
  const NAME: &'static str = "error";
}

/// The `exit` event.
#[derive(Debug, Clone, Copy)]
pub struct Exit;

impl crate::rust::key_seal::KeySeal for Exit {}

impl crate::rust::event_name::EventName for Exit {
  const NAME: &'static str = "exit";
}

/// The `finish` event.
#[derive(Debug, Clone, Copy)]
pub struct Finish;

impl crate::rust::key_seal::KeySeal for Finish {}

impl crate::rust::event_name::EventName for Finish {
  const NAME: &'static str = "finish";
}

/// The `focus` event.
#[derive(Debug, Clone, Copy)]
pub struct Focus;

impl crate::rust::key_seal::KeySeal for Focus {}

impl crate::rust::event_name::EventName for Focus {
  const NAME: &'static str = "focus";
}

/// The `focusin` event.
#[derive(Debug, Clone, Copy)]
pub struct FocusIn;

impl crate::rust::key_seal::KeySeal for FocusIn {}

impl crate::rust::event_name::EventName for FocusIn {
  const NAME: &'static str = "focusin";
}

/// The `focusout` event.
#[derive(Debug, Clone, Copy)]
pub struct FocusOut;

impl crate::rust::key_seal::KeySeal for FocusOut {}

impl crate::rust::event_name::EventName for FocusOut {
  const NAME: &'static str = "focusout";
}

/// The `formdata` event.
#[derive(Debug, Clone, Copy)]
pub struct FormDataKey;

impl crate::rust::key_seal::KeySeal for FormDataKey {}

impl crate::rust::event_name::EventName for FormDataKey {
  const NAME: &'static str = "formdata";
}

/// The `fullscreenchange` event.
#[derive(Debug, Clone, Copy)]
pub struct FullscreenChange;

impl crate::rust::key_seal::KeySeal for FullscreenChange {}

impl crate::rust::event_name::EventName for FullscreenChange {
  const NAME: &'static str = "fullscreenchange";
}

/// The `fullscreenerror` event.
#[derive(Debug, Clone, Copy)]
pub struct FullscreenError;

impl crate::rust::key_seal::KeySeal for FullscreenError {}

impl crate::rust::event_name::EventName for FullscreenError {
  const NAME: &'static str = "fullscreenerror";
}

/// The `gamepadconnected` event.
#[derive(Debug, Clone, Copy)]
pub struct GamepadConnected;

impl crate::rust::key_seal::KeySeal for GamepadConnected {}

impl crate::rust::event_name::EventName for GamepadConnected {
  const NAME: &'static str = "gamepadconnected";
}

/// The `gamepaddisconnected` event.
#[derive(Debug, Clone, Copy)]
pub struct GamepadDisconnected;

impl crate::rust::key_seal::KeySeal for GamepadDisconnected {}

impl crate::rust::event_name::EventName for GamepadDisconnected {
  const NAME: &'static str = "gamepaddisconnected";
}

/// The `gatheringstatechange` event.
#[derive(Debug, Clone, Copy)]
pub struct GatheringStateChange;

impl crate::rust::key_seal::KeySeal for GatheringStateChange {}

impl crate::rust::event_name::EventName for GatheringStateChange {
  const NAME: &'static str = "gatheringstatechange";
}

/// The `gotpointercapture` event.
#[derive(Debug, Clone, Copy)]
pub struct GotPointerCapture;

impl crate::rust::key_seal::KeySeal for GotPointerCapture {}

impl crate::rust::event_name::EventName for GotPointerCapture {
  const NAME: &'static str = "gotpointercapture";
}

/// The `hashchange` event.
#[derive(Debug, Clone, Copy)]
pub struct HashChange;

impl crate::rust::key_seal::KeySeal for HashChange {}

impl crate::rust::event_name::EventName for HashChange {
  const NAME: &'static str = "hashchange";
}

/// The `icecandidate` event.
#[derive(Debug, Clone, Copy)]
pub struct IceCandidate;

impl crate::rust::key_seal::KeySeal for IceCandidate {}

impl crate::rust::event_name::EventName for IceCandidate {
  const NAME: &'static str = "icecandidate";
}

/// The `icecandidateerror` event.
#[derive(Debug, Clone, Copy)]
pub struct IceCandidateError;

impl crate::rust::key_seal::KeySeal for IceCandidateError {}

impl crate::rust::event_name::EventName for IceCandidateError {
  const NAME: &'static str = "icecandidateerror";
}

/// The `iceconnectionstatechange` event.
#[derive(Debug, Clone, Copy)]
pub struct IceConnectionStateChange;

impl crate::rust::key_seal::KeySeal for IceConnectionStateChange {}

impl crate::rust::event_name::EventName for IceConnectionStateChange {
  const NAME: &'static str = "iceconnectionstatechange";
}

/// The `icegatheringstatechange` event.
#[derive(Debug, Clone, Copy)]
pub struct IceGatheringStateChange;

impl crate::rust::key_seal::KeySeal for IceGatheringStateChange {}

impl crate::rust::event_name::EventName for IceGatheringStateChange {
  const NAME: &'static str = "icegatheringstatechange";
}

/// The `input` event.
#[derive(Debug, Clone, Copy)]
pub struct Input;

impl crate::rust::key_seal::KeySeal for Input {}

impl crate::rust::event_name::EventName for Input {
  const NAME: &'static str = "input";
}

/// The `invalid` event.
#[derive(Debug, Clone, Copy)]
pub struct Invalid;

impl crate::rust::key_seal::KeySeal for Invalid {}

impl crate::rust::event_name::EventName for Invalid {
  const NAME: &'static str = "invalid";
}

/// The `keydown` event.
#[derive(Debug, Clone, Copy)]
pub struct KeyDown;

impl crate::rust::key_seal::KeySeal for KeyDown {}

impl crate::rust::event_name::EventName for KeyDown {
  const NAME: &'static str = "keydown";
}

/// The `keypress` event.
#[derive(Debug, Clone, Copy)]
pub struct KeyPress;

impl crate::rust::key_seal::KeySeal for KeyPress {}

impl crate::rust::event_name::EventName for KeyPress {
  const NAME: &'static str = "keypress";
}

/// The `keystatuseschange` event.
#[derive(Debug, Clone, Copy)]
pub struct KeyStatusesChange;

impl crate::rust::key_seal::KeySeal for KeyStatusesChange {}

impl crate::rust::event_name::EventName for KeyStatusesChange {
  const NAME: &'static str = "keystatuseschange";
}

/// The `keyup` event.
#[derive(Debug, Clone, Copy)]
pub struct KeyUp;

impl crate::rust::key_seal::KeySeal for KeyUp {}

impl crate::rust::event_name::EventName for KeyUp {
  const NAME: &'static str = "keyup";
}

/// The `languagechange` event.
#[derive(Debug, Clone, Copy)]
pub struct LanguageChange;

impl crate::rust::key_seal::KeySeal for LanguageChange {}

impl crate::rust::event_name::EventName for LanguageChange {
  const NAME: &'static str = "languagechange";
}

/// The `leavepictureinpicture` event.
#[derive(Debug, Clone, Copy)]
pub struct LeavePictureInPicture;

impl crate::rust::key_seal::KeySeal for LeavePictureInPicture {}

impl crate::rust::event_name::EventName for LeavePictureInPicture {
  const NAME: &'static str = "leavepictureinpicture";
}

/// The `load` event.
#[derive(Debug, Clone, Copy)]
pub struct Load;

impl crate::rust::key_seal::KeySeal for Load {}

impl crate::rust::event_name::EventName for Load {
  const NAME: &'static str = "load";
}

/// The `loadeddata` event.
#[derive(Debug, Clone, Copy)]
pub struct LoadedData;

impl crate::rust::key_seal::KeySeal for LoadedData {}

impl crate::rust::event_name::EventName for LoadedData {
  const NAME: &'static str = "loadeddata";
}

/// The `loadedmetadata` event.
#[derive(Debug, Clone, Copy)]
pub struct LoadedMetadata;

impl crate::rust::key_seal::KeySeal for LoadedMetadata {}

impl crate::rust::event_name::EventName for LoadedMetadata {
  const NAME: &'static str = "loadedmetadata";
}

/// The `loadend` event.
#[derive(Debug, Clone, Copy)]
pub struct LoadEnd;

impl crate::rust::key_seal::KeySeal for LoadEnd {}

impl crate::rust::event_name::EventName for LoadEnd {
  const NAME: &'static str = "loadend";
}

/// The `loading` event.
#[derive(Debug, Clone, Copy)]
pub struct Loading;

impl crate::rust::key_seal::KeySeal for Loading {}

impl crate::rust::event_name::EventName for Loading {
  const NAME: &'static str = "loading";
}

/// The `loadingdone` event.
#[derive(Debug, Clone, Copy)]
pub struct LoadingDone;

impl crate::rust::key_seal::KeySeal for LoadingDone {}

impl crate::rust::event_name::EventName for LoadingDone {
  const NAME: &'static str = "loadingdone";
}

/// The `loadingerror` event.
#[derive(Debug, Clone, Copy)]
pub struct LoadingError;

impl crate::rust::key_seal::KeySeal for LoadingError {}

impl crate::rust::event_name::EventName for LoadingError {
  const NAME: &'static str = "loadingerror";
}

/// The `loadstart` event.
#[derive(Debug, Clone, Copy)]
pub struct LoadStart;

impl crate::rust::key_seal::KeySeal for LoadStart {}

impl crate::rust::event_name::EventName for LoadStart {
  const NAME: &'static str = "loadstart";
}

/// The `lostpointercapture` event.
#[derive(Debug, Clone, Copy)]
pub struct LostPointerCapture;

impl crate::rust::key_seal::KeySeal for LostPointerCapture {}

impl crate::rust::event_name::EventName for LostPointerCapture {
  const NAME: &'static str = "lostpointercapture";
}

/// The `mark` event.
#[derive(Debug, Clone, Copy)]
pub struct Mark;

impl crate::rust::key_seal::KeySeal for Mark {}

impl crate::rust::event_name::EventName for Mark {
  const NAME: &'static str = "mark";
}

/// The `message` event.
#[derive(Debug, Clone, Copy)]
pub struct Message;

impl crate::rust::key_seal::KeySeal for Message {}

impl crate::rust::event_name::EventName for Message {
  const NAME: &'static str = "message";
}

/// The `messageerror` event.
#[derive(Debug, Clone, Copy)]
pub struct MessageError;

impl crate::rust::key_seal::KeySeal for MessageError {}

impl crate::rust::event_name::EventName for MessageError {
  const NAME: &'static str = "messageerror";
}

/// The `midimessage` event.
#[derive(Debug, Clone, Copy)]
pub struct MidiMessage;

impl crate::rust::key_seal::KeySeal for MidiMessage {}

impl crate::rust::event_name::EventName for MidiMessage {
  const NAME: &'static str = "midimessage";
}

/// The `mousedown` event.
#[derive(Debug, Clone, Copy)]
pub struct MouseDown;

impl crate::rust::key_seal::KeySeal for MouseDown {}

impl crate::rust::event_name::EventName for MouseDown {
  const NAME: &'static str = "mousedown";
}

/// The `mouseenter` event.
#[derive(Debug, Clone, Copy)]
pub struct MouseEnter;

impl crate::rust::key_seal::KeySeal for MouseEnter {}

impl crate::rust::event_name::EventName for MouseEnter {
  const NAME: &'static str = "mouseenter";
}

/// The `mouseleave` event.
#[derive(Debug, Clone, Copy)]
pub struct MouseLeave;

impl crate::rust::key_seal::KeySeal for MouseLeave {}

impl crate::rust::event_name::EventName for MouseLeave {
  const NAME: &'static str = "mouseleave";
}

/// The `mousemove` event.
#[derive(Debug, Clone, Copy)]
pub struct MouseMove;

impl crate::rust::key_seal::KeySeal for MouseMove {}

impl crate::rust::event_name::EventName for MouseMove {
  const NAME: &'static str = "mousemove";
}

/// The `mouseout` event.
#[derive(Debug, Clone, Copy)]
pub struct MouseOut;

impl crate::rust::key_seal::KeySeal for MouseOut {}

impl crate::rust::event_name::EventName for MouseOut {
  const NAME: &'static str = "mouseout";
}

/// The `mouseover` event.
#[derive(Debug, Clone, Copy)]
pub struct MouseOver;

impl crate::rust::key_seal::KeySeal for MouseOver {}

impl crate::rust::event_name::EventName for MouseOver {
  const NAME: &'static str = "mouseover";
}

/// The `mouseup` event.
#[derive(Debug, Clone, Copy)]
pub struct MouseUp;

impl crate::rust::key_seal::KeySeal for MouseUp {}

impl crate::rust::event_name::EventName for MouseUp {
  const NAME: &'static str = "mouseup";
}

/// The `mute` event.
#[derive(Debug, Clone, Copy)]
pub struct Mute;

impl crate::rust::key_seal::KeySeal for Mute {}

impl crate::rust::event_name::EventName for Mute {
  const NAME: &'static str = "mute";
}

/// The `navigate` event.
#[derive(Debug, Clone, Copy)]
pub struct Navigate;

impl crate::rust::key_seal::KeySeal for Navigate {}

impl crate::rust::event_name::EventName for Navigate {
  const NAME: &'static str = "navigate";
}

/// The `navigateerror` event.
#[derive(Debug, Clone, Copy)]
pub struct NavigateError;

impl crate::rust::key_seal::KeySeal for NavigateError {}

impl crate::rust::event_name::EventName for NavigateError {
  const NAME: &'static str = "navigateerror";
}

/// The `navigatesuccess` event.
#[derive(Debug, Clone, Copy)]
pub struct NavigateSuccess;

impl crate::rust::key_seal::KeySeal for NavigateSuccess {}

impl crate::rust::event_name::EventName for NavigateSuccess {
  const NAME: &'static str = "navigatesuccess";
}

/// The `negotiationneeded` event.
#[derive(Debug, Clone, Copy)]
pub struct NegotiationNeeded;

impl crate::rust::key_seal::KeySeal for NegotiationNeeded {}

impl crate::rust::event_name::EventName for NegotiationNeeded {
  const NAME: &'static str = "negotiationneeded";
}

/// The `offline` event.
#[derive(Debug, Clone, Copy)]
pub struct Offline;

impl crate::rust::key_seal::KeySeal for Offline {}

impl crate::rust::event_name::EventName for Offline {
  const NAME: &'static str = "offline";
}

/// The `online` event.
#[derive(Debug, Clone, Copy)]
pub struct Online;

impl crate::rust::key_seal::KeySeal for Online {}

impl crate::rust::event_name::EventName for Online {
  const NAME: &'static str = "online";
}

/// The `open` event.
#[derive(Debug, Clone, Copy)]
pub struct Open;

impl crate::rust::key_seal::KeySeal for Open {}

impl crate::rust::event_name::EventName for Open {
  const NAME: &'static str = "open";
}

/// The `orientationchange` event.
#[derive(Debug, Clone, Copy)]
pub struct OrientationChange;

impl crate::rust::key_seal::KeySeal for OrientationChange {}

impl crate::rust::event_name::EventName for OrientationChange {
  const NAME: &'static str = "orientationchange";
}

/// The `pagehide` event.
#[derive(Debug, Clone, Copy)]
pub struct PageHide;

impl crate::rust::key_seal::KeySeal for PageHide {}

impl crate::rust::event_name::EventName for PageHide {
  const NAME: &'static str = "pagehide";
}

/// The `pagereveal` event.
#[derive(Debug, Clone, Copy)]
pub struct PageReveal;

impl crate::rust::key_seal::KeySeal for PageReveal {}

impl crate::rust::event_name::EventName for PageReveal {
  const NAME: &'static str = "pagereveal";
}

/// The `pageshow` event.
#[derive(Debug, Clone, Copy)]
pub struct PageShow;

impl crate::rust::key_seal::KeySeal for PageShow {}

impl crate::rust::event_name::EventName for PageShow {
  const NAME: &'static str = "pageshow";
}

/// The `pageswap` event.
#[derive(Debug, Clone, Copy)]
pub struct PageSwap;

impl crate::rust::key_seal::KeySeal for PageSwap {}

impl crate::rust::event_name::EventName for PageSwap {
  const NAME: &'static str = "pageswap";
}

/// The `paste` event.
#[derive(Debug, Clone, Copy)]
pub struct Paste;

impl crate::rust::key_seal::KeySeal for Paste {}

impl crate::rust::event_name::EventName for Paste {
  const NAME: &'static str = "paste";
}

/// The `pause` event.
#[derive(Debug, Clone, Copy)]
pub struct Pause;

impl crate::rust::key_seal::KeySeal for Pause {}

impl crate::rust::event_name::EventName for Pause {
  const NAME: &'static str = "pause";
}

/// The `payerdetailchange` event.
#[derive(Debug, Clone, Copy)]
pub struct PayerDetailChange;

impl crate::rust::key_seal::KeySeal for PayerDetailChange {}

impl crate::rust::event_name::EventName for PayerDetailChange {
  const NAME: &'static str = "payerdetailchange";
}

/// The `paymentmethodchange` event.
#[derive(Debug, Clone, Copy)]
pub struct PaymentMethodChange;

impl crate::rust::key_seal::KeySeal for PaymentMethodChange {}

impl crate::rust::event_name::EventName for PaymentMethodChange {
  const NAME: &'static str = "paymentmethodchange";
}

impl crate::rust::key_seal::KeySeal for crate::rust::play::Play {}

impl crate::rust::event_name::EventName for crate::rust::play::Play {
  const NAME: &'static str = <crate::rust::play::Play as crate::rust::event_key::EventKey>::NAME;
}

/// The `playing` event.
#[derive(Debug, Clone, Copy)]
pub struct Playing;

impl crate::rust::key_seal::KeySeal for Playing {}

impl crate::rust::event_name::EventName for Playing {
  const NAME: &'static str = "playing";
}

/// The `pointercancel` event.
#[derive(Debug, Clone, Copy)]
pub struct PointerCancel;

impl crate::rust::key_seal::KeySeal for PointerCancel {}

impl crate::rust::event_name::EventName for PointerCancel {
  const NAME: &'static str = "pointercancel";
}

/// The `pointerdown` event.
#[derive(Debug, Clone, Copy)]
pub struct PointerDown;

impl crate::rust::key_seal::KeySeal for PointerDown {}

impl crate::rust::event_name::EventName for PointerDown {
  const NAME: &'static str = "pointerdown";
}

/// The `pointerenter` event.
#[derive(Debug, Clone, Copy)]
pub struct PointerEnter;

impl crate::rust::key_seal::KeySeal for PointerEnter {}

impl crate::rust::event_name::EventName for PointerEnter {
  const NAME: &'static str = "pointerenter";
}

/// The `pointerleave` event.
#[derive(Debug, Clone, Copy)]
pub struct PointerLeave;

impl crate::rust::key_seal::KeySeal for PointerLeave {}

impl crate::rust::event_name::EventName for PointerLeave {
  const NAME: &'static str = "pointerleave";
}

/// The `pointerlockchange` event.
#[derive(Debug, Clone, Copy)]
pub struct PointerLockChange;

impl crate::rust::key_seal::KeySeal for PointerLockChange {}

impl crate::rust::event_name::EventName for PointerLockChange {
  const NAME: &'static str = "pointerlockchange";
}

/// The `pointerlockerror` event.
#[derive(Debug, Clone, Copy)]
pub struct PointerLockError;

impl crate::rust::key_seal::KeySeal for PointerLockError {}

impl crate::rust::event_name::EventName for PointerLockError {
  const NAME: &'static str = "pointerlockerror";
}

/// The `pointermove` event.
#[derive(Debug, Clone, Copy)]
pub struct PointerMove;

impl crate::rust::key_seal::KeySeal for PointerMove {}

impl crate::rust::event_name::EventName for PointerMove {
  const NAME: &'static str = "pointermove";
}

/// The `pointerout` event.
#[derive(Debug, Clone, Copy)]
pub struct PointerOut;

impl crate::rust::key_seal::KeySeal for PointerOut {}

impl crate::rust::event_name::EventName for PointerOut {
  const NAME: &'static str = "pointerout";
}

/// The `pointerover` event.
#[derive(Debug, Clone, Copy)]
pub struct PointerOver;

impl crate::rust::key_seal::KeySeal for PointerOver {}

impl crate::rust::event_name::EventName for PointerOver {
  const NAME: &'static str = "pointerover";
}

/// The `pointerrawupdate` event.
#[derive(Debug, Clone, Copy)]
pub struct PointerRawUpdate;

impl crate::rust::key_seal::KeySeal for PointerRawUpdate {}

impl crate::rust::event_name::EventName for PointerRawUpdate {
  const NAME: &'static str = "pointerrawupdate";
}

/// The `pointerup` event.
#[derive(Debug, Clone, Copy)]
pub struct PointerUp;

impl crate::rust::key_seal::KeySeal for PointerUp {}

impl crate::rust::event_name::EventName for PointerUp {
  const NAME: &'static str = "pointerup";
}

/// The `popstate` event.
#[derive(Debug, Clone, Copy)]
pub struct PopState;

impl crate::rust::key_seal::KeySeal for PopState {}

impl crate::rust::event_name::EventName for PopState {
  const NAME: &'static str = "popstate";
}

/// The `prioritychange` event.
#[derive(Debug, Clone, Copy)]
pub struct PriorityChange;

impl crate::rust::key_seal::KeySeal for PriorityChange {}

impl crate::rust::event_name::EventName for PriorityChange {
  const NAME: &'static str = "prioritychange";
}

/// The `processorerror` event.
#[derive(Debug, Clone, Copy)]
pub struct ProcessorError;

impl crate::rust::key_seal::KeySeal for ProcessorError {}

impl crate::rust::event_name::EventName for ProcessorError {
  const NAME: &'static str = "processorerror";
}

/// The `progress` event.
#[derive(Debug, Clone, Copy)]
pub struct Progress;

impl crate::rust::key_seal::KeySeal for Progress {}

impl crate::rust::event_name::EventName for Progress {
  const NAME: &'static str = "progress";
}

/// The `ratechange` event.
#[derive(Debug, Clone, Copy)]
pub struct RateChange;

impl crate::rust::key_seal::KeySeal for RateChange {}

impl crate::rust::event_name::EventName for RateChange {
  const NAME: &'static str = "ratechange";
}

/// The `readystatechange` event.
#[derive(Debug, Clone, Copy)]
pub struct ReadyStateChange;

impl crate::rust::key_seal::KeySeal for ReadyStateChange {}

impl crate::rust::event_name::EventName for ReadyStateChange {
  const NAME: &'static str = "readystatechange";
}

/// The `rejectionhandled` event.
#[derive(Debug, Clone, Copy)]
pub struct RejectionHandled;

impl crate::rust::key_seal::KeySeal for RejectionHandled {}

impl crate::rust::event_name::EventName for RejectionHandled {
  const NAME: &'static str = "rejectionhandled";
}

/// The `release` event.
#[derive(Debug, Clone, Copy)]
pub struct Release;

impl crate::rust::key_seal::KeySeal for Release {}

impl crate::rust::event_name::EventName for Release {
  const NAME: &'static str = "release";
}

/// The `remove` event.
#[derive(Debug, Clone, Copy)]
pub struct Remove;

impl crate::rust::key_seal::KeySeal for Remove {}

impl crate::rust::event_name::EventName for Remove {
  const NAME: &'static str = "remove";
}

/// The `removesourcebuffer` event.
#[derive(Debug, Clone, Copy)]
pub struct RemoveSourceBuffer;

impl crate::rust::key_seal::KeySeal for RemoveSourceBuffer {}

impl crate::rust::event_name::EventName for RemoveSourceBuffer {
  const NAME: &'static str = "removesourcebuffer";
}

/// The `removetrack` event.
#[derive(Debug, Clone, Copy)]
pub struct RemoveTrack;

impl crate::rust::key_seal::KeySeal for RemoveTrack {}

impl crate::rust::event_name::EventName for RemoveTrack {
  const NAME: &'static str = "removetrack";
}

/// The `reset` event.
#[derive(Debug, Clone, Copy)]
pub struct Reset;

impl crate::rust::key_seal::KeySeal for Reset {}

impl crate::rust::event_name::EventName for Reset {
  const NAME: &'static str = "reset";
}

/// The `resize` event.
#[derive(Debug, Clone, Copy)]
pub struct Resize;

impl crate::rust::key_seal::KeySeal for Resize {}

impl crate::rust::event_name::EventName for Resize {
  const NAME: &'static str = "resize";
}

/// The `resourcetimingbufferfull` event.
#[derive(Debug, Clone, Copy)]
pub struct ResourceTimingBufferFull;

impl crate::rust::key_seal::KeySeal for ResourceTimingBufferFull {}

impl crate::rust::event_name::EventName for ResourceTimingBufferFull {
  const NAME: &'static str = "resourcetimingbufferfull";
}

/// The `resume` event.
#[derive(Debug, Clone, Copy)]
pub struct Resume;

impl crate::rust::key_seal::KeySeal for Resume {}

impl crate::rust::event_name::EventName for Resume {
  const NAME: &'static str = "resume";
}

/// The `scroll` event.
#[derive(Debug, Clone, Copy)]
pub struct Scroll;

impl crate::rust::key_seal::KeySeal for Scroll {}

impl crate::rust::event_name::EventName for Scroll {
  const NAME: &'static str = "scroll";
}

/// The `scrollend` event.
#[derive(Debug, Clone, Copy)]
pub struct ScrollEnd;

impl crate::rust::key_seal::KeySeal for ScrollEnd {}

impl crate::rust::event_name::EventName for ScrollEnd {
  const NAME: &'static str = "scrollend";
}

/// The `securitypolicyviolation` event.
#[derive(Debug, Clone, Copy)]
pub struct SecurityPolicyViolation;

impl crate::rust::key_seal::KeySeal for SecurityPolicyViolation {}

impl crate::rust::event_name::EventName for SecurityPolicyViolation {
  const NAME: &'static str = "securitypolicyviolation";
}

/// The `seeked` event.
#[derive(Debug, Clone, Copy)]
pub struct Seeked;

impl crate::rust::key_seal::KeySeal for Seeked {}

impl crate::rust::event_name::EventName for Seeked {
  const NAME: &'static str = "seeked";
}

/// The `seeking` event.
#[derive(Debug, Clone, Copy)]
pub struct Seeking;

impl crate::rust::key_seal::KeySeal for Seeking {}

impl crate::rust::event_name::EventName for Seeking {
  const NAME: &'static str = "seeking";
}

/// The `select` event.
#[derive(Debug, Clone, Copy)]
pub struct Select;

impl crate::rust::key_seal::KeySeal for Select {}

impl crate::rust::event_name::EventName for Select {
  const NAME: &'static str = "select";
}

/// The `selectedcandidatepairchange` event.
#[derive(Debug, Clone, Copy)]
pub struct SelectedCandidatePairChange;

impl crate::rust::key_seal::KeySeal for SelectedCandidatePairChange {}

impl crate::rust::event_name::EventName for SelectedCandidatePairChange {
  const NAME: &'static str = "selectedcandidatepairchange";
}

/// The `selectionchange` event.
#[derive(Debug, Clone, Copy)]
pub struct SelectionChange;

impl crate::rust::key_seal::KeySeal for SelectionChange {}

impl crate::rust::event_name::EventName for SelectionChange {
  const NAME: &'static str = "selectionchange";
}

/// The `selectstart` event.
#[derive(Debug, Clone, Copy)]
pub struct SelectStart;

impl crate::rust::key_seal::KeySeal for SelectStart {}

impl crate::rust::event_name::EventName for SelectStart {
  const NAME: &'static str = "selectstart";
}

/// The `shippingaddresschange` event.
#[derive(Debug, Clone, Copy)]
pub struct ShippingAddressChange;

impl crate::rust::key_seal::KeySeal for ShippingAddressChange {}

impl crate::rust::event_name::EventName for ShippingAddressChange {
  const NAME: &'static str = "shippingaddresschange";
}

/// The `shippingoptionchange` event.
#[derive(Debug, Clone, Copy)]
pub struct ShippingOptionChange;

impl crate::rust::key_seal::KeySeal for ShippingOptionChange {}

impl crate::rust::event_name::EventName for ShippingOptionChange {
  const NAME: &'static str = "shippingoptionchange";
}

/// The `show` event.
#[derive(Debug, Clone, Copy)]
pub struct Show;

impl crate::rust::key_seal::KeySeal for Show {}

impl crate::rust::event_name::EventName for Show {
  const NAME: &'static str = "show";
}

/// The `signalingstatechange` event.
#[derive(Debug, Clone, Copy)]
pub struct SignalingStateChange;

impl crate::rust::key_seal::KeySeal for SignalingStateChange {}

impl crate::rust::event_name::EventName for SignalingStateChange {
  const NAME: &'static str = "signalingstatechange";
}

/// The `slotchange` event.
#[derive(Debug, Clone, Copy)]
pub struct SlotChange;

impl crate::rust::key_seal::KeySeal for SlotChange {}

impl crate::rust::event_name::EventName for SlotChange {
  const NAME: &'static str = "slotchange";
}

/// The `sourceclose` event.
#[derive(Debug, Clone, Copy)]
pub struct SourceClose;

impl crate::rust::key_seal::KeySeal for SourceClose {}

impl crate::rust::event_name::EventName for SourceClose {
  const NAME: &'static str = "sourceclose";
}

/// The `sourceended` event.
#[derive(Debug, Clone, Copy)]
pub struct SourceEnded;

impl crate::rust::key_seal::KeySeal for SourceEnded {}

impl crate::rust::event_name::EventName for SourceEnded {
  const NAME: &'static str = "sourceended";
}

/// The `sourceopen` event.
#[derive(Debug, Clone, Copy)]
pub struct SourceOpen;

impl crate::rust::key_seal::KeySeal for SourceOpen {}

impl crate::rust::event_name::EventName for SourceOpen {
  const NAME: &'static str = "sourceopen";
}

/// The `stalled` event.
#[derive(Debug, Clone, Copy)]
pub struct Stalled;

impl crate::rust::key_seal::KeySeal for Stalled {}

impl crate::rust::event_name::EventName for Stalled {
  const NAME: &'static str = "stalled";
}

/// The `start` event.
#[derive(Debug, Clone, Copy)]
pub struct Start;

impl crate::rust::key_seal::KeySeal for Start {}

impl crate::rust::event_name::EventName for Start {
  const NAME: &'static str = "start";
}

/// The `statechange` event.
#[derive(Debug, Clone, Copy)]
pub struct StateChange;

impl crate::rust::key_seal::KeySeal for StateChange {}

impl crate::rust::event_name::EventName for StateChange {
  const NAME: &'static str = "statechange";
}

/// The `stop` event.
#[derive(Debug, Clone, Copy)]
pub struct Stop;

impl crate::rust::key_seal::KeySeal for Stop {}

impl crate::rust::event_name::EventName for Stop {
  const NAME: &'static str = "stop";
}

/// The `storage` event.
#[derive(Debug, Clone, Copy)]
pub struct StorageKey;

impl crate::rust::key_seal::KeySeal for StorageKey {}

impl crate::rust::event_name::EventName for StorageKey {
  const NAME: &'static str = "storage";
}

/// The `submit` event.
#[derive(Debug, Clone, Copy)]
pub struct Submit;

impl crate::rust::key_seal::KeySeal for Submit {}

impl crate::rust::event_name::EventName for Submit {
  const NAME: &'static str = "submit";
}

/// The `success` event.
#[derive(Debug, Clone, Copy)]
pub struct Success;

impl crate::rust::key_seal::KeySeal for Success {}

impl crate::rust::event_name::EventName for Success {
  const NAME: &'static str = "success";
}

/// The `suspend` event.
#[derive(Debug, Clone, Copy)]
pub struct Suspend;

impl crate::rust::key_seal::KeySeal for Suspend {}

impl crate::rust::event_name::EventName for Suspend {
  const NAME: &'static str = "suspend";
}

/// The `timeout` event.
#[derive(Debug, Clone, Copy)]
pub struct Timeout;

impl crate::rust::key_seal::KeySeal for Timeout {}

impl crate::rust::event_name::EventName for Timeout {
  const NAME: &'static str = "timeout";
}

/// The `timeupdate` event.
#[derive(Debug, Clone, Copy)]
pub struct TimeUpdate;

impl crate::rust::key_seal::KeySeal for TimeUpdate {}

impl crate::rust::event_name::EventName for TimeUpdate {
  const NAME: &'static str = "timeupdate";
}

/// The `toggle` event.
#[derive(Debug, Clone, Copy)]
pub struct Toggle;

impl crate::rust::key_seal::KeySeal for Toggle {}

impl crate::rust::event_name::EventName for Toggle {
  const NAME: &'static str = "toggle";
}

/// The `tonechange` event.
#[derive(Debug, Clone, Copy)]
pub struct ToneChange;

impl crate::rust::key_seal::KeySeal for ToneChange {}

impl crate::rust::event_name::EventName for ToneChange {
  const NAME: &'static str = "tonechange";
}

/// The `touchcancel` event.
#[derive(Debug, Clone, Copy)]
pub struct TouchCancel;

impl crate::rust::key_seal::KeySeal for TouchCancel {}

impl crate::rust::event_name::EventName for TouchCancel {
  const NAME: &'static str = "touchcancel";
}

/// The `touchend` event.
#[derive(Debug, Clone, Copy)]
pub struct TouchEnd;

impl crate::rust::key_seal::KeySeal for TouchEnd {}

impl crate::rust::event_name::EventName for TouchEnd {
  const NAME: &'static str = "touchend";
}

/// The `touchmove` event.
#[derive(Debug, Clone, Copy)]
pub struct TouchMove;

impl crate::rust::key_seal::KeySeal for TouchMove {}

impl crate::rust::event_name::EventName for TouchMove {
  const NAME: &'static str = "touchmove";
}

/// The `touchstart` event.
#[derive(Debug, Clone, Copy)]
pub struct TouchStart;

impl crate::rust::key_seal::KeySeal for TouchStart {}

impl crate::rust::event_name::EventName for TouchStart {
  const NAME: &'static str = "touchstart";
}

/// The `track` event.
#[derive(Debug, Clone, Copy)]
pub struct Track;

impl crate::rust::key_seal::KeySeal for Track {}

impl crate::rust::event_name::EventName for Track {
  const NAME: &'static str = "track";
}

impl crate::rust::key_seal::KeySeal for crate::rust::transition_cancel::TransitionCancel {}

impl crate::rust::event_name::EventName for crate::rust::transition_cancel::TransitionCancel {
  const NAME: &'static str =
    <crate::rust::transition_cancel::TransitionCancel as crate::rust::event_key::EventKey>::NAME;
}

impl crate::rust::key_seal::KeySeal for crate::rust::transition_end::TransitionEnd {}

impl crate::rust::event_name::EventName for crate::rust::transition_end::TransitionEnd {
  const NAME: &'static str =
    <crate::rust::transition_end::TransitionEnd as crate::rust::event_key::EventKey>::NAME;
}

/// The `transitionrun` event.
#[derive(Debug, Clone, Copy)]
pub struct TransitionRun;

impl crate::rust::key_seal::KeySeal for TransitionRun {}

impl crate::rust::event_name::EventName for TransitionRun {
  const NAME: &'static str = "transitionrun";
}

/// The `transitionstart` event.
#[derive(Debug, Clone, Copy)]
pub struct TransitionStart;

impl crate::rust::key_seal::KeySeal for TransitionStart {}

impl crate::rust::event_name::EventName for TransitionStart {
  const NAME: &'static str = "transitionstart";
}

/// The `uncapturederror` event.
#[derive(Debug, Clone, Copy)]
pub struct UncapturedError;

impl crate::rust::key_seal::KeySeal for UncapturedError {}

impl crate::rust::event_name::EventName for UncapturedError {
  const NAME: &'static str = "uncapturederror";
}

/// The `unhandledrejection` event.
#[derive(Debug, Clone, Copy)]
pub struct UnhandledRejection;

impl crate::rust::key_seal::KeySeal for UnhandledRejection {}

impl crate::rust::event_name::EventName for UnhandledRejection {
  const NAME: &'static str = "unhandledrejection";
}

/// The `unload` event.
#[derive(Debug, Clone, Copy)]
pub struct Unload;

impl crate::rust::key_seal::KeySeal for Unload {}

impl crate::rust::event_name::EventName for Unload {
  const NAME: &'static str = "unload";
}

/// The `unmute` event.
#[derive(Debug, Clone, Copy)]
pub struct Unmute;

impl crate::rust::key_seal::KeySeal for Unmute {}

impl crate::rust::event_name::EventName for Unmute {
  const NAME: &'static str = "unmute";
}

/// The `update` event.
#[derive(Debug, Clone, Copy)]
pub struct Update;

impl crate::rust::key_seal::KeySeal for Update {}

impl crate::rust::event_name::EventName for Update {
  const NAME: &'static str = "update";
}

/// The `updateend` event.
#[derive(Debug, Clone, Copy)]
pub struct UpdateEnd;

impl crate::rust::key_seal::KeySeal for UpdateEnd {}

impl crate::rust::event_name::EventName for UpdateEnd {
  const NAME: &'static str = "updateend";
}

/// The `updatefound` event.
#[derive(Debug, Clone, Copy)]
pub struct UpdateFound;

impl crate::rust::key_seal::KeySeal for UpdateFound {}

impl crate::rust::event_name::EventName for UpdateFound {
  const NAME: &'static str = "updatefound";
}

/// The `updatestart` event.
#[derive(Debug, Clone, Copy)]
pub struct UpdateStart;

impl crate::rust::key_seal::KeySeal for UpdateStart {}

impl crate::rust::event_name::EventName for UpdateStart {
  const NAME: &'static str = "updatestart";
}

/// The `upgradeneeded` event.
#[derive(Debug, Clone, Copy)]
pub struct UpgradeNeeded;

impl crate::rust::key_seal::KeySeal for UpgradeNeeded {}

impl crate::rust::event_name::EventName for UpgradeNeeded {
  const NAME: &'static str = "upgradeneeded";
}

/// The `versionchange` event.
#[derive(Debug, Clone, Copy)]
pub struct VersionChange;

impl crate::rust::key_seal::KeySeal for VersionChange {}

impl crate::rust::event_name::EventName for VersionChange {
  const NAME: &'static str = "versionchange";
}

/// The `visibilitychange` event.
#[derive(Debug, Clone, Copy)]
pub struct VisibilityChange;

impl crate::rust::key_seal::KeySeal for VisibilityChange {}

impl crate::rust::event_name::EventName for VisibilityChange {
  const NAME: &'static str = "visibilitychange";
}

/// The `voiceschanged` event.
#[derive(Debug, Clone, Copy)]
pub struct VoicesChanged;

impl crate::rust::key_seal::KeySeal for VoicesChanged {}

impl crate::rust::event_name::EventName for VoicesChanged {
  const NAME: &'static str = "voiceschanged";
}

/// The `volumechange` event.
#[derive(Debug, Clone, Copy)]
pub struct VolumeChange;

impl crate::rust::key_seal::KeySeal for VolumeChange {}

impl crate::rust::event_name::EventName for VolumeChange {
  const NAME: &'static str = "volumechange";
}

/// The `waiting` event.
#[derive(Debug, Clone, Copy)]
pub struct Waiting;

impl crate::rust::key_seal::KeySeal for Waiting {}

impl crate::rust::event_name::EventName for Waiting {
  const NAME: &'static str = "waiting";
}

/// The `waitingforkey` event.
#[derive(Debug, Clone, Copy)]
pub struct WaitingForKey;

impl crate::rust::key_seal::KeySeal for WaitingForKey {}

impl crate::rust::event_name::EventName for WaitingForKey {
  const NAME: &'static str = "waitingforkey";
}

/// The `webkitanimationend` event.
#[derive(Debug, Clone, Copy)]
pub struct WebkitAnimationEnd;

impl crate::rust::key_seal::KeySeal for WebkitAnimationEnd {}

impl crate::rust::event_name::EventName for WebkitAnimationEnd {
  const NAME: &'static str = "webkitanimationend";
}

/// The `webkitanimationiteration` event.
#[derive(Debug, Clone, Copy)]
pub struct WebkitAnimationIteration;

impl crate::rust::key_seal::KeySeal for WebkitAnimationIteration {}

impl crate::rust::event_name::EventName for WebkitAnimationIteration {
  const NAME: &'static str = "webkitanimationiteration";
}

/// The `webkitanimationstart` event.
#[derive(Debug, Clone, Copy)]
pub struct WebkitAnimationStart;

impl crate::rust::key_seal::KeySeal for WebkitAnimationStart {}

impl crate::rust::event_name::EventName for WebkitAnimationStart {
  const NAME: &'static str = "webkitanimationstart";
}

/// The `webkittransitionend` event.
#[derive(Debug, Clone, Copy)]
pub struct WebkitTransitionEnd;

impl crate::rust::key_seal::KeySeal for WebkitTransitionEnd {}

impl crate::rust::event_name::EventName for WebkitTransitionEnd {
  const NAME: &'static str = "webkittransitionend";
}

/// The `wheel` event.
#[derive(Debug, Clone, Copy)]
pub struct Wheel;

impl crate::rust::key_seal::KeySeal for Wheel {}

impl crate::rust::event_name::EventName for Wheel {
  const NAME: &'static str = "wheel";
}
