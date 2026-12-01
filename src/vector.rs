//! Small helpers for 3-vectors `[T; 3]`: the shared vector arithmetic of the state functions.
//!
//! Design point C7 (`PLAN.md`). The functions are exact in their operation order (no fused
//! operations), so a result is the same bits on every platform. [`norm`] scales by the largest
//! part, so it does not overflow or underflow when the result is a normal value.

use crate::float::Float;

/// The sum `a + b`.
///
/// # Usage
///
/// Use it to add two vectors part by part; for a difference use [`sub`].
/// Both inputs must have the same unit (for example both a length `L`) and the same frame.
/// There is no range check: `NaN` and infinite parts follow the float arithmetic.
/// `f32` and `f64` both work; the result has the type of the inputs.
/// Common mistake: adding a velocity (`L / t`) to a position without first using [`scale`]
/// to multiply it by a time.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::vector::add;
///
/// let position = [7000.0_f64, 0.0, 0.0];
/// let step = [0.0, 75.0, -5.0];
/// assert_eq!(add(position, step), [7000.0, 75.0, -5.0]);
/// ```
///
/// # See also
///
/// - [`sub`]: the difference `a - b`.
/// - [`scale`]: multiplies a vector by a number.
#[must_use]
pub fn add<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3] {
    let ([ax, ay, az], [bx, by, bz]) = (a, b);
    [ax + bx, ay + by, az + bz]
}

/// The difference `a - b`.
///
/// # Usage
///
/// Use it for a relative vector or a change, for example a velocity change; for a sum use
/// [`add`].
/// Both inputs must have the same unit and the same frame; the result has that unit.
/// There is no range check: `NaN` and infinite parts follow the float arithmetic.
/// Nearly equal inputs lose relative precision; prefer `f64` over `f32` then.
/// Common mistake: swapping the arguments, which reverses the sign (use `sub(new, old)`).
///
/// # Examples
///
/// ```
/// use ricemath_orbit::vector::sub;
///
/// let before = [0.0_f64, 7.5, 0.0];
/// let after = [0.0, 7.75, 0.5];
/// assert_eq!(sub(after, before), [0.0, 0.25, 0.5]);
/// ```
///
/// # See also
///
/// - [`add`]: the sum `a + b`.
/// - [`norm`]: the length of the difference, for example the size of a velocity change.
#[must_use]
pub fn sub<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3] {
    let ([ax, ay, az], [bx, by, bz]) = (a, b);
    [ax - bx, ay - by, az - bz]
}

/// The product `s a`.
///
/// # Usage
///
/// Use it to multiply each part of a vector by one number; to combine two vectors use [`add`],
/// [`sub`], [`dot`] or [`cross`].
/// The unit of the result is the unit of `s` times the unit of `a` (for example `t` times
/// `L / t` gives `L`).
/// There is no range check; a product too large for the type becomes infinite, sooner in `f32`.
/// Common mistake: a time `s` in a unit other than the time unit of the velocity.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::vector::scale;
///
/// let velocity = [0.0_f64, 7.5, -0.5];
/// assert_eq!(scale(10.0, velocity), [0.0, 75.0, -5.0]);
/// ```
///
/// # See also
///
/// - [`add`]: adds the scaled vector to another vector.
/// - [`norm`]: the length, which `scale` by its reciprocal turns into a unit vector.
#[must_use]
pub fn scale<T: Float>(s: T, a: [T; 3]) -> [T; 3] {
    let [ax, ay, az] = a;
    [s * ax, s * ay, s * az]
}

/// The dot product `ax bx + ay by + az bz`, summed in this order.
#[must_use]
pub fn dot<T: Float>(a: [T; 3], b: [T; 3]) -> T {
    let ([ax, ay, az], [bx, by, bz]) = (a, b);
    ax * bx + ay * by + az * bz
}

/// The cross product `a x b`.
#[must_use]
pub fn cross<T: Float>(a: [T; 3], b: [T; 3]) -> [T; 3] {
    let ([ax, ay, az], [bx, by, bz]) = (a, b);
    [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx]
}

/// The Euclidean norm `sqrt(ax^2 + ay^2 + az^2)`.
///
/// Method: `m` is the largest absolute part; the result is `m sqrt((ax/m)^2 + (ay/m)^2 +
/// (az/m)^2)`, and 0 when `m` is 0. `NaN` when a part is `NaN`; infinite when a part is
/// infinite.
#[must_use]
pub fn norm<T: Float>(a: [T; 3]) -> T {
    let [ax, ay, az] = a;
    let m = ax.abs().max(ay.abs()).max(az.abs());
    if ax.is_nan() || ay.is_nan() || az.is_nan() {
        return T::NAN;
    }
    if m == T::ZERO || !m.is_finite() {
        return m;
    }
    let (x, y, z) = (ax / m, ay / m, az / m);
    m * (x * x + y * y + z * z).sqrt()
}

#[cfg(test)]
mod tests {
    use super::{add, cross, dot, norm, scale, sub};
    use crate::float::Float;

    fn bits(a: [f64; 3]) -> [u64; 3] {
        a.map(f64::to_bits)
    }

    #[test]
    fn arithmetic() {
        let a = [1.0_f64, 2.0, 3.0];
        let b = [4.0_f64, -5.0, 6.0];
        assert_eq!(bits(add(a, b)), bits([5.0, -3.0, 9.0]));
        assert_eq!(bits(sub(a, b)), bits([-3.0, 7.0, -3.0]));
        assert_eq!(bits(scale(2.0, a)), bits([2.0, 4.0, 6.0]));
        assert_eq!(dot(a, b).to_bits(), 12.0_f64.to_bits());
        assert_eq!(bits(cross(a, b)), bits([27.0, 6.0, -13.0]));
        assert_eq!(
            bits(cross([1.0, 0.0, 0.0], [0.0, 1.0, 0.0])),
            bits([0.0, 0.0, 1.0])
        );
    }

    #[test]
    fn norm_scales() {
        assert_eq!(norm([3.0_f64, 4.0, 12.0]).to_bits(), 13.0_f64.to_bits());
        assert_eq!(norm([0.0_f32; 3]).to_bits(), 0.0_f32.to_bits());
        let big = norm([3e300_f64, 4e300, 0.0]);
        assert!(Float::abs(big - 5e300) <= 4.0 * f64::EPSILON * 5e300);
        let small = norm([3e-30_f32, 0.0, 4e-30]);
        assert!(Float::abs(small - 5e-30) <= 4.0 * f32::EPSILON * 5e-30);
        assert!(norm([f64::NAN, 1.0, f64::INFINITY]).is_nan());
        assert!(norm([1.0_f64, f64::NEG_INFINITY, 0.0]).is_infinite());
    }
}
