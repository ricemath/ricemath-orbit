\name{cw_propagate}
\alias{cw_propagate}
\alias{cw_propagate_f32}
\title{Predicts where a chaser is, relative to a target on a circular orbit, after some time}
\description{Predicts where a chaser is, relative to a target on a circular orbit, after some time. Use it to follow a close approach.

The function \code{cw_propagate_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
cw_propagate(state, n, t)
cw_propagate_f32(state, n, t)
}
\arguments{
\item{state}{See the function page of the library.}
\item{n}{mean motion of the target in rad/s; finite and greater than zero.}
\item{t}{elapsed time in s; finite, may be negative.}
}
\value{The position in \code{L} and the velocity in \code{L/t} at time \code{t}.}
\section{Errors}{It fails when: An input breaks the limits above, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
