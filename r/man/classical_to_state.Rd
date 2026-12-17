\name{classical_to_state}
\alias{classical_to_state}
\alias{classical_to_state_f32}
\title{Gives position and velocity from six path coordinates}
\description{Gives position and velocity from six path coordinates. Use it when your orbit data describes the size, shape, tilt, and current angle.

The function \code{classical_to_state_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
classical_to_state(elements, mu)
classical_to_state_f32(elements, mu)
}
\arguments{
\item{elements}{classical input, with the fields and limits above.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{A state with position in \code{L} and velocity in \code{L/t}.}
\section{Errors}{It fails when: An input breaks the limits above, the angle has no point on the conic, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
