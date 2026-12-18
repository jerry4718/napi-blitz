//! The `Selection` layer — document text selection.

use std::{cell::Cell, rc::Rc};

use blitz::dom::{BaseDocument, Node, NodeData, NodeId};
use napi::{Error, Result, Status, bindgen_prelude::Object};
use napi_helpers::inherits::{Constructed, RootLayer, Super, proc::layer, with_own};

use crate::dom::{layers::node::NodeLayer, shared::doc::SharedDocument};

type Point = (NodeId, usize);
/// A selection range with its endpoints reduced to stable node locations
/// (parent + anonymous sibling index for anonymous inline roots).
type Range = (NodeId, Option<usize>, usize, usize);

/// Own block of the `Selection` class.
#[layer]
pub struct SelectionLayer {
    pub(crate) shared_doc: Rc<SharedDocument>,
    /// DOM-level endpoints set through `setBaseAndExtent`. Cleared when a
    /// pointer selection replaces the rendered range.
    points: Cell<Option<[Point; 2]>>,
    /// Snapshot of the rendered selection at the time `points` were applied.
    rendered_range: Cell<Option<[Range; 2]>>,
}

impl SelectionLayer {
    pub(crate) fn new(shared_doc: Rc<SharedDocument>) -> Self {
        Self {
            shared_doc,
            points: Cell::new(None),
            rendered_range: Cell::new(None),
        }
    }
}

#[layer(js_name = "Selection")]
impl SelectionLayer {
    #[layer(parent)]
    type Parent = RootLayer;

    #[layer(constructor)]
    fn build(_sup: Super<RootLayer>) -> Result<Constructed<Self>> {
        Err(Error::from_reason(
            "Selection cannot be constructed directly; use document.getSelection()",
        ))
    }

    /// `selection.setBaseAndExtent(anchorNode, anchorOffset, focusNode, focusOffset)`
    #[layer]
    fn set_base_and_extent(
        &self,
        anchor_node: Object,
        anchor_offset: u32,
        focus_node: Object,
        focus_offset: u32,
    ) -> Result<()> {
        let anchor = with_own::<NodeLayer, _>(&anchor_node, |node| node.node_id)?;
        let focus = with_own::<NodeLayer, _>(&focus_node, |node| node.node_id)?;
        let points = [
            (anchor, anchor_offset as usize),
            (focus, focus_offset as usize),
        ];

        let mut doc = self.shared_doc.base_mut();
        for &(id, offset) in &points {
            let Some(node) = doc.get_node(id) else {
                return Ok(());
            };
            let length = match &node.data {
                NodeData::Text(text) => text.content.encode_utf16().count(),
                NodeData::Comment { contents } => contents.encode_utf16().count(),
                _ => node.children.len(),
            };
            if offset > length {
                return Err(Error::new(
                    Status::InvalidArg,
                    "Selection offset exceeds the node's length",
                ));
            }
        }
        if points.iter().any(|&(id, _)| {
            !doc.get_node(id)
                .is_some_and(|node| node.flags.is_in_document())
        }) {
            return Ok(());
        }
        doc.resolve_at_frame_time();
        apply_points(&mut doc, points);
        self.points.set(Some(points));
        self.rendered_range.set(range_endpoints(&doc));
        Ok(())
    }

    #[layer(js_name = "toString")]
    fn selected_text(&self) -> String {
        let mut doc = self.shared_doc.base_mut();
        // A pointer selection replaces a selection previously made by script.
        if range_endpoints(&doc) != self.rendered_range.get() {
            self.points.set(None);
        }
        doc.resolve_at_frame_time();
        if let Some(points) = self.points.get() {
            apply_points(&mut doc, points);
            self.rendered_range.set(range_endpoints(&doc));
        }
        doc.get_selected_text().unwrap_or_default()
    }

    #[layer]
    fn remove_all_ranges(&self) {
        self.points.set(None);
        self.rendered_range.set(None);
        self.shared_doc.base_mut().clear_text_selection();
    }

    #[layer]
    fn empty(&self) {
        self.remove_all_ranges();
    }
}

fn range_endpoints(doc: &BaseDocument) -> Option<[Range; 2]> {
    let ranges = doc.get_text_selection_ranges();
    let stable_range = |&(id, start, end): &(NodeId, usize, usize)| {
        let node = doc.get_node(id)?;
        // Anonymous inline roots are rebuilt, so compare their stable location.
        let (id, index) = if node.is_anonymous() {
            let parent = doc.get_node(node.parent?)?;
            let children = parent.layout_children.borrow();
            let index = children
                .as_ref()?
                .iter()
                .take_while(|&&child| child != node.id)
                .filter(|&&child| doc.get_node(child).is_some_and(Node::is_anonymous))
                .count();
            (parent.id, Some(index))
        } else {
            (id, None)
        };
        Some((id, index, start, end))
    };
    Some([
        stable_range(ranges.first()?)?,
        stable_range(ranges.last()?)?,
    ])
}

fn apply_points(doc: &mut BaseDocument, points: [Point; 2]) {
    match (
        rendered_point(doc, points[0]),
        rendered_point(doc, points[1]),
    ) {
        (Some((anchor, start)), Some((focus, end))) => {
            doc.set_text_selection(anchor, start, focus, end)
        }
        _ => doc.clear_text_selection(),
    }
}

fn rendered_point(doc: &BaseDocument, point: Point) -> Option<Point> {
    own_point(doc, point).or_else(|| {
        // An element that renders nothing in an inline layout (e.g. an empty
        // `<span>`) is positioned by the content next to it.
        let node = doc.get_node(point.0)?;
        let root = inline_root(doc, node.id).filter(|&root| root != node.id)?;
        adjacent_point(doc, node.id, root)
    })
}

/// The rendered position of `point` from its own node and descendants.
fn own_point(doc: &BaseDocument, point: Point) -> Option<Point> {
    let node = doc.get_node(point.0)?;
    if !node.flags.is_in_document() {
        return None;
    }
    // A point in a comment renders where the comment sits in its parent.
    if matches!(&node.data, NodeData::Comment { .. }) {
        let parent = doc.get_node(node.parent?)?;
        let index = parent.children.iter().position(|&id| id == node.id)?;
        return rendered_point(doc, (parent.id, index));
    }
    if let Some(root) = inline_root(doc, node.id) {
        let layout = doc
            .get_node(root)?
            .element_data()?
            .inline_layout_data
            .as_ref()?;
        let source = match &node.data {
            NodeData::Text(data) => Some(utf16_to_byte_offset(&data.content, point.1)),
            // Inline boxes and `<br>` map as one unit: before and after the element.
            NodeData::Element(_) if node.id != root => Some(usize::from(point.1 > 0)),
            _ => None,
        };
        if let Some(offset) =
            source.and_then(|source| layout.offset_map.layout_offset(node.id.as_u64(), source))
        {
            return Some((root, offset));
        }
    }

    // Block containers have no inline layout of their own. Use the adjacent text.
    let offset = point.1.min(node.children.len());
    node.children[offset..]
        .iter()
        .find_map(|&id| subtree_point(doc, id, false))
        .or_else(|| {
            node.children[..offset]
                .iter()
                .rev()
                .find_map(|&id| subtree_point(doc, id, true))
        })
}

/// The rendered position of the nearest content after `id` (or else before it)
/// inside the inline formatting context of `root`, or the start of `root` if
/// it has none.
fn adjacent_point(doc: &BaseDocument, mut id: NodeId, root: NodeId) -> Option<Point> {
    while id != root {
        let parent = doc.get_node(doc.get_node(id)?.parent?)?;
        let index = parent.children.iter().position(|&child| child == id)?;
        let point = parent.children[index + 1..]
            .iter()
            .find_map(|&id| subtree_point(doc, id, false))
            .or_else(|| {
                parent.children[..index]
                    .iter()
                    .rev()
                    .find_map(|&id| subtree_point(doc, id, true))
            });
        if point.is_some() {
            return point;
        }
        id = parent.id;
    }
    Some((root, 0))
}

fn inline_root(doc: &BaseDocument, mut id: NodeId) -> Option<NodeId> {
    loop {
        let node = doc.get_node(id)?;
        if node
            .element_data()
            .is_some_and(|element| element.inline_layout_data.is_some())
        {
            return Some(id);
        }
        id = node.layout_parent.get()?;
    }
}

fn subtree_point(doc: &BaseDocument, id: NodeId, end: bool) -> Option<Point> {
    let node = doc.get_node(id)?;
    if matches!(&node.data, NodeData::Comment { .. }) {
        return None;
    }
    if let NodeData::Text(data) = &node.data {
        let offset = if end {
            data.content.encode_utf16().count()
        } else {
            0
        };
        return own_point(doc, (id, offset));
    }
    if node.children.is_empty() {
        return own_point(doc, (id, usize::from(end)));
    }
    if end {
        node.children
            .iter()
            .rev()
            .find_map(|&id| subtree_point(doc, id, end))
    } else {
        node.children
            .iter()
            .find_map(|&id| subtree_point(doc, id, end))
    }
}

fn utf16_to_byte_offset(text: &str, utf16_offset: usize) -> usize {
    let mut units = 0;
    for (index, c) in text.char_indices() {
        if units >= utf16_offset {
            return index;
        }
        units += c.len_utf16();
    }
    text.len()
}
