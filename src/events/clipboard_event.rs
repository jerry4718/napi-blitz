//! `ClipboardEvent` layer — extends `Event`.

use crate::events::{base::EventLayer, drag_event::DataTransferLayer};
use napi::{Error, Result};
use napi_helpers::inherits::{Constructed, LayerRef, Super, proc::layer};

/// Own block of the `ClipboardEvent` class.
#[layer]
pub struct ClipboardEventLayer {
    pub(crate) clipboard_data: LayerRef<DataTransferLayer>,
}

#[layer(js_name = "ClipboardEvent")]
impl ClipboardEventLayer {
    #[layer(parent)]
    type Parent = EventLayer;

    #[layer(constructor)]
    fn build(_sup: Super<EventLayer>) -> Result<Constructed<Self>> {
        Err(Error::from_reason(
            "ClipboardEvent is dispatched by the engine, not constructed directly",
        ))
    }

    #[layer(getter)]
    fn clipboard_data(&self) -> LayerRef<DataTransferLayer> {
        self.clipboard_data.clone()
    }
}
