\name{sub}
\alias{sub}
\alias{sub_f32}
\title{Finds the directed change from one amount to another}
\description{Finds the directed change from one amount to another. Use the new vector first and the old vector second.

The function \code{sub_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
sub(a, b)
sub_f32(a, b)
}
\arguments{
\item{a}{See the function page of the library.}
\item{b}{See the function page of the library.}
}
\value{Three-part difference in the input unit.}
\section{Errors}{It fails when: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
