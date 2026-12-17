\name{delaunay_to_classical}
\alias{delaunay_to_classical}
\alias{delaunay_to_classical_f32}
\title{Recovers an oval path description from its Delaunay coordinates}
\description{Recovers an oval path description from its Delaunay coordinates. Use it to get size, shape, and orientation for other orbit calculations.

The function \code{delaunay_to_classical_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
delaunay_to_classical(d, mu)
delaunay_to_classical_f32(d, mu)
}
\arguments{
\item{d}{See the function page of the library.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{Elliptic classical elements; \code{p} in \code{L}, \code{e} dimensionless, angles in rad, with supplied angle turns retained.}
\section{Errors}{It fails when: An input breaks the limits above, the ellipse is not representable, a calculated value is not finite, or the equation search fails. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
