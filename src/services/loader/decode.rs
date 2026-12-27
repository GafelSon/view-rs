//! Turns a picture in a file into a texture.

use std::path::Path;

use gltf::{buffer::Data, image::Format};

use crate::models::Texture;

/// Reads one picture, keeping only the bytes that are shown.
pub fn decode(texture: &gltf::Texture, base: &Path, buffers: &[Data]) -> Result<Texture, String> {
    let source = texture.source().source();
    // The library panics, rather than failing, on a view past the end of its buffer.
    if let gltf::image::Source::View { view, .. } = &source {
        let length = buffers.get(view.buffer().index()).map_or(0, |b| b.len());
        if view.offset().saturating_add(view.length()) > length {
            return Err("the picture lies outside the file's data".into());
        }
    }
    let data =
        gltf::image::Data::from_source(source, Some(base), buffers).map_err(|e| e.to_string())?;

    let (step, keep) = layout(data.format).ok_or("its pixel format is not supported")?;
    let (width, height) = (data.width as usize, data.height as usize);
    let mut pixels = data.pixels;
    if pixels.is_empty() || pixels.len() / step != width * height {
        return Err("the picture is incomplete".into());
    }
    keep_bytes(&mut pixels, step, keep);
    let sampler = texture.sampler();
    Ok(Texture {
        width,
        height,
        pixels,
        gray: keep.len() == 1,
        wrap: [sampler.wrap_s(), sampler.wrap_t()],
    })
}

/// Bytes per pixel, and which to keep: gray, or red, green and blue. 16-bit
/// values keep their high byte.
fn layout(format: Format) -> Option<(usize, &'static [usize])> {
    Some(match format {
        Format::R8 => (1, &[0]),
        Format::R8G8 => (2, &[0]), // gray and alpha
        Format::R8G8B8 => (3, &[0, 1, 2]),
        Format::R8G8B8A8 => (4, &[0, 1, 2]),
        Format::R16 => (2, &[1]),
        Format::R16G16 => (4, &[1]),
        Format::R16G16B16 => (6, &[1, 3, 5]),
        Format::R16G16B16A16 => (8, &[1, 3, 5]),
        _ => return None,
    })
}

/// Keeps the bytes numbered `keep`, in rising order, of every `step`. Works in
/// place, as pictures are large.
pub(crate) fn keep_bytes(bytes: &mut Vec<u8>, step: usize, keep: &[usize]) {
    if step == keep.len() {
        return;
    }
    let count = bytes.len() / step;
    for i in 0..count {
        for (k, from) in keep.iter().enumerate() {
            bytes[i * keep.len() + k] = bytes[i * step + from];
        }
    }
    bytes.truncate(count * keep.len());
    bytes.shrink_to_fit();
}
