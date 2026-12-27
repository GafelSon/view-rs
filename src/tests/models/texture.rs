use gltf::texture::WrappingMode;

use crate::models::Texture;

/// The largest difference from `color` in a texture of this size, over all pixels.
fn error(size: [usize; 2], color: impl Fn(usize, usize) -> [u8; 3]) -> u8 {
    let [width, height] = size;
    let all = || (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    let pixels = all().flat_map(|(x, y)| color(x, y)).collect();
    let texture = Texture::new(size, pixels, false, [WrappingMode::Repeat; 2]);
    let middle = |at: usize, side: usize| (at as f32 + 0.5) / side as f32;
    all()
        .flat_map(|(x, y)| {
            let shown = texture.sample([middle(x, width), middle(y, height)]);
            let wanted = color(x, y);
            [0, 1, 2].map(|k| shown[k].abs_diff(wanted[k]))
        })
        .max()
        .unwrap()
}

#[test]
fn texture_coordinates_wrap_as_the_file_asks() {
    let sample = |wrap, u| {
        let pixels = (0..12).map(|i| i / 3).collect();
        let texture = Texture::new([4, 1], pixels, false, [wrap; 2]);
        texture.sample([u, 0.0])[0]
    };
    assert_eq!(sample(WrappingMode::Repeat, 1.3), 1);
    assert_eq!(sample(WrappingMode::Repeat, -0.1), 3);
    assert_eq!(sample(WrappingMode::MirroredRepeat, 1.1), 3);
    assert_eq!(sample(WrappingMode::ClampToEdge, 7.0), 3);
}

#[test]
fn large_textures_keep_their_colors_nearly() {
    // Sides that are no multiple of a block.
    let size = [303, 257];
    assert_eq!(error(size, |_, _| [200, 3, 77]), 0);
    let edge = |x, _| {
        if x % 5 < 2 {
            [255, 0, 10]
        } else {
            [0, 90, 255]
        }
    };
    assert!(error(size, edge) <= 1);
    let slope = |x, y| [(x / 2) as u8, (y / 2) as u8, 128];
    assert!(error(size, slope) <= 3);
}

#[test]
fn small_textures_stay_exact() {
    let noise = |x, y| [(x * 91) as u8, (y * 57) as u8, (x * y * 13) as u8];
    assert_eq!(error([64, 64], noise), 0);
}
