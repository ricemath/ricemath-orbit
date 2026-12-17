\name{scale}
\alias{scale}
\alias{scale_f32}
\title{Changes the size of a directed amount}
\description{Changes the size of a directed amount. Use it to turn a velocity into a position change by multiplying by time.

The function \code{scale_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
scale(s, a)
scale_f32(s, a)
}
\arguments{
\item{s}{multiplier; any float value, with the unit needed for the calculation.}
\item{a}{three-part vector; any float parts in a common unit.}
}
\value{A vector whose unit is the product of the input units.}
\section{Errors}{It fails when: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
