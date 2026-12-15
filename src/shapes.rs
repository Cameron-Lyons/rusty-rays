use crate::bvh::Aabb;
use crate::material::Material;
use crate::vec3::Vec3f;

#[derive(Clone, Debug)]
pub struct HitRecord {
    pub t: f32,
    pub point: Vec3f,
    pub normal: Vec3f,
    pub material: Material,
}

pub trait Shape: Send + Sync {
    fn ray_intersect(&self, orig: &Vec3f, dir: &Vec3f) -> Option<HitRecord>;
    fn bounding_box(&self) -> Aabb;
}

pub struct Sphere {
    pub center: Vec3f,
    pub radius: f32,
    pub material: Material,
}

impl Sphere {
    pub fn new(center: Vec3f, radius: f32, material: Material) -> Self {
        Sphere {
            center,
            radius,
            material,
        }
    }
}

impl Shape for Sphere {
    fn ray_intersect(&self, orig: &Vec3f, dir: &Vec3f) -> Option<HitRecord> {
        let l = self.center - *orig;
        let tca = l.dot(dir);
        let d2 = l.magnitude_squared() - tca * tca;
        let r2 = self.radius * self.radius;
        if d2 > r2 {
            return None;
        }
        let thc = (r2 - d2).sqrt();
        let mut t0 = tca - thc;
        let t1 = tca + thc;
        if t0 < 0.0 {
            t0 = t1;
        }
        if t0 < 0.0 {
            return None;
        }
        let point = *orig + *dir * t0;
        let normal = (point - self.center).normalize();
        Some(HitRecord {
            t: t0,
            point,
            normal,
            material: self.material,
        })
    }

    fn bounding_box(&self) -> Aabb {
        let r = Vec3f(self.radius, self.radius, self.radius);
        Aabb::new(self.center - r, self.center + r)
    }
}

pub struct Cube {
    center: Vec3f,
    side_length: f32,
    material: Material,
}

impl Cube {
    pub fn new(center: Vec3f, side_length: f32, material: Material) -> Self {
        Cube {
            center,
            side_length,
            material,
        }
    }
}

impl Shape for Cube {
    fn ray_intersect(&self, orig: &Vec3f, dir: &Vec3f) -> Option<HitRecord> {
        let Aabb { min, max } = self.bounding_box();

        let t1 = (min.0 - orig.0) / dir.0;
        let t2 = (max.0 - orig.0) / dir.0;
        let t3 = (min.1 - orig.1) / dir.1;
        let t4 = (max.1 - orig.1) / dir.1;
        let t5 = (min.2 - orig.2) / dir.2;
        let t6 = (max.2 - orig.2) / dir.2;

        let tmin = t1.min(t2).max(t3.min(t4)).max(t5.min(t6));
        let tmax = t1.max(t2).min(t3.max(t4)).min(t5.max(t6));

        if tmax < 0.0 || tmin > tmax {
            return None;
        }

        let t = if tmin < 0.0 { tmax } else { tmin };
        let point = *orig + *dir * t;
        let normal = aabb_normal(&point, &min, &max);
        Some(HitRecord {
            t,
            point,
            normal,
            material: self.material,
        })
    }

    fn bounding_box(&self) -> Aabb {
        let h = self.side_length / 2.0;
        let offset = Vec3f(h, h, h);
        Aabb::new(self.center - offset, self.center + offset)
    }
}

pub struct Cone {
    apex: Vec3f,
    height: f32,
    base_radius: f32,
    material: Material,
}

impl Cone {
    pub fn new(apex: Vec3f, height: f32, base_radius: f32, material: Material) -> Self {
        Cone {
            apex,
            height,
            base_radius,
            material,
        }
    }
}

impl Shape for Cone {
    fn ray_intersect(&self, orig: &Vec3f, dir: &Vec3f) -> Option<HitRecord> {
        let k = self.base_radius / self.height;

        let a = dir.0 * dir.0 + dir.2 * dir.2 - k * k * dir.1 * dir.1;
        let b = 2.0
            * (dir.0 * (orig.0 - self.apex.0) + dir.2 * (orig.2 - self.apex.2)
                - k * k * dir.1 * (orig.1 - self.apex.1));
        let c = (orig.0 - self.apex.0) * (orig.0 - self.apex.0)
            + (orig.2 - self.apex.2) * (orig.2 - self.apex.2)
            - k * k * (orig.1 - self.apex.1) * (orig.1 - self.apex.1);

        let t = solve_bounded_quadratic(
            a,
            b,
            c,
            orig.1,
            dir.1,
            self.apex.1,
            self.apex.1 + self.height,
        )?;

        let point = *orig + *dir * t;
        let dx = point.0 - self.apex.0;
        let dy = point.1 - self.apex.1;
        let dz = point.2 - self.apex.2;
        let normal = Vec3f(dx, -k * k * dy, dz).normalize();
        Some(HitRecord {
            t,
            point,
            normal,
            material: self.material,
        })
    }

    fn bounding_box(&self) -> Aabb {
        Aabb::new(
            Vec3f(
                self.apex.0 - self.base_radius,
                self.apex.1,
                self.apex.2 - self.base_radius,
            ),
            Vec3f(
                self.apex.0 + self.base_radius,
                self.apex.1 + self.height,
                self.apex.2 + self.base_radius,
            ),
        )
    }
}

pub struct Cylinder {
    base_center: Vec3f,
    height: f32,
    radius: f32,
    material: Material,
}

impl Cylinder {
    pub fn new(base_center: Vec3f, height: f32, radius: f32, material: Material) -> Self {
        Cylinder {
            base_center,
            height,
            radius,
            material,
        }
    }
}

impl Shape for Cylinder {
    fn ray_intersect(&self, orig: &Vec3f, dir: &Vec3f) -> Option<HitRecord> {
        let a = dir.0 * dir.0 + dir.2 * dir.2;
        let b =
            2.0 * (dir.0 * (orig.0 - self.base_center.0) + dir.2 * (orig.2 - self.base_center.2));
        let c = (orig.0 - self.base_center.0).powi(2) + (orig.2 - self.base_center.2).powi(2)
            - self.radius * self.radius;

        let t = solve_bounded_quadratic(
            a,
            b,
            c,
            orig.1,
            dir.1,
            self.base_center.1,
            self.base_center.1 + self.height,
        )?;

        let point = *orig + *dir * t;
        let normal = Vec3f(
            point.0 - self.base_center.0,
            0.0,
            point.2 - self.base_center.2,
        )
        .normalize();
        Some(HitRecord {
            t,
            point,
            normal,
            material: self.material,
        })
    }

    fn bounding_box(&self) -> Aabb {
        Aabb::new(
            Vec3f(
                self.base_center.0 - self.radius,
                self.base_center.1,
                self.base_center.2 - self.radius,
            ),
            Vec3f(
                self.base_center.0 + self.radius,
                self.base_center.1 + self.height,
                self.base_center.2 + self.radius,
            ),
        )
    }
}

pub struct CheckerFloor {
    y: f32,
    x_range: (f32, f32),
    z_range: (f32, f32),
}

impl CheckerFloor {
    pub fn new(y: f32, x_range: (f32, f32), z_range: (f32, f32)) -> Self {
        CheckerFloor {
            y,
            x_range,
            z_range,
        }
    }
}

impl Shape for CheckerFloor {
    fn ray_intersect(&self, orig: &Vec3f, dir: &Vec3f) -> Option<HitRecord> {
        if dir.1.abs() < 1e-3 {
            return None;
        }
        let t = (self.y - orig.1) / dir.1;
        if t < 1e-3 {
            return None;
        }
        let point = *orig + *dir * t;
        if point.0 < self.x_range.0
            || point.0 > self.x_range.1
            || point.2 < self.z_range.0
            || point.2 > self.z_range.1
        {
            return None;
        }
        let diffuse_color = if ((0.5 * point.0 + 1000.0) as i32 + (0.5 * point.2) as i32) & 1 == 0 {
            Vec3f(0.3, 0.3, 0.3)
        } else {
            Vec3f(0.3, 0.2, 0.1)
        };
        Some(HitRecord {
            t,
            point,
            normal: Vec3f(0.0, 1.0, 0.0),
            material: Material {
                refractive_index: 1.0,
                albedo: [1.0, 0.0, 0.0, 0.0],
                diffuse_color,
                specular_exponent: 0.0,
            },
        })
    }

    fn bounding_box(&self) -> Aabb {
        Aabb::new(
            Vec3f(self.x_range.0, self.y - 0.01, self.z_range.0),
            Vec3f(self.x_range.1, self.y + 0.01, self.z_range.1),
        )
    }
}

fn solve_bounded_quadratic(
    a: f32,
    b: f32,
    c: f32,
    orig_y: f32,
    dir_y: f32,
    y_min: f32,
    y_max: f32,
) -> Option<f32> {
    let discriminant = b * b - 4.0 * a * c;
    if discriminant < 0.0 {
        return None;
    }

    let sqrt_disc = discriminant.sqrt();
    let t0 = (-b - sqrt_disc) / (2.0 * a);
    let t1 = (-b + sqrt_disc) / (2.0 * a);
    let is_valid = |t: f32| {
        let y = orig_y + t * dir_y;
        t > 0.0 && y >= y_min && y <= y_max
    };

    match (is_valid(t0), is_valid(t1)) {
        (true, true) => Some(t0.min(t1)),
        (true, false) => Some(t0),
        (false, true) => Some(t1),
        (false, false) => None,
    }
}

fn aabb_normal(point: &Vec3f, min: &Vec3f, max: &Vec3f) -> Vec3f {
    let eps = 1e-3;
    if (point.0 - min.0).abs() < eps {
        Vec3f(-1.0, 0.0, 0.0)
    } else if (point.0 - max.0).abs() < eps {
        Vec3f(1.0, 0.0, 0.0)
    } else if (point.1 - min.1).abs() < eps {
        Vec3f(0.0, -1.0, 0.0)
    } else if (point.1 - max.1).abs() < eps {
        Vec3f(0.0, 1.0, 0.0)
    } else if (point.2 - min.2).abs() < eps {
        Vec3f(0.0, 0.0, -1.0)
    } else {
        Vec3f(0.0, 0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::IVORY;

    #[test]
    fn test_sphere_hit() {
        let s = Sphere::new(Vec3f(0.0, 0.0, -5.0), 1.0, IVORY);
        let orig = Vec3f(0.0, 0.0, 0.0);
        let dir = Vec3f(0.0, 0.0, -1.0);
        let hit = s.ray_intersect(&orig, &dir);
        assert!(hit.is_some());
        let hit = hit.unwrap();
        assert!((hit.t - 4.0).abs() < 1e-3);
    }

    #[test]
    fn test_sphere_miss() {
        let s = Sphere::new(Vec3f(0.0, 0.0, -5.0), 1.0, IVORY);
        let orig = Vec3f(0.0, 0.0, 0.0);
        let dir = Vec3f(0.0, 1.0, 0.0);
        assert!(s.ray_intersect(&orig, &dir).is_none());
    }

    #[test]
    fn test_sphere_inside() {
        let s = Sphere::new(Vec3f(0.0, 0.0, 0.0), 5.0, IVORY);
        let orig = Vec3f(0.0, 0.0, 0.0);
        let dir = Vec3f(0.0, 0.0, -1.0);
        let hit = s.ray_intersect(&orig, &dir);
        assert!(hit.is_some());
        assert!(hit.unwrap().t > 0.0);
    }
}
