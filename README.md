# rusty-rays

rusty-rays is a CPU ray tracer written in Rust. It renders 3D scenes with reflection, refraction, shadows, and a checkerboard floor plane. It saves the image as a PNG by default.

## Features

- Phong lighting model with diffuse and specular components
- Recursive reflection and refraction to a default depth of 4, set with `--max-depth`
- Soft shadows from multiple spherical lights, with 8 shadow samples per light by default
- Predefined materials: ivory, glass, red rubber, mirror, metal, gold, and Corten steel
- Shapes: sphere, cube, cone, cylinder, and checkerboard floor
- A bounding volume hierarchy, so each ray only tests the shapes whose bounding boxes it hits
- Parallel rendering with [rayon](https://github.com/rayon-rs/rayon)

## Usage

```fish
cargo run
```

This renders the default scene at 1024x768 and saves it to `out.png`. `cargo run -- --help` lists the options for image size, sampling, camera, and output path.

## Building

```fish
cargo build --release
```

## Testing

```fish
cargo test
```

## Project structure

```
src/
  main.rs      - command-line options, scene setup, rendering loop, image output
  vec3.rs      - 3D vector type with arithmetic operations
  shapes.rs    - ray-intersectable shapes
  bvh.rs       - bounding boxes and the bounding volume hierarchy
  light.rs     - lighting, reflection, refraction, shadow casting
  material.rs  - material properties and the predefined materials
  quartic.rs   - polynomial equation solvers
```
