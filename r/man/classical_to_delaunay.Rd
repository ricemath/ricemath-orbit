\name{classical_to_delaunay}
\alias{classical_to_delaunay}
\alias{classical_to_delaunay_f32}
\title{Changes an oval path description into size and angle coordinates used in orbit theory}
\description{Changes an oval path description into size and angle coordinates used in orbit theory. Use it when a calculation needs Delaunay coordinates.

The function \code{classical_to_delaunay_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
classical_to_delaunay(elements, mu)
classical_to_delaunay_f32(elements, mu)
}
\arguments{
\item{elements}{elliptic classical input, with the fields and limits above.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{Delaunay actions \code{big_l}, \code{big_g}, \code{big_h} in \code{L^2/t}, and angles \code{l} (mean anomaly), \code{g} (periapsis argument), \code{h} (node longitude) in rad; supplied angle turns are retained.}
\section{Errors}{It fails when: An input breaks the limits above, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
