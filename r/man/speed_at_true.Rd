\name{speed_at_true}
\alias{speed_at_true}
\alias{speed_at_true_f32}
\title{Tells you how fast a body moves at a chosen direction on a path}
\description{Tells you how fast a body moves at a chosen direction on a path. Use it to estimate speed near or far from the central body.

The function \code{speed_at_true_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
speed_at_true(p, e, nu, mu)
speed_at_true_f32(p, e, nu, mu)
}
\arguments{
\item{p}{semi-latus rectum in \code{L}; finite and greater than zero.}
\item{e}{dimensionless eccentricity; finite and at least zero.}
\item{nu}{true anomaly in rad; any finite value.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{Speed in \code{L/t}.}
\section{Errors}{It fails when: An input breaks the limits above, the conic radius denominator is nonpositive, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
