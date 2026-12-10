// Vue 3 custom renderer targeting napi-blitz's standard DOM API.
//
// One renderer per document: every operation closes over the document
// handed in, so several windows can mount Vue trees at the same time
// without racing on a module-level "current document" cell.

import {
    ComponentInternalInstance,
    createRenderer,
    ElementNamespace,
    Renderer,
    VNodeProps,
} from 'vue'
import { Element, HTMLDocument, HTMLElement, Node } from '@ylcc/napi-blitz'

/**
 * Build a Vue renderer bound to `document`. The renderer mounts Vue
 * trees into nodes belonging to that document.
 */
export function createRendererFor(document: HTMLDocument): Renderer<Element> {
    return createRenderer<Node, Element>({
        cloneNode(node: Node): Node {
            return node.cloneNode(true)
        },

        createComment(text: string): Node {
            return document.createComment(text)
        },

        createElement(
            type: string,
            _namespace: ElementNamespace | undefined,
            _isCustomizedBuiltIn: string | undefined,
            _vNodeProps: (VNodeProps & { [p: string]: any }) | null | undefined,
        ): Element {
            return document.createElement(type)
        },

        createText(text: string): Node {
            return document.createTextNode(text)
        },

        insert(el: Node, parent: Element, anchor: Node | null | undefined): void {
            if (anchor) {
                parent.insertBefore(el, anchor)
            } else {
                parent.appendChild(el)
            }
        },

        nextSibling(node: Node): Node | null {
            return node.nextSibling
        },

        parentNode(node: Node): Element | null {
            const parent = node.parentNode
            return parent && parent.nodeType === 1 ? (parent as Element) : null
        },

        patchProp(
            el: Element,
            key: string,
            prevValue: any,
            nextValue: any,
            _namespace: ElementNamespace | undefined,
            _parentComponent: ComponentInternalInstance | null | undefined,
        ): void {
            if (prevValue === nextValue) return

            // Vue may hand a text/comment node to `patchProp`.
            if (typeof (el as any).setAttribute !== 'function') return

            if (key === 'style') {
                const htmlEl = el as unknown as HTMLElement
                const prev = (prevValue ?? {}) as Record<string, string>
                const next = (nextValue ?? {}) as Record<string, string>

                for (const k of Object.keys(prev)) {
                    if (next[k] === undefined) {
                        delete htmlEl.style[k]
                    }
                }
                for (const [k, v] of Object.entries(next)) {
                    if (v !== prev[k]) {
                        htmlEl.style[k] = String(v)
                    }
                }
                return
            }

            // Vue passes listeners as `onClick`, `onMousemove`, ...
            if (/^on[A-Z]/.test(key)) {
                const event = key.replace(/^on/, '').toLowerCase()
                if (prevValue) el.removeEventListener(event, prevValue)
                if (nextValue) el.addEventListener(event, nextValue)
                return
            }

            if (typeof nextValue === 'string' || typeof nextValue === 'boolean') {
                el.setAttribute(key, String(nextValue))
                return
            }

            if (nextValue == null) {
                el.removeAttribute(key)
            } else {
                el.setAttribute(key, String(nextValue))
            }
        },

        querySelector(selector: string): Element | null {
            return document.querySelector(selector)
        },

        remove(el: Node): void {
            el.remove()
        },

        setElementText(node: Node, text: string): void {
            node.textContent = text
        },

        setScopeId(el: Element, id: string): void {
            el.setAttribute(id, '')
        },

        setText(node: Node, text: string): void {
            node.textContent = text
        },
    })
}
