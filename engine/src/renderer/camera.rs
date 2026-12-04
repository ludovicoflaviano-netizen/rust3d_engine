use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use winit::keyboard::KeyCode;

use crate::input::InputState;

/// A standard fly/FPS-style camera: WASD + Q/E to move, mouse to look
/// (hook mouse-delta into `handle_mouse` from your window's DeviceEvent).
pub struct Camera {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub fovy: f32,
    pub aspect: f32,
    pub znear: f32,
    pub zfar: f32,
    pub move_speed: f32,
    pub look_speed: f32,
}

impl Camera {
    pub fn new(aspect: f32) -> Self {
        Self {
            position: Vec3::new(0.0, 1.5, 6.0),
            yaw: -90f32.to_radians(),
            pitch: 0.0,
            fovy: 60f32.to_radians(),
            aspect,
            znear: 0.1,
            zfar: 200.0,
            move_speed: 4.0,
            look_speed: 0.002,
        }
    }

    pub fn forward(&self) -> Vec3 {
        Vec3::new(
            self.yaw.cos() * self.pitch.cos(),
            self.pitch.sin(),
            self.yaw.sin() * self.pitch.cos(),
        )
        .normalize()
    }

    pub fn handle_mouse(&mut self, dx: f32, dy: f32) {
        self.yaw += dx * self.look_speed;
        self.pitch -= dy * self.look_speed;
        self.pitch = self.pitch.clamp(-1.54, 1.54); // ~88 degrees
    }

    pub fn update_from_input(&mut self, input: &InputState, dt: f32) {
        let forward = self.forward();
        let right = forward.cross(Vec3::Y).normalize();
        let speed = self.move_speed * dt;

        if input.is_down(KeyCode::KeyW) {
            self.position += forward * speed;
        }
        if input.is_down(KeyCode::KeyS) {
            self.position -= forward * speed;
        }
        if input.is_down(KeyCode::KeyA) {
            self.position -= right * speed;
        }
        if input.is_down(KeyCode::KeyD) {
            self.position += right * speed;
        }
        if input.is_down(KeyCode::KeyE) {
            self.position += Vec3::Y * speed;
        }
        if input.is_down(KeyCode::KeyQ) {
            self.position -= Vec3::Y * speed;
        }
    }

    pub fn view_proj(&self) -> Mat4 {
        let view = Mat4::look_at_rh(self.position, self.position + self.forward(), Vec3::Y);
        let proj = Mat4::perspective_rh(self.fovy, self.aspect, self.znear, self.zfar);
        proj * view
    }
}

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable)]
pub struct CameraUniform {
    pub view_proj: [[f32; 4]; 4],
}

impl CameraUniform {
    pub fn from_camera(camera: &Camera) -> Self {
        Self {
            view_proj: camera.view_proj().to_cols_array_2d(),
        }
    }
}
