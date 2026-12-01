//! `TouchEvent` and `Touch` layers.

use crate::events::{
    base::{DispatchTarget, EventTargetLayer},
    ui_event::UIEventLayer,
};
use blitz::traits::events::BlitzPointerEvent;
use napi::{Env, Error, Result};
use napi_helpers::inherits::{Constructed, LayerRef, RootLayer, Super, from_chain, proc::layer};

/// Own block of the `Touch` class: one contact point of a touch event.
#[layer]
pub struct TouchLayer {
    #[layer(getter)]
    pub identifier: i32,
    pub target: DispatchTarget,
    #[layer(getter)]
    pub client_x: f64,
    #[layer(getter)]
    pub client_y: f64,
    #[layer(getter)]
    pub page_x: f64,
    #[layer(getter)]
    pub page_y: f64,
    #[layer(getter)]
    pub screen_x: f64,
    #[layer(getter)]
    pub screen_y: f64,
    #[layer(getter)]
    pub radius_x: f64,
    #[layer(getter)]
    pub radius_y: f64,
    #[layer(getter)]
    pub rotation_angle: f64,
    #[layer(getter)]
    pub force: f64,
}

impl TouchLayer {
    /// Materialize a `Touch` for one blitz pointer payload.
    pub(crate) fn from_blitz(env: &Env, e: &BlitzPointerEvent) -> Result<LayerRef<Self>> {
        let obj = from_chain!(
            (TouchLayer, env),
            TouchLayer {
                identifier: e.id.as_i32(),
                target: DispatchTarget::None,
                client_x: e.coords.client_x as f64,
                client_y: e.coords.client_y as f64,
                page_x: e.coords.page_x as f64,
                page_y: e.coords.page_y as f64,
                screen_x: e.coords.screen_x as f64,
                screen_y: e.coords.screen_y as f64,
                radius_x: 0.0,
                radius_y: 0.0,
                rotation_angle: 0.0,
                force: e.details.pressure,
            },
        )?;
        LayerRef::new(env, &obj)
    }
}

#[layer(js_name = "Touch")]
impl TouchLayer {
    #[layer(parent)]
    type Parent = RootLayer;

    #[layer(constructor)]
    fn build(_sup: Super<RootLayer>) -> Result<Constructed<Self>> {
        Err(Error::from_reason(
            "Touch cannot be constructed directly; it is created by TouchEvent",
        ))
    }

    #[layer(getter)]
    fn target(&self, env: &Env) -> Result<Option<LayerRef<EventTargetLayer>>> {
        self.target.resolve(env)
    }
}

/// Own block of the `TouchEvent` class.
#[layer]
pub struct TouchEventLayer {
    pub(crate) touches: Vec<LayerRef<TouchLayer>>,
    pub(crate) target_touches: Vec<LayerRef<TouchLayer>>,
    pub(crate) changed_touches: Vec<LayerRef<TouchLayer>>,
    #[layer(getter)]
    pub ctrl_key: bool,
    #[layer(getter)]
    pub alt_key: bool,
    #[layer(getter)]
    pub shift_key: bool,
    #[layer(getter)]
    pub meta_key: bool,
}

#[layer(js_name = "TouchEvent")]
impl TouchEventLayer {
    #[layer(parent)]
    type Parent = UIEventLayer;

    #[layer(constructor)]
    fn build(_sup: Super<UIEventLayer>) -> Result<Constructed<Self>> {
        Err(Error::from_reason(
            "TouchEvent is dispatched by the engine, not constructed directly",
        ))
    }

    /// All currently active touch points on the surface.
    #[layer(getter)]
    fn touches(&self) -> Vec<LayerRef<TouchLayer>> {
        self.touches.clone()
    }

    /// Touch points whose target is the event target.
    #[layer(getter)]
    fn target_touches(&self) -> Vec<LayerRef<TouchLayer>> {
        self.target_touches.clone()
    }

    /// Touch points that changed in this event.
    #[layer(getter)]
    fn changed_touches(&self) -> Vec<LayerRef<TouchLayer>> {
        self.changed_touches.clone()
    }
}
