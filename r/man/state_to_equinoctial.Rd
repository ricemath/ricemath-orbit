\name{state_to_equinoctial}
\alias{state_to_equinoctial}
\alias{state_to_equinoctial_f32}
\title{Describes a measured path with coordinates that stay useful near a circle or an untilted plane}
\description{Describes a measured path with coordinates that stay useful near a circle or an untilted plane. Use it to avoid poorly defined classical orientation angles.

The function \code{state_to_equinoctial_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
state_to_equinoctial(state, mu)
state_to_equinoctial_f32(state, mu)
}
\arguments{
\item{state}{state input, with the fields and limits above.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{Modified equinoctial elements, with \code{p} in \code{L}, \code{f}, \code{g}, \code{h}, \code{k} dimensionless, and \code{l} in \code{[0, 2 pi)} rad.}
\section{Errors}{It fails when: An input breaks the limits above, motion is radial, inclination is pi, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
