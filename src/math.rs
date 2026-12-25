//! Core fixed-size 3D mathematics for E32.
//!
//! This module is deliberately small: fixed-size values, no allocation, no
//! external dependencies and no hardware access. It is compatible with
//! `core`-only builds and can also be compiled and tested on the host.
//!
//! # Coordinate and matrix conventions
//!
//! * Right-handed coordinate system.
//! * World `+X` is right, world `+Y` is up, world `+Z` is toward the viewer.
//! * The camera looks down view-space `-Z`; camera right is `+X`, camera up
//!   is `+Y`.
//! * Angles are radians and positive rotations follow the right-hand rule.
//! * Matrices are row-major: `m[row][column]`.
//! * Vectors are row vectors. A vector is transformed as `v' = v * M`.
//! * Translation lives in the final matrix row.
//! * Model-to-clip composition is:
//!
//!   `v_clip = v_model * M_model * M_view * M_projection`
//!
//! The row-vector form is used everywhere. Do not mix it with a column-vector
//! equation.
//!
//! # Numeric notes
//!
//! The ESP32 target does not expose usable `sqrt`, `sin`, `cos`, `round`,
//! `floor` or `ceil` through `core` in this environment, so this module
//! provides its own `sqrt_f32` and rotation constructors take precomputed
//! sine and cosine values. All maths uses `f32`.

use core::ops::{Add, Mul, Sub};

/// Vertical field of view used by the default projection: 60 degrees.
pub const DEFAULT_FOV_Y_RAD: f32 = 1.047_197_55;
/// Aspect ratio used by the default projection (width / height).
pub const DEFAULT_ASPECT: f32 = 0.8;
/// Near plane used by the default projection.
pub const DEFAULT_NEAR: f32 = 0.1;
/// Far plane used by the default projection.
pub const DEFAULT_FAR: f32 = 100.0;
/// `tan(60 degrees / 2)`, precomputed because `tan` is unavailable on target.
pub const TAN_30_DEG: f32 = 0.577_350_26;
/// ST7735 native width in pixels.
pub const SCREEN_WIDTH: u16 = 128;
/// ST7735 native height in pixels.
pub const SCREEN_HEIGHT: u16 = 160;
/// Smallest clip-space `w` accepted by screen conversion.
pub const MIN_CLIP_W: f32 = 1.0e-6;

/// Square root for `f32`.
///
/// A bit-based estimate seeds a bounded Newton-Raphson iteration. Positive
/// subnormals are scaled into the normal range first so the exponent trick
/// remains meaningful. Zero and `+infinity` are returned unchanged, negative
/// inputs and NaN produce NaN.
pub fn sqrt_f32(x: f32) -> f32 {
    if x.is_nan() || x == 0.0 {
        return x;
    }
    if x < 0.0 {
        return f32::NAN;
    }
    if x == f32::INFINITY {
        return x;
    }
    if x < f32::MIN_POSITIVE {
        let scaled = sqrt_normal(x * 16_777_216.0);
        return scaled * 0.000_244_140_625;
    }
    sqrt_normal(x)
}

/// Square root for a strictly positive, finite normal `f32`.
fn sqrt_normal(x: f32) -> f32 {
    let mut y = f32::from_bits((x.to_bits() >> 1) + 0x1fc0_0000);
    y = 0.5 * (y + x / y);
    y = 0.5 * (y + x / y);
    y = 0.5 * (y + x / y);
    y = 0.5 * (y + x / y);
    y = 0.5 * (y + x / y);
    y
}

/// Two-component vector.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub const ZERO: Self = Self::new(0.0, 0.0);

    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y
    }

    pub fn squared_length(self) -> f32 {
        self.dot(self)
    }

    pub fn length(self) -> f32 {
        sqrt_f32(self.squared_length())
    }
}

impl Add for Vec2 {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y)
    }
}

impl Sub for Vec2 {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }
}

impl Mul<f32> for Vec2 {
    type Output = Self;

    fn mul(self, scalar: f32) -> Self {
        Self::new(self.x * scalar, self.y * scalar)
    }
}

/// Three-component vector.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub const ZERO: Self = Self::new(0.0, 0.0, 0.0);

    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn squared_length(self) -> f32 {
        self.dot(self)
    }

    pub fn length(self) -> f32 {
        sqrt_f32(self.squared_length())
    }

    /// Returns the unit vector, or `None` if the vector is zero, has a
    /// non-finite component or cannot be normalized safely.
    pub fn normalize(self) -> Option<Self> {
        if !self.is_finite() {
            return None;
        }
        let length_squared = self.squared_length();
        if !length_squared.is_finite() || length_squared <= 0.0 {
            return None;
        }
        let length = sqrt_f32(length_squared);
        if !length.is_finite() || length <= 0.0 {
            return None;
        }
        let normalized = self * (1.0 / length);
        if normalized.is_finite() {
            Some(normalized)
        } else {
            None
        }
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

impl Add for Vec3 {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }
}

impl Sub for Vec3 {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }
}

impl Mul<f32> for Vec3 {
    type Output = Self;

    fn mul(self, scalar: f32) -> Self {
        Self::new(self.x * scalar, self.y * scalar, self.z * scalar)
    }
}

/// Four-component vector used for homogeneous coordinates.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Vec4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Vec4 {
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }

    /// Constructs a homogeneous point, `w = 1`.
    pub const fn point(x: f32, y: f32, z: f32) -> Self {
        Self::new(x, y, z, 1.0)
    }

    /// Constructs a homogeneous direction, `w = 0`.
    pub const fn direction(x: f32, y: f32, z: f32) -> Self {
        Self::new(x, y, z, 0.0)
    }

    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z + self.w * other.w
    }

    pub fn xyz(self) -> Vec3 {
        Vec3::new(self.x, self.y, self.z)
    }

    /// Linear interpolation from `self` to `other` by `t`.
    pub fn lerp(self, other: Self, t: f32) -> Self {
        self + (other - self) * t
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite() && self.w.is_finite()
    }
}

impl Add for Vec4 {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self::new(
            self.x + other.x,
            self.y + other.y,
            self.z + other.z,
            self.w + other.w,
        )
    }
}

impl Sub for Vec4 {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self::new(
            self.x - other.x,
            self.y - other.y,
            self.z - other.z,
            self.w - other.w,
        )
    }
}

impl Mul<f32> for Vec4 {
    type Output = Self;

    fn mul(self, scalar: f32) -> Self {
        Self::new(
            self.x * scalar,
            self.y * scalar,
            self.z * scalar,
            self.w * scalar,
        )
    }
}
/// A 4x4 matrix stored row-major as `m[row][column]`.
///
/// For row vectors, `v' = v * M`, so translation is stored in the final row.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Mat4 {
    pub m: [[f32; 4]; 4],
}

impl Mat4 {
    pub const fn from_rows(m: [[f32; 4]; 4]) -> Self {
        Self { m }
    }

    pub const fn identity() -> Self {
        Self::from_rows([
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    /// Row-vector translation; the offset is in the final row.
    pub const fn translation(x: f32, y: f32, z: f32) -> Self {
        Self::from_rows([
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [x, y, z, 1.0],
        ])
    }

    pub const fn scale(x: f32, y: f32, z: f32) -> Self {
        Self::from_rows([
            [x, 0.0, 0.0, 0.0],
            [0.0, y, 0.0, 0.0],
            [0.0, 0.0, z, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    pub const fn scale_uniform(s: f32) -> Self {
        Self::scale(s, s, s)
    }

    /// Right-handed rotation about `+X` using precomputed `sin` and `cos`.
    pub const fn rotation_x(sin: f32, cos: f32) -> Self {
        Self::from_rows([
            [1.0, 0.0, 0.0, 0.0],
            [0.0, cos, sin, 0.0],
            [0.0, -sin, cos, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    /// Right-handed rotation about `+Y` using precomputed `sin` and `cos`.
    pub const fn rotation_y(sin: f32, cos: f32) -> Self {
        Self::from_rows([
            [cos, 0.0, -sin, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [sin, 0.0, cos, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    /// Right-handed rotation about `+Z` using precomputed `sin` and `cos`.
    pub const fn rotation_z(sin: f32, cos: f32) -> Self {
        Self::from_rows([
            [cos, sin, 0.0, 0.0],
            [-sin, cos, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ])
    }

    /// Row-vector matrix multiplication: `self * rhs`.
    pub fn mul_mat4(self, rhs: Self) -> Self {
        let mut out = [[0.0_f32; 4]; 4];
        let mut row = 0;
        while row < 4 {
            let mut column = 0;
            while column < 4 {
                let mut sum = 0.0_f32;
                let mut k = 0;
                while k < 4 {
                    sum += self.m[row][k] * rhs.m[k][column];
                    k += 1;
                }
                out[row][column] = sum;
                column += 1;
            }
            row += 1;
        }
        Self::from_rows(out)
    }
}

impl Mul for Mat4 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        self.mul_mat4(rhs)
    }
}
impl Mat4 {
    /// Transforms a homogeneous vector as `v * self`.
    pub fn transform_vec4(self, v: Vec4) -> Vec4 {
        Vec4::new(
            v.x * self.m[0][0]
                + v.y * self.m[1][0]
                + v.z * self.m[2][0]
                + v.w * self.m[3][0],
            v.x * self.m[0][1]
                + v.y * self.m[1][1]
                + v.z * self.m[2][1]
                + v.w * self.m[3][1],
            v.x * self.m[0][2]
                + v.y * self.m[1][2]
                + v.z * self.m[2][2]
                + v.w * self.m[3][2],
            v.x * self.m[0][3]
                + v.y * self.m[1][3]
                + v.z * self.m[2][3]
                + v.w * self.m[3][3],
        )
    }

    /// Transforms a point, `w = 1`, including translation.
    pub fn transform_point(self, point: Vec3) -> Vec4 {
        self.transform_vec4(Vec4::point(point.x, point.y, point.z))
    }

    /// Transforms a direction, `w = 0`, ignoring translation.
    pub fn transform_direction(self, direction: Vec3) -> Vec4 {
        self.transform_vec4(Vec4::direction(direction.x, direction.y, direction.z))
    }

    /// Right-handed perspective projection for row vectors.
    ///
    /// `tan_half_fov_y` is precomputed because `tan` is unavailable on target.
    /// The resulting clip-space `w` is `-view.z`. NDC depth maps the near plane
    /// to `-1` and the far plane to `+1` for a view-space point at `z = -near`
    /// and `z = -far` respectively.
    ///
    /// Returns `None` for any non-finite or out-of-range parameter.
    pub fn perspective(
        tan_half_fov_y: f32,
        aspect: f32,
        near: f32,
        far: f32,
    ) -> Option<Self> {
        if !tan_half_fov_y.is_finite() || tan_half_fov_y <= 0.0 {
            return None;
        }
        if !aspect.is_finite() || aspect <= 0.0 {
            return None;
        }
        if !near.is_finite() || near <= 0.0 {
            return None;
        }
        if !far.is_finite() || far <= near {
            return None;
        }

        let focal = 1.0 / tan_half_fov_y;
        if !focal.is_finite() {
            return None;
        }

        let depth_scale = (far + near) / (near - far);
        let depth_bias = (2.0 * far * near) / (near - far);
        if !depth_scale.is_finite() || !depth_bias.is_finite() {
            return None;
        }

        Some(Self::from_rows([
            [focal / aspect, 0.0, 0.0, 0.0],
            [0.0, focal, 0.0, 0.0],
            [0.0, 0.0, depth_scale, -1.0],
            [0.0, 0.0, depth_bias, 0.0],
        ]))
    }

    /// E32 default projection: 60 degree vertical FOV, aspect 0.8,
    /// near 0.1 and far 100.
    pub fn perspective_default() -> Self {
        Self::perspective(TAN_30_DEG, DEFAULT_ASPECT, DEFAULT_NEAR, DEFAULT_FAR)
            .expect("default perspective parameters are valid")
    }
}

/// Minimal pinhole camera description. This is data only; no scene graph.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Camera {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub fov_y: f32,
    pub near: f32,
    pub far: f32,
    pub aspect: f32,
}

impl Camera {
    pub const fn new(
        position: Vec3,
        yaw: f32,
        pitch: f32,
        fov_y: f32,
        near: f32,
        far: f32,
        aspect: f32,
    ) -> Self {
        Self {
            position,
            yaw,
            pitch,
            fov_y,
            near,
            far,
            aspect,
        }
    }

    /// Camera at the origin with the E32 default projection parameters.
    pub const fn e32_default() -> Self {
        Self::new(
            Vec3::ZERO,
            0.0,
            0.0,
            DEFAULT_FOV_Y_RAD,
            DEFAULT_NEAR,
            DEFAULT_FAR,
            DEFAULT_ASPECT,
        )
    }

    /// Builds a row-vector view matrix for this camera position and a
    /// precomputed orthonormal basis. The basis carries the orientation until
    /// a measured trigonometric implementation is selected.
    pub fn view_matrix(&self, basis: CameraBasis) -> Option<Mat4> {
        basis.view_matrix(self.position)
    }
}

/// Precomputed orthonormal camera basis.
///
/// `forward` is the world-space direction the camera looks along. The default
/// identity basis is `right = +X`, `up = +Y`, `forward = -Z`, which yields an
/// identity orientation. Basis vectors are not normalized here; callers must
/// supply an orthonormal set derived from precomputed sine/cosine values.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CameraBasis {
    pub right: Vec3,
    pub up: Vec3,
    pub forward: Vec3,
}

impl CameraBasis {
    pub const fn identity() -> Self {
        Self {
            right: Vec3::new(1.0, 0.0, 0.0),
            up: Vec3::new(0.0, 1.0, 0.0),
            forward: Vec3::new(0.0, 0.0, -1.0),
        }
    }

    pub fn new(right: Vec3, up: Vec3, forward: Vec3) -> Option<Self> {
        if usable_basis_vector(right) && usable_basis_vector(up) && usable_basis_vector(forward) {
            Some(Self {
                right,
                up,
                forward,
            })
        } else {
            None
        }
    }

    /// Builds the row-vector view matrix:
    ///
    /// `view.x = (world - position) . right`
    /// `view.y = (world - position) . up`
    /// `view.z = -(world - position) . forward`
    pub fn view_matrix(self, position: Vec3) -> Option<Mat4> {
        if !usable_basis_vector(self.right)
            || !usable_basis_vector(self.up)
            || !usable_basis_vector(self.forward)
            || !position.is_finite()
        {
            return None;
        }

        Some(Mat4::from_rows([
            [self.right.x, self.up.x, -self.forward.x, 0.0],
            [self.right.y, self.up.y, -self.forward.y, 0.0],
            [self.right.z, self.up.z, -self.forward.z, 0.0],
            [
                -position.dot(self.right),
                -position.dot(self.up),
                position.dot(self.forward),
                1.0,
            ],
        ]))
    }
}

fn usable_basis_vector(v: Vec3) -> bool {
    if !v.is_finite() {
        return false;
    }
    let length_squared = v.squared_length();
    length_squared.is_finite() && length_squared > 0.0
}

/// A screen-space point produced after projection.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ScreenPoint {
    pub x: f32,
    pub y: f32,
    pub depth: f32,
    pub inv_w: f32,
}

impl ScreenPoint {
    pub const fn new(x: f32, y: f32, depth: f32, inv_w: f32) -> Self {
        Self {
            x,
            y,
            depth,
            inv_w,
        }
    }

    /// Converts a valid clip-space point to floating-point screen coordinates.
    ///
    /// NDC `x` maps to `0..=127` and NDC `y` maps to `0..=159` with vertical
    /// inversion (NDC `+Y` is the top of the screen). `depth` stores NDC depth
    /// `clip.z / clip.w`; rasterization is responsible for rounding to integer
    /// pixels. Returns `None` for a non-positive or near-zero `clip.w`, any
    /// non-finite component, or a non-finite result.
    pub fn from_clip(clip: Vec4) -> Option<Self> {
        if !clip.is_finite() {
            return None;
        }
        if clip.w <= MIN_CLIP_W {
            return None;
        }

        let inv_w = 1.0 / clip.w;
        if !inv_w.is_finite() {
            return None;
        }

        let ndc_x = clip.x * inv_w;
        let ndc_y = clip.y * inv_w;
        let depth = clip.z * inv_w;
        if !ndc_x.is_finite() || !ndc_y.is_finite() || !depth.is_finite() {
            return None;
        }

        let x = (ndc_x + 1.0) * 0.5 * (SCREEN_WIDTH as f32 - 1.0);
        let y = (1.0 - ndc_y) * 0.5 * (SCREEN_HEIGHT as f32 - 1.0);
        if !x.is_finite() || !y.is_finite() {
            return None;
        }

        Some(Self::new(x, y, depth, inv_w))
    }
}

/// Converts a valid clip-space point to floating-point screen coordinates.
pub fn clip_to_screen(clip: Vec4) -> Option<ScreenPoint> {
    ScreenPoint::from_clip(clip)
}

/// Plane equation `normal . p + d = 0`.
///
/// For view-space clipping the stored normal is oriented outward from the
/// visible region: the near-plane normal points toward the camera (`+Z`) and
/// the far-plane normal points away from it (`-Z`). Signed distance is
/// therefore measured opposite to the normal so that positive still means
/// inside, as required by the clipping convention.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Plane {
    pub normal: Vec3,
    pub d: f32,
}

impl Plane {
    pub const fn new(normal: Vec3, d: f32) -> Self {
        Self { normal, d }
    }

    /// Positive inside, negative outside, zero on the plane.
    pub fn signed_distance(self, point: Vec3) -> f32 {
        -(self.normal.dot(point) + self.d)
    }

    pub fn is_inside(self, point: Vec3) -> bool {
        self.signed_distance(point) > 0.0
    }

    pub fn is_outside(self, point: Vec3) -> bool {
        self.signed_distance(point) < 0.0
    }

    /// View-space near plane at `z = -near`, normal toward the camera.
    pub const fn view_near(near: f32) -> Self {
        Self::new(Vec3::new(0.0, 0.0, 1.0), near)
    }

    /// View-space far plane at `z = -far`, normal away from the camera.
    pub const fn view_far(far: f32) -> Self {
        Self::new(Vec3::new(0.0, 0.0, -1.0), -far)
    }
}

/// Maximum vertices produced by clipping a triangle against near and far.
/// A triangle can become a pentagon when both parallel planes cut it.
pub const MAX_CLIP_VERTICES: usize = 5;

/// Fixed-capacity result of near/far clipping. Output order preserves winding.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ClippedPolygon {
    vertices: [Vec4; MAX_CLIP_VERTICES],
    len: usize,
}

impl ClippedPolygon {
    pub fn as_slice(&self) -> &[Vec4] {
        &self.vertices[..self.len]
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}

#[derive(Copy, Clone)]
enum ClipSide {
    Near,
    Far,
}

impl ClipSide {
    fn distance(self, z: f32, near: f32, far: f32) -> f32 {
        match self {
            ClipSide::Near => -near - z,
            ClipSide::Far => z + far,
        }
    }
}

const CLIP_EPSILON: f32 = 1.0e-6;

/// Clips a view-space triangle against the near and far planes.
///
/// Inside conditions are `z <= -near` and `z >= -far`, with non-negative
/// signed distances `-near - z` and `z + far`. Clipping order is near then far;
/// winding is preserved and the result is limited to
/// [`MAX_CLIP_VERTICES`] vertices. Adjacent duplicate vertices are removed and
/// empty or zero-area outputs are rejected.
///
/// Returns `None` for invalid plane values, non-finite vertices, failed
/// intersection calculations or degenerate output.
pub fn clip_triangle_near_far(
    triangle: [Vec4; 3],
    near: f32,
    far: f32,
) -> Option<ClippedPolygon> {
    if !near.is_finite() || near <= 0.0 {
        return None;
    }
    if !far.is_finite() || far <= near {
        return None;
    }
    for vertex in &triangle {
        if !vertex.is_finite() {
            return None;
        }
    }

    let mut near_output = [Vec4::new(0.0, 0.0, 0.0, 0.0); MAX_CLIP_VERTICES];
    let near_len = clip_pass(
        &triangle,
        &mut near_output,
        ClipSide::Near,
        near,
        far,
    )?;

    let mut far_output = [Vec4::new(0.0, 0.0, 0.0, 0.0); MAX_CLIP_VERTICES];
    let far_len = clip_pass(
        &near_output[..near_len],
        &mut far_output,
        ClipSide::Far,
        near,
        far,
    )?;

    let mut deduped = [Vec4::new(0.0, 0.0, 0.0, 0.0); MAX_CLIP_VERTICES];
    let len = dedupe_vertices(&far_output[..far_len], &mut deduped);
    if len < 3 || !polygon_has_area(&deduped[..len]) {
        return None;
    }

    Some(ClippedPolygon {
        vertices: deduped,
        len,
    })
}

fn clip_pass(
    input: &[Vec4],
    output: &mut [Vec4; MAX_CLIP_VERTICES],
    side: ClipSide,
    near: f32,
    far: f32,
) -> Option<usize> {
    if input.is_empty() {
        return Some(0);
    }
    if input.len() > MAX_CLIP_VERTICES {
        return None;
    }

    let mut output_len = 0;
    let mut previous = input[input.len() - 1];
    let mut previous_distance = side.distance(previous.z, near, far);
    if !previous_distance.is_finite() {
        return None;
    }

    for &current in input {
        let current_distance = side.distance(current.z, near, far);
        if !current_distance.is_finite() {
            return None;
        }

        let previous_inside = previous_distance >= 0.0;
        let current_inside = current_distance >= 0.0;

        if current_inside {
            if !previous_inside {
                let intersection = clip_intersection(
                    previous,
                    previous_distance,
                    current,
                    current_distance,
                )?;
                if !clip_push(output, &mut output_len, intersection) {
                    return None;
                }
            }
            if !clip_push(output, &mut output_len, current) {
                return None;
            }
        } else if previous_inside {
            let intersection =
                clip_intersection(previous, previous_distance, current, current_distance)?;
            if !clip_push(output, &mut output_len, intersection) {
                return None;
            }
        }

        previous = current;
        previous_distance = current_distance;
    }

    Some(output_len)
}

fn clip_push(output: &mut [Vec4; MAX_CLIP_VERTICES], len: &mut usize, vertex: Vec4) -> bool {
    if *len >= MAX_CLIP_VERTICES || !vertex.is_finite() {
        return false;
    }
    output[*len] = vertex;
    *len += 1;
    true
}

fn clip_intersection(a: Vec4, distance_a: f32, b: Vec4, distance_b: f32) -> Option<Vec4> {
    let denominator = distance_a - distance_b;
    if !denominator.is_finite() || denominator == 0.0 {
        return None;
    }

    let mut t = distance_a / denominator;
    if !t.is_finite() {
        return None;
    }
    if t < 0.0 {
        t = 0.0;
    } else if t > 1.0 {
        t = 1.0;
    }

    let intersection = a.lerp(b, t);
    if intersection.is_finite() {
        Some(intersection)
    } else {
        None
    }
}

fn dedupe_vertices(
    input: &[Vec4],
    output: &mut [Vec4; MAX_CLIP_VERTICES],
) -> usize {
    let mut len = 0;
    for &vertex in input {
        if len == 0 || !approximately_equal(output[len - 1], vertex) {
            output[len] = vertex;
            len += 1;
        }
    }
    if len > 1 && approximately_equal(output[len - 1], output[0]) {
        len -= 1;
    }
    len
}

fn approximately_equal(a: Vec4, b: Vec4) -> bool {
    approximately_equal_component(a.x, b.x)
        && approximately_equal_component(a.y, b.y)
        && approximately_equal_component(a.z, b.z)
        && approximately_equal_component(a.w, b.w)
}

fn approximately_equal_component(a: f32, b: f32) -> bool {
    (a - b).abs() <= CLIP_EPSILON * (1.0 + a.abs() + b.abs())
}

fn polygon_has_area(vertices: &[Vec4]) -> bool {
    if vertices.len() < 3 {
        return false;
    }

    let origin = vertices[0].xyz();
    let mut area = Vec3::ZERO;
    let mut max_edge_squared = 0.0_f32;
    let mut index = 1;
    while index < vertices.len() - 1 {
        let a = vertices[index].xyz() - origin;
        let b = vertices[index + 1].xyz() - origin;
        let cross = a.cross(b);
        if !cross.is_finite() {
            return false;
        }
        area = area + cross;

        let a_squared = a.squared_length();
        let b_squared = b.squared_length();
        if a_squared > max_edge_squared {
            max_edge_squared = a_squared;
        }
        if b_squared > max_edge_squared {
            max_edge_squared = b_squared;
        }
        index += 1;
    }

    if !area.is_finite() || !max_edge_squared.is_finite() || max_edge_squared <= 0.0 {
        return false;
    }
    let area_squared = area.squared_length();
    if !area_squared.is_finite() {
        return false;
    }

    area_squared > 1.0e-12 * max_edge_squared * max_edge_squared
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: f32, expected: f32) {
        let tolerance = 1.0e-5 * (1.0 + actual.abs() + expected.abs());
        assert!(
            (actual - expected).abs() <= tolerance,
            "actual {actual} expected {expected} tolerance {tolerance}"
        );
    }

    fn assert_vec3_close(actual: Vec3, expected: Vec3) {
        assert_close(actual.x, expected.x);
        assert_close(actual.y, expected.y);
        assert_close(actual.z, expected.z);
    }

    fn assert_vec4_close(actual: Vec4, expected: Vec4) {
        assert_close(actual.x, expected.x);
        assert_close(actual.y, expected.y);
        assert_close(actual.z, expected.z);
        assert_close(actual.w, expected.w);
    }

    fn vec4_close(a: Vec4, b: Vec4) -> bool {
        let close = |a: f32, b: f32| {
            (a - b).abs() <= 1.0e-5 * (1.0 + a.abs() + b.abs())
        };
        close(a.x, b.x) && close(a.y, b.y) && close(a.z, b.z) && close(a.w, b.w)
    }

    fn contains_vertex(vertices: &[Vec4], expected: Vec4) -> bool {
        vertices.iter().any(|vertex| vec4_close(*vertex, expected))
    }

    fn assert_no_adjacent_duplicates(vertices: &[Vec4]) {
        for index in 0..vertices.len() {
            let next = (index + 1) % vertices.len();
            assert!(
                !vec4_close(vertices[index], vertices[next]),
                "adjacent duplicate at {index} and {next}"
            );
        }
    }

    fn signed_area_xy(vertices: &[Vec4]) -> f32 {
        let mut sum = 0.0;
        for index in 0..vertices.len() {
            let a = vertices[index];
            let b = vertices[(index + 1) % vertices.len()];
            sum += a.x * b.y - b.x * a.y;
        }
        0.5 * sum
    }

    fn assert_screen_close(actual: ScreenPoint, expected: ScreenPoint) {
        assert_close(actual.x, expected.x);
        assert_close(actual.y, expected.y);
        assert_close(actual.depth, expected.depth);
        assert_close(actual.inv_w, expected.inv_w);
    }

    #[test]
    fn vec2_addition_and_subtraction() {
        let a = Vec2::new(1.0, 2.0);
        let b = Vec2::new(3.0, 5.0);
        assert_eq!(a + b, Vec2::new(4.0, 7.0));
        assert_eq!(b - a, Vec2::new(2.0, 3.0));
    }

    #[test]
    fn vec3_addition_and_subtraction() {
        let a = Vec3::new(1.0, 2.0, 3.0);
        let b = Vec3::new(-4.0, 5.0, 0.5);
        assert_eq!(a + b, Vec3::new(-3.0, 7.0, 3.5));
        assert_eq!(a - b, Vec3::new(5.0, -3.0, 2.5));
    }

    #[test]
    fn vec3_dot_product() {
        let a = Vec3::new(1.0, 2.0, 3.0);
        let b = Vec3::new(4.0, -5.0, 6.0);
        assert_eq!(a.dot(b), 12.0);
    }

    #[test]
    fn vec3_cross_product() {
        let x = Vec3::new(1.0, 0.0, 0.0);
        let y = Vec3::new(0.0, 1.0, 0.0);
        assert_eq!(x.cross(y), Vec3::new(0.0, 0.0, 1.0));
        assert_eq!(y.cross(x), Vec3::new(0.0, 0.0, -1.0));

        let a = Vec3::new(2.0, 3.0, 4.0);
        let b = Vec3::new(-1.0, 5.0, 2.0);
        assert_vec3_close(a.cross(b), Vec3::new(-14.0, -8.0, 13.0));
    }

    #[test]
    fn vec3_squared_length() {
        assert_eq!(Vec3::new(3.0, 4.0, 12.0).squared_length(), 169.0);
    }

    #[test]
    fn vec3_length() {
        assert_close(Vec3::new(3.0, 4.0, 12.0).length(), 13.0);
    }

    #[test]
    fn vec3_normalization() {
        let normalized = Vec3::new(0.0, 3.0, 4.0).normalize().expect("non-zero");
        assert_vec3_close(normalized, Vec3::new(0.0, 0.6, 0.8));
        assert_close(normalized.length(), 1.0);
    }

    #[test]
    fn zero_length_normalization_is_none() {
        assert!(Vec3::ZERO.normalize().is_none());
    }

    #[test]
    fn non_finite_normalization_is_none() {
        assert!(Vec3::new(f32::INFINITY, 0.0, 0.0).normalize().is_none());
        assert!(Vec3::new(f32::NAN, 1.0, 0.0).normalize().is_none());
        assert!(
            Vec3::new(f32::MAX, f32::MAX, f32::MAX)
                .normalize()
                .is_none()
        );
    }

    #[test]
    fn vec4_point_and_direction_construction() {
        assert_eq!(Vec4::point(1.0, 2.0, 3.0), Vec4::new(1.0, 2.0, 3.0, 1.0));
        assert_eq!(
            Vec4::direction(1.0, 2.0, 3.0),
            Vec4::new(1.0, 2.0, 3.0, 0.0)
        );
    }

    #[test]
    fn square_root_special_values() {
        assert_eq!(sqrt_f32(0.0), 0.0);
        assert_eq!(sqrt_f32(-0.0).to_bits(), (-0.0_f32).to_bits());
        assert!(sqrt_f32(-1.0).is_nan());
        assert_eq!(sqrt_f32(f32::INFINITY), f32::INFINITY);
        assert!(sqrt_f32(f32::NAN).is_nan());
    }

    #[test]
    fn square_root_accuracy() {
        let values = [
            1.0_f32,
            2.0,
            3.0,
            4.0,
            0.25,
            0.5,
            1.0e-30,
            1.0e-38,
            f32::from_bits(1),
            12_345.678,
            1.0e30,
            1.0e38,
            f32::MAX,
        ];
        for value in values {
            let expected = value.sqrt();
            let actual = sqrt_f32(value);
            let tolerance = 1.0e-5 * expected;
            assert!(
                (actual - expected).abs() <= tolerance,
                "sqrt({value}) actual {actual} expected {expected}"
            );
        }
    }
    #[test]
    fn matrix_identity() {
        let p = Vec3::new(3.0, -4.0, 5.0);
        assert_vec4_close(
            Mat4::identity().transform_point(p),
            Vec4::new(3.0, -4.0, 5.0, 1.0),
        );
        assert_eq!(Mat4::identity().m[3], [0.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn translation_uses_final_row() {
        let translation = Mat4::translation(1.0, 2.0, 3.0);
        assert_eq!(translation.m[3], [1.0, 2.0, 3.0, 1.0]);
        assert_vec4_close(
            translation.transform_point(Vec3::new(4.0, 5.0, 6.0)),
            Vec4::new(5.0, 7.0, 9.0, 1.0),
        );
        assert_vec4_close(
            translation.transform_direction(Vec3::new(4.0, 5.0, 6.0)),
            Vec4::new(4.0, 5.0, 6.0, 0.0),
        );
    }

    #[test]
    fn scaling() {
        let scaling = Mat4::scale(2.0, 3.0, 4.0);
        assert_vec4_close(
            scaling.transform_point(Vec3::new(1.0, 2.0, 3.0)),
            Vec4::new(2.0, 6.0, 12.0, 1.0),
        );
        assert_vec4_close(
            scaling.transform_direction(Vec3::new(1.0, 1.0, 1.0)),
            Vec4::new(2.0, 3.0, 4.0, 0.0),
        );
    }

    #[test]
    fn rotation_x_right_handed() {
        let rotation = Mat4::rotation_x(1.0, 0.0);
        assert_vec4_close(
            rotation.transform_direction(Vec3::new(0.0, 1.0, 0.0)),
            Vec4::new(0.0, 0.0, 1.0, 0.0),
        );
        assert_vec4_close(
            rotation.transform_direction(Vec3::new(0.0, 0.0, 1.0)),
            Vec4::new(0.0, -1.0, 0.0, 0.0),
        );
    }

    #[test]
    fn rotation_y_right_handed() {
        let rotation = Mat4::rotation_y(1.0, 0.0);
        assert_vec4_close(
            rotation.transform_direction(Vec3::new(1.0, 0.0, 0.0)),
            Vec4::new(0.0, 0.0, -1.0, 0.0),
        );
        assert_vec4_close(
            rotation.transform_direction(Vec3::new(0.0, 0.0, 1.0)),
            Vec4::new(1.0, 0.0, 0.0, 0.0),
        );
    }

    #[test]
    fn rotation_z_right_handed() {
        let rotation = Mat4::rotation_z(1.0, 0.0);
        assert_vec4_close(
            rotation.transform_direction(Vec3::new(1.0, 0.0, 0.0)),
            Vec4::new(0.0, 1.0, 0.0, 0.0),
        );
        assert_vec4_close(
            rotation.transform_direction(Vec3::new(0.0, 1.0, 0.0)),
            Vec4::new(-1.0, 0.0, 0.0, 0.0),
        );
    }

    #[test]
    fn matrix_multiplication() {
        let rotate = Mat4::rotation_z(1.0, 0.0);
        let translate = Mat4::translation(1.0, 0.0, 0.0);
        let combined = rotate.mul_mat4(translate);
        assert_vec4_close(
            combined.transform_point(Vec3::new(1.0, 0.0, 0.0)),
            Vec4::new(1.0, 1.0, 0.0, 1.0),
        );
    }

    #[test]
    fn matrix_composition_order() {
        let scale = Mat4::scale_uniform(2.0);
        let translate = Mat4::translation(1.0, 0.0, 0.0);

        let scale_then_translate = scale.mul_mat4(translate);
        assert_vec4_close(
            scale_then_translate.transform_point(Vec3::new(1.0, 0.0, 0.0)),
            Vec4::new(3.0, 0.0, 0.0, 1.0),
        );

        let translate_then_scale = translate.mul_mat4(scale);
        assert_vec4_close(
            translate_then_scale.transform_point(Vec3::new(1.0, 0.0, 0.0)),
            Vec4::new(4.0, 0.0, 0.0, 1.0),
        );

        let rotate = Mat4::rotation_x(0.5, 0.866_025_4);
        let left = scale.mul_mat4(translate).mul_mat4(rotate);
        let right = scale.mul_mat4(translate.mul_mat4(rotate));
        let sample = Vec3::new(1.0, 2.0, 3.0);
        assert_vec4_close(left.transform_point(sample), right.transform_point(sample));
    }

    #[test]
    fn perspective_projection() {
        let projection = Mat4::perspective_default();
        let point = Vec3::new(1.0, 2.0, -5.0);
        let clip = projection.transform_point(point);
        let focal = 1.0 / TAN_30_DEG;
        assert_close(clip.x, focal / DEFAULT_ASPECT);
        assert_close(clip.y, 2.0 * focal);
        assert_close(clip.w, 5.0);
        assert!(projection.m[2][3] == -1.0);
    }

    #[test]
    fn clip_w_equals_negative_view_z() {
        let projection = Mat4::perspective_default();
        for z in [-0.5_f32, -1.0, -7.0, -100.0] {
            let clip = projection.transform_point(Vec3::new(2.0, -3.0, z));
            assert_close(clip.w, -z);
        }
    }

    #[test]
    fn near_plane_maps_to_minus_one() {
        let projection = Mat4::perspective_default();
        let clip = projection
            .transform_point(Vec3::new(0.0, 0.0, -DEFAULT_NEAR));
        assert_close(clip.z / clip.w, -1.0);
    }

    #[test]
    fn far_plane_maps_to_plus_one() {
        let projection = Mat4::perspective_default();
        let clip = projection.transform_point(Vec3::new(0.0, 0.0, -DEFAULT_FAR));
        assert_close(clip.z / clip.w, 1.0);
    }

    #[test]
    fn plane_signed_distance() {
        let plane = Plane::new(Vec3::new(0.0, 0.0, 1.0), 0.0);
        assert_eq!(plane.signed_distance(Vec3::ZERO), 0.0);
        assert!(plane.signed_distance(Vec3::new(0.0, 0.0, -2.0)) > 0.0);
        assert!(plane.signed_distance(Vec3::new(0.0, 0.0, 2.0)) < 0.0);
        assert!(plane.is_inside(Vec3::new(0.0, 0.0, -2.0)));
        assert!(plane.is_outside(Vec3::new(0.0, 0.0, 2.0)));
    }

    #[test]
    fn view_space_near_and_far_planes() {
        let near = Plane::view_near(DEFAULT_NEAR);
        assert_eq!(near.normal, Vec3::new(0.0, 0.0, 1.0));
        assert!(near.is_inside(Vec3::new(0.0, 0.0, -5.0)));
        assert!(!near.is_inside(Vec3::new(0.0, 0.0, 0.0)));
        assert_eq!(near.signed_distance(Vec3::new(0.0, 0.0, -DEFAULT_NEAR)), 0.0);

        let far = Plane::view_far(DEFAULT_FAR);
        assert_eq!(far.normal, Vec3::new(0.0, 0.0, -1.0));
        assert!(far.is_inside(Vec3::new(0.0, 0.0, -50.0)));
        assert!(far.is_outside(Vec3::new(0.0, 0.0, -150.0)));
        assert_eq!(far.signed_distance(Vec3::new(0.0, 0.0, -DEFAULT_FAR)), 0.0);
    }

    #[test]
    fn invalid_projection_parameters_are_rejected() {
        let cases = [
            Mat4::perspective(0.0, 1.25, 0.1, 100.0),
            Mat4::perspective(-1.0, 1.25, 0.1, 100.0),
            Mat4::perspective(f32::INFINITY, 1.25, 0.1, 100.0),
            Mat4::perspective(f32::NAN, 1.25, 0.1, 100.0),
            Mat4::perspective(TAN_30_DEG, 0.0, 0.1, 100.0),
            Mat4::perspective(TAN_30_DEG, -1.25, 0.1, 100.0),
            Mat4::perspective(TAN_30_DEG, f32::INFINITY, 0.1, 100.0),
            Mat4::perspective(TAN_30_DEG, 1.25, 0.0, 100.0),
            Mat4::perspective(TAN_30_DEG, 1.25, -0.1, 100.0),
            Mat4::perspective(TAN_30_DEG, 1.25, 0.1, 0.1),
            Mat4::perspective(TAN_30_DEG, 1.25, 0.1, 0.05),
            Mat4::perspective(TAN_30_DEG, 1.25, 0.1, f32::INFINITY),
            Mat4::perspective(TAN_30_DEG, 1.25, f32::INFINITY, 100.0),
        ];
        for case in cases {
            assert!(case.is_none());
        }
        assert!(Mat4::perspective(TAN_30_DEG, 1.25, 0.1, 100.0).is_some());
    }

    #[test]
    fn default_camera_view_matrix_is_identity() {
        let camera = Camera::e32_default();
        let view = camera
            .view_matrix(CameraBasis::identity())
            .expect("valid default view");
        assert_eq!(view, Mat4::identity());
        assert_vec4_close(
            view.transform_point(Vec3::new(3.0, -4.0, 5.0)),
            Vec4::new(3.0, -4.0, 5.0, 1.0),
        );
    }

    #[test]
    fn camera_translation_view_matrix() {
        let camera = Camera::new(
            Vec3::new(10.0, -2.0, 3.0),
            0.0,
            0.0,
            DEFAULT_FOV_Y_RAD,
            DEFAULT_NEAR,
            DEFAULT_FAR,
            DEFAULT_ASPECT,
        );
        let view = camera
            .view_matrix(CameraBasis::identity())
            .expect("valid translated view");
        assert_eq!(view.m[3], [-10.0, 2.0, -3.0, 1.0]);
        assert_vec4_close(
            view.transform_point(Vec3::new(10.0, -2.0, 3.0)),
            Vec4::new(0.0, 0.0, 0.0, 1.0),
        );
        assert_vec4_close(
            view.transform_point(Vec3::new(11.0, -4.0, 1.0)),
            Vec4::new(1.0, -2.0, -2.0, 1.0),
        );
    }

    #[test]
    fn camera_basis_orientation() {
        let basis = CameraBasis::new(
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0),
        )
        .expect("valid rotated basis");
        let view = basis
            .view_matrix(Vec3::ZERO)
            .expect("valid rotated view");

        assert_vec4_close(
            view.transform_direction(basis.right),
            Vec4::new(1.0, 0.0, 0.0, 0.0),
        );
        assert_vec4_close(
            view.transform_direction(basis.up),
            Vec4::new(0.0, 1.0, 0.0, 0.0),
        );
        assert_vec4_close(
            view.transform_direction(basis.forward),
            Vec4::new(0.0, 0.0, -1.0, 0.0),
        );
    }

    #[test]
    fn points_in_front_and_behind_camera() {
        let view = Camera::e32_default()
            .view_matrix(CameraBasis::identity())
            .expect("valid view");

        let front = view.transform_point(Vec3::new(0.0, 0.0, -5.0));
        let behind = view.transform_point(Vec3::new(0.0, 0.0, 5.0));
        assert!(front.z < 0.0);
        assert!(behind.z > 0.0);
    }

    #[test]
    fn clip_triangle_entirely_inside_near_and_far() {
        let near = 1.0;
        let far = 10.0;
        let triangle = [
            Vec4::point(0.0, 0.0, -2.0),
            Vec4::point(2.0, 0.0, -3.0),
            Vec4::point(0.0, 2.0, -4.0),
        ];
        let clipped = clip_triangle_near_far(triangle, near, far).expect("inside triangle");
        assert_eq!(clipped.len(), 3);
        assert_vec4_close(clipped.as_slice()[0], triangle[0]);
        assert_vec4_close(clipped.as_slice()[1], triangle[1]);
        assert_vec4_close(clipped.as_slice()[2], triangle[2]);
    }

    #[test]
    fn clip_triangle_crossing_near_plane() {
        let near = 1.0;
        let far = 10.0;
        let triangle = [
            Vec4::point(0.0, 0.0, 0.0),
            Vec4::point(2.0, 0.0, -2.0),
            Vec4::point(0.0, 2.0, -2.0),
        ];
        let clipped =
            clip_triangle_near_far(triangle, near, far).expect("near-clipped triangle");
        let vertices = clipped.as_slice();
        assert_eq!(clipped.len(), 4);
        assert!(contains_vertex(vertices, Vec4::point(1.0, 0.0, -1.0)));
        assert!(contains_vertex(vertices, Vec4::point(0.0, 1.0, -1.0)));
        assert!(contains_vertex(vertices, triangle[1]));
        assert!(contains_vertex(vertices, triangle[2]));
        for vertex in vertices {
            assert!(vertex.z <= -near + 1.0e-5);
        }
    }

    #[test]
    fn clip_triangle_crossing_far_plane() {
        let near = 1.0;
        let far = 3.0;
        let triangle = [
            Vec4::point(0.0, 0.0, -2.0),
            Vec4::point(2.0, 0.0, -2.0),
            Vec4::point(0.0, 2.0, -5.0),
        ];
        let clipped =
            clip_triangle_near_far(triangle, near, far).expect("far-clipped triangle");
        let vertices = clipped.as_slice();
        assert_eq!(clipped.len(), 4);
        assert!(contains_vertex(
            vertices,
            Vec4::point(0.0, 2.0 / 3.0, -3.0)
        ));
        assert!(contains_vertex(
            vertices,
            Vec4::point(4.0 / 3.0, 2.0 / 3.0, -3.0)
        ));
        for vertex in vertices {
            assert!(vertex.z >= -far - 1.0e-5);
            assert!(vertex.z <= -near + 1.0e-5);
        }
    }

    #[test]
    fn clip_triangle_crossing_both_planes() {
        let near = 1.0;
        let far = 3.0;
        let triangle = [
            Vec4::point(0.0, 0.0, 0.0),
            Vec4::point(2.0, 0.0, -2.0),
            Vec4::point(0.0, 2.0, -5.0),
        ];
        let clipped =
            clip_triangle_near_far(triangle, near, far).expect("both-clipped triangle");
        let vertices = clipped.as_slice();
        assert_eq!(clipped.len(), MAX_CLIP_VERTICES);
        assert!(contains_vertex(vertices, Vec4::point(1.0, 0.0, -1.0)));
        assert!(contains_vertex(
            vertices,
            Vec4::point(0.0, 2.0 / 5.0, -1.0)
        ));
        assert!(contains_vertex(
            vertices,
            Vec4::point(4.0 / 3.0, 2.0 / 3.0, -3.0)
        ));
        for vertex in vertices {
            assert!(vertex.z >= -far - 1.0e-5);
            assert!(vertex.z <= -near + 1.0e-5);
        }
    }

    #[test]
    fn clip_triangle_before_near_plane_is_rejected() {
        let triangle = [
            Vec4::point(0.0, 0.0, 0.0),
            Vec4::point(1.0, 0.0, 0.5),
            Vec4::point(0.0, 1.0, 0.2),
        ];
        assert!(clip_triangle_near_far(triangle, 1.0, 10.0).is_none());
    }

    #[test]
    fn clip_triangle_beyond_far_plane_is_rejected() {
        let triangle = [
            Vec4::point(0.0, 0.0, -5.0),
            Vec4::point(1.0, 0.0, -6.0),
            Vec4::point(0.0, 1.0, -7.0),
        ];
        assert!(clip_triangle_near_far(triangle, 1.0, 3.0).is_none());
    }

    #[test]
    fn clip_intersection_parameter_is_correct() {
        let triangle = [
            Vec4::point(0.0, 0.0, 0.0),
            Vec4::point(4.0, 0.0, -4.0),
            Vec4::point(0.0, 4.0, -2.0),
        ];
        let clipped = clip_triangle_near_far(triangle, 1.0, 10.0).expect("near crossing");
        let vertices = clipped.as_slice();
        assert!(contains_vertex(vertices, Vec4::point(1.0, 0.0, -1.0)));
        assert!(contains_vertex(vertices, Vec4::point(0.0, 2.0, -1.0)));
    }

    #[test]
    fn clip_preserves_polygon_winding() {
        let near = 1.0;
        let far = 10.0;
        let counter_clockwise = [
            Vec4::point(0.0, 0.0, 0.0),
            Vec4::point(2.0, 0.0, -2.0),
            Vec4::point(0.0, 2.0, -2.0),
        ];
        let clipped =
            clip_triangle_near_far(counter_clockwise, near, far).expect("counter-clockwise");
        assert!(signed_area_xy(&counter_clockwise) > 0.0);
        assert!(signed_area_xy(clipped.as_slice()) > 0.0);

        let clockwise = [counter_clockwise[0], counter_clockwise[2], counter_clockwise[1]];
        let clipped = clip_triangle_near_far(clockwise, near, far).expect("clockwise");
        assert!(signed_area_xy(&clockwise) < 0.0);
        assert!(signed_area_xy(clipped.as_slice()) < 0.0);
    }

    #[test]
    fn clip_removes_duplicate_adjacent_vertices() {
        let triangle = [
            Vec4::point(0.0, 0.0, -1.0),
            Vec4::point(0.0, 0.0, 0.0),
            Vec4::point(2.0, 0.0, -2.0),
        ];
        let clipped = clip_triangle_near_far(triangle, 1.0, 10.0).expect("on-plane vertex");
        let vertices = clipped.as_slice();
        assert_eq!(clipped.len(), 3);
        assert_no_adjacent_duplicates(vertices);
        assert!(contains_vertex(vertices, Vec4::point(0.0, 0.0, -1.0)));
        assert!(contains_vertex(vertices, Vec4::point(1.0, 0.0, -1.0)));
        assert!(contains_vertex(vertices, Vec4::point(2.0, 0.0, -2.0)));
    }

    #[test]
    fn clip_handles_vertices_exactly_on_planes() {
        let near = 1.0;
        let far = 3.0;
        let triangle = [
            Vec4::point(0.0, 0.0, -1.0),
            Vec4::point(2.0, 0.0, -2.0),
            Vec4::point(0.0, 2.0, -3.0),
        ];
        let clipped = clip_triangle_near_far(triangle, near, far).expect("on both planes");
        assert_eq!(clipped.len(), 3);
        assert_vec4_close(clipped.as_slice()[0], triangle[0]);
        assert_vec4_close(clipped.as_slice()[1], triangle[1]);
        assert_vec4_close(clipped.as_slice()[2], triangle[2]);
    }

    #[test]
    fn clip_rejects_degenerate_polygons() {
        let collinear = [
            Vec4::point(-1.0, 0.0, -2.0),
            Vec4::point(0.0, 0.0, -2.0),
            Vec4::point(1.0, 0.0, -2.0),
        ];
        assert!(clip_triangle_near_far(collinear, 1.0, 10.0).is_none());

        let duplicate = [
            Vec4::point(0.0, 0.0, -2.0),
            Vec4::point(0.0, 0.0, -2.0),
            Vec4::point(1.0, 0.0, -2.0),
        ];
        assert!(clip_triangle_near_far(duplicate, 1.0, 10.0).is_none());
    }

    #[test]
    fn clip_rejects_non_finite_inputs() {
        let nan_vertex = [
            Vec4::point(0.0, 0.0, -2.0),
            Vec4::point(f32::NAN, 0.0, -2.0),
            Vec4::point(0.0, 1.0, -2.0),
        ];
        assert!(clip_triangle_near_far(nan_vertex, 1.0, 10.0).is_none());

        let inf_vertex = [
            Vec4::point(0.0, 0.0, -2.0),
            Vec4::point(f32::INFINITY, 0.0, -2.0),
            Vec4::point(0.0, 1.0, -2.0),
        ];
        assert!(clip_triangle_near_far(inf_vertex, 1.0, 10.0).is_none());

        let finite = [
            Vec4::point(0.0, 0.0, -2.0),
            Vec4::point(1.0, 0.0, -2.0),
            Vec4::point(0.0, 1.0, -2.0),
        ];
        assert!(clip_triangle_near_far(finite, f32::NAN, 10.0).is_none());
        assert!(clip_triangle_near_far(finite, 1.0, f32::INFINITY).is_none());
        assert!(clip_triangle_near_far(finite, 2.0, 1.0).is_none());
    }

    #[test]
    fn perspective_divide_for_screen_conversion() {
        let clip = Vec4::new(1.0, 0.5, 0.2, 2.0);
        let point = clip_to_screen(clip).expect("valid clip point");
        assert_screen_close(
            point,
            ScreenPoint::new(95.25, 59.625, 0.1, 0.5),
        );
    }

    #[test]
    fn screen_coordinate_corners() {
        let cases = [
            (
                Vec4::new(-1.0, -1.0, 0.0, 1.0),
                ScreenPoint::new(0.0, 159.0, 0.0, 1.0),
            ),
            (
                Vec4::new(-1.0, 1.0, 0.0, 1.0),
                ScreenPoint::new(0.0, 0.0, 0.0, 1.0),
            ),
            (
                Vec4::new(1.0, 1.0, 0.0, 1.0),
                ScreenPoint::new(127.0, 0.0, 0.0, 1.0),
            ),
            (
                Vec4::new(1.0, -1.0, 0.0, 1.0),
                ScreenPoint::new(127.0, 159.0, 0.0, 1.0),
            ),
        ];
        for (clip, expected) in cases {
            let actual = clip_to_screen(clip).expect("corner maps");
            assert_screen_close(actual, expected);
        }
    }

    #[test]
    fn viewport_center_and_boundary_mapping() {
        let center = clip_to_screen(Vec4::new(0.0, 0.0, 0.0, 1.0)).expect("center");
        assert_screen_close(center, ScreenPoint::new(63.5, 79.5, 0.0, 1.0));

        let top_left = clip_to_screen(Vec4::new(-1.0, 1.0, -0.5, 1.0)).expect("top left");
        assert!(top_left.x >= 0.0 && top_left.x <= 127.0);
        assert!(top_left.y >= 0.0 && top_left.y <= 159.0);

        let bottom_right =
            clip_to_screen(Vec4::new(1.0, -1.0, 0.5, 1.0)).expect("bottom right");
        assert!(bottom_right.x >= 0.0 && bottom_right.x <= 127.0);
        assert!(bottom_right.y >= 0.0 && bottom_right.y <= 159.0);
    }

    #[test]
    fn invalid_clip_w_is_rejected() {
        let invalid = [
            Vec4::new(1.0, 1.0, 0.0, 0.0),
            Vec4::new(1.0, 1.0, 0.0, 1.0e-9),
            Vec4::new(1.0, 1.0, 0.0, -1.0),
            Vec4::new(1.0, 1.0, 0.0, f32::NAN),
            Vec4::new(1.0, 1.0, 0.0, f32::INFINITY),
            Vec4::new(f32::NAN, 1.0, 0.0, 1.0),
            Vec4::new(1.0, f32::INFINITY, 0.0, 1.0),
            Vec4::new(1.0, 1.0, f32::NAN, 1.0),
        ];
        for clip in invalid {
            assert!(clip_to_screen(clip).is_none());
        }
        assert!(ScreenPoint::from_clip(Vec4::new(0.0, 0.0, 0.0, 1.0)).is_some());
    }
}
