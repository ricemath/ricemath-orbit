\name{hohmann}
\alias{hohmann}
\alias{hohmann_f32}
\title{Tells you the two velocity changes and travel time between circular paths in the same plane}
\description{Tells you the two velocity changes and travel time between circular paths in the same plane. Use it to plan a direct change of orbit height.

The function \code{hohmann_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
hohmann(r1, r2, mu)
hohmann_f32(r1, r2, mu)
}
\arguments{
\item{r1}{starting circular radius in \code{L}; finite and greater than zero.}
\item{r2}{ending circular radius in \code{L}; finite and greater than zero.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{\code{Hohmann.dv1}, \code{dv2} in \code{L/t} and \code{tof} in \code{t}; inward-transfer changes are negative.}
\section{Errors}{It fails when: An input breaks the limits above, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
