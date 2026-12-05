use crate::geometry::interval::Interval;

use super::vec3;
use vec3::Vec3;

pub type Color3 = Vec3;

// Impl Display instead
impl Color3 {
    pub fn new(r: f64, g: f64, b: f64) -> Self {
        Vec3(r, g, b)
    }
    pub fn write(&self) -> String {
        let (r, g, b) = self.coords();

        const INTENSITY: Interval = Interval(0.000, 0.999);
        let rbyte = (255.99 * INTENSITY.clamp(r)) as usize;
        let gbyte = (255.99 * INTENSITY.clamp(g)) as usize;
        let bbyte = (255.99 * INTENSITY.clamp(b)) as usize;

        format!("{} {} {}", rbyte, gbyte, bbyte)
    }
}
