\name{propagate}
\alias{propagate}
\alias{propagate_f32}
\title{Tells you where a body will be and how fast it will move after a time step}
\description{Tells you where a body will be and how fast it will move after a time step. Use it to predict a satellite location from a measured position and velocity.

The function \code{propagate_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
propagate(state, dt, mu)
propagate_f32(state, dt, mu)
}
\arguments{
\item{state}{state input, with the fields and limits above.}
\item{dt}{time step in \code{t}; finite, with either sign or zero.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{A state with position in \code{L} and velocity in \code{L/t}, in the input frame.}
\section{Errors}{It fails when: An input breaks the limits above, the new radius is zero, a calculated value is not finite, or the universal-anomaly search fails. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
