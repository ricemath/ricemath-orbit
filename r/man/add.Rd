\name{add}
\alias{add}
\alias{add_f32}
\title{Adds two directed amounts}
\description{Adds two directed amounts. Use it to combine two position changes or two velocity changes.

The function \code{add_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
add(a, b)
add_f32(a, b)
}
\arguments{
\item{a}{See the function page of the library.}
\item{b}{See the function page of the library.}
}
\value{Three-part sum in the input unit.}
\section{Errors}{It fails when: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
