//! Draws a model with OpenGL, off screen, and copies the picture back, as the
//! window can only be given pixels.

mod context;
mod model;
mod shaders;

use std::{
    ffi::CString,
    sync::{Arc, Weak},
};

use glow::HasContext;

use self::{
    context::Context,
    model::{POSITION, TINT, UV, Uploaded, attribute, bytes},
};
use super::{Picture, Renderer, grid, projection::Projection, visible::Visible};
use crate::models::{Box3, Camera, Model, Vec3};

pub struct OpenGl {
    gl: glow::Context,
    program: glow::Program,
    frame: glow::Framebuffer,
    color: glow::Renderbuffer,
    depth: glow::Renderbuffer,
    /// The model that is on the graphics processor.
    uploaded: Option<(Weak<Model>, Uploaded)>,
    /// Dropped last: it takes everything above with it.
    context: Context,
}

impl OpenGl {
    pub fn new() -> Result<Self, String> {
        let context = Context::new()?;
        let entered = context.enter();
        // SAFETY: the context is current, and the names are those of OpenGL.
        unsafe {
            let gl = glow::Context::from_loader_function(|name| {
                let name = CString::new(name).unwrap_or_default();
                libc::dlsym(libc::RTLD_DEFAULT, name.as_ptr())
            });
            let program = program(&gl)?;
            let frame = gl.create_framebuffer()?;
            let color = gl.create_renderbuffer()?;
            let depth = gl.create_renderbuffer()?;
            drop(entered);
            Ok(Self {
                gl,
                program,
                frame,
                color,
                depth,
                uploaded: None,
                context,
            })
        }
    }

    /// Gives the frame buffers of this size. They are as large as two pictures,
    /// so they are shrunk again once the picture has been read back.
    ///
    /// # Safety
    /// The context must be current.
    unsafe fn resize(&self, size: [usize; 2]) -> Result<(), String> {
        let gl = &self.gl;
        unsafe {
            gl.bind_framebuffer(glow::FRAMEBUFFER, Some(self.frame));
            let [width, height] = size.map(|side| side as i32);
            for (buffer, format, place) in [
                (self.color, glow::RGBA8, glow::COLOR_ATTACHMENT0),
                (self.depth, glow::DEPTH_COMPONENT32F, glow::DEPTH_ATTACHMENT),
            ] {
                gl.bind_renderbuffer(glow::RENDERBUFFER, Some(buffer));
                gl.renderbuffer_storage(glow::RENDERBUFFER, format, width, height);
                gl.framebuffer_renderbuffer(
                    glow::FRAMEBUFFER,
                    place,
                    glow::RENDERBUFFER,
                    Some(buffer),
                );
            }
            if gl.check_framebuffer_status(glow::FRAMEBUFFER) != glow::FRAMEBUFFER_COMPLETE {
                return Err(format!("OpenGL cannot draw at {width} x {height}"));
            }
        }
        Ok(())
    }

    /// # Safety
    /// The context must be current.
    unsafe fn upload(&mut self, model: &Arc<Model>) -> Result<(), String> {
        let same = self
            .uploaded
            .as_ref()
            .and_then(|(held, _)| held.upgrade())
            .is_some_and(|held| Arc::ptr_eq(&held, model));
        if !same {
            unsafe {
                if let Some((_, old)) = self.uploaded.take() {
                    old.delete(&self.gl);
                }
                let new = Uploaded::new(&self.gl, model)?;
                self.uploaded = Some((Arc::downgrade(model), new));
            }
        }
        Ok(())
    }
}

impl Renderer for OpenGl {
    fn name(&self) -> &'static str {
        "OpenGL"
    }

    fn render(
        &mut self,
        model: &Arc<Model>,
        camera: Camera,
        size: [usize; 2],
        with_grid: bool,
    ) -> Result<Option<Picture>, String> {
        let projection = Projection::new(model, camera, size, with_grid);
        let floor = with_grid.then(|| grid::area(model, camera.zoom));
        let Some(visible) = Visible::find(model, &projection, size, floor.as_ref()) else {
            return Ok(None);
        };
        let range = depth_range(model, &projection, floor.as_ref());
        let mut picture = Picture::new(&visible.columns, &visible.rows);

        let entered = self.context.enter();
        // SAFETY: the context is current, and the picture has room for what is read.
        unsafe {
            self.resize(size)?;
            self.upload(model)?;
            let gl = &self.gl;
            let Some((_, uploaded)) = &self.uploaded else {
                return Ok(None);
            };
            gl.viewport(0, 0, size[0] as i32, size[1] as i32);
            gl.clear_color(0.0, 0.0, 0.0, 0.0);
            gl.clear(glow::COLOR_BUFFER_BIT | glow::DEPTH_BUFFER_BIT);
            gl.enable(glow::DEPTH_TEST);
            gl.disable(glow::BLEND);
            gl.use_program(Some(self.program));

            let place = |name| gl.get_uniform_location(self.program, name);
            let turn = camera.turn();
            let turn = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(turn);
            gl.uniform_matrix_3_f32_slice(place("turn").as_ref(), false, turn.as_flattened());
            let [x, y, z] = model.center;
            gl.uniform_3_f32(place("center").as_ref(), x, y, z);
            gl.uniform_1_f32(place("scale").as_ref(), projection.scale);
            let [x, y] = projection.middle;
            gl.uniform_2_f32(place("middle").as_ref(), x, y);
            let eye = projection.lens.map_or(0.0, |lens| lens.distance);
            gl.uniform_1_f32(place("eye").as_ref(), eye);
            gl.uniform_2_f32(place("size").as_ref(), size[0] as f32, size[1] as f32);
            gl.uniform_1_f32(place("range").as_ref(), range);

            let light = camera.light.shine();
            let [x, y, z] = light.towards;
            gl.uniform_3_f32(place("light").as_ref(), x, y, z);
            gl.uniform_1_f32(place("strength").as_ref(), light.strength);
            gl.uniform_1_f32(place("ambient").as_ref(), light.ambient);

            let textured = place("textured");
            let (extent, wrap) = (place("extent"), place("wrap"));
            // Each kind of texture has a unit of its own.
            gl.uniform_1_i32(place("image").as_ref(), 0);
            gl.uniform_1_i32(place("blocks").as_ref(), 1);
            gl.uniform_1_i32(place("line").as_ref(), 0);
            for mesh in &uploaded.meshes {
                let image = mesh.texture.filter(|_| !camera.plain);
                let image = image.map(|i| uploaded.textures[i]);
                let kind = match image {
                    None => 0,
                    Some(image) => {
                        let unit = match image.packed {
                            None => glow::TEXTURE0,
                            Some(([width, height], [across, down])) => {
                                gl.uniform_2_i32(extent.as_ref(), width, height);
                                gl.uniform_2_i32(wrap.as_ref(), across, down);
                                glow::TEXTURE1
                            }
                        };
                        gl.active_texture(unit);
                        gl.bind_texture(glow::TEXTURE_2D, Some(image.texture));
                        if image.packed.is_some() { 2 } else { 1 }
                    }
                };
                gl.uniform_1_i32(textured.as_ref(), kind);
                gl.bind_vertex_array(Some(mesh.array));
                if let Some([r, g, b]) = mesh.tint {
                    gl.vertex_attrib_4_f32(TINT, r, g, b, 1.0);
                }
                gl.draw_elements(glow::TRIANGLES, mesh.count, glow::UNSIGNED_INT, 0);
            }

            if with_grid {
                gl.uniform_1_i32(place("line").as_ref(), 1);
                draw_floor(gl, model, camera.zoom)?;
            }

            gl.read_pixels(
                picture.left as i32,
                picture.top as i32,
                picture.width as i32,
                picture.height as i32,
                glow::BGRA,
                glow::UNSIGNED_INT_8_8_8_8_REV,
                glow::PixelPackData::Slice(Some(&mut picture.pixels)),
            );
            for buffer in [self.color, self.depth] {
                gl.bind_renderbuffer(glow::RENDERBUFFER, Some(buffer));
                gl.renderbuffer_storage(glow::RENDERBUFFER, glow::RGBA8, 1, 1);
            }
            gl.flush();
            let error = gl.get_error();
            if error != glow::NO_ERROR {
                return Err(format!("OpenGL error {error:#x}"));
            }
        }
        drop(entered);
        if with_grid {
            unmix(&mut picture.pixels);
        }
        Ok(Some(picture))
    }

    fn release(&mut self) {
        if let Some((_, old)) = self.uploaded.take() {
            let _entered = self.context.enter();
            // SAFETY: the context is current.
            unsafe { old.delete(&self.gl) };
        }
    }
}

/// The largest depth of anything drawn, with room to spare.
fn depth_range<T: Fn(Vec3) -> Vec3>(
    model: &Model,
    projection: &Projection<T>,
    floor: Option<&Box3>,
) -> f32 {
    let around = Box3 {
        center: model.center,
        half: [model.radius; 3],
    };
    let mut range = f32::MIN_POSITIVE;
    for area in std::iter::once(&around).chain(floor) {
        for corner in 0..8 {
            let point = projection.point(std::array::from_fn(|i| {
                let side = if corner >> i & 1 == 0 { -1.0 } else { 1.0 };
                area.center[i] + side * area.half[i]
            }));
            range = range.max(point[2].abs());
        }
    }
    range * 1.01
}

/// The lines are few and change with the zoom, so they are not kept.
///
/// # Safety
/// The context must be current, with the program in use.
unsafe fn draw_floor(gl: &glow::Context, model: &Model, zoom: f32) -> Result<(), String> {
    let (mut points, mut colors) = (Vec::new(), Vec::new());
    for (ends, [b, g, r, a]) in grid::lines(model, zoom) {
        points.extend(ends);
        colors.extend([[r, g, b, a]; 2]);
    }
    unsafe {
        gl.enable(glow::BLEND);
        gl.blend_func_separate(
            glow::SRC_ALPHA,
            glow::ONE_MINUS_SRC_ALPHA,
            glow::ONE,
            glow::ONE_MINUS_SRC_ALPHA,
        );
        let array = gl.create_vertex_array()?;
        gl.bind_vertex_array(Some(array));
        let buffers = [
            attribute(gl, POSITION, 3, glow::FLOAT, bytes(&points))?,
            attribute(gl, TINT, 4, glow::UNSIGNED_BYTE, bytes(&colors))?,
        ];
        gl.disable_vertex_attrib_array(UV);
        gl.draw_arrays(glow::LINES, 0, points.len() as i32);
        gl.delete_vertex_array(array);
        buffers.into_iter().for_each(|b| gl.delete_buffer(b));
    }
    Ok(())
}

/// A line over nothing comes out darkened by its own strength: undo that, as the
/// window wants colors as they are.
fn unmix(pixels: &mut [u8]) {
    for pixel in pixels.as_chunks_mut::<4>().0 {
        let alpha = u32::from(pixel[3]);
        if alpha != 0 && alpha != 255 {
            for color in &mut pixel[..3] {
                *color = (u32::from(*color) * 255 / alpha).min(255) as u8;
            }
        }
    }
}

unsafe fn program(gl: &glow::Context) -> Result<glow::Program, String> {
    unsafe {
        let program = gl.create_program()?;
        for (kind, source) in [
            (glow::VERTEX_SHADER, shaders::VERTEX),
            (glow::FRAGMENT_SHADER, shaders::FRAGMENT),
        ] {
            let shader = gl.create_shader(kind)?;
            gl.shader_source(shader, source);
            gl.compile_shader(shader);
            if !gl.get_shader_compile_status(shader) {
                return Err(gl.get_shader_info_log(shader));
            }
            gl.attach_shader(program, shader);
        }
        for (at, name) in [(POSITION, "position"), (UV, "uv"), (TINT, "tint")] {
            gl.bind_attrib_location(program, at, name);
        }
        gl.link_program(program);
        if !gl.get_program_link_status(program) {
            return Err(gl.get_program_info_log(program));
        }
        Ok(program)
    }
}
