\name{time_of_flight}
\alias{time_of_flight}
\alias{time_of_flight_f32}
\title{Tells you how long travel takes between two directions on the same path}
\description{Tells you how long travel takes between two directions on the same path. Use it to schedule arrival at a chosen location.

The function \code{time_of_flight_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
time_of_flight(p, e, nu1, nu2, mu)
time_of_flight_f32(p, e, nu1, nu2, mu)
}
\arguments{
\item{p}{semi-latus rectum in \code{L}; finite and greater than zero.}
\item{e}{dimensionless eccentricity; finite and at least zero.}
\item{nu1}{starting true anomaly in rad; any finite value.}
\item{nu2}{ending true anomaly in rad; any finite value.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{Time in \code{t}; in \code{[0, period)} for an ellipse, and signed for an open path.}
\section{Errors}{It fails when: An input breaks the limits above, an endpoint is at or beyond an open-path asymptote, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
