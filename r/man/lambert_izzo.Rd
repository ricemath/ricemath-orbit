\name{lambert_izzo}
\alias{lambert_izzo}
\alias{lambert_izzo_f32}
\title{Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method}
\description{Finds the departure and arrival velocities needed to reach a chosen place at a chosen time, by the Izzo method. Use it to plan travel with less than one full revolution.

The function \code{lambert_izzo_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
lambert_izzo(r1, r2, tof, mu, direction)
lambert_izzo_f32(r1, r2, tof, mu, direction)
}
\arguments{
\item{r1}{starting position vector in \code{L}; three finite parts and a nonzero vector.}
\item{r2}{ending position vector in \code{L}; three finite parts and a nonzero vector.}
\item{tof}{travel time in \code{t}; finite and greater than zero.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
\item{direction}{\code{Direction::Prograde} or \code{Direction::Retrograde}; no physical unit.}
}
\value{\code{Lambert.v1} and \code{Lambert.v2}, each a velocity vector in \code{L/t}.}
\section{Errors}{It fails when: An input breaks the limits above, the positions are collinear and do not fix a plane, or a calculation is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
