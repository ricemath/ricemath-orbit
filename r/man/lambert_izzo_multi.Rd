\name{lambert_izzo_multi}
\alias{lambert_izzo_multi}
\alias{lambert_izzo_multi_f32}
\title{Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body}
\description{Finds departure and arrival velocities by the Izzo method for travel that can include full trips around the central body. Use it to compare longer travel options.

The function \code{lambert_izzo_multi_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
lambert_izzo_multi(r1, r2, tof, mu, direction, revs, right_branch)
lambert_izzo_multi_f32(r1, r2, tof, mu, direction, revs, right_branch)
}
\arguments{
\item{r1}{starting position vector in \code{L}; three finite parts and a nonzero vector.}
\item{r2}{ending position vector in \code{L}; three finite parts and a nonzero vector.}
\item{tof}{travel time in \code{t}; finite and greater than zero.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
\item{direction}{\code{Direction::Prograde} or \code{Direction::Retrograde}; no physical unit.}
\item{revs}{number of full revolutions; integer in \code{[0, 65535]}, dimensionless.}
\item{right_branch}{Boolean; \code{true} selects the root with larger \code{x}, \code{false} the other; ignored when \code{revs = 0}. Larger \code{x} is the low universal-variable branch, so this flag is the opposite of \code{lambert_multi}.}
}
\value{\code{Lambert.v1} and \code{Lambert.v2}, each a velocity vector in \code{L/t}.}
\section{Errors}{It fails when: An input breaks the limits above, the positions are collinear and do not fix a plane, or a calculation is not finite. It also fails if \code{revs} is above 65535 or travel time is below the minimum. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
