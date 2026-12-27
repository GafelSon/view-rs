# GafView window (no viewer yet)

    cargo run
    cargo test

Everything it needs is in this folder: the libraries in `vendor/`, Zed's fonts
and icons in `assets/`. Zed is pinned at 51241d4560. Zed's crates are
GPL-3.0-or-later, so GafView is too once it ships with them.

## Folders, as in view-rs

| Folder | Here | When connecting view-rs |
| --- | --- | --- |
| `app/` | state and commands | `drawing.rs` and the camera input come in; `open.rs` loads a model instead of bytes |
| `ui/` | what the window looks like | `viewport.rs` paints the model |
| `services/` | themes, extensions, recent files | `loader/` and `renderer/` come in |
| `models/` | extension, journal | `Model`, `Camera` and the rest come in |
| `utils/` | file names and sizes | `allocator`, `usage` and the rest come in |
| `tests/` | by the folder they test | |

Still to settle then:

- view-rs uses gpui 0.3.0 from crates.io; this uses Zed's pinned gpui. view-rs
  has to move to this one.
- The renderer paints a fixed background color. It has to come from the theme.

After changing a dependency in `Cargo.toml`, remove the `[source]` parts of
`.cargo/config.toml`, run `cargo vendor`, put the new ones back, and restore
`vendor/zed/RELEASE_CHANNEL` (from Zed's `crates/zed/`), which vendoring removes.

Sounds, pictures, theme copies and four unused font weights were removed from
`assets/`. Bring a file back from Zed if the window starts to need it.
