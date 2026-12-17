\name{sun_synchronous_semi_major_axis}
\alias{sun_synchronous_semi_major_axis}
\alias{sun_synchronous_semi_major_axis_f32}
\title{Finds the size of an oval path whose plane turns at a chosen rate}
\description{Finds the size of an oval path whose plane turns at a chosen rate. Use it when you have already chosen the shape and tilt.

The function \code{sun_synchronous_semi_major_axis_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
sun_synchronous_semi_major_axis(e, i, raan_dot, mu, j2, r_eq)
sun_synchronous_semi_major_axis_f32(e, i, raan_dot, mu, j2, r_eq)
}
\arguments{
\item{e}{dimensionless eccentricity; finite in \code{[0, 1)}.}
\item{i}{inclination in rad; finite in \code{[0, pi]} with mathematical pi as the upper bound.}
\item{raan_dot}{desired node longitude rate in \code{rad/t}; any finite value.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
\item{j2}{dimensionless bulge coefficient; any finite value, including zero and either sign.}
\item{r_eq}{equatorial radius of the central body in \code{L}; finite and greater than zero.}
}
\value{Semi-major axis in \code{L}.}
\section{Errors}{It fails when: An input breaks the limits above, the desired rate is zero, no positive axis can give that rate, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
