\name{equinoctial_to_classical}
\alias{equinoctial_to_classical}
\alias{equinoctial_to_classical_f32}
\title{Changes modified equinoctial coordinates into familiar size, shape, and orientation angles}
\description{Changes modified equinoctial coordinates into familiar size, shape, and orientation angles. Use it to display or exchange orbit data.

The function \code{equinoctial_to_classical_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
equinoctial_to_classical(elements)
equinoctial_to_classical_f32(elements)
}
\arguments{
\item{elements}{equinoctial input, with the fields and limits above.}
}
\value{Classical elements; \code{raan} and \code{argp} in \code{[0, 2 pi)}, \code{nu} in \code{(-pi, pi]}, \code{i} in \code{[0, pi]} rad; zero tilt or eccentricity uses zero node or periapsis longitude.}
\section{Errors}{It fails when: An input breaks the limits above, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
