\name{true_from_mean}
\alias{true_from_mean}
\alias{true_from_mean_f32}
\title{Tells you the direction to a body from its time coordinate}
\description{Tells you the direction to a body from its time coordinate. Use it when the path can be closed or open.

The function \code{true_from_mean_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
true_from_mean(mean_anomaly, e)
true_from_mean_f32(mean_anomaly, e)
}
\arguments{
\item{mean_anomaly}{finite mean anomaly; rad for an ellipse, dimensionless hyperbolic mean anomaly for a hyperbola, or Barker's parabolic mean anomaly for a parabola.}
\item{e}{dimensionless eccentricity; finite and at least zero.}
}
\value{True anomaly in rad; full turns are retained for an ellipse.}
\section{Errors}{It fails when: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
