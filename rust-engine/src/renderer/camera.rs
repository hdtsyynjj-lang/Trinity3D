//! Камера от первого лица с поддержкой 16:9, FOV и плавного обзора.

use crate::core::math::{Angles, Mat4, Vec3};

#[derive(Debug, Clone)]
pub struct Camera {
    pub position: Vec3,
    pub angles: Angles,
    pub fov_deg: f32,
    pub aspect: f32,
    pub near: f32,
    pub far: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, 2.0, 5.0),
            angles: Angles::default(),
            fov_deg: 90.0,
            aspect: 16.0 / 9.0,
            near: 0.1,
            far: 2000.0,
        }
    }
}

impl Camera {
    pub fn view_matrix(&self) -> Mat4 {
        let forward = self.angles.forward();
        Mat4::look_to_rh(self.position, forward, Vec3::Y)
    }

    pub fn projection_matrix(&self) -> Mat4 {
        Mat4::perspective_rh(self.fov_deg.to_radians(), self.aspect, self.near, self.far)
    }

    pub fn view_proj(&self) -> Mat4 {
        self.projection_matrix() * self.view_matrix()
    }

    pub fn set_resolution(&mut self, width: u32, height: u32) {
        if height > 0 {
            self.aspect = width as f32 / height as f32;
        }
    }

    pub fn rotate(&mut self, yaw_delta: f32, pitch_delta: f32) {
        self.angles.yaw += yaw_delta;
        self.angles.pitch += pitch_delta;
        self.angles.normalize();
    }
}
