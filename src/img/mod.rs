use crate::geometry::{
    HittableList, Point3, Ray, ScatteringMode,
    color::Color3,
    objects::Sphere,
    vec3::{MulS, Vec3},
};
use rand::{self, RngExt};

#[inline]
pub fn random_f64() -> f64 {
    let mut rng = rand::rng();
    rng.random_range(0.0..1.0)
}

#[inline]
pub fn random_f64_in(min: f64, max: f64) -> f64 {
    min + (max - min) * random_f64()
}

#[derive(Debug)]
enum NetpbmVar {
    PPM,
    _PBM,
    _PGM,
}

#[derive(Debug)]
pub struct Camera {
    focal_length: f64,
    viewport_height: f64,
    viewport_width: f64,
    viewport_u: Vec3,
    viewport_v: Vec3,
    viewport_upper_left: Point3,
    pixel_delta_u: Vec3,
    pixel_delta_v: Vec3,
    center: Point3,
    pix00_loc: Point3,
    pub size: (usize, usize),
    _type: NetpbmVar,      // Always PPM for this usecase
    pub aspect_ratio: f64, // Aspect ratio is only "ideal", in the sense that it does not certainly reflect the real ratio of the image, as height is constrainted to be an integer >=1... Thus, viewport sizze cannot be computed from using aspect ratio directly.
    px: Vec<Color3>,       // size.0 * size.1 vector size
    pub samples_per_pixel: usize,
    pixel_samples_scale: f64,
    pub max_depth: usize, //  Maximum number of bounces that rays are able to take, a good average limit is 10
}

impl Camera {
    pub fn init(
        focal_length: f64,
        viewport_height: f64,
        center: Point3,
        aspect_ratio: f64,
        width: usize,
        samples_per_pixel: usize,
        max_depth: usize,
    ) -> Self {
        let height = ((width as f64) / aspect_ratio).round() as usize;
        let viewport_width = viewport_height * aspect_ratio;
        let viewport_u = Vec3(viewport_width, 0., 0.);
        let viewport_v = Vec3(0., -viewport_height, 0.);
        let pixel_delta_u = viewport_u.muls(1. / (width as f64));
        let pixel_delta_v = viewport_v.muls(1. / (height as f64));
        let viewport_upper_left =
            center - Vec3(0., 0., focal_length) - viewport_u.muls(0.5) - viewport_v.muls(0.5);

        Camera {
            focal_length,
            viewport_height,
            viewport_width,
            viewport_u,
            viewport_v,
            viewport_upper_left,
            pixel_delta_u,
            pixel_delta_v,
            center,
            pix00_loc: viewport_upper_left + (pixel_delta_u + pixel_delta_v).muls(0.5),
            aspect_ratio,
            size: if height < 1 {
                (1, width)
            } else {
                (height, width)
            },
            _type: NetpbmVar::PPM,
            px: Vec::from_fn(width * height, |_| Color3::new(0., 0., 0.)),
            samples_per_pixel,
            pixel_samples_scale: 1.0 / (samples_per_pixel as f64),
            max_depth,
        }
    }

    pub fn get_px(&self, c: (usize, usize)) -> &Color3 {
        &self.px[(c.0 * self.size.1 + c.1) as usize]
    }

    pub fn set_px(&mut self, c: (usize, usize), px: Color3) {
        self.px[(c.0 * self.size.1 + c.1) as usize] = px;
    }

    fn get_ray(&self, i: usize, j: usize) -> Ray {
        // Constructs a camera ray from the origin, directed at randomly sampled point around the pixel location (i, j)
        let offset = Camera::sample_square();
        let pixel_sample = self.pix00_loc
            + self.pixel_delta_u.muls(i as f64 + offset.0)
            + self.pixel_delta_v.muls(j as f64 + offset.1);
        let ray_origin = self.center;
        let ray_dir = pixel_sample - ray_origin;

        Ray::new(ray_origin, ray_dir)
    }

    fn sample_square() -> Vec3 {
        Vec3(random_f64() - 0.5, random_f64() - 0.5, 0.)
    }

    // Alter "self" image in place
    pub fn render(&mut self) {
        let magic = if let NetpbmVar::PPM = self._type {
            3
        } else {
            panic!("Wrong Netpbm format type...");
        };

        let mut world = HittableList::new();
        world.add(Sphere::new(Vec3(0., 0., -1.), 0.5));
        world.add(Sphere::new(Vec3(0., -100.5, -1.), 100.));

        let mut contents = String::new();

        for i in 0..self.size.0 {
            eprintln!("Scanlines remaining: {}", self.size.0 - i); // On stderr for now, may redirect to some other stream later on
            for j in 0..self.size.1 {
                let mut pixel_color = Vec3(0., 0., 0.);
                for _ in 0..self.samples_per_pixel {
                    let r = self.get_ray(j, i);
                    pixel_color = pixel_color
                        + r.ray_color(self.max_depth, &world, ScatteringMode::Lambertian);
                }
                contents.push_str(&format!(
                    "{}\n",
                    pixel_color.muls(self.pixel_samples_scale).write()
                ));
            }
        }

        let contents = format!(
            "P{}\n{} {}\n{}\n{}",
            magic, self.size.1, self.size.0, 255, &contents
        );
        println!("{}", contents);
    }
}

#[cfg(test)]
mod test {
    // use crate::img::rainbow_test;
}
