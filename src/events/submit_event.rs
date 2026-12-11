//! `SubmitEvent` layer — extends `Event`.

use crate::{
    dom::layers::HTMLElementLayer,
    events::base::{EventInit, EventLayer},
};
use napi::{
    Env, Result,
    bindgen_prelude::{FnArgs, Object},
};
use napi_helpers::{
    anything::Anything,
    inherits::{Constructed, LayerRef, Super, proc::layer},
};

/// `dictionary SubmitEventInit : EventInit { HTMLElement? submitter = null; }`
#[napi(object)]
#[derive(Default)]
pub struct SubmitEventInit {
    #[napi(ts_type = "HTMLElement | null")]
    pub submitter: Option<Anything>,
    pub bubbles: Option<bool>,
    pub cancelable: Option<bool>,
    pub composed: Option<bool>,
}

/// Own block of the `SubmitEvent` class.
#[layer]
pub struct SubmitEventLayer {
    pub(crate) submitter: Option<LayerRef<HTMLElementLayer>>,
}

#[layer(js_name = "SubmitEvent")]
impl SubmitEventLayer {
    #[layer(parent)]
    type Parent = EventLayer;

    #[layer(constructor)]
    fn build(
        type_: String,
        init: Option<SubmitEventInit>,
        env: &Env,
        sup: Super<EventLayer>,
    ) -> Result<Constructed<Self>> {
        let SubmitEventInit {
            submitter,
            bubbles,
            cancelable,
            composed,
        } = init.unwrap_or_default();
        let done = sup.call(FnArgs::from((
            type_,
            Some(EventInit {
                bubbles,
                cancelable,
                composed,
            }),
        )))?;
        let submitter = match submitter {
            Some(Anything::Object(other)) => {
                let value = other.raw_value(env)?;
                let object = Object::from_raw(env.raw(), value);
                Some(LayerRef::<HTMLElementLayer>::new(env, &object)?)
            }
            _ => None,
        };
        Ok(Constructed::new(done, Self { submitter }))
    }

    #[layer(getter, ts_return_type = "HTMLElement | null")]
    fn submitter(&self) -> Option<LayerRef<HTMLElementLayer>> {
        self.submitter.clone()
    }
}
