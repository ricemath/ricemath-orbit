\name{nodal_period}
\alias{nodal_period}
\alias{nodal_period_f32}
\title{Estimates the time between two upward crossings of the reference plane}
\description{Estimates the time between two upward crossings of the reference plane. Use it when the central body's bulge changes the crossing time.

The function \code{nodal_period_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
nodal_period(a, e, i, mu, j2, r_eq)
nodal_period_f32(a, e, i, mu, j2, r_eq)
}
\arguments{
\item{a}{semi-major axis in \code{L}; finite and greater than zero.}
\item{e}{dimensionless eccentricity; finite in \code{[0, 1)}.}
\item{i}{inclination in rad; finite in \code{[0, pi]} with mathematical pi as the upper bound.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
\item{j2}{dimensionless bulge coefficient; any finite value, including zero and either sign.}
\item{r_eq}{equatorial radius of the central body in \code{L}; finite and greater than zero.}
}
\value{Node-to-node period in \code{t}.}
\section{Errors}{It fails when: An input breaks the limits above, the summed rate is not positive, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
