\name{lambert_min_energy}
\alias{lambert_min_energy}
\alias{lambert_min_energy_f32}
\title{Finds the oval transfer path with the least orbital energy between two positions}
\description{Finds the oval transfer path with the least orbital energy between two positions. Use its size and travel time as a reference when you compare transfers.

The function \code{lambert_min_energy_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
lambert_min_energy(r1, r2, mu, direction)
lambert_min_energy_f32(r1, r2, mu, direction)
}
\arguments{
\item{r1}{starting position vector in \code{L}; three finite parts and a nonzero vector.}
\item{r2}{ending position vector in \code{L}; three finite parts and a nonzero vector.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
\item{direction}{\code{Direction::Prograde} or \code{Direction::Retrograde}; no physical unit.}
}
\value{A pair \code{(axis, time)}: semi-major axis in \code{L} and transfer time in \code{t}.}
\section{Errors}{It fails when: An input breaks the limits above, the positions are collinear and do not fix a plane, a calculation is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
