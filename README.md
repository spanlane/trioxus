<p align="center">
  <img src="https://raw.githubusercontent.com/techton7/trioxus/main/assets/icon.svg" alt="trioxus logo" width="160" height="160" />
</p>

<h1 align="center">trioxus</h1>

<p align="center">
  <strong>Dioxus-facing declarative graphics facade over <code>tricore</code> across Web and Desktop.</strong>
</p>

<p align="center">
  <a href="https://crates.io/crates/trioxus"><img src="https://img.shields.io/crates/v/trioxus.svg" alt="Crates.io" /></a>
  <a href="https://docs.rs/trioxus"><img src="https://docs.rs/trioxus/badge.svg" alt="docs.rs" /></a>
  <a href="https://github.com/techton7/trioxus/blob/main/LICENSE-MIT"><img src="https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg" alt="License" /></a>
</p>

---

> **Status:** Early foundation crate. `trioxus` currently provides the generic `<TrioxusCanvas>` component, `CanvasHostHandle` / `CanvasHostContext`, reactive `TrioxusRuntime` invalidation hooks, and the DPR-aware coordinate/input bridge. Platform-specific Web and Native render adapters (`platform::web`, `platform::native`) are still evolving.

## Overview

**Trioxus** is the declarative graphics component facade for the [Dioxus](https://dioxuslabs.com/) ecosystem. It connects Dioxus RSX components and reactive invalidation with [`tricore`](https://github.com/techton7/tricore) — the pure Rust, host-agnostic WGPU graphics runtime.

## What Is Available Today

- **Declarative `<TrioxusCanvas>` Component (`components`)**: Renders a `<canvas>` on `wasm32` targets and supports optional Blitz custom widget `<object>` embedding on desktop when the `dioxus-native` feature is enabled.
- **Reactive Runtime & Host Handles (`runtime`, `platform`)**: `use_trioxus_runtime()`, `use_trioxus_runtime_with_host()`, `TrioxusRuntime`, `CanvasHostHandle`, and `CanvasHostContext` for coordinating redraw requests without dirtying the host document tree.
- **DPR-Aware Coordinate & Input Bridge (`bridge`)**: Normalizes host pointer, wheel, and keyboard events into host-neutral `tricore` viewport coordinates.
- **`tricore` Re-Export**: Re-exports `tricore` when the default `tricore` feature is enabled, or provides lightweight viewport/math compatibility types when built with `--no-default-features`.

## Cargo Features

| Feature | Default | Description |
|---|---|---|
| `tricore` | Yes | Re-exports [`tricore`](https://github.com/techton7/tricore) as the underlying graphics core (`default = ["tricore"]`). |
| `dioxus-native` | No | Enables `CustomWidgetAttr` and Blitz `<object>` custom widget binding on non-WASM targets via `dioxus-native-dom`. *(Note: `dioxus-native-dom` currently references an upstream git tag while awaiting a crates.io release.)* |

## Quick Start

Add `trioxus` to your `Cargo.toml`:

```toml
[dependencies]
dioxus = { version = "0.8.0-alpha.4", features = ["web"] }
trioxus = "0.1"
```

### Usage in RSX

```rust
use dioxus::prelude::*;
use trioxus::{TrioxusCanvas, use_trioxus_runtime};

#[component]
pub fn App() -> Element {
    let runtime = use_trioxus_runtime();

    rsx! {
        div { class: "w-screen h-screen relative",
            TrioxusCanvas {
                id: "main-canvas",
                class: "w-full h-full",
            }
            button {
                class: "absolute top-4 left-4 bg-blue-600 text-white p-2 rounded",
                onclick: move |_| runtime.request_render(),
                "Request Render"
            }
        }
    }
}
```

## Ecosystem

- [`graphics-core`](https://github.com/techton7/graphics-core): Low-level WGPU offscreen/readback/pipeline substrate.
- [`tricore`](https://github.com/techton7/tricore): Host-agnostic WGPU graphics runtime and 3D scene core.

## License

Dual-licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/techton7/trioxus/blob/main/LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT License ([LICENSE-MIT](https://github.com/techton7/trioxus/blob/main/LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.
