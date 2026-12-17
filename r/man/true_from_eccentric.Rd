\name{true_from_eccentric}
\alias{true_from_eccentric}
\alias{true_from_eccentric_f32}
\title{Tells you where a body is on an oval path from its helper-circle angle}
\description{Tells you where a body is on an oval path from its helper-circle angle. Use it to turn that angle into a direction from the central body.

The function \code{true_from_eccentric_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
true_from_eccentric(eccentric_anomaly, e)
true_from_eccentric_f32(eccentric_anomaly, e)
}
\arguments{
\item{eccentric_anomaly}{eccentric anomaly in rad; any finite value.}
\item{e}{dimensionless eccentricity; finite in \code{[0, 1)}.}
}
\value{True anomaly in rad, with full turns retained.}
\section{Errors}{It fails when: An input breaks the limits above, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
