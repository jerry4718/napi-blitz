//! Renderer backend selection.
//!
//! Pick exactly one renderer feature at build time:
//!   `vello`          – GPU-only Vello (wgpu)
//!   `vello-gpu`      – GPU Vello (default)
//!   `vello-cpu-*`    – CPU-only Vello
//!   `skia` / `skia-pixels` / `skia-softbuffer` – Skia

#[cfg(feature = "vello")]
pub use anyrender_vello::VelloWindowRenderer as CurrentRenderer;

#[cfg(feature = "vello-gpu")]
pub use anyrender_vello_gpu::VelloGpuWindowRenderer as CurrentRenderer;

#[cfg(feature = "vello-cpu-base")]
pub use anyrender_vello_cpu::VelloCpuWindowRenderer as CurrentRenderer;

#[cfg(feature = "skia")]
pub use anyrender_skia::SkiaWindowRenderer as CurrentRenderer;

#[cfg(any(feature = "skia-pixels", feature = "skia-softbuffer"))]
pub use anyrender_skia::raster::SkiaRasterWindowRenderer as CurrentRenderer;

/// Build a renderer for a window.
///
/// The vello GPU backend rasterizes glyphs into an atlas that is keyed by font
/// and size; with `glyph_caching` off every glyph of every frame is rasterized
/// again during scene encoding, which dominates a repaint on text-heavy pages.
#[cfg(feature = "vello-gpu")]
pub fn create_renderer() -> CurrentRenderer {
    let mut options = anyrender_vello_gpu::VelloGpuRendererOptions::default();
    options.glyph_caching = true;
    CurrentRenderer::with_options(options)
}

#[cfg(not(feature = "vello-gpu"))]
pub fn create_renderer() -> CurrentRenderer {
    CurrentRenderer::new()
}
