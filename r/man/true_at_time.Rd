\name{true_at_time}
\alias{true_at_time}
\alias{true_at_time_f32}
\title{Tells you the direction to a body after a time step}
\description{Tells you the direction to a body after a time step. Use it when you know its path and starting direction.

The function \code{true_at_time_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
true_at_time(p, e, nu0, dt, mu)
true_at_time_f32(p, e, nu0, dt, mu)
}
\arguments{
\item{p}{semi-latus rectum in \code{L}; finite and greater than zero.}
\item{e}{dimensionless eccentricity; finite and at least zero.}
\item{nu0}{starting true anomaly in rad; any finite value.}
\item{dt}{time step in \code{t}; finite, with either sign or zero.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{True anomaly in \code{(-pi, pi]} rad.}
\section{Errors}{It fails when: An input breaks the limits above, the starting point is beyond an asymptote, or a calculation or equation search fails. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
