use glam::{Quat, Vec3};

/// Position/rotation/scale for any entity in the world.
pub struct Transform {
    pub position: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Transform {
    pub fn from_position(position: Vec3) -> Self {
        Self {
            position,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }

    pub fn matrix(&self) -> glam::Mat4 {
        glam::Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.position)
    }
}

/// Simple per-entity rotation speed (radians/sec) — a stand-in for real
/// gameplay components you'll add (health, AI state, physics body, etc).
pub struct Velocity {
    pub spin: f32,
}

/// Which mesh an entity should be drawn with. Only "cube" exists so far;
/// extend this (and the renderer's mesh registry) as you add shapes/models.
pub struct MeshRef {
    pub name: &'static str,
}

/// Thin wrapper around hecs::World so main.rs doesn't need to know hecs
/// directly, and so spawning helpers live in one place.
pub struct World {
    pub ecs: hecs::World,
}

impl World {
    pub fn new() -> Self {
        Self {
            ecs: hecs::World::new(),
        }
    }

    pub fn spawn_cube(&mut self, position: Vec3) -> hecs::Entity {
        self.ecs.spawn((
            Transform::from_position(position),
            Velocity { spin: 0.6 },
            MeshRef { name: "cube" },
        ))
    }
}
