\name{cw_state_transition}
\alias{cw_state_transition}
\alias{cw_state_transition_f32}
\title{Gives the matrix that moves a small relative state forward in time near a target on a circular orbit}
\description{Gives the matrix that moves a small relative state forward in time near a target on a circular orbit. Use it to propagate many states with one matrix.

The function \code{cw_state_transition_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
cw_state_transition(n, t)
cw_state_transition_f32(n, t)
}
\arguments{
\item{n}{mean motion of the target in rad/s; finite and greater than zero.}
\item{t}{elapsed time in s; finite, may be negative.}
}
\value{A 6 by 6 matrix of numbers, row by row.}
\section{Errors}{It fails when: \code{n} or \code{t} breaks the limits above, or an entry is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
