//! Static HTML in a real window, launched through blitz-shell with the same
//! document configuration napi-blitz uses (system fonts, default UA sheet).
//! Scroll it and the engine's per-frame timing is printed.
//!
//! Usage: blitz-static-tags [vello-gpu|vello]

use std::sync::Arc;

use blitz_dom::{BULLET_FONT, DocumentConfig, FontContext, UserAgentStylesheet};
use blitz_html::HtmlDocument;
use blitz_shell::{BlitzApplication, BlitzShellProxy, WindowConfig, create_default_event_loop};
use fontique::Blob;

const HTML: &str = include_str!("../assets/html-tags-static.html");

fn main() {
    let backend = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "vello-gpu".to_owned());
    match backend.as_str() {
        "vello" => run(anyrender_vello::VelloWindowRenderer::new()),
        "vello-gpu" => {
            let mut options = anyrender_vello_gpu::VelloGpuRendererOptions::default();
            options.glyph_caching = true;
            run(anyrender_vello_gpu::VelloGpuWindowRenderer::with_options(
                options,
            ))
        }
        other => panic!("unknown backend {other:?}, expected vello or vello-gpu"),
    }
}

fn run<R: anyrender::WindowRenderer + 'static>(renderer: R) {
    let event_loop = create_default_event_loop();
    let (proxy, receiver) = BlitzShellProxy::new(event_loop.create_proxy());
    let mut application = BlitzApplication::new(proxy, receiver);

    // Same font context construction as napi-blitz: a fresh context with the
    // built-in bullet font registered and both maps made shared.
    let mut font_ctx = FontContext::new();
    font_ctx
        .collection
        .register_fonts(Blob::new(Arc::new(BULLET_FONT) as _), None);
    font_ctx.collection.make_shared();
    font_ctx.source_cache.make_shared();

    let document = HtmlDocument::from_html(
        HTML,
        DocumentConfig {
            ua_stylesheets: vec![UserAgentStylesheet::default_sheet()],
            font_ctx: Some(font_ctx),
            ..Default::default()
        },
    );
    let window = WindowConfig::new(Box::new(document) as _, renderer);
    application.add_window(window);

    event_loop.run_app(Box::new(application)).unwrap();
}
