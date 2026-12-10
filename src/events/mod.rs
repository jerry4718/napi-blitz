//! Event layers for the DOM hierarchy, mirroring the boa-gui-runtime
//! design: each event class holds its own scalar fields, constructed
//! directly from the blitz event payload (no JS-factory/payload shim).

pub mod base;

// Module order matters for the `#[layer]` extends resolution: the parent
// layer's struct must be expanded before the child's impl (the layer
// registry is build-order dependent). List parents before their children.
mod ui_event;
mod composition_event;
mod focus_event;
mod input_event;
mod keyboard_event;
mod mouse_event;
mod pointer_event;
mod touch_event;
mod drag_event;
mod wheel_event;

pub(crate) use composition_event::CompositionEventLayer;
pub(crate) use drag_event::{DataTransferLayer, DragEventLayer};
pub(crate) use focus_event::FocusEventLayer;
pub(crate) use input_event::InputEventLayer;
pub(crate) use keyboard_event::KeyboardEventLayer;
pub(crate) use mouse_event::MouseEventLayer;
pub(crate) use pointer_event::PointerEventLayer;
pub(crate) use touch_event::{TouchEventLayer, TouchLayer};
pub(crate) use ui_event::UIEventLayer;
pub(crate) use wheel_event::WheelEventLayer;

use crate::events::base::{DispatchTarget, EventLayer};
use blitz::traits::events::{BlitzImeEvent, DomEventData};
use napi::{Env, Result, bindgen_prelude::Object};
use napi_helpers::inherits::{from_chain, layer_chain};

/// Build the most specific `Event` layer chain for a blitz payload and
/// materialize the JS instance from Rust data (no `new Event(...)` path).
pub(crate) fn build_event<'env>(
    env: &'env Env,
    event_type: &str,
    data: &DomEventData,
    bubbles: bool,
    cancelable: bool,
) -> Result<Object<'env>> {
    let event = EventLayer::with_init(event_type, bubbles, cancelable, false);

    let base_chain = layer_chain!(event, UIEventLayer::default());

    match data {
        DomEventData::PointerMove(e)
        | DomEventData::PointerDown(e)
        | DomEventData::PointerUp(e)
        | DomEventData::PointerOver(e)
        | DomEventData::PointerOut(e)
        | DomEventData::PointerEnter(e)
        | DomEventData::PointerLeave(e)
        | DomEventData::Click(e)
        | DomEventData::ContextMenu(e)
        | DomEventData::DoubleClick(e)
        | DomEventData::AuxClick(e) => {
            from_chain!(
                (PointerEventLayer, env),
                ..base_chain,
                MouseEventLayer::from_blitz(e),
                PointerEventLayer::from_blitz(e),
            )
        }
        DomEventData::MouseMove(e)
        | DomEventData::MouseDown(e)
        | DomEventData::MouseUp(e)
        | DomEventData::MouseOver(e)
        | DomEventData::MouseOut(e)
        | DomEventData::MouseEnter(e)
        | DomEventData::MouseLeave(e) => {
            from_chain!(
                (MouseEventLayer, env),
                ..base_chain,
                MouseEventLayer::from_blitz(e),
            )
        }
        DomEventData::Wheel(e) => {
            from_chain!(
                (WheelEventLayer, env),
                ..base_chain,
                MouseEventLayer::from_blitz_wheel(e),
                WheelEventLayer::from_blitz(e),
            )
        }
        DomEventData::KeyDown(e) | DomEventData::KeyUp(e) | DomEventData::KeyPress(e) => {
            from_chain!(
                (KeyboardEventLayer, env),
                ..base_chain,
                KeyboardEventLayer::from_blitz(e),
            )
        }
        DomEventData::Input(e) => {
            from_chain!(
                (InputEventLayer, env),
                ..base_chain,
                InputEventLayer {
                    data: e.value.clone()
                },
            )
        }
        DomEventData::Ime(e) => {
            let data = match e {
                BlitzImeEvent::Commit(s) => s.clone(),
                BlitzImeEvent::Preedit(s, _) => s.clone(),
                _ => String::new(),
            };
            from_chain!(
                (CompositionEventLayer, env),
                ..base_chain,
                CompositionEventLayer { data },
            )
        }
        DomEventData::Focus(_)
        | DomEventData::Blur(_)
        | DomEventData::FocusIn(_)
        | DomEventData::FocusOut(_) => {
            from_chain!(
                (FocusEventLayer, env),
                ..base_chain,
                FocusEventLayer {
                    related_target: DispatchTarget::None,
                },
            )
        }
        DomEventData::PointerCancel(e)
        | DomEventData::GotPointerCapture(e)
        | DomEventData::LostPointerCapture(e) => {
            from_chain!(
                (PointerEventLayer, env),
                ..base_chain,
                MouseEventLayer::from_blitz(e),
                PointerEventLayer::from_blitz(e),
            )
        }
        DomEventData::DragEnter(e)
        | DomEventData::DragOver(e)
        | DomEventData::DragLeave(e)
        | DomEventData::Drop(e) => {
            let data_transfer = DataTransferLayer::from_arc(env, &e.data_transfer)?;
            from_chain!(
                (DragEventLayer, env),
                ..base_chain,
                MouseEventLayer::from_blitz_drag(e),
                DragEventLayer { data_transfer },
            )
        }
        DomEventData::TouchStart(e)
        | DomEventData::TouchMove(e)
        | DomEventData::TouchEnd(e)
        | DomEventData::TouchCancel(e) => {
            let active = e.active_pointers.borrow();
            let mut touches = Vec::with_capacity(active.len());
            for pointer in active.iter() {
                touches.push(TouchLayer::from_blitz(env, pointer)?);
            }
            // TODO(touch): reuse the `Touch` instance from `touches` by
            // `e.id` instead of building a new one, so all three lists refer
            // to the same object for one contact. Needs touch input injection
            // in tests before the identity can be asserted.
            let changed_touches = vec![TouchLayer::from_blitz(env, e)?];
            from_chain!(
                (TouchEventLayer, env),
                ..base_chain,
                TouchEventLayer {
                    touches: touches.clone(),
                    target_touches: touches,
                    changed_touches,
                    ctrl_key: e.mods.ctrl(),
                    alt_key: e.mods.alt(),
                    shift_key: e.mods.shift(),
                    meta_key: e.mods.meta(),
                },
            )
        }
        // `scroll`/`scrollend` are plain events and `resize` a UIEvent, none
        // carries members of its own; the Apple keybinding notification is
        // internal and has no DOM counterpart.
        DomEventData::Scroll(_)
        | DomEventData::ScrollEnd(_)
        | DomEventData::Resize(_)
        | DomEventData::AppleStandardKeybinding(_) => {
            from_chain!((UIEventLayer, env), ..base_chain)
        }
    }
}
