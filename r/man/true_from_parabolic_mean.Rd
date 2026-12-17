\name{true_from_parabolic_mean}
\alias{true_from_parabolic_mean}
\alias{true_from_parabolic_mean_f32}
\title{Tells you the direction to a body on the boundary between a bound orbit and escape}
\description{Tells you the direction to a body on the boundary between a bound orbit and escape. Use it when you know the parabolic time coordinate.

The function \code{true_from_parabolic_mean_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
true_from_parabolic_mean(mean_anomaly)
true_from_parabolic_mean_f32(mean_anomaly)
}
\arguments{
\item{mean_anomaly}{dimensionless parabolic mean anomaly from Barker's equation; any finite value.}
}
\value{True anomaly in rad.}
\section{Errors}{It fails when: An input breaks the limits above, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
