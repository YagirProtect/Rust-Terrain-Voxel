# Rust-Terrain-Voxel

Simple voxel-space terrain renderer in Rust (`minifb` + `image`).

---

## About

This project renders a heightmap-based landscape in real time with a classic voxel-space approach.

Inspired by: [s-macke/VoxelSpace](https://github.com/s-macke/VoxelSpace)

---

## Features

- Heightmap + colormap terrain rendering
- First-person camera movement
- Keyboard controls for navigation
- Build script that copies non-`.rs` files from `src/` near the executable

---

## Controls

- `W` / `S` - move forward / backward
- `A` / `D` - rotate left / right
- `Space` / `LeftShift` - move up / down
- `Esc` - close window

---

## Quick Start

```bash
cargo run
```

Build debug binary:

```bash
cargo build
```

After build, runtime assets are available near the binary in `target/debug/src/...` (copied automatically by `build.rs`).

---

## Tech Stack

- Rust 2024 edition
- `minifb`
- `image`
- `lerp`

---

## License

This project is dual-licensed under open-source licenses:

- Apache License 2.0
- MIT License

You may choose either license for use, modification, and distribution.
