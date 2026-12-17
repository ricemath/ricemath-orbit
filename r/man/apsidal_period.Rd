\name{apsidal_period}
\alias{apsidal_period}
\alias{apsidal_period_f32}
\title{Estimates how long the nearest point of an orbit takes to turn once in the orbit plane}
\description{Estimates how long the nearest point of an orbit takes to turn once in the orbit plane. Use it to compare slow changes caused by a planet's bulge.

The function \code{apsidal_period_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
apsidal_period(a, e, i, mu, j2, r_eq)
apsidal_period_f32(a, e, i, mu, j2, r_eq)
}
\arguments{
\item{a}{semi-major axis in \code{L}; finite and greater than zero.}
\item{e}{dimensionless eccentricity; finite in \code{[0, 1)}.}
\item{i}{inclination in rad; finite in \code{[0, pi]} with mathematical pi as the upper bound.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
\item{j2}{dimensionless bulge coefficient; any finite value, including zero and either sign.}
\item{r_eq}{equatorial radius of the central body in \code{L}; finite and greater than zero.}
}
\value{Periapsis rotation period in \code{t}, using the magnitude of its rate.}
\section{Errors}{It fails when: An input breaks the limits above, the periapsis argument rate is zero, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
