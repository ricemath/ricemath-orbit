\name{equinoctial_to_state}
\alias{equinoctial_to_state}
\alias{equinoctial_to_state_f32}
\title{Gives position and velocity from path coordinates that also work for circular or untilted orbits}
\description{Gives position and velocity from path coordinates that also work for circular or untilted orbits. Use it when your data uses modified equinoctial elements.

The function \code{equinoctial_to_state_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
equinoctial_to_state(elements, mu)
equinoctial_to_state_f32(elements, mu)
}
\arguments{
\item{elements}{equinoctial input, with the fields and limits above.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{A state with position in \code{L} and velocity in \code{L/t}.}
\section{Errors}{It fails when: An input breaks the limits above, the longitude gives a nonpositive radius denominator, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
