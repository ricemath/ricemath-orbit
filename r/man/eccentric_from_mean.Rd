\name{eccentric_from_mean}
\alias{eccentric_from_mean}
\alias{eccentric_from_mean_f32}
\title{Finds the helper-circle angle after a known amount of progress around an oval path}
\description{Finds the helper-circle angle after a known amount of progress around an oval path. Use it to solve for position from a time coordinate.

The function \code{eccentric_from_mean_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
eccentric_from_mean(mean_anomaly, e)
eccentric_from_mean_f32(mean_anomaly, e)
}
\arguments{
\item{mean_anomaly}{elliptic mean anomaly in rad; any finite value.}
\item{e}{dimensionless eccentricity; finite in \code{[0, 1)}.}
}
\value{Eccentric anomaly in rad, with full turns retained.}
\section{Errors}{It fails when: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
