use caustic::{
    geometry::vec3::Vec3,
    img::{self, Camera},
};

fn main() {
    let ratio = 16. / 9.;
    let img_width = 400;
    let mut camera = Camera::init(1.0, 2.0, Vec3(0., 0., 0.), ratio, img_width, 50, 10);
    camera.render();
}
