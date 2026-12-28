# GafView

**A light, fast 3D model viewer for glTF, written in Rust, where the features are extensions you switch on.**

Built with [GPUI](https://github.com/zed-industries/gpui), the UI framework of the [Zed](https://zed.dev) editor.

![GafView showing a lantern model, with the floor grid, the navigator and the processor card](docs/screenshot.png)

## Why

Many 3D tools are too heavy for an older computer when all you want is to *look* at a model. GafView is small at its core. Everything more is an extension: all are on from the start, and one you uninstall does no work, which matters on an older computer.

## What it does

- Opens `.glb` and `.gltf` files, by button or drag and drop
- Turn, zoom and move with the mouse
- Zed-style themes, keymap and diagnostics pages
- A side panel of cards you can drag into order and minimize

| Extension | What you get |
| --- | --- |
| **Grid** | A Blender-like floor, colored axes and perspective |
| **Navigator** | Axis compass, zoom, move, starting view and perspective buttons |
| **OpenGL** | Drawing on the graphics processor (macOS) |
| **Processor** | Live CPU use, memory and draw time |
| **Inspector** | Size in meters, triangles, vertices and textures |
| **Textures** | The model's textures and their size, with a button to hide them |
| **Lights** | How strong the light is and where it comes from |
| **Ray Tracing** | A still picture with soft shadows, on the CPU |
| **Blueprint** | Drawings from all six sides with their sizes, also in full screen |
| **Themes** | One, Ayu, Gruvbox and GafElson |

Install and uninstall them on the **Extensions** page inside the app.

![GafView with the Blueprint card beside a helmet, showing its front drawing and size](docs/blueprint.png)

*Blueprint: pick a side on the unfolded cube, and the main view turns to match.*

### Numbers

`DamagedHelmet.glb` on a large canvas, Apple M1 Pro, release build:

| | CPU renderer | OpenGL extension |
| --- | --- | --- |
| One frame | about 44 ms | about 7 ms |

With OpenGL on and the helmet open, the app uses about 125 MB of memory. Measure your own with the Processor extension, and please share what you get, above all from older machines.

## Run it

You need macOS, [Rust](https://rustup.rs) and the Xcode Command Line Tools (`xcode-select --install`). The right Rust version is picked up from `rust-toolchain.toml`.

```sh
git clone https://github.com/GafelSon/view-rs.git
cd view-rs
# Download the libraries instead of looking for a local vendor/ folder
printf '[build]\ntarget-dir = "target"\n' > .cargo/config.toml
cargo run --release
```

The first build downloads and compiles Zed's libraries, so it takes a while.

| Action | How |
| --- | --- |
| Turn | Drag |
| Zoom | Scroll |
| Move | Press the scroll wheel and drag |
| Back to the starting view | `F` |
| Close the model | `Cmd W` |

## Built on Zed's parts

GafView uses GPUI and Zed's `ui`, `theme` and `settings` crates, pinned to one revision, along with Zed's fonts and icons. So it looks and feels like Zed, and theme extensions use the same format. GafView is an independent project, not made or endorsed by Zed Industries.

## Contributing

Help is very welcome, from a typo to a new renderer. Good places to start:

- **Linux and Windows.** Only macOS is supported today.
- **Faster CPU drawing.** It uses one core.
- **Better shading.** Smooth normals, and more than the base color texture.
- **More formats**, such as STL and OBJ.
- **A DirectX renderer** next to the OpenGL one.
- **New cards and extensions.**

See [CONTRIBUTING.md](CONTRIBUTING.md). If you like the idea, a ⭐ helps others find it.

## License

[GPL-3.0-or-later](LICENSE), as Zed's UI crates require. Fonts, icons and themes keep their own licenses, found beside them. The models in the screenshots come from the [Khronos glTF sample assets](https://github.com/KhronosGroup/glTF-Sample-Assets): *Lantern* (CC0), and *Damaged Helmet* by theblueturtle_ ([CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/)), converted to glTF by ctxwing ([CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)).
