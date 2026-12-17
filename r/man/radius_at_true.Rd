\name{radius_at_true}
\alias{radius_at_true}
\alias{radius_at_true_f32}
\title{Tells you the distance from the central body at a chosen direction on a path}
\description{Tells you the distance from the central body at a chosen direction on a path. Use it to check height or clearance.

The function \code{radius_at_true_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
radius_at_true(p, e, nu)
radius_at_true_f32(p, e, nu)
}
\arguments{
\item{p}{semi-latus rectum in \code{L}; finite and greater than zero.}
\item{e}{dimensionless eccentricity; finite and at least zero.}
\item{nu}{true anomaly in rad; any finite value.}
}
\value{Radius in \code{L}, measured from the centre rather than the surface.}
\section{Errors}{It fails when: An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
