# rust3d_engine

A minimal, from-scratch 3D engine starter in Rust, built on `wgpu` (GPU
rendering) + `winit` (windowing/input) + `hecs` (ECS) + `glam` (math), plus
a launcher (`eframe`/`egui`) for picking display settings before the engine
starts.

It renders a handful of spinning cubes with a fly camera and basic diffuse
lighting. It's meant as a *foundation* to build an actual game/engine on top
of, not a finished product.

This is a Cargo **workspace** with three crates:

- `engine/` — the actual game/renderer (binary: `rust3d_engine`)
- `launcher/` — a small settings GUI that writes `config.toml` and then
  spawns the engine (binary: `launcher`)
- `shared/` — the `EngineConfig` struct both of the above use, so they
  can't drift out of sync with each other

## Build & run

Build everything once:

```bash
cargo build --release
```

Then either run the engine directly:

```bash
cargo run --release -p engine
```

...or run the launcher, which lets you set resolution/fullscreen/vsync/
quality, writes `config.toml`, and launches the engine for you:

```bash
cargo run --release -p launcher
```

The launcher looks for the engine binary next to itself first (how you'd
ship a packaged build — both `.exe`s in one folder), then falls back to
`target/release/` or `target/debug/` in this workspace, so it works
straight out of a dev checkout too. If it can't find the engine binary
it'll tell you to build it first rather than failing silently.

Requires a Vulkan/Metal/DX12-capable GPU and drivers (wgpu picks the best
available backend automatically). First build will take a while — it's
compiling the whole wgpu/winit/egui stack.

> This project was written without the ability to compile it in a sandbox
> (no network access there), so **please `cargo build` it yourself first**
> and check the version numbers in `Cargo.toml` still resolve — `wgpu` and
> `winit` move fast and occasionally have breaking releases. If something
> doesn't compile, it's almost always a crate-version API mismatch — check
> each crate's changelog for the version Cargo actually resolves to.

## Controls

- `W A S D` — move
- `Q / E` — down / up
- Mouse movement — look around
- `Esc` — quit

## Architecture

```
shared/src/lib.rs        EngineConfig: resolution/fullscreen/vsync/quality,
                          with load()/save() to and from config.toml

engine/src/
  main.rs                event loop; loads config, applies window settings,
                          ties input/ecs/renderer together per frame
  ecs.rs                 hecs wrapper + Transform/Velocity/MeshRef components
  input.rs               tracks held keys
  renderer/
    mod.rs               wgpu setup: device, pipeline, depth buffer, draw loop
    camera.rs            fly camera (view/projection + WASD+mouse controls)
    mesh.rs              vertex layout + procedural cube mesh
    shader.wgsl          vertex/fragment shader (MVP transform + diffuse light)

launcher/src/main.rs     egui settings window; writes config.toml and
                          spawns the engine binary as a child process
```

### Key design points worth understanding before you extend this

- **ECS**: entities are just IDs; components (`Transform`, `Velocity`,
  `MeshRef`) are plain structs attached via `hecs`. Add new components for
  your own gameplay (health, physics body, AI state) and query them in
  `main.rs::update` or wherever makes sense.
- **Per-entity GPU uniforms**: each entity's model matrix lives in its own
  slot of one big uniform buffer, selected per draw call via a *dynamic
  offset*. This is the standard wgpu pattern — don't rewrite a single
  uniform buffer *between* draw calls inside one render pass and expect
  each draw to see a different value; the GPU doesn't work that way. If
  you want a step up in performance/scale later, switch to instanced
  rendering (one vertex buffer of per-instance matrices, drawn with
  `draw_indexed_instanced`).
- **Mesh registry**: `renderer::meshes` is just a `HashMap<&str, GpuMesh>`.
  Add a loader (gltf/obj) and insert loaded meshes into this map the same
  way `cube_mesh()` does.
- **Depth buffer**: recreated on resize; standard `Depth32Float` test.

## Where to go next

Roughly in order of "most engines need this early":

1. **Asset/model loading** — swap the procedural cube for a real glTF
   loader (`gltf` crate) so you can import models from Blender.
2. **Instanced rendering** — once you have many entities, switch from
   per-draw dynamic offsets to a single instance buffer for the whole
   batch.
3. **Physics** — `rapier3d` is the standard Rust choice; it slots in as
   another ECS component (`RigidBodyHandle`) + a system that syncs
   `Transform` from the physics world each frame.
4. **Scene graph / parenting** — right now every `Transform` is
   world-space; add a `Parent` component if you need hierarchies.
5. **Audio** — `rodio` or `kira`.
6. **UI** — `egui` integrates with wgpu directly and is the path of least
   resistance for in-game debug UI / menus.
7. **Scripting** — if you want designers/modders to write gameplay without
   recompiling, `mlua` (Lua) or `rhai` are common choices.

None of this is wired up yet — it's a rendering + ECS + input skeleton,
which is usually the most annoying 20% to get right from scratch.
