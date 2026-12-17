\name{dot}
\alias{dot}
\alias{dot_f32}
\title{Measures how much two directed amounts point along each other}
\description{Measures how much two directed amounts point along each other. Use it to find the part of one vector along another.

The function \code{dot_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
dot(a, b)
dot_f32(a, b)
}
\arguments{
\item{a}{See the function page of the library.}
\item{b}{See the function page of the library.}
}
\value{One number with the product of the input units.}
\section{Errors}{It fails when: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
