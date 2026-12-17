\name{classical_to_equinoctial}
\alias{classical_to_equinoctial}
\alias{classical_to_equinoctial_f32}
\title{Changes a description by size and angles into coordinates suited to nearly circular or untilted paths}
\description{Changes a description by size and angles into coordinates suited to nearly circular or untilted paths. Use it before calculations that need those coordinates.

The function \code{classical_to_equinoctial_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
classical_to_equinoctial(elements)
classical_to_equinoctial_f32(elements)
}
\arguments{
\item{elements}{classical input, with the fields and limits above.}
}
\value{Modified equinoctial elements; \code{p} in \code{L}, \code{f}, \code{g}, \code{h}, \code{k} dimensionless, and \code{l} in rad with turns retained.}
\section{Errors}{It fails when: An input breaks the limits above, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
