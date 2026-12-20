use super::*;
use image::{Frame, RgbaImage};
use resvg::{tiny_skia, usvg};

const MAX_SIDE: u32 = 2048;

pub(in crate::app) struct Picture {
    pub(in crate::app) result: Option<anyhow::Result<Arc<RenderImage>>>,
    _load: Task<()>,
}

impl Picture {
    pub(super) fn load(
        decode: impl FnOnce() -> anyhow::Result<RgbaImage> + Send + 'static,
        cx: &mut App,
    ) -> Entity<Self> {
        cx.new(|cx: &mut Context<Self>| {
            cx.on_release(|picture, cx| {
                if let Some(Ok(image)) = picture.result.take() {
                    cx.drop_image(image, None);
                }
            })
            .detach();
            let task = cx.background_spawn(async move {
                decode().map(|pixels| Arc::new(RenderImage::new([Frame::new(pixels)])))
            });
            let load = cx.spawn(async move |weak, cx| {
                let result = task.await;
                let _ = weak.update(cx, |picture, cx| {
                    picture.result = Some(result);
                    cx.notify();
                });
            });
            Self {
                result: None,
                _load: load,
            }
        })
    }
}

// Both Core Graphics and tiny-skia return premultiplied RGBA. GPUI wants straight BGRA.
fn bgra(width: u32, height: u32, mut bytes: Vec<u8>) -> RgbaImage {
    bytes.truncate(width as usize * height as usize * 4);
    for pixel in bytes.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
        let alpha = pixel[3] as u32;
        if alpha != 0 && alpha != 255 {
            for color in &mut pixel[..3] {
                *color = ((*color as u32 * 255 + alpha / 2) / alpha).min(255) as u8;
            }
        }
    }
    RgbaImage::from_raw(width, height, bytes).unwrap()
}

#[cfg(target_os = "macos")]
pub(super) fn raster(path: &Path) -> anyhow::Result<RgbaImage> {
    use std::{
        ffi::{CString, c_char},
        os::unix::ffi::OsStrExt,
    };
    unsafe extern "C" {
        fn relay_thumbnail(
            path: *const c_char,
            side: u32,
            pixels: *mut u8,
            width: *mut u32,
            height: *mut u32,
        ) -> bool;
    }
    let path = CString::new(path.as_os_str().as_bytes())?;
    let mut pixels = vec![0; (MAX_SIDE * MAX_SIDE * 4) as usize];
    let (mut width, mut height) = (0, 0);
    // The native helper checks both dimensions before writing into the buffer.
    let ok = unsafe {
        relay_thumbnail(
            path.as_ptr(),
            MAX_SIDE,
            pixels.as_mut_ptr(),
            &mut width,
            &mut height,
        )
    };
    anyhow::ensure!(ok, "The image is damaged or its format is unsupported.");
    Ok(bgra(width, height, pixels))
}

#[cfg(not(target_os = "macos"))]
pub(super) fn raster(path: &Path) -> anyhow::Result<RgbaImage> {
    let source = image::open(path)?;
    let mut pixels = if source.width().max(source.height()) > MAX_SIDE {
        source.thumbnail(MAX_SIDE, MAX_SIDE)
    } else {
        source
    }
    .into_rgba8();
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
    Ok(pixels)
}

pub(super) fn svg(text: &str) -> anyhow::Result<RgbaImage> {
    static FONTS: std::sync::LazyLock<Arc<usvg::fontdb::Database>> =
        std::sync::LazyLock::new(|| {
            let mut db = usvg::fontdb::Database::new();
            db.load_system_fonts();
            db.set_sans_serif_family("Helvetica");
            db.set_monospace_family("Menlo");
            Arc::new(db)
        });
    let mut options = usvg::Options::default();
    if text.contains("<text") {
        options.fontdb = FONTS.clone();
    }
    // Allow embedded data, but never follow file references from project artwork.
    options.image_href_resolver.resolve_string = Box::new(|_, _| None);
    let tree = usvg::Tree::from_str(text, &options)?;
    let size = tree.size();
    let scale = MAX_SIDE as f32 / size.width().max(size.height());
    let dimension = |n: f32| (n * scale).round().clamp(1., MAX_SIDE as f32) as u32;
    let (w, h) = (dimension(size.width()), dimension(size.height()));
    let mut pixmap = tiny_skia::Pixmap::new(w, h).unwrap();
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    Ok(bgra(w, h, pixmap.take()))
}

#[cfg(test)]
mod tests {
    use super::{MAX_SIDE, RgbaImage, fs, raster, svg};
    #[test]
    fn raster_preserves_orientation_and_color() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("two rows.png");
        RgbaImage::from_raw(1, 2, vec![255, 0, 0, 255, 0, 0, 255, 255])
            .unwrap()
            .save(&path)
            .unwrap();
        let pixels = raster(&path).unwrap();
        assert_eq!(pixels.dimensions(), (1, 2));
        assert_eq!(pixels.as_raw(), &[0, 0, 255, 255, 255, 0, 0, 255]);
        fs::write(&path, "broken").unwrap();
        assert!(raster(&path).is_err());
    }

    #[test]
    fn svg_scales_to_fit_and_preserves_transparency() {
        let pixels = svg(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100000 10000"><rect width="50000" height="10000" fill="red" opacity=".5"/></svg>"#).unwrap();
        assert_eq!(pixels.dimensions(), (MAX_SIDE, 205));
        assert_eq!(pixels.get_pixel(10, 10).0, [0, 0, 255, 128]);
        assert_eq!(pixels.get_pixel(MAX_SIDE - 10, 10).0, [0; 4]);
        assert!(svg("<svg").is_err());
    }
}
