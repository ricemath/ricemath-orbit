\name{lambert_multi}
\alias{lambert_multi}
\alias{lambert_multi_f32}
\title{Finds departure and arrival velocities for travel that can include full trips around the central body}
\description{Finds departure and arrival velocities for travel that can include full trips around the central body. Use it to compare longer travel options.

The function \code{lambert_multi_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
lambert_multi(r1, r2, tof, mu, direction, revs, right_branch)
lambert_multi_f32(r1, r2, tof, mu, direction, revs, right_branch)
}
\arguments{
\item{r1}{starting position vector in \code{L}; three finite parts and a nonzero vector.}
\item{r2}{ending position vector in \code{L}; three finite parts and a nonzero vector.}
\item{tof}{travel time in \code{t}; finite and greater than zero.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
\item{direction}{\code{Direction::Prograde} or \code{Direction::Retrograde}; no physical unit.}
\item{revs}{number of full revolutions; integer in \code{[0, 4294967295]}, dimensionless.}
\item{right_branch}{Boolean; \code{true} selects the higher universal-variable solution, \code{false} the lower; ignored when \code{revs = 0}.}
}
\value{\code{Lambert.v1} and \code{Lambert.v2}, each a velocity vector in \code{L/t}.}
\section{Errors}{It fails when: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite, or the equation search cannot finish. It also fails if travel time is below the minimum or the revolution interval is not representable. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
