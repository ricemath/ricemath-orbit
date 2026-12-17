\name{mean_from_hyperbolic}
\alias{mean_from_hyperbolic}
\alias{mean_from_hyperbolic_f32}
\title{Turns a location on an open escape path into a time coordinate}
\description{Turns a location on an open escape path into a time coordinate. Use it to connect that location to time.

The function \code{mean_from_hyperbolic_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
mean_from_hyperbolic(hyperbolic_anomaly, e)
mean_from_hyperbolic_f32(hyperbolic_anomaly, e)
}
\arguments{
\item{hyperbolic_anomaly}{dimensionless hyperbolic anomaly; any finite value.}
\item{e}{dimensionless eccentricity; finite and greater than one.}
}
\value{Dimensionless hyperbolic mean anomaly.}
\section{Errors}{It fails when: An input breaks the limits above, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
