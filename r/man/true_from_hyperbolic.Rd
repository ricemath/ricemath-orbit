\name{true_from_hyperbolic}
\alias{true_from_hyperbolic}
\alias{true_from_hyperbolic_f32}
\title{Tells you the direction to a body on an open escape path}
\description{Tells you the direction to a body on an open escape path. Use it when its location is given by the hyperbolic helper coordinate.

The function \code{true_from_hyperbolic_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
true_from_hyperbolic(hyperbolic_anomaly, e)
true_from_hyperbolic_f32(hyperbolic_anomaly, e)
}
\arguments{
\item{hyperbolic_anomaly}{dimensionless hyperbolic anomaly; any finite value.}
\item{e}{dimensionless eccentricity; finite and greater than one.}
}
\value{True anomaly in rad.}
\section{Errors}{It fails when: An input breaks the limits above, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
