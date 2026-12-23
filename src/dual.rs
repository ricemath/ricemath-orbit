//! A private value-with-derivatives type for the `_u` and `_propagate` forms.
//!
//! Each operation carries the exact partial derivatives by the chain rule. The value part uses
//! the same operations in the same order as the plain code, so its bits agree with the plain call.

use crate::float::Float;
use crate::uncertain::{Propagated, Unavailable, UncertainError, Warning, assemble};
use core::ops::{Add, Div, Mul, Neg, Sub};

/// Result of one output of a `_propagate` form.
pub(crate) type PropField<T, const N: usize> = Result<Propagated<T, N>, Unavailable>;

/// A value and its gradient with respect to the `N` inputs.
#[derive(Clone, Copy)]
pub(crate) struct D<T: Float, const N: usize> {
    pub v: T,
    pub g: [T; N],
}

impl<T: Float, const N: usize> D<T, N> {
    /// A constant.
    pub(crate) fn c(v: T) -> Self {
        Self { v, g: [T::ZERO; N] }
    }

    /// Input number `i`.
    pub(crate) fn var(v: T, i: usize) -> Self {
        let mut g = [T::ZERO; N];
        if let Some(s) = g.get_mut(i) {
            *s = T::ONE;
        }
        Self { v, g }
    }

    fn chain(self, v: T, slope: T) -> Self {
        let mut g = self.g;
        for x in &mut g {
            // A zero partial stays zero when the slope is infinite.
            if *x != T::ZERO {
                *x = *x * slope;
            }
        }
        Self { v, g }
    }

    pub(crate) fn sqrt(self) -> Self {
        let r = self.v.sqrt();
        self.chain(r, T::HALF / r)
    }

    pub(crate) fn sin(self) -> Self {
        self.chain(self.v.sin(), self.v.cos())
    }

    pub(crate) fn cos(self) -> Self {
        self.chain(self.v.cos(), -self.v.sin())
    }

    pub(crate) fn ln_1p(self) -> Self {
        self.chain(self.v.ln_1p(), T::ONE / (T::ONE + self.v))
    }

    pub(crate) fn exp_m1(self) -> Self {
        self.chain(self.v.exp_m1(), self.v.exp())
    }

    /// Absolute value; the slope at 0 is taken as +1 (the two sides differ only in sign).
    pub(crate) fn abs(self) -> Self {
        if self.v < T::ZERO {
            -self
        } else {
            self.chain(self.v.abs(), T::ONE)
        }
    }

    pub(crate) fn acos(self) -> Self {
        let s = (T::ONE - self.v * self.v).sqrt();
        self.chain(self.v.acos(), -T::ONE / s)
    }

    /// `atan2(self, x)`: `self` is the `y` argument.
    pub(crate) fn atan2(self, x: Self) -> Self {
        let n = x.v * x.v + self.v * self.v;
        let mut g = self.g;
        for ((o, a), b) in g.iter_mut().zip(self.g.iter()).zip(x.g.iter()) {
            *o = (x.v * *a - self.v * *b) / n;
        }
        Self {
            v: self.v.atan2(x.v),
            g,
        }
    }

    pub(crate) fn hypot(self, o: Self) -> Self {
        let h = self.v.hypot(o.v);
        let mut g = self.g;
        for ((x, a), b) in g.iter_mut().zip(self.g.iter()).zip(o.g.iter()) {
            *x = (self.v * *a + o.v * *b) / h;
        }
        Self { v: h, g }
    }
}

impl<T: Float, const N: usize> Add for D<T, N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        let mut g = self.g;
        for (x, y) in g.iter_mut().zip(o.g.iter()) {
            *x = *x + *y;
        }
        Self { v: self.v + o.v, g }
    }
}

impl<T: Float, const N: usize> Sub for D<T, N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        let mut g = self.g;
        for (x, y) in g.iter_mut().zip(o.g.iter()) {
            *x = *x - *y;
        }
        Self { v: self.v - o.v, g }
    }
}

impl<T: Float, const N: usize> Mul for D<T, N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        let (av, bv) = (self.v, o.v);
        let mut g = self.g;
        for ((x, a), b) in g.iter_mut().zip(self.g.iter()).zip(o.g.iter()) {
            *x = *a * bv + av * *b;
        }
        Self { v: av * bv, g }
    }
}

impl<T: Float, const N: usize> Div for D<T, N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let (av, bv) = (self.v, o.v);
        let mut g = self.g;
        for ((x, a), b) in g.iter_mut().zip(self.g.iter()).zip(o.g.iter()) {
            *x = (*a * bv - av * *b) / (bv * bv);
        }
        Self { v: av / bv, g }
    }
}

impl<T: Float, const N: usize> Neg for D<T, N> {
    type Output = Self;
    fn neg(self) -> Self {
        let mut g = self.g;
        for x in &mut g {
            *x = -*x;
        }
        Self { v: -self.v, g }
    }
}

/// The reason text for an input with no finite single derivative.
pub(crate) fn no_slope(name: &str) -> &'static str {
    match name {
        "r" => "the derivative with respect to r is not finite or has no single value",
        "r1" => "the derivative with respect to r1 is not finite or has no single value",
        "r2" => "the derivative with respect to r2 is not finite or has no single value",
        "rb" => "the derivative with respect to rb is not finite or has no single value",
        "mu" => "the derivative with respect to mu is not finite or has no single value",
        "v" => "the derivative with respect to v is not finite or has no single value",
        "v1" => "the derivative with respect to v1 is not finite or has no single value",
        "v2" => "the derivative with respect to v2 is not finite or has no single value",
        "v_inf" => "the derivative with respect to v_inf is not finite or has no single value",
        "angle" => "the derivative with respect to angle is not finite or has no single value",
        "phase" => "the derivative with respect to phase is not finite or has no single value",
        "psi" => "the derivative with respect to psi is not finite or has no single value",
        _ => "the derivative with respect to an input is not finite or has no single value",
    }
}

/// Builds one output. `mask` is true for a `_u` call: the derivative of an exact input is not used.
pub(crate) fn finish<T: Float, const N: usize>(
    plain: T,
    mut gradient: [T; N],
    std_dev: &[T; N],
    names: &[&'static str; N],
    correlation: Option<&[[T; N]; N]>,
    mask: bool,
    warning: Option<Warning>,
) -> PropField<T, N> {
    for ((g, s), n) in gradient.iter_mut().zip(std_dev.iter()).zip(names.iter()) {
        if !g.is_finite() {
            if mask && *s == T::ZERO {
                *g = T::ZERO;
            } else {
                return Err(Unavailable {
                    reason: no_slope(n),
                });
            }
        }
    }
    assemble(plain, gradient, std_dev, correlation, warning).map_err(|e| match e {
        UncertainError::Unavailable(u) => u,
        _ => Unavailable {
            reason: "the standard deviation is not finite",
        },
    })
}
