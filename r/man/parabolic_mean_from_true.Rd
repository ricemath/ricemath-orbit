\name{parabolic_mean_from_true}
\alias{parabolic_mean_from_true}
\alias{parabolic_mean_from_true_f32}
\title{Finds the time coordinate at a known direction on a parabolic path}
\description{Finds the time coordinate at a known direction on a parabolic path. Use it to connect a location to time.

The function \code{parabolic_mean_from_true_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
parabolic_mean_from_true(true_anomaly)
parabolic_mean_from_true_f32(true_anomaly)
}
\arguments{
\item{true_anomaly}{true anomaly, with magnitude less than mathematical pi in rad; any finite value.}
}
\value{Dimensionless parabolic mean anomaly.}
\section{Errors}{It fails when: The angle is not finite, lies at or beyond the parabolic asymptote, or gives an answer that is not finite; \code{f64::PI} lies inside mathematical pi, while \code{f32::PI} lies outside. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
