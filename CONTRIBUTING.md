# Contributing to GafView

Thank you for helping. For anything large, open an issue first so we can agree on the direction.

## Before a pull request

    cargo fmt
    cargo clippy --all-targets
    cargo test

Keep the change small and say what you checked. For anything you can see, add a screenshot. For anything about speed or memory, add numbers from before and after, with your machine.

The one rule that matters most: **a feature that is switched off costs nothing.**

Do not commit your changed `.cargo/config.toml` (see the README).

## Where things are

| Folder in `src/` | Holds |
| --- | --- |
| `ui/` | What the window looks like |
| `app/` | State and what the user can do |
| `services/` | Files, themes, extensions, loading and drawing models |
| `models/` | The data they share |
| `utils/` | Small helpers |
| `tests/` | Tests, by the folder they test |

Each may use only those below it in `src/lib.rs`.

## How to extend it

- **An extension** is a folder in `extensions/` with an `extension.toml`. Themes are read from its `themes/` folder. `category` is `viewport`, `rendering` or `panel`, and gives the label and the tab; one with themes needs none. `features = ["name"]` switches on code that is built into the app, in `app/extensions.rs`. Extensions cannot bring code of their own yet.
- **A panel card:** write a function that returns its content and list it in `CARDS` in `ui/cards.rs`. Dragging, minimizing and saving come with it.
- **A renderer:** implement `Renderer` in `services/renderer/`. `services/renderer/opengl/` is the example, and its tests compare the picture with the CPU's.

## Vendored libraries

The maintainer builds offline from a `vendor/` folder, which is not in Git. After changing a dependency, remove the `[source]` parts of `.cargo/config.toml`, run `cargo vendor`, put the new ones back, and restore `vendor/zed/RELEASE_CHANNEL` (from Zed's `crates/zed/`), which vendoring removes. New files in `assets/` need `cargo clean -p assets` to be picked up in a vendored build.

By contributing you agree that your work is released under GPL-3.0-or-later.
