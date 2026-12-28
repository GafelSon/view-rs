//! A model's copy on the graphics processor.

use glow::HasContext;
use gltf::texture::WrappingMode;

use crate::models::{Model, Part, Pixels, Texture};

pub const POSITION: u32 = 0;
pub const UV: u32 = 1;
pub const TINT: u32 = 2;

pub struct Mesh {
    pub array: glow::VertexArray,
    buffers: Vec<glow::Buffer>,
    pub count: i32,
    pub texture: Option<usize>,
    /// The color of the whole mesh, without one at each vertex.
    pub tint: Option<[f32; 3]>,
}

#[derive(Default)]
pub struct Uploaded {
    pub meshes: Vec<Mesh>,
    pub textures: Vec<Image>,
}

#[derive(Clone, Copy)]
pub struct Image {
    pub texture: glow::Texture,
    /// For one sent as packed blocks: its size in pixels and how it wraps,
    /// which the shader then sees to.
    pub packed: Option<([i32; 2], [i32; 2])>,
}

/// The bytes of a list of plain numbers.
pub fn bytes<T: Copy>(values: &[T]) -> &[u8] {
    // SAFETY: only used with numbers and arrays of them, which have no padding.
    unsafe { std::slice::from_raw_parts(values.as_ptr().cast(), size_of_val(values)) }
}

impl Uploaded {
    /// # Safety
    /// The context of `gl` must be current, here and in `delete`.
    pub unsafe fn new(gl: &glow::Context, model: &Model) -> Result<Self, String> {
        let mut uploaded = Self::default();
        unsafe {
            for texture in &model.textures {
                uploaded.textures.push(upload_texture(gl, texture)?);
            }
            for part in &model.parts {
                uploaded.meshes.push(upload_part(gl, part)?);
            }
        }
        Ok(uploaded)
    }

    /// # Safety
    /// As for `new`.
    pub unsafe fn delete(self, gl: &glow::Context) {
        unsafe {
            for mesh in self.meshes {
                gl.delete_vertex_array(mesh.array);
                mesh.buffers.into_iter().for_each(|b| gl.delete_buffer(b));
            }
            for image in self.textures {
                gl.delete_texture(image.texture);
            }
        }
    }
}

/// Puts `data` in a new buffer, and reads attribute `at` of the bound array from it.
///
/// # Safety
/// As for `Uploaded::new`, with a vertex array bound.
pub unsafe fn attribute(
    gl: &glow::Context,
    at: u32,
    size: i32,
    kind: u32,
    data: &[u8],
) -> Result<glow::Buffer, String> {
    unsafe {
        let buffer = gl.create_buffer()?;
        gl.bind_buffer(glow::ARRAY_BUFFER, Some(buffer));
        gl.buffer_data_u8_slice(glow::ARRAY_BUFFER, data, glow::STATIC_DRAW);
        gl.enable_vertex_attrib_array(at);
        // Whole numbers count as shares of their largest value.
        gl.vertex_attrib_pointer_f32(at, size, kind, kind != glow::FLOAT, 0, 0);
        Ok(buffer)
    }
}

unsafe fn upload_part(gl: &glow::Context, part: &Part) -> Result<Mesh, String> {
    unsafe {
        let array = gl.create_vertex_array()?;
        gl.bind_vertex_array(Some(array));
        let points = bytes(&part.points);
        let mut buffers = vec![attribute(gl, POSITION, 3, glow::FLOAT, points)?];
        if !part.uvs.is_empty() {
            buffers.push(attribute(gl, UV, 2, glow::FLOAT, bytes(&part.uvs))?);
        }
        if !part.colors.is_empty() {
            let colors = bytes(&part.colors);
            buffers.push(attribute(gl, TINT, 3, glow::UNSIGNED_SHORT, colors)?);
        }
        let corners = gl.create_buffer()?;
        gl.bind_buffer(glow::ELEMENT_ARRAY_BUFFER, Some(corners));
        let data = bytes(&part.corners);
        gl.buffer_data_u8_slice(glow::ELEMENT_ARRAY_BUFFER, data, glow::STATIC_DRAW);
        buffers.push(corners);
        gl.bind_vertex_array(None);
        Ok(Mesh {
            array,
            buffers,
            count: (part.corners.len() * 3) as i32,
            texture: part.texture,
            tint: part.colors.is_empty().then_some(part.tint),
        })
    }
}

/// Sends a texture as small as the CPU keeps it.
unsafe fn upload_texture(gl: &glow::Context, texture: &Texture) -> Result<Image, String> {
    let size = texture.size();
    let wrap = texture.wrap();
    let (size_sent, internal, format, kind, data) = match texture.pixels() {
        Pixels::Gray(pixels) => (size, glow::R8, glow::RED, glow::UNSIGNED_BYTE, &pixels[..]),
        Pixels::Rgb(pixels) => (
            size,
            glow::RGB8,
            glow::RGB,
            glow::UNSIGNED_BYTE,
            &pixels[..],
        ),
        // Three numbers of 32 bits are one block.
        Pixels::Packed(blocks) => {
            let (size, data) = blocks.raw();
            (
                size,
                glow::RGB32UI,
                glow::RGB_INTEGER,
                glow::UNSIGNED_INT,
                data,
            )
        }
    };
    let [across, down] = wrap.map(|wrap| match wrap {
        WrappingMode::ClampToEdge => glow::CLAMP_TO_EDGE as i32,
        WrappingMode::Repeat => glow::REPEAT as i32,
        WrappingMode::MirroredRepeat => glow::MIRRORED_REPEAT as i32,
    });
    unsafe {
        let made = gl.create_texture()?;
        gl.bind_texture(glow::TEXTURE_2D, Some(made));
        gl.pixel_store_i32(glow::UNPACK_ALIGNMENT, 1);
        gl.tex_image_2d(
            glow::TEXTURE_2D,
            0,
            internal as i32,
            size_sent[0] as i32,
            size_sent[1] as i32,
            0,
            format,
            kind,
            glow::PixelUnpackData::Slice(Some(data)),
        );
        // The nearest pixel, as the CPU takes.
        for (name, value) in [
            (glow::TEXTURE_MIN_FILTER, glow::NEAREST as i32),
            (glow::TEXTURE_MAG_FILTER, glow::NEAREST as i32),
            (glow::TEXTURE_WRAP_S, across),
            (glow::TEXTURE_WRAP_T, down),
        ] {
            gl.tex_parameter_i32(glow::TEXTURE_2D, name, value);
        }
        if let Pixels::Gray(_) = texture.pixels() {
            for name in [glow::TEXTURE_SWIZZLE_G, glow::TEXTURE_SWIZZLE_B] {
                gl.tex_parameter_i32(glow::TEXTURE_2D, name, glow::RED as i32);
            }
        }
        let packed = matches!(texture.pixels(), Pixels::Packed(_)).then(|| {
            let modes = wrap.map(|wrap| match wrap {
                WrappingMode::ClampToEdge => 0,
                WrappingMode::Repeat => 1,
                WrappingMode::MirroredRepeat => 2,
            });
            (size.map(|side| side as i32), modes)
        });
        Ok(Image {
            texture: made,
            packed,
        })
    }
}
