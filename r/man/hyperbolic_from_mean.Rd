\name{hyperbolic_from_mean}
\alias{hyperbolic_from_mean}
\alias{hyperbolic_from_mean_f32}
\title{Finds the helper coordinate after a known amount of progress along an open escape path}
\description{Finds the helper coordinate after a known amount of progress along an open escape path. Use it to solve for position from time.

The function \code{hyperbolic_from_mean_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
hyperbolic_from_mean(mean_anomaly, e)
hyperbolic_from_mean_f32(mean_anomaly, e)
}
\arguments{
\item{mean_anomaly}{dimensionless hyperbolic mean anomaly; any finite value.}
\item{e}{dimensionless eccentricity; finite and greater than one.}
}
\value{Dimensionless hyperbolic anomaly.}
\section{Errors}{It fails when: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
