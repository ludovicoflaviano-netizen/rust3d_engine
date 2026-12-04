mod ecs;
mod input;
mod renderer;

use engine_shared::EngineConfig;

use std::time::Instant;
use winit::{
    event::{DeviceEvent, ElementState, Event, KeyEvent, WindowEvent},
    event_loop::EventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::WindowBuilder,
};

use ecs::{Transform, Velocity, World};
use input::InputState;
use renderer::Renderer;

fn main() -> anyhow::Result<()> {
    env_logger::init();

    let config = EngineConfig::load();
    log::info!("loaded config: {config:?}");

    let event_loop = EventLoop::new()?;
    let mut window_builder = WindowBuilder::new()
        .with_title("Rust3D Engine")
        .with_inner_size(winit::dpi::LogicalSize::new(config.width, config.height));

    if config.fullscreen {
        // Borderless fullscreen on the primary monitor. (Exclusive
        // fullscreen is also available via winit if you want the OS to
        // do a real display-mode switch instead.)
        window_builder = window_builder.with_fullscreen(Some(winit::window::Fullscreen::Borderless(None)));
    }

    let window = window_builder.build(&event_loop)?;

    let mut renderer = pollster::block_on(Renderer::new(&window, config.vsync))?;
    let mut input = InputState::default();
    let mut world = World::new();

    // Spawn a handful of entities so there's something to see and move.
    world.spawn_cube(glam::Vec3::new(0.0, 0.0, 0.0));
    world.spawn_cube(glam::Vec3::new(3.0, 0.0, -2.0));
    world.spawn_cube(glam::Vec3::new(-3.0, 1.0, -4.0));

    let mut last_frame = Instant::now();

    event_loop.run(move |event, elwt| match event {
        Event::WindowEvent { event, window_id } if window_id == window.id() => match event {
            WindowEvent::CloseRequested => elwt.exit(),
            WindowEvent::Resized(size) => renderer.resize(size),
            WindowEvent::KeyboardInput {
                event:
                    KeyEvent {
                        physical_key: PhysicalKey::Code(code),
                        state,
                        ..
                    },
                ..
            } => {
                if code == KeyCode::Escape && state == ElementState::Pressed {
                    elwt.exit();
                }
                input.handle_key(code, state == ElementState::Pressed);
            }
            WindowEvent::RedrawRequested => {
                let now = Instant::now();
                let dt = (now - last_frame).as_secs_f32();
                last_frame = now;

                update(&mut world, &input, &mut renderer, dt);

                match renderer.render(&world) {
                    Ok(_) => {}
                    Err(wgpu::SurfaceError::Lost | wgpu::SurfaceError::Outdated) => {
                        renderer.resize(renderer.size())
                    }
                    Err(wgpu::SurfaceError::OutOfMemory) => elwt.exit(),
                    Err(e) => log::warn!("render error: {e:?}"),
                }
                window.request_redraw();
            }
            _ => {}
        },
        Event::DeviceEvent {
            event: DeviceEvent::MouseMotion { delta },
            ..
        } => {
            renderer.camera.handle_mouse(delta.0 as f32, delta.1 as f32);
        }
        Event::AboutToWait => window.request_redraw(),
        _ => {}
    })?;

    Ok(())
}

/// Game-logic tick: camera movement from input, and a simple spin on every
/// entity with a Velocity component. This is the seam where your own
/// gameplay code goes.
fn update(world: &mut World, input: &InputState, renderer: &mut Renderer, dt: f32) {
    renderer.camera.update_from_input(input, dt);

    for (_, (transform, velocity)) in world.ecs.query_mut::<(&mut Transform, &Velocity)>() {
        transform.rotation *= glam::Quat::from_rotation_y(velocity.spin * dt);
    }
}
