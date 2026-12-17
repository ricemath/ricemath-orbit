\name{mean_from_eccentric}
\alias{mean_from_eccentric}
\alias{mean_from_eccentric_f32}
\title{Turns an oval path location into a time coordinate}
\description{Turns an oval path location into a time coordinate. Use it to connect that location to time.

The function \code{mean_from_eccentric_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
mean_from_eccentric(eccentric_anomaly, e)
mean_from_eccentric_f32(eccentric_anomaly, e)
}
\arguments{
\item{eccentric_anomaly}{eccentric anomaly in rad; any finite value.}
\item{e}{dimensionless eccentricity; finite in \code{[0, 1)}.}
}
\value{Elliptic mean anomaly in rad, with full turns retained.}
\section{Errors}{It fails when: An input breaks the limits above, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
