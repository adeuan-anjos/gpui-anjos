// Added by gpui-anjos; see the README at the repository root.
//! Textures produced outside GPUI (a video decoder, a PDF rasterizer on the
//! GPU) and drawn by the renderer inside the scene, in paint order, clipped
//! by the content mask like any other primitive.
//!
//! Correção do gpui-anjos (33). Only the Windows renderer draws them today:
//! a BGRA8 `ID3D11Texture2D` created on the renderer's own device (see
//! [`crate::Window::external_texture_device`]). Other renderers skip the
//! primitive; the type is platform neutral so a Linux engine can plug in
//! later without changing the element API.
//!
//! Lifetime contract. The scene keeps a clone of the [`ExternalTexture`]
//! until the next frame replaces it, so the producer knows a texture is
//! still referenced while [`ExternalTexture::in_use`] (or `Arc::strong_count`
//! on its own handle) says so. Reads by the renderer and later writes by the
//! producer go through the same D3D11 immediate context, which executes them
//! in submission order: once the scene dropped its clone, the GPU work that
//! read the texture was already submitted ahead of any new write.
//!
//! The same order lets the producer rewrite a texture that is still in the
//! scene (correção 47), as long as it writes through the immediate context of
//! the window's device, on the window's thread and never while the renderer is
//! submitting the scene: the frame already submitted finishes reading first,
//! and the next one reads the new picture. The monitor shows the swap chain,
//! never the texture. [`crate::Window::refresh_external_texture`] then presents
//! the scene again without redrawing the window. The scene keeps the bounds it
//! was painted with, so another content size or position needs a redraw
//! (`cx.notify()`).

use crate::{DevicePixels, Size};
use std::{ffi::c_void, fmt, sync::Arc};

/// The native object behind an [`ExternalTexture`].
///
/// # Safety
///
/// [`Self::native_texture`] must return a pointer to a live texture of the
/// kind described there for as long as the source is alive: the renderer
/// dereferences it while a scene holds the [`ExternalTexture`].
pub unsafe trait ExternalTextureSource: Send + Sync + 'static {
    /// Windows: a borrowed `ID3D11Texture2D*` (BGRA8, single mip, not
    /// multisampled, created on the renderer device). The renderer adds its
    /// own COM reference while it keeps a view of it.
    fn native_texture(&self) -> *mut c_void;
    /// Size of the texture in texels.
    fn size(&self) -> Size<DevicePixels>;
    /// The part of the texture that holds the picture (defaults to all of
    /// it). Decoders that round the surface up to a macroblock size use it.
    fn content_size(&self) -> Size<DevicePixels> {
        self.size()
    }
}

/// A texture drawn by [`crate::Window::paint_external_texture`] or the
/// [`crate::surface`] element.
#[derive(Clone)]
pub struct ExternalTexture(Arc<dyn ExternalTextureSource>);

impl ExternalTexture {
    /// Wraps a texture source.
    pub fn new(source: Arc<dyn ExternalTextureSource>) -> Self {
        Self(source)
    }

    /// See [`ExternalTextureSource::native_texture`].
    pub fn native_texture(&self) -> *mut c_void {
        self.0.native_texture()
    }

    /// See [`ExternalTextureSource::size`].
    pub fn size(&self) -> Size<DevicePixels> {
        self.0.size()
    }

    /// See [`ExternalTextureSource::content_size`].
    pub fn content_size(&self) -> Size<DevicePixels> {
        self.0.content_size()
    }

    /// Whether both handles wrap the same source.
    pub fn ptr_eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    /// Whether anything besides this handle (a scene, another clone) still
    /// holds the source.
    pub fn in_use(&self) -> bool {
        Arc::strong_count(&self.0) > 1
    }
}

impl PartialEq for ExternalTexture {
    fn eq(&self, other: &Self) -> bool {
        self.ptr_eq(other)
    }
}

impl Eq for ExternalTexture {}

impl fmt::Debug for ExternalTexture {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ExternalTexture")
            .field("native_texture", &self.native_texture())
            .field("size", &self.size())
            .finish()
    }
}

/// The GPU device external textures must be created on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ExternalTextureDevice {
    /// Windows: a borrowed `ID3D11Device*`, valid while [`Self::generation`]
    /// stays the same. Clone it (`AddRef`) on the thread that asked for it.
    pub native_device: *mut c_void,
    /// Changes every time the renderer recreates its device (device lost,
    /// adapter change). Textures of an older generation are not drawn:
    /// recreate the producer.
    pub generation: u64,
    /// The adapter is the software rasterizer (WARP): no hardware video
    /// decoding is available on it.
    pub software: bool,
    /// The device accepts video decoders (`D3D11_CREATE_DEVICE_VIDEO_SUPPORT`).
    /// Without it, decode to the CPU instead.
    pub video_support: bool,
}
