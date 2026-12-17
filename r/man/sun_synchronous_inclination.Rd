\name{sun_synchronous_inclination}
\alias{sun_synchronous_inclination}
\alias{sun_synchronous_inclination_f32}
\title{Finds the tilt that makes an orbit plane turn at a chosen rate}
\description{Finds the tilt that makes an orbit plane turn at a chosen rate. Use it to design a path that follows the Sun's apparent motion.

The function \code{sun_synchronous_inclination_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
sun_synchronous_inclination(a, e, raan_dot, mu, j2, r_eq)
sun_synchronous_inclination_f32(a, e, raan_dot, mu, j2, r_eq)
}
\arguments{
\item{a}{semi-major axis in \code{L}; finite and greater than zero.}
\item{e}{dimensionless eccentricity; finite in \code{[0, 1)}.}
\item{raan_dot}{desired node longitude rate in \code{rad/t}; any finite value.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
\item{j2}{dimensionless bulge coefficient; any finite value, including zero and either sign.}
\item{r_eq}{equatorial radius of the central body in \code{L}; finite and greater than zero.}
}
\value{Inclination in \code{[0, pi]} rad.}
\section{Errors}{It fails when: An input breaks the limits above, the J2 rate factor is zero, the desired rate is unreachable, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
