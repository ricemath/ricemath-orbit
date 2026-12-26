\name{constant_acceleration_time}
\alias{constant_acceleration_time}
\alias{constant_acceleration_time_f32}
\title{Gives the time of a burn at a steady push}
\description{Gives the time of a burn at a steady push. Use it to turn a speed change into a duration.

The function \code{constant_acceleration_time_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
constant_acceleration_time(dv, a)
constant_acceleration_time_f32(dv, a)
}
\arguments{
\item{dv}{speed change in \code{L/t}; finite and at least zero.}
\item{a}{acceleration in \code{L/t^2}; finite and greater than zero.}
}
\value{The time in s when \code{dv} is in \code{L/s}.}
\section{Errors}{It fails when: An input breaks the limits above, or the result is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
