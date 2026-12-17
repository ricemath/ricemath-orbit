\name{eccentric_from_true}
\alias{eccentric_from_true}
\alias{eccentric_from_true_f32}
\title{Finds the helper-circle angle for a known direction on an oval path}
\description{Finds the helper-circle angle for a known direction on an oval path. Use it before you calculate elapsed time.

The function \code{eccentric_from_true_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
eccentric_from_true(true_anomaly, e)
eccentric_from_true_f32(true_anomaly, e)
}
\arguments{
\item{true_anomaly}{true anomaly in rad; any finite value.}
\item{e}{dimensionless eccentricity; finite in \code{[0, 1)}.}
}
\value{Eccentric anomaly in rad, with full turns retained.}
\section{Errors}{It fails when: An input breaks the limits above, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
