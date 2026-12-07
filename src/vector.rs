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
/// # Precision and provenance
///
/// Arithmetic runs in the caller's type `T`: an `f32` call keeps `f32`
/// intermediates and an `f32` result; an `f64` call keeps `f64`. No computed
/// value is widened; an input range check may compare an exact `f64` copy of an
/// input (for example an angle against pi).
/// read: none; the vector identity is elementary and no text source
/// was read.
/// locator: missing; no citation locator was read.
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
/// # Precision and provenance
///
/// Arithmetic runs in the caller's type `T`: an `f32` call keeps `f32`
/// intermediates and an `f32` result; an `f64` call keeps `f64`. No computed
/// value is widened; an input range check may compare an exact `f64` copy of an
/// input (for example an angle against pi).
/// read: none; the vector identity is elementary and no text source
/// was read.
/// locator: missing; no citation locator was read.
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
/// # Precision and provenance
///
/// Arithmetic runs in the caller's type `T`: an `f32` call keeps `f32`
/// intermediates and an `f32` result; an `f64` call keeps `f64`. No computed
/// value is widened; an input range check may compare an exact `f64` copy of an
/// input (for example an angle against pi).
/// read: none; the vector identity is elementary and no text source
/// was read.
/// locator: missing; no citation locator was read.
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
///
/// # Usage
///
/// Use it for a projection or a test of perpendicular vectors; for the normal of the two
/// vectors use [`cross`], and for a length use [`norm`].
/// The inputs must share a frame; the unit of the result is the product of their units.
/// There is no scaling: large or small parts can overflow or underflow, sooner in `f32`.
/// Common mistakes: reading the result as a cosine without dividing by both norms; testing a
/// rounded result for exact zero.
///
/// # Precision and provenance
///
/// Arithmetic runs in the caller's type `T`: an `f32` call keeps `f32`
/// intermediates and an `f32` result; an `f64` call keeps `f64`. No computed
/// value is widened; an input range check may compare an exact `f64` copy of an
/// input (for example an angle against pi).
/// read: none; the vector identity is elementary and no text source
/// was read.
/// locator: missing; no citation locator was read.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::vector::dot;
///
/// let position = [7000.0_f64, 0.0, 0.0];
/// let velocity = [0.5, 7.5, 0.0];
/// assert_eq!(dot(position, velocity), 3500.0);
/// ```
///
/// # See also
///
/// - [`cross`]: the vector product of the same two inputs.
/// - [`norm`]: `sqrt(dot(a, a))` with scaling against overflow and underflow.
#[must_use]
pub fn dot<T: Float>(a: [T; 3], b: [T; 3]) -> T {
    let ([ax, ay, az], [bx, by, bz]) = (a, b);
    ax * bx + ay * by + az * bz
}

/// The cross product `a x b`.
///
/// # Usage
///
/// Use it for a vector perpendicular to both inputs, for example the specific angular
/// momentum `r x v`; for the scalar product use [`dot`].
/// The inputs must share a frame; the unit of the result is the product of their units.
/// Parallel inputs give a zero vector in exact arithmetic, so no direction is defined.
/// Nearly parallel inputs lose relative precision; prefer `f64` over `f32` then.
/// Common mistake: swapping the arguments, which reverses the sign (`v x r` is not `r x v`).
///
/// # Precision and provenance
///
/// Arithmetic runs in the caller's type `T`: an `f32` call keeps `f32`
/// intermediates and an `f32` result; an `f64` call keeps `f64`. No computed
/// value is widened; an input range check may compare an exact `f64` copy of an
/// input (for example an angle against pi).
/// read: none; the vector identity is elementary and no text source
/// was read.
/// locator: missing; no citation locator was read.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::vector::cross;
///
/// let position = [7000.0_f64, 0.0, 0.0];
/// let velocity = [0.0, 7.5, 0.0];
/// assert_eq!(cross(position, velocity), [0.0, 0.0, 52500.0]);
/// ```
///
/// # See also
///
/// - [`dot`]: the scalar product of the same two inputs.
/// - [`norm`]: the length of the result.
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
///
/// # Usage
///
/// Use it for the length of a vector, such as a radius or a speed, in the unit of the parts.
/// Prefer it to `sqrt(dot(a, a))` (see [`dot`]), which can overflow or underflow.
/// Any parts are accepted; a `NaN` part gives `NaN`, even beside an infinite part.
/// `f32` and `f64` both work, but a length above the largest value of the type is infinite.
/// Common mistake: using a zero length as a divisor to make a unit vector.
///
/// # Precision and provenance
///
/// Arithmetic runs in the caller's type `T`: an `f32` call keeps `f32`
/// intermediates and an `f32` result; an `f64` call keeps `f64`. No computed
/// value is widened; an input range check may compare an exact `f64` copy of an
/// input (for example an angle against pi).
/// read: none; the vector identity is elementary and no text source
/// was read.
/// locator: missing; no citation locator was read.
///
/// # Examples
///
/// ```
/// use ricemath_orbit::vector::norm;
///
/// assert_eq!(norm([3.0_f64, 4.0, 12.0]), 13.0);
/// ```
///
/// # See also
///
/// - [`dot`]: the scalar product, without the scaling.
/// - [`sub`]: gives the vector between two points, whose norm is their distance.
/// - [`scale`]: divides a vector by its length when called with the reciprocal.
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
