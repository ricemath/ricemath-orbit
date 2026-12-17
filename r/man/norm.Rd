\name{norm}
\alias{norm}
\alias{norm_f32}
\title{Tells you the size of a directed amount}
\description{Tells you the size of a directed amount. Use it to get distance from a position vector or speed from a velocity vector.

The function \code{norm_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
norm(a)
norm_f32(a)
}
\arguments{
\item{a}{three-part vector with a common unit; no range checks.}
}
\value{Nonnegative vector length in the input unit for finite inputs.}
\section{Errors}{It fails when: It returns no error; invalid numbers and overflow follow float arithmetic and can produce infinity or NaN. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
