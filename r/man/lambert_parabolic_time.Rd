\name{lambert_parabolic_time}
\alias{lambert_parabolic_time}
\alias{lambert_parabolic_time_f32}
\title{Finds the travel time at the boundary between a bound transfer and an escape transfer}
\description{Finds the travel time at the boundary between a bound transfer and an escape transfer. Use it to compare a proposed transfer time with that boundary.

The function \code{lambert_parabolic_time_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
lambert_parabolic_time(r1, r2, mu, direction)
lambert_parabolic_time_f32(r1, r2, mu, direction)
}
\arguments{
\item{r1}{starting position vector in \code{L}; three finite parts and a nonzero vector.}
\item{r2}{ending position vector in \code{L}; three finite parts and a nonzero vector.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
\item{direction}{\code{Direction::Prograde} or \code{Direction::Retrograde}; no physical unit.}
}
\value{Parabolic transfer time in \code{t}.}
\section{Errors}{It fails when: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
