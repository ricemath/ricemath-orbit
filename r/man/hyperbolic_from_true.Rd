\name{hyperbolic_from_true}
\alias{hyperbolic_from_true}
\alias{hyperbolic_from_true_f32}
\title{Finds the helper coordinate for a known direction on an open escape path}
\description{Finds the helper coordinate for a known direction on an open escape path. Use it before you calculate the time at that location.

The function \code{hyperbolic_from_true_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
hyperbolic_from_true(true_anomaly, e)
hyperbolic_from_true_f32(true_anomaly, e)
}
\arguments{
\item{true_anomaly}{true anomaly; it must lie strictly between the hyperbola's asymptotes in rad; any finite value.}
\item{e}{dimensionless eccentricity; finite and greater than one.}
}
\value{Dimensionless hyperbolic anomaly.}
\section{Errors}{It fails when: An input breaks the limits above, the direction is at or beyond an asymptote, or the answer is not finite; full turns are not accepted. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
