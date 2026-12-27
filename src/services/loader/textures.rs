//! Reads each texture once, however many materials use it.

use std::{collections::HashMap, path::Path};

use gltf::buffer::Data;

use super::decode::decode;
use crate::models::Texture;

/// A texture's place in the list, and the coordinate set that goes with it.
#[derive(Clone, Copy)]
pub struct TextureUse {
    pub place: usize,
    pub coordinates: u32,
}

pub struct Textures<'a> {
    base: &'a Path,
    buffers: &'a [Data],
    /// Document texture number to place in `list`, or `None` if unreadable.
    places: HashMap<usize, Option<usize>>,
    pub list: Vec<Texture>,
    /// Why the last unreadable texture failed.
    pub warning: Option<String>,
}

impl<'a> Textures<'a> {
    pub fn new(base: &'a Path, buffers: &'a [Data]) -> Self {
        Self {
            base,
            buffers,
            places: HashMap::new(),
            list: Vec::new(),
            warning: None,
        }
    }

    /// The texture that colors `primitive`, if it has one and it can be read.
    pub fn of(&mut self, primitive: &gltf::Primitive) -> Option<TextureUse> {
        let material = primitive.material().pbr_metallic_roughness();
        let info = material.base_color_texture()?;
        let coordinates = info.tex_coord();
        primitive.get(&gltf::Semantic::TexCoords(coordinates))?;

        let texture = info.texture();
        let place = match self.places.get(&texture.index()) {
            Some(place) => *place,
            None => {
                let place = self.read(&texture);
                self.places.insert(texture.index(), place);
                place
            }
        };
        place.map(|place| TextureUse { place, coordinates })
    }

    fn read(&mut self, texture: &gltf::Texture) -> Option<usize> {
        match decode(texture, self.base, self.buffers) {
            Ok(image) => {
                self.list.push(image);
                Some(self.list.len() - 1)
            }
            Err(reason) => {
                self.warning = Some(format!("A texture could not be read: {reason}"));
                None
            }
        }
    }
}
