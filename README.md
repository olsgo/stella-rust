# Stella Rust - 3D NYT-style Crossword Game

A 3D crossword puzzle game built with **Rust**, **Bevy game engine**, and **Rolt** (Jolt Physics bindings).

## Features

- **3D Crossword Grid**: Tactile, interactive 3D puzzle interface
- **Physics Integration**: Soft-body, rounded cubes with bouncy, Play-Doh-like interactions via Rolt/Jolt
- **UI/UX Overlay**: Bevy UI system layered over 3D playfield
- **Procedural Generation**: Dynamic generation of 3D puzzle elements
- **Cross-platform Support**: 
  - WebAssembly (WASM) compatible
  - iOS exportable with Metal rendering
  - macOS, Linux, Windows support

## Project Structure

```
stella-rust/
├── src/
│   ├── main.rs              # Entry point
│   ├── systems/             # Bevy systems (input, physics, render)
│   ├── components/          # Bevy components (transforms, physics data)
│   └── plugins/             # Custom plugins
├── assets/
│   ├── models/              # 3D models
│   ├── textures/            # Texture assets
│   ├── audio/               # Audio files
│   ├── shaders/             # Custom GLSL/WGSL shaders
│   └── fonts/               # Font files
├── examples/                # Example applications
└── tests/                   # Integration tests
```

## Dependencies

- **Bevy 0.17.3**: Game engine with PBR rendering, UI system, and animation support
- **Rolt 0.3.1**: Rust bindings for Jolt Physics Engine
- **Rust 1.88.0+**: Minimum supported Rust version (MSRV)

## Building

```bash
cargo build
cargo run
```

### Release Build

```bash
cargo build --release
cargo run --release
```

### WebAssembly Build

```bash
cargo install wasm-bindgen-cli
cargo build --target wasm32-unknown-unknown --release
```

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://www.apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)

at your option.

## Next Steps

- [ ] Implement core game systems
- [ ] Add crossword generation logic
- [ ] Integrate physics with Rolt
- [ ] Build UI overlay
- [ ] Test on iOS/WASM
