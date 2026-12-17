\name{stumpff_c3}
\alias{stumpff_c3}
\alias{stumpff_c3_f32}
\title{Calculates a helper value for a calculation of time and position that works for open and closed paths}
\description{Calculates a helper value for a calculation of time and position that works for open and closed paths. Use it when you implement a universal-variable calculation.

The function \code{stumpff_c3_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
stumpff_c3(psi)
stumpff_c3_f32(psi)
}
\arguments{
\item{psi}{dimensionless universal-variable argument \code{alpha * chi^2}; any finite value.}
}
\value{Dimensionless helper value; at zero the value is one sixth.}
\section{Errors}{It fails when: The input is not finite or the result overflows the selected float type. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
