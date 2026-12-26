\name{cr3bp_mass_ratio}
\alias{cr3bp_mass_ratio}
\alias{cr3bp_mass_ratio_f32}
\title{Gives the mass ratio of a two-body system for the three-body problem}
\description{Gives the mass ratio of a two-body system for the three-body problem. Use it to set up the other three-body calls.

The function \code{cr3bp_mass_ratio_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
cr3bp_mass_ratio(m1, m2)
cr3bp_mass_ratio_f32(m1, m2)
}
\arguments{
\item{m1}{mass of the larger body in any one unit; finite and greater than zero.}
\item{m2}{mass of the smaller body in the same unit; finite, greater than zero and at most \code{m1}.}
}
\value{The ratio \code{m2/(m1+m2)}, a number in \code{(0, 1/2]}.}
\section{Errors}{It fails when: \code{m1} or \code{m2} breaks the limits above. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
