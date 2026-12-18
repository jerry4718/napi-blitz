//! The `Document` layer — document-level queries and node creation.

use std::{cell::RefCell, rc::Rc};

use blitz::dom::{Attribute as BlitzAttribute, LocalName, Node, local_name};
use napi::{Env, Error, Result};
use napi_helpers::inherits::{Constructed, LayerRef, Super, from_chain, proc::layer};

use crate::dom::{
    layers::{
        comment::CommentLayer, element::ElementLayer, node::NodeLayer, selection::SelectionLayer,
        text::TextLayer,
    },
    shared::{
        doc::SharedDocument,
        ops::{AttrInit, make_qual_name},
        wrap_node_ref,
    },
};

/// Own block of the `Document` class. The blitz document node is always
/// the root node, so the members here work off `doc` alone (the parent
/// `NodeLayer` slot carries the `node_id`).
#[layer]
pub struct DocumentLayer {
    pub(crate) shared: Rc<SharedDocument>,
    pub(crate) selection: RefCell<Option<LayerRef<SelectionLayer>>>,
}

#[layer(js_name = "Document")]
impl DocumentLayer {
    #[layer(parent)]
    type Parent = NodeLayer;

    #[layer(constructor)]
    fn build(_sup: Super<NodeLayer>) -> Result<Constructed<Self>> {
        Err(Error::from_reason(
            "Document is abstract; use createDocument",
        ))
    }

    #[layer]
    fn query_selector(
        &self,
        env: &Env,
        selector: String,
    ) -> Result<Option<LayerRef<ElementLayer>>> {
        let state = self.shared.base();
        state
            .query_selector(&selector)
            .map_err(|err| Error::from_reason(format!("query_selector: {err:?}")))?
            .map(|id| wrap_node_ref(&self.shared, env, id))
            .transpose()
    }

    #[layer]
    fn query_selector_all(
        &self,
        env: &Env,
        selector: String,
    ) -> Result<Vec<LayerRef<ElementLayer>>> {
        let state = self.shared.base();
        let ids = state
            .query_selector_all(&selector)
            .map_err(|err| Error::from_reason(format!("query_selector_all: {err:?}")))?;
        ids.into_iter()
            .map(|id| wrap_node_ref(&self.shared, env, id))
            .collect()
    }

    #[layer]
    fn get_element_by_id(&self, env: &Env, id: String) -> Result<Option<LayerRef<ElementLayer>>> {
        self.shared
            .base()
            .get_element_by_id(&id)
            .map(|node_id| wrap_node_ref(&self.shared, env, node_id))
            .transpose()
    }

    /// `document.getSelection()` — the document's `Selection`, created on
    /// first access and reused afterwards.
    #[layer]
    fn get_selection(&self, env: &Env) -> Result<LayerRef<SelectionLayer>> {
        if let Some(selection) = self.selection.borrow().clone() {
            return Ok(selection);
        }
        let object = from_chain!(
            (SelectionLayer, env),
            SelectionLayer::new(Rc::clone(&self.shared)),
        )?;
        let selection = LayerRef::<SelectionLayer>::new(env, &object)?;
        *self.selection.borrow_mut() = Some(selection.clone());
        Ok(selection)
    }

    #[layer]
    fn get_elements_by_tag_name(
        &self,
        env: &Env,
        name: String,
    ) -> Result<Vec<LayerRef<ElementLayer>>> {
        let doc = self.shared.clone();
        // Tag matching is ASCII case-insensitive per the HTML spec.
        let name = name.to_ascii_lowercase();
        let root = doc.base().root_node().id;
        let ids = doc.dfs(root, |n| name == "*" || is_element_with_tag(n, &name));
        ids.into_iter()
            .map(|id| wrap_node_ref(&doc, env, id))
            .collect()
    }

    #[layer]
    fn get_elements_by_class_name(
        &self,
        env: &Env,
        class_name: String,
    ) -> Result<Vec<LayerRef<ElementLayer>>> {
        let doc = self.shared.clone();
        let root = doc.base().root_node().id;
        let ids = doc.dfs(root, |n| {
            n.attr(local_name!("class"))
                .map(|c| c.split_whitespace().any(|w| w == class_name))
                .unwrap_or(false)
        });
        ids.into_iter()
            .map(|id| wrap_node_ref(&doc, env, id))
            .collect()
    }

    #[layer]
    fn create_element(
        &mut self,
        env: &Env,
        local_name: String,
        namespace: Option<String>,
        attrs: Option<Vec<AttrInit>>,
    ) -> Result<LayerRef<ElementLayer>> {
        let mut state = self.shared.base_mut();
        let mut mutator = state.mutate();
        let qn = make_qual_name(&local_name, namespace.as_deref());
        let attr_vec: Vec<BlitzAttribute> = attrs
            .unwrap_or_default()
            .into_iter()
            .map(|a| BlitzAttribute {
                name: make_qual_name(&a.name, a.namespace.as_deref()),
                value: a.value,
            })
            .collect();
        let node_id = mutator.create_element(qn, attr_vec);
        drop(mutator);
        drop(state);
        self.shared.mark_host_dirty();
        wrap_node_ref(&self.shared, env, node_id)
    }

    #[layer]
    fn create_text_node(&mut self, env: &Env, text: String) -> Result<LayerRef<TextLayer>> {
        let mut state = self.shared.base_mut();
        let mut mutator = state.mutate();
        let node_id = mutator.create_text_node(&text);
        drop(mutator);
        drop(state);
        self.shared.mark_host_dirty();
        wrap_node_ref(&self.shared, env, node_id)
    }

    #[layer]
    fn create_comment(&mut self, env: &Env, text: String) -> Result<LayerRef<CommentLayer>> {
        let mut state = self.shared.base_mut();
        let mut mutator = state.mutate();
        let node_id = mutator.create_comment_node(&text);
        drop(mutator);
        drop(state);
        self.shared.mark_host_dirty();
        wrap_node_ref(&self.shared, env, node_id)
    }

    #[layer(getter)]
    fn document_element(&self, env: &Env) -> Result<Option<LayerRef<ElementLayer>>> {
        self.shared
            .find_first(|n| is_element_with_tag(n, "html"))
            .map(|id| wrap_node_ref(&self.shared, env, id))
            .transpose()
    }

    #[layer(getter)]
    fn head(&self, env: &Env) -> Result<Option<LayerRef<ElementLayer>>> {
        self.shared
            .find_first(|n| is_element_with_tag(n, "head"))
            .map(|id| wrap_node_ref(&self.shared, env, id))
            .transpose()
    }

    #[layer(getter)]
    fn body(&self, env: &Env) -> Result<Option<LayerRef<ElementLayer>>> {
        self.shared
            .find_first(|n| is_element_with_tag(n, "body"))
            .map(|id| wrap_node_ref(&self.shared, env, id))
            .transpose()
    }

    #[layer(getter)]
    fn title(&self) -> String {
        let Some(id) = self.shared.find_first(|n| is_element_with_tag(n, "title")) else {
            return String::new();
        };
        self.shared
            .base()
            .get_node(id)
            .map(|n| n.text_content())
            .unwrap_or_default()
    }

    /// `document.title = ...` — update the existing `<title>`'s text, or
    /// create one inside `<head>` when the document has none.
    #[layer(setter)]
    fn set_title(&mut self, title: String) {
        // All lookups borrow the document; run them before `mutate()`.
        let existing = self.shared.find_first(|n| is_element_with_tag(n, "title"));
        let head = self.shared.find_first(|n| is_element_with_tag(n, "head"));
        // `<title>` is an element; its text lives in the Text child.
        let text_child = existing.and_then(|id| {
            let state = self.shared.base();
            let child = state.get_node(id).and_then(|n| n.children.first().copied());
            child.filter(|&c| state.get_node(c).map(|t| t.is_text_node()).unwrap_or(false))
        });
        let mut state = self.shared.base_mut();
        let mut mutator = state.mutate();
        match existing {
            Some(id) => match text_child {
                Some(c) => mutator.set_node_text(c, &title),
                None => {
                    let text_id = mutator.create_text_node(&title);
                    mutator.append_children(id, &[text_id]);
                }
            },
            None => {
                if let Some(head) = head {
                    let title_id = mutator.create_element(make_qual_name("title", None), vec![]);
                    let text_id = mutator.create_text_node(&title);
                    mutator.append_children(title_id, &[text_id]);
                    mutator.append_children(head, &[title_id]);
                }
            }
        }
        drop(mutator);
        drop(state);
        self.shared.mark_host_dirty();
    }
}

#[inline]
fn is_element_with_tag(node: &Node, name: &str) -> bool {
    node.data.is_element_with_tag_name(&LocalName::from(name))
}
