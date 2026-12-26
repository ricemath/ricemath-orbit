\name{jacobi_constant}
\alias{jacobi_constant}
\alias{jacobi_constant_f32}
\title{Gives the Jacobi constant of a small body near two large bodies}
\description{Gives the Jacobi constant of a small body near two large bodies. Use it to see if an integration keeps its energy or to compare a path with the zero-velocity curves.

The function \code{jacobi_constant_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
jacobi_constant(r, v, m)
jacobi_constant_f32(r, v, m)
}
\arguments{
\item{r}{position in distance units; three finite numbers, not at a body.}
\item{v}{velocity in the rotating frame; three finite numbers.}
\item{m}{mass ratio; finite, greater than zero and at most 1/2.}
}
\value{The Jacobi constant, a number without unit.}
\section{Errors}{It fails when: An input breaks the limits above, or a value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
