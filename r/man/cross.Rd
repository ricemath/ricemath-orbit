\name{cross}
\alias{cross}
\alias{cross_f32}
\title{Finds a direction perpendicular to two directed amounts}
\description{Finds a direction perpendicular to two directed amounts. Use it to find the plane of orbital motion from position and velocity.

The function \code{cross_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
cross(a, b)
cross_f32(a, b)
}
\arguments{
\item{a}{See the function page of the library.}
\item{b}{See the function page of the library.}
}
\value{A perpendicular vector with the product of the input units.}
\section{Errors}{It fails when: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
