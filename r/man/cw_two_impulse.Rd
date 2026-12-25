\name{cw_two_impulse}
\alias{cw_two_impulse}
\alias{cw_two_impulse_f32}
\title{Finds the two burns that take a chaser to the target and leave it at rest there}
\description{Finds the two burns that take a chaser to the target and leave it at rest there. Use it to plan the last part of a rendezvous.

The function \code{cw_two_impulse_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
cw_two_impulse(state, n, tof)
cw_two_impulse_f32(state, n, tof)
}
\arguments{
\item{state}{See the function page of the library.}
\item{n}{mean motion of the target in rad/s; finite and greater than zero.}
\item{tof}{flight time in s; finite and greater than zero.}
}
\value{Two burns, each three numbers in \code{L/t}: the first at the start and the second at arrival.}
\section{Errors}{It fails when: An input breaks the limits above, the flight time is at a singular time (the function returns an error, not a very large number), or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
