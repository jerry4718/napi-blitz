//! `TransitionEvent` layer — extends `Event`.

use crate::events::base::{EventInit, EventLayer};
use napi::{Result, bindgen_prelude::FnArgs};
use napi_helpers::inherits::{Constructed, Super, proc::layer};

/// `dictionary TransitionEventInit : EventInit { DOMString propertyName = ""; double elapsedTime = 0; DOMString pseudoElement = ""; }`
#[napi(object)]
#[derive(Default)]
pub struct TransitionEventInit {
    pub property_name: Option<String>,
    pub elapsed_time: Option<f64>,
    pub pseudo_element: Option<String>,
    pub bubbles: Option<bool>,
    pub cancelable: Option<bool>,
    pub composed: Option<bool>,
}

/// Own block of the `TransitionEvent` class.
#[layer]
pub struct TransitionEventLayer {
    pub(crate) property_name: String,
    pub(crate) elapsed_time: f64,
    pub(crate) pseudo_element: String,
}

#[layer(js_name = "TransitionEvent")]
impl TransitionEventLayer {
    #[layer(parent)]
    type Parent = EventLayer;

    #[layer(constructor)]
    fn build(
        type_: String,
        init: Option<TransitionEventInit>,
        sup: Super<EventLayer>,
    ) -> Result<Constructed<Self>> {
        let TransitionEventInit {
            property_name,
            elapsed_time,
            pseudo_element,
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
        Ok(Constructed::new(
            done,
            Self {
                property_name: property_name.unwrap_or_default(),
                elapsed_time: elapsed_time.unwrap_or_default(),
                pseudo_element: pseudo_element.unwrap_or_default(),
            },
        ))
    }

    #[layer(getter)]
    fn property_name(&self) -> String {
        self.property_name.clone()
    }

    #[layer(getter)]
    fn elapsed_time(&self) -> f64 {
        self.elapsed_time
    }

    #[layer(getter)]
    fn pseudo_element(&self) -> String {
        self.pseudo_element.clone()
    }
}
