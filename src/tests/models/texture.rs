use gltf::texture::WrappingMode;

use crate::models::Texture;

#[test]
fn texture_coordinates_wrap_as_the_file_asks() {
    let sample = |wrap, u| {
        let texture = Texture {
            width: 4,
            height: 1,
            pixels: (0..12).map(|i| i / 3).collect(),
            gray: false,
            wrap: [wrap; 2],
        };
        texture.sample([u, 0.0])[0]
    };
    assert_eq!(sample(WrappingMode::Repeat, 1.3), 1);
    assert_eq!(sample(WrappingMode::Repeat, -0.1), 3);
    assert_eq!(sample(WrappingMode::MirroredRepeat, 1.1), 3);
    assert_eq!(sample(WrappingMode::ClampToEdge, 7.0), 3);
}
