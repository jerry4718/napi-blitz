//! `DragEvent` and `DataTransfer` layers.

use crate::events::mouse_event::MouseEventLayer;
use blitz::traits::events::BlitzDataTransferArc;
use napi::{Env, Error, Result};
use napi_helpers::inherits::{Constructed, LayerRef, RootLayer, Super, from_chain, proc::layer};

/// Own block of the `DataTransfer` class: the drag data store shared by
/// every event of one drag.
#[layer]
pub struct DataTransferLayer {
    pub(crate) transfer: BlitzDataTransferArc,
}

impl DataTransferLayer {
    /// Wrap the drag's shared data store for JS.
    pub(crate) fn from_arc(
        env: &Env,
        transfer: &BlitzDataTransferArc,
    ) -> Result<LayerRef<DataTransferLayer>> {
        let obj = from_chain!(
            (DataTransferLayer, env),
            DataTransferLayer {
                transfer: transfer.clone(),
            },
        )?;
        LayerRef::new(env, &obj)
    }
}

#[layer(js_name = "DataTransfer")]
impl DataTransferLayer {
    #[layer(parent)]
    type Parent = RootLayer;

    #[layer(constructor)]
    fn build(_sup: Super<RootLayer>) -> Result<Constructed<Self>> {
        Err(Error::from_reason(
            "DataTransfer cannot be constructed directly; it is created by DragEvent",
        ))
    }

    /// The formats the drag carries (`text/plain`, `Files`, ...).
    #[layer(getter)]
    fn types(&self) -> Vec<String> {
        self.transfer.borrow().types()
    }

    /// Dragged files as filesystem paths; `File` objects are not exposed yet.
    #[layer(getter)]
    fn files(&self) -> Vec<String> {
        self.transfer
            .borrow()
            .files()
            .map(|path| path.display().to_string())
            .collect()
    }

    #[layer(getter)]
    fn effect_allowed(&self) -> String {
        self.transfer.borrow().effect_allowed_str().to_string()
    }

    #[layer(setter)]
    fn set_effect_allowed(&mut self, value: String) {
        self.transfer.borrow_mut().set_effect_allowed_str(&value);
    }

    #[layer(getter)]
    fn drop_effect(&self) -> String {
        self.transfer.borrow().drop_effect().as_str().to_string()
    }

    #[layer(setter)]
    fn set_drop_effect(&mut self, value: String) {
        self.transfer.borrow_mut().set_drop_effect_str(&value);
    }

    #[layer]
    fn get_data(&self, format: String) -> Option<String> {
        self.transfer.borrow().get_data(&format)
    }

    #[layer]
    fn set_data(&mut self, format: String, data: String) -> Result<()> {
        self.transfer
            .borrow_mut()
            .set_data(&format, &data)
            .map_err(Error::from_reason)
    }

    #[layer]
    fn clear_data(&mut self, format: Option<String>) -> Result<()> {
        self.transfer
            .borrow_mut()
            .clear_data(format.as_deref())
            .map_err(Error::from_reason)
    }
}

/// Own block of the `DragEvent` class.
#[layer]
pub struct DragEventLayer {
    pub(crate) data_transfer: LayerRef<DataTransferLayer>,
}

#[layer(js_name = "DragEvent")]
impl DragEventLayer {
    #[layer(parent)]
    type Parent = MouseEventLayer;

    #[layer(constructor)]
    fn build(_sup: Super<MouseEventLayer>) -> Result<Constructed<Self>> {
        Err(Error::from_reason(
            "DragEvent is dispatched by the engine, not constructed directly",
        ))
    }

    #[layer(getter)]
    fn data_transfer(&self) -> LayerRef<DataTransferLayer> {
        self.data_transfer.clone()
    }
}
