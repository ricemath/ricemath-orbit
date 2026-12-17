\name{state_to_classical}
\alias{state_to_classical}
\alias{state_to_classical_f32}
\title{Finds the size, shape, and orientation of a path from position and velocity}
\description{Finds the size, shape, and orientation of a path from position and velocity. Use it to interpret a measured state.

The function \code{state_to_classical_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
state_to_classical(state, mu)
state_to_classical_f32(state, mu)
}
\arguments{
\item{state}{state input, with the fields and limits above.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{Classical elements with the units and principal angle ranges above.}
\section{Errors}{It fails when: An input breaks the limits above, motion is purely radial and has no orbit plane, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
